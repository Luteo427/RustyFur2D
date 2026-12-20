# Записи 931001–932000

[По модулям](README.md) · [Предыдущий том](symbols-0931.md) · [Следующий том](symbols-0933.md)

<a id="sym-931001"></a>

## SetDW

Shaders/Public/LaneVectorization.ush, строка 652 · function

```
void SetDW(inout uint DW[1],const uint Index,uint V)
```

AST · строки 652–655

```
654 Записывает в DW[Index] значение V
```

<a id="sym-931002"></a>

## SetDW

Shaders/Public/LaneVectorization.ush, строка 657 · function

```
void SetDW(inout uint DW[2],const uint Index,uint V)
```

AST · строки 657–660

```
659 Записывает в DW[Index] значение V
```

<a id="sym-931003"></a>

## SetDW

Shaders/Public/LaneVectorization.ush, строка 662 · function

```
void SetDW(inout uint DW[3],const uint Index,uint V)
```

AST · строки 662–665

```
664 Записывает в DW[Index] значение V
```

<a id="sym-931004"></a>

## SetDW

Shaders/Public/LaneVectorization.ush, строка 667 · function

```
void SetDW(inout uint DW[4],const uint Index,uint V)
```

AST · строки 667–670

```
669 Записывает в DW[Index] значение V
```

<a id="sym-931005"></a>

## WriteDwordToLDS

Shaders/Public/LaneVectorization.ush, строка 678 · function

```
void WriteDwordToLDS(const uint SharedIndex,uint V)
```

AST · строки 678–681

```
680 Записывает в SharedData[SharedIndex] значение V
```

<a id="sym-931006"></a>

## ReadDwordFromLDS

Shaders/Public/LaneVectorization.ush, строка 683 · function

```
uint ReadDwordFromLDS(const uint SharedIndex)
```

Возвращает результат индексирования SharedData значением SharedIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SharedData.

AST · строки 683–686

```
685 Возвращает SharedData[SharedIndex]
```

<a id="sym-931007"></a>

## AtomicIncrementLDSDword

Shaders/Public/LaneVectorization.ush, строка 688 · function

```
void AtomicIncrementLDSDword(const uint SharedIndex,uint V)
```

Передаёт управление InterlockedAdd с аргументами /* inout */ SharedData[SharedIndex], V. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает InterlockedAdd(/* inout */ SharedData[SharedIndex], V)
```

<a id="sym-931008"></a>

## WriteVectorToLDS

Shaders/Public/LaneVectorization.ush, строка 694 · function

```
void WriteVectorToLDS(const uint SharedIndex,vector<ScalarType,VectorSize> V)
```

AST с фрагментами · строки 694–718

```
698 Объявляет — uint DW[GetVectorDwordSize(ScalarType, VectorSize)];
699 Вызывает PackVectorToDwords(V, /* out */ DW)
701 Если (GetVectorDwordSize(ScalarType, VectorSize) == 1)
703   Записывает в SharedData[SharedIndex + 0 * LDS_SIZE] значение GetDW(DW, 0)
705 Иначе
705   Если (GetVectorDwordSize(ScalarType, VectorSize) == 2)
707     Записывает в SharedData[SharedIndex + 0 * LDS_SIZE] значение GetDW(DW, 0)
708     Записывает в SharedData[SharedIndex + 1 * LDS_SIZE] значение GetDW(DW, 1)
710   Иначе
712     Объявляет — UNROLL for (uint i = 0;
713     Операция — i < GetVectorDwordSize(ScalarType, VectorSize)
713     Фрагмент с неоднозначным синтаксисом — i++)
715     Записывает в SharedData[SharedIndex + i * LDS_SIZE] значение GetDW(DW, i)
```

<a id="sym-931009"></a>

## ReadVectorFromLDS

Shaders/Public/LaneVectorization.ush, строка 721 · function

```
void ReadVectorFromLDS(const uint SharedIndex,out vector<ScalarType,VectorSize> V)
```

AST с фрагментами · строки 721–743

```
723 Объявляет — uint DW[GetVectorDwordSize(ScalarType, VectorSize)];
725 Если (GetVectorDwordSize(ScalarType, VectorSize) == 1)
727   Вызывает SetDW(DW, 0, SharedData[SharedIndex + 0 * LDS_SIZE])
729 Иначе
729   Если (GetVectorDwordSize(ScalarType, VectorSize) == 2)
731     Вызывает SetDW(DW, 0, SharedData[SharedIndex + 0 * LDS_SIZE])
732     Вызывает SetDW(DW, 1, SharedData[SharedIndex + 1 * LDS_SIZE])
734   Иначе
736     Объявляет — UNROLL for (uint i = 0;
737     Операция — i < GetVectorDwordSize(ScalarType, VectorSize)
737     Фрагмент с неоднозначным синтаксисом — i++)
739     Вызывает SetDW(DW, i, SharedData[SharedIndex + i * LDS_SIZE])
742 Вызывает UnpackDwordsToVector(DW, /* out */ V)
```

<a id="sym-931010"></a>

## FRegisters_S_OneVector::GetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 778 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,RegisterRowSize> FRegisters_S_OneVector::GetRegisterRow(const uint RegisterRowIndex)
```

AST · строки 778–781

```
780 Возвращает E
```

<a id="sym-931011"></a>

## FRegisters_S_OneVector::SetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 784 · function

```
CALL_SITE_DEBUGLOC void FRegisters_S_OneVector::SetRegisterRow(const uint RegisterRowIndex,vector<ScalarType,RegisterRowSize> RegisterRow)
```

Выполняет присваивание E из RegisterRow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 784–787

```
786 Записывает в E значение RegisterRow
```

<a id="sym-931012"></a>

## FRegisters_S_OneVector::GetElement

Shaders/Public/LaneVectorization.ush, строка 793 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> FRegisters_S_OneVector::GetElement(const uint ElementIndex)
```

AST · строки 793–796

```
795 Возвращает E
```

<a id="sym-931013"></a>

## FRegisters_S_OneVector::SetElement

Shaders/Public/LaneVectorization.ush, строка 799 · function

```
CALL_SITE_DEBUGLOC void FRegisters_S_OneVector::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

Выполняет присваивание E из Element. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 799–802

```
801 Записывает в E значение Element
```

<a id="sym-931014"></a>

## FRegisters_S_OneVector::WaveBroadcastElement

Shaders/Public/LaneVectorization.ush, строка 804 · function

```
vector<ScalarType,VectorSize> FRegisters_S_OneVector::WaveBroadcastElement(const FWaveBroadcastSettings BroadcastSettings,const uint ElementIndex)
```

AST · строки 804–807

```
806 Возвращает WaveBroadcast(BroadcastSettings, GetElement(ElementIndex))
```

<a id="sym-931015"></a>

## FRegisters_S_OneVector::GetElementComponent

Shaders/Public/LaneVectorization.ush, строка 813 · function

```
CALL_SITE_DEBUGLOC ScalarType FRegisters_S_OneVector::GetElementComponent(const uint ElementIndex,const uint ComponentIndex)
```

Возвращает результат индексирования E значением ComponentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа E.

AST · строки 813–816

```
815 Возвращает E[ComponentIndex]
```

<a id="sym-931016"></a>

## FRegisters_S_OneVector::SetElementComponent

Shaders/Public/LaneVectorization.ush, строка 819 · function

```
CALL_SITE_DEBUGLOC void FRegisters_S_OneVector::SetElementComponent(const uint ElementIndex,const uint ComponentIndex,ScalarType Component)
```

AST · строки 819–822

```
821 Записывает в E[ComponentIndex] значение Component
```

<a id="sym-931017"></a>

## FRegisters_AoS_VectorArray::GetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 845 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,RegisterRowSize> FRegisters_AoS_VectorArray::GetRegisterRow(const uint RegisterRowIndex)
```

Возвращает результат индексирования Array значением RegisterRowIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

AST · строки 845–848

```
847 Возвращает Array[RegisterRowIndex]
```

<a id="sym-931018"></a>

## FRegisters_AoS_VectorArray::SetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 851 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_VectorArray::SetRegisterRow(const uint RegisterRowIndex,vector<ScalarType,RegisterRowSize> RegisterRow)
```

AST · строки 851–854

```
853 Записывает в Array[RegisterRowIndex] значение RegisterRow
```

<a id="sym-931019"></a>

## FRegisters_AoS_VectorArray::GetElement

Shaders/Public/LaneVectorization.ush, строка 860 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> FRegisters_AoS_VectorArray::GetElement(const uint ElementIndex)
```

Возвращает результат индексирования Array значением ElementIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

AST · строки 860–863

```
862 Возвращает Array[ElementIndex]
```

<a id="sym-931020"></a>

## FRegisters_AoS_VectorArray::SetElement

Shaders/Public/LaneVectorization.ush, строка 866 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_VectorArray::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

AST · строки 866–869

```
868 Записывает в Array[ElementIndex] значение Element
```

<a id="sym-931021"></a>

## FRegisters_AoS_VectorArray::WaveBroadcastElement

Shaders/Public/LaneVectorization.ush, строка 871 · function

```
vector<ScalarType,VectorSize> FRegisters_AoS_VectorArray::WaveBroadcastElement(const FWaveBroadcastSettings BroadcastSettings,const uint ElementIndex)
```

AST · строки 871–874

```
873 Возвращает WaveBroadcast(BroadcastSettings, GetElement(ElementIndex))
```

<a id="sym-931022"></a>

## FRegisters_AoS_VectorArray::GetElementComponent

Shaders/Public/LaneVectorization.ush, строка 880 · function

```
CALL_SITE_DEBUGLOC ScalarType FRegisters_AoS_VectorArray::GetElementComponent(const uint ElementIndex,const uint ComponentIndex)
```

AST · строки 880–883

```
882 Возвращает Array[ElementIndex][ComponentIndex]
```

<a id="sym-931023"></a>

## FRegisters_AoS_VectorArray::SetElementComponent

Shaders/Public/LaneVectorization.ush, строка 886 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_VectorArray::SetElementComponent(const uint ElementIndex,const uint ComponentIndex,ScalarType Component)
```

AST · строки 886–889

```
888 Записывает в Array[ElementIndex][ComponentIndex] значение Component
```

<a id="sym-931024"></a>

## FRegisters_AoS_Matrix::GetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 912 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,RegisterRowSize> FRegisters_AoS_Matrix::GetRegisterRow(const uint RegisterRowIndex)
```

Возвращает результат индексирования M значением RegisterRowIndex. Проверка допустимости индекса внутри оператора [] зависит от типа M.

AST · строки 912–915

```
914 Возвращает M[RegisterRowIndex]
```

<a id="sym-931025"></a>

## FRegisters_AoS_Matrix::SetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 918 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_Matrix::SetRegisterRow(const uint RegisterRowIndex,vector<ScalarType,RegisterRowSize> RegisterRow)
```

AST · строки 918–921

```
920 Записывает в M[RegisterRowIndex] значение RegisterRow
```

<a id="sym-931026"></a>

## FRegisters_AoS_Matrix::GetElement

Shaders/Public/LaneVectorization.ush, строка 927 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> FRegisters_AoS_Matrix::GetElement(const uint ElementIndex)
```

Возвращает результат индексирования M значением ElementIndex. Проверка допустимости индекса внутри оператора [] зависит от типа M.

AST · строки 927–930

```
929 Возвращает M[ElementIndex]
```

<a id="sym-931027"></a>

## FRegisters_AoS_Matrix::SetElement

Shaders/Public/LaneVectorization.ush, строка 933 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_Matrix::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

AST · строки 933–936

```
935 Записывает в M[ElementIndex] значение Element
```

<a id="sym-931028"></a>

## FRegisters_AoS_Matrix::WaveBroadcastElement

Shaders/Public/LaneVectorization.ush, строка 938 · function

```
vector<ScalarType,VectorSize> FRegisters_AoS_Matrix::WaveBroadcastElement(const FWaveBroadcastSettings BroadcastSettings,const uint ElementIndex)
```

AST · строки 938–941

```
940 Возвращает WaveBroadcast(BroadcastSettings, GetElement(ElementIndex))
```

<a id="sym-931029"></a>

## FRegisters_AoS_Matrix::GetElementComponent

Shaders/Public/LaneVectorization.ush, строка 947 · function

```
CALL_SITE_DEBUGLOC ScalarType FRegisters_AoS_Matrix::GetElementComponent(const uint ElementIndex,const uint ComponentIndex)
```

AST · строки 947–950

```
949 Возвращает M[ElementIndex][ComponentIndex]
```

<a id="sym-931030"></a>

## FRegisters_AoS_Matrix::SetElementComponent

Shaders/Public/LaneVectorization.ush, строка 953 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_Matrix::SetElementComponent(const uint ElementIndex,const uint ComponentIndex,ScalarType Component)
```

AST · строки 953–956

```
955 Записывает в M[ElementIndex][ComponentIndex] значение Component
```

<a id="sym-931031"></a>

## FRegisters_SoA_Matrix::GetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 979 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,RegisterRowSize> FRegisters_SoA_Matrix::GetRegisterRow(const uint RegisterRowIndex)
```

Возвращает результат индексирования M значением RegisterRowIndex. Проверка допустимости индекса внутри оператора [] зависит от типа M.

AST · строки 979–982

```
981 Возвращает M[RegisterRowIndex]
```

<a id="sym-931032"></a>

## FRegisters_SoA_Matrix::SetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 985 · function

```
CALL_SITE_DEBUGLOC void FRegisters_SoA_Matrix::SetRegisterRow(const uint RegisterRowIndex,vector<ScalarType,RegisterRowSize> RegisterRow)
```

AST · строки 985–988

```
987 Записывает в M[RegisterRowIndex] значение RegisterRow
```

<a id="sym-931033"></a>

## FRegisters_SoA_Matrix::GetElement

Shaders/Public/LaneVectorization.ush, строка 994 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> FRegisters_SoA_Matrix::GetElement(const uint ElementIndex)
```

AST с фрагментами · строки 994–1016

```
996 Объявляет — vector<ScalarType, VectorSize> Element;
997 Если (VectorSize == 1)
999   Записывает в Element[0] значение M[0][ElementIndex]
1001 Иначе
1001   Если (VectorSize == 3)
1003     Записывает в Element[0] значение M[0][ElementIndex]
1004     Записывает в Element[1] значение M[1][ElementIndex]
1005     Записывает в Element[2] значение M[2][ElementIndex]
1007   Иначе
1009     Объявляет — UNROLL for (uint ComponentIndex = 0;
1010     Операция — ComponentIndex < VectorSize
1010     Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1012     Записывает в Element[ComponentIndex] значение M[ComponentIndex][ElementIndex]
1015 Возвращает Element
```

<a id="sym-931034"></a>

## FRegisters_SoA_Matrix::SetElement

Shaders/Public/LaneVectorization.ush, строка 1019 · function

```
CALL_SITE_DEBUGLOC void FRegisters_SoA_Matrix::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

AST с фрагментами · строки 1019–1039

```
1021 Если (VectorSize == 1)
1023   Записывает в M[0][ElementIndex] значение Element[0]
1025 Иначе
1025   Если (VectorSize == 3)
1027     Записывает в M[0][ElementIndex] значение Element[0]
1028     Записывает в M[1][ElementIndex] значение Element[1]
1029     Записывает в M[2][ElementIndex] значение Element[2]
1031   Иначе
1033     Объявляет — UNROLL for (uint ComponentIndex = 0;
1034     Операция — ComponentIndex < VectorSize
1034     Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1036     Записывает в M[ComponentIndex][ElementIndex] значение Element[ComponentIndex]
```

<a id="sym-931035"></a>

## FRegisters_SoA_Matrix::WaveBroadcastElement

Shaders/Public/LaneVectorization.ush, строка 1041 · function

```
vector<ScalarType,VectorSize> FRegisters_SoA_Matrix::WaveBroadcastElement(const FWaveBroadcastSettings BroadcastSettings,const uint ElementIndex)
```

AST с фрагментами · строки 1041–1064

```
1043 Объявляет — vector<ScalarType, VectorSize> Element;
1045 Если (VectorSize == 1)
1047   Записывает в Element[0] значение WaveBroadcast(BroadcastSettings, M[0])[ElementIndex]
1049 Иначе
1049   Если (VectorSize == 3)
1051     Записывает в Element[0] значение WaveBroadcast(BroadcastSettings, M[0])[ElementIndex]
1052     Записывает в Element[1] значение WaveBroadcast(BroadcastSettings, M[1])[ElementIndex]
1053     Записывает в Element[2] значение WaveBroadcast(BroadcastSettings, M[2])[ElementIndex]
1055   Иначе
1057     Объявляет — UNROLL for (uint ComponentIndex = 0;
1058     Операция — ComponentIndex < VectorSize
1058     Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1060     Записывает в Element[ComponentIndex] значение WaveBroadcast(BroadcastSettings, M[ComponentIndex])[ElementIndex]
1063 Возвращает Element
```

<a id="sym-931036"></a>

## FRegisters_SoA_Matrix::GetElementComponent

Shaders/Public/LaneVectorization.ush, строка 1070 · function

```
CALL_SITE_DEBUGLOC ScalarType FRegisters_SoA_Matrix::GetElementComponent(const uint ElementIndex,const uint ComponentIndex)
```

AST · строки 1070–1073

```
1072 Возвращает M[ComponentIndex][ElementIndex]
```

<a id="sym-931037"></a>

## FRegisters_SoA_Matrix::SetElementComponent

Shaders/Public/LaneVectorization.ush, строка 1076 · function

```
CALL_SITE_DEBUGLOC void FRegisters_SoA_Matrix::SetElementComponent(const uint ElementIndex,const uint ComponentIndex,ScalarType Component)
```

AST · строки 1076–1079

```
1078 Записывает в M[ComponentIndex][ElementIndex] значение Component
```

<a id="sym-931038"></a>

## FRegisters_AoS_PairArray::GetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 1102 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,RegisterRowSize> FRegisters_AoS_PairArray::GetRegisterRow(const uint RegisterRowIndex)
```

Возвращает результат индексирования M значением RegisterRowIndex. Проверка допустимости индекса внутри оператора [] зависит от типа M.

AST · строки 1102–1105

```
1104 Возвращает M[RegisterRowIndex]
```

<a id="sym-931039"></a>

## FRegisters_AoS_PairArray::SetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 1108 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_PairArray::SetRegisterRow(const uint RegisterRowIndex,vector<ScalarType,RegisterRowSize> RegisterRow)
```

AST · строки 1108–1111

```
1110 Записывает в M[RegisterRowIndex] значение RegisterRow
```

<a id="sym-931040"></a>

## FRegisters_AoS_PairArray::GetElement

Shaders/Public/LaneVectorization.ush, строка 1117 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> FRegisters_AoS_PairArray::GetElement(const uint ElementIndex)
```

AST с фрагментами · строки 1117–1126

```
1119 Объявляет — vector<ScalarType, VectorSize> Element;
1120 Объявляет — UNROLL for (uint ComponentIndex = 0;
1121 Операция — ComponentIndex < VectorSize
1121 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1123 Записывает в Element[ComponentIndex] значение GetElementComponent(ElementIndex, ComponentIndex)
1125 Возвращает Element
```

<a id="sym-931041"></a>

## FRegisters_AoS_PairArray::SetElement

Shaders/Public/LaneVectorization.ush, строка 1129 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_PairArray::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

AST с фрагментами · строки 1129–1136

```
1131 Объявляет — UNROLL for (uint ComponentIndex = 0;
1132 Операция — ComponentIndex < VectorSize
1132 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1134 Вызывает SetElementComponent(ElementIndex, ComponentIndex, Element[ComponentIndex])
```

<a id="sym-931042"></a>

## FRegisters_AoS_PairArray::WaveBroadcastElement

Shaders/Public/LaneVectorization.ush, строка 1138 · function

```
vector<ScalarType,VectorSize> FRegisters_AoS_PairArray::WaveBroadcastElement(const FWaveBroadcastSettings BroadcastSettings,const uint ElementIndex)
```

AST с фрагментами · строки 1138–1169

```
1140 Объявляет — vector<ScalarType, VectorSize> Element;
1141 Если (sizeof(ScalarType) == 4)
1143   Объявляет — UNROLL for (uint ComponentIndex = 0;
1144   Операция — ComponentIndex < VectorSize
1144   Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1146   Объявляет — const uint ArrayIndex = ComponentIndex + VectorSize * ElementIndex;
1147   Записывает в Element[ComponentIndex] значение WaveBroadcast(BroadcastSettings, M[ArrayIndex / 2u][ArrayIndex % 2u])
1150 Иначе
1152   Объявляет — const uint FirstArrayIndex = VectorSize * ElementIndex;
1154   Объявляет — vector<ScalarType, RegisterRowSize> BroadcastedArray[(VectorSize + 1u) / 2u];
1155   Объявляет — UNROLL for (uint BroadcastIndex = 0;
1156   Операция — BroadcastIndex < ((VectorSize + 1u) / 2u)
1156   Фрагмент с неоднозначным синтаксисом — BroadcastIndex++)
1158   Записывает в BroadcastedArray[BroadcastIndex] значение WaveBroadcast(BroadcastSettings, M[FirstArrayIndex / 2u + BroadcastIndex])
1161   Объявляет — UNROLL for (uint ComponentIndex = 0;
1162   Операция — ComponentIndex < VectorSize
1162   Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1164   Объявляет — const uint BroadcastedArrayIndex = ComponentIndex + VectorSize * ElementIndex - (FirstArrayIndex / 2u) * 2u;
1165   Записывает в Element[ComponentIndex] значение BroadcastedArray[BroadcastedArrayIndex / 2u][BroadcastedArrayIndex % 2u]
1168 Возвращает Element
```

<a id="sym-931043"></a>

## FRegisters_AoS_PairArray::GetElementComponent

Shaders/Public/LaneVectorization.ush, строка 1175 · function

```
CALL_SITE_DEBUGLOC ScalarType FRegisters_AoS_PairArray::GetElementComponent(const uint ElementIndex,const uint ComponentIndex)
```

AST · строки 1175–1179

```
1177 Объявляет — const uint ArrayIndex = ComponentIndex + VectorSize * ElementIndex;
1178 Возвращает M[ArrayIndex / 2u][ArrayIndex % 2u]
```

<a id="sym-931044"></a>

## FRegisters_AoS_PairArray::SetElementComponent

Shaders/Public/LaneVectorization.ush, строка 1182 · function

```
CALL_SITE_DEBUGLOC void FRegisters_AoS_PairArray::SetElementComponent(const uint ElementIndex,const uint ComponentIndex,ScalarType Component)
```

AST · строки 1182–1186

```
1184 Объявляет — const uint ArrayIndex = ComponentIndex + VectorSize * ElementIndex;
1185 Записывает в M[ArrayIndex / 2u][ArrayIndex % 2u] значение Component
```

<a id="sym-931045"></a>

## FRegisters_SoA_PairArray::GetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 1209 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,RegisterRowSize> FRegisters_SoA_PairArray::GetRegisterRow(const uint RegisterRowIndex)
```

Возвращает результат индексирования M значением RegisterRowIndex. Проверка допустимости индекса внутри оператора [] зависит от типа M.

AST · строки 1209–1212

```
1211 Возвращает M[RegisterRowIndex]
```

<a id="sym-931046"></a>

## FRegisters_SoA_PairArray::SetRegisterRow

Shaders/Public/LaneVectorization.ush, строка 1215 · function

```
CALL_SITE_DEBUGLOC void FRegisters_SoA_PairArray::SetRegisterRow(const uint RegisterRowIndex,vector<ScalarType,RegisterRowSize> RegisterRow)
```

AST · строки 1215–1218

```
1217 Записывает в M[RegisterRowIndex] значение RegisterRow
```

<a id="sym-931047"></a>

## FRegisters_SoA_PairArray::GetElement

Shaders/Public/LaneVectorization.ush, строка 1224 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> FRegisters_SoA_PairArray::GetElement(const uint ElementIndex)
```

AST с фрагментами · строки 1224–1233

```
1226 Объявляет — vector<ScalarType, VectorSize> Element;
1227 Объявляет — UNROLL for (uint ComponentIndex = 0;
1228 Операция — ComponentIndex < VectorSize
1228 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1230 Записывает в Element[ComponentIndex] значение GetElementComponent(ElementIndex, ComponentIndex)
1232 Возвращает Element
```

<a id="sym-931048"></a>

## FRegisters_SoA_PairArray::SetElement

Shaders/Public/LaneVectorization.ush, строка 1236 · function

```
CALL_SITE_DEBUGLOC void FRegisters_SoA_PairArray::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

AST с фрагментами · строки 1236–1243

```
1238 Объявляет — UNROLL for (uint ComponentIndex = 0;
1239 Операция — ComponentIndex < VectorSize
1239 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1241 Вызывает SetElementComponent(ElementIndex, ComponentIndex, Element[ComponentIndex])
```

<a id="sym-931049"></a>

## FRegisters_SoA_PairArray::WaveBroadcastElement

Shaders/Public/LaneVectorization.ush, строка 1245 · function

```
vector<ScalarType,VectorSize> FRegisters_SoA_PairArray::WaveBroadcastElement(const FWaveBroadcastSettings BroadcastSettings,const uint ElementIndex)
```

AST с фрагментами · строки 1245–1255

```
1247 Объявляет — vector<ScalarType, VectorSize> Element;
1248 Объявляет — UNROLL for (uint ComponentIndex = 0;
1249 Операция — ComponentIndex < VectorSize
1249 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1251 Объявляет — const uint ArrayIndex = ElementIndex + VectorSize * ComponentIndex;
1252 Записывает в Element[ComponentIndex] значение WaveBroadcast(BroadcastSettings, M[ArrayIndex / 2u])[ArrayIndex % 2u]
1254 Возвращает Element
```

<a id="sym-931050"></a>

## FRegisters_SoA_PairArray::GetElementComponent

Shaders/Public/LaneVectorization.ush, строка 1261 · function

```
CALL_SITE_DEBUGLOC ScalarType FRegisters_SoA_PairArray::GetElementComponent(const uint ElementIndex,const uint ComponentIndex)
```

AST · строки 1261–1265

```
1263 Объявляет — const uint ArrayIndex = ElementIndex + VectorSize * ComponentIndex;
1264 Возвращает M[ArrayIndex / 2u][ArrayIndex % 2u]
```

<a id="sym-931051"></a>

## FRegisters_SoA_PairArray::SetElementComponent

Shaders/Public/LaneVectorization.ush, строка 1268 · function

```
CALL_SITE_DEBUGLOC void FRegisters_SoA_PairArray::SetElementComponent(const uint ElementIndex,const uint ComponentIndex,ScalarType Component)
```

AST · строки 1268–1272

```
1270 Объявляет — const uint ArrayIndex = ElementIndex + VectorSize * ComponentIndex;
1271 Записывает в M[ArrayIndex / 2u][ArrayIndex % 2u] значение Component
```

<a id="sym-931052"></a>

## TLaneVector2D::GetElement

Shaders/Public/LaneVectorization.ush, строка 1301 · function

```
CALL_SITE_DEBUGLOC vector<ScalarType,VectorSize> TLaneVector2D::GetElement(const uint ElementIndex)
```

Возвращает результат Registers.GetElement с аргументами ElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1304

```
1303 Возвращает Registers.GetElement(ElementIndex)
```

<a id="sym-931053"></a>

## TLaneVector2D::SetElement

Shaders/Public/LaneVectorization.ush, строка 1307 · function

```
CALL_SITE_DEBUGLOC void TLaneVector2D::SetElement(const uint ElementIndex,vector<ScalarType,VectorSize> Element)
```

Передаёт управление Registers.SetElement с аргументами ElementIndex, Element. Сам вызов записан как отдельная инструкция.

AST · строки 1307–1310

```
1309 Вызывает Registers.SetElement(ElementIndex, Element)
```

<a id="sym-931054"></a>

## TLaneVector2D::SetAllElements

Shaders/Public/LaneVectorization.ush, строка 1313 · function

```
CALL_SITE_DEBUGLOC void TLaneVector2D::SetAllElements(vector<ScalarType,VectorSize> Element)
```

AST с фрагментами · строки 1313–1335

```
1315 Если (SimdSize == 2)
1317   Вызывает Registers.SetElement(0, Element)
1318   Вызывает Registers.SetElement(1, Element)
1320 Иначе
1320   Если (SimdSize == 4)
1322     Вызывает Registers.SetElement(0, Element)
1323     Вызывает Registers.SetElement(1, Element)
1324     Вызывает Registers.SetElement(2, Element)
1325     Вызывает Registers.SetElement(3, Element)
1327   Иначе
1329     Объявляет — UNROLL for (uint ElementIndex = 0;
1330     Операция — ElementIndex < SimdSize
1330     Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1332     Вызывает Registers.SetElement(ElementIndex, Element)
```

<a id="sym-931055"></a>

## TLaneVector2D::GetComponent

Shaders/Public/LaneVectorization.ush, строка 1340 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,1,SimdSizeX,SimdSizeY> TLaneVector2D::GetComponent(const uint ComponentIndex)
```

AST с фрагментами · строки 1340–1364

```
1342 Объявляет — TLaneVector2D<ScalarType, 1, SimdSizeX, SimdSizeY> R;
1343 Если (SimdSize == 2)
1345   Вызывает R.SetElement(0, Registers.GetElementComponent(0, ComponentIndex))
1346   Вызывает R.SetElement(1, Registers.GetElementComponent(1, ComponentIndex))
1348 Иначе
1348   Если (SimdSize == 4)
1350     Вызывает R.SetElement(0, Registers.GetElementComponent(0, ComponentIndex))
1351     Вызывает R.SetElement(1, Registers.GetElementComponent(1, ComponentIndex))
1352     Вызывает R.SetElement(2, Registers.GetElementComponent(2, ComponentIndex))
1353     Вызывает R.SetElement(3, Registers.GetElementComponent(3, ComponentIndex))
1355   Иначе
1357     Объявляет — UNROLL for (uint ElementIndex = 0;
1358     Операция — ElementIndex < SimdSize
1358     Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1360     Вызывает R.SetElement(ElementIndex, Registers.GetElementComponent(ElementIndex, ComponentIndex))
1363 Возвращает R
```

<a id="sym-931056"></a>

## TLaneVector2D::SetComponent

Shaders/Public/LaneVectorization.ush, строка 1367 · function

```
CALL_SITE_DEBUGLOC void TLaneVector2D::SetComponent(uint ComponentIndex,TLaneVector2D<ScalarType,1,SimdSizeX,SimdSizeY> Comp)
```

AST с фрагментами · строки 1367–1389

```
1369 Если (SimdSize == 2)
1371   Вызывает Registers.SetElementComponent(0, ComponentIndex, Comp.GetElement(0))
1372   Вызывает Registers.SetElementComponent(1, ComponentIndex, Comp.GetElement(1))
1374 Иначе
1374   Если (SimdSize == 4)
1376     Вызывает Registers.SetElementComponent(0, ComponentIndex, Comp.GetElement(0))
1377     Вызывает Registers.SetElementComponent(1, ComponentIndex, Comp.GetElement(1))
1378     Вызывает Registers.SetElementComponent(2, ComponentIndex, Comp.GetElement(2))
1379     Вызывает Registers.SetElementComponent(3, ComponentIndex, Comp.GetElement(3))
1381   Иначе
1383     Объявляет — UNROLL for (uint ElementIndex = 0;
1384     Операция — ElementIndex < SimdSize
1384     Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1386     Вызывает Registers.SetElementComponent(ElementIndex, ComponentIndex, Comp.GetElement(ElementIndex))
```

<a id="sym-931057"></a>

## TLaneVector2D::operator []

Shaders/Public/LaneVectorization.ush, строка 1392 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,1,SimdSizeX,SimdSizeY> TLaneVector2D::operator [](const uint ComponentIndex)
```

Возвращает результат GetComponent с аргументами ComponentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1395

```
1394 Возвращает GetComponent(ComponentIndex)
```

<a id="sym-931058"></a>

## TLaneVector2D::Vectorize

Shaders/Public/LaneVectorization.ush, строка 1402 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::Vectorize(TLaneVector2D<ScalarType,1,SimdSizeX,SimdSizeY> A)
```

AST с фрагментами · строки 1402–1427

```
1405 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1406 Если (SimdSize == 2)
1408   Вызывает R.SetElement(0, A.GetElement(0))
1409   Вызывает R.SetElement(1, A.GetElement(1))
1411 Иначе
1411   Если (SimdSize == 4)
1413     Вызывает R.SetElement(0, A.GetElement(0))
1414     Вызывает R.SetElement(1, A.GetElement(1))
1415     Вызывает R.SetElement(2, A.GetElement(2))
1416     Вызывает R.SetElement(3, A.GetElement(3))
1418   Иначе
1420     Объявляет — UNROLL for (uint ElementIndex = 0;
1421     Операция — ElementIndex < SimdSize
1421     Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1423     Вызывает R.SetElement(ElementIndex, A.GetElement(ElementIndex))
1426 Возвращает R
```

<a id="sym-931059"></a>

## TLaneVector2D::Const

Shaders/Public/LaneVectorization.ush, строка 1431 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::Const(vector<ScalarType,VectorSize> A)
```

AST с фрагментами · строки 1431–1456

```
1434 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1435 Если (SimdSize == 2)
1437   Вызывает R.SetElement(0, A)
1438   Вызывает R.SetElement(1, A)
1440 Иначе
1440   Если (SimdSize == 4)
1442     Вызывает R.SetElement(0, A)
1443     Вызывает R.SetElement(1, A)
1444     Вызывает R.SetElement(2, A)
1445     Вызывает R.SetElement(3, A)
1447   Иначе
1449     Объявляет — UNROLL for (uint ElementIndex = 0;
1450     Операция — ElementIndex < SimdSize
1450     Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1452     Вызывает R.SetElement(ElementIndex, A)
1455 Возвращает R
```

<a id="sym-931060"></a>

## TLaneVector2D::CastFrom

Shaders/Public/LaneVectorization.ush, строка 1461 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::CastFrom(TLaneVector2D<SourceScalarType,VectorSize,SimdSizeX,SimdSizeY> A)
```

AST с фрагментами · строки 1461–1486

```
1464 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1465 Если (SimdSize == 2)
1467   Вызывает R.SetElement(0, vector<ScalarType, VectorSize>(A.GetElement(0)))
1468   Вызывает R.SetElement(1, vector<ScalarType, VectorSize>(A.GetElement(1)))
1470 Иначе
1470   Если (SimdSize == 4)
1472     Вызывает R.SetElement(0, vector<ScalarType, VectorSize>(A.GetElement(0)))
1473     Вызывает R.SetElement(1, vector<ScalarType, VectorSize>(A.GetElement(1)))
1474     Вызывает R.SetElement(2, vector<ScalarType, VectorSize>(A.GetElement(2)))
1475     Вызывает R.SetElement(3, vector<ScalarType, VectorSize>(A.GetElement(3)))
1477   Иначе
1479     Объявляет — UNROLL for (uint ElementIndex = 0;
1480     Операция — ElementIndex < SimdSize
1480     Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1482     Вызывает R.SetElement(ElementIndex, vector<ScalarType, VectorSize>(A.GetElement(ElementIndex)))
1485 Возвращает R
```

<a id="sym-931061"></a>

## TLaneVector2D::TightenRegisters

Shaders/Public/LaneVectorization.ush, строка 1490 · function

```
CALL_SITE_DEBUGLOC void TLaneVector2D::TightenRegisters()
```

Границы Ctags с фрагментами · строки 1490–1513

```
1493 Если (RegisterRowCount == 2)
1495   Вызывает Registers.SetRegisterRow(0, PackRegistersTightly(Registers.GetRegisterRow(0)))
1496   Вызывает Registers.SetRegisterRow(1, PackRegistersTightly(Registers.GetRegisterRow(1)))
1498 Иначе
1498   Если (RegisterRowCount == 4)
1500     Вызывает Registers.SetRegisterRow(0, PackRegistersTightly(Registers.GetRegisterRow(0)))
1501     Вызывает Registers.SetRegisterRow(1, PackRegistersTightly(Registers.GetRegisterRow(1)))
1502     Вызывает Registers.SetRegisterRow(2, PackRegistersTightly(Registers.GetRegisterRow(2)))
1503     Вызывает Registers.SetRegisterRow(3, PackRegistersTightly(Registers.GetRegisterRow(3)))
1505   Иначе
1507     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1508     Операция — RegisterRowIndex < RegisterRowCount
1508     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1510     Вызывает Registers.SetRegisterRow(RegisterRowIndex, PackRegistersTightly(Registers.GetRegisterRow(RegisterRowIndex)))
```

<a id="sym-931062"></a>

## TLaneVector2D::GetLDSSpillDwordSize

Shaders/Public/LaneVectorization.ush, строка 1523 · function

```
uint TLaneVector2D::GetLDSSpillDwordSize()
```

AST · строки 1523–1526

```
1525 Возвращает RegisterRowCount * GetVectorDwordSize(ScalarType, RegisterRowSize)
```

<a id="sym-931063"></a>

## TLaneVector2D::StoreLDSSpill

Shaders/Public/LaneVectorization.ush, строка 1530 · function

```
CALL_SITE_DEBUGLOC void TLaneVector2D::StoreLDSSpill(const uint DespillDwordOffset)
```

AST с фрагментами · строки 1530–1546

```
1532 Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1533 Операция — RegisterRowIndex < RegisterRowCount
1533 Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1535 Объявляет — vector<ScalarType, RegisterRowSize> ResgiterRow = Registers.GetRegisterRow(RegisterRowIndex);
1537 Объявляет — uint ResgiterRowDW[GetVectorDwordSize(ScalarType, RegisterRowSize)];
1538 Вызывает PackVectorToDwords(ResgiterRow, /* out */ ResgiterRowDW)
1540 Объявляет — UNROLL for (uint i = 0;
1541 Операция — i < GetVectorDwordSize(ScalarType, RegisterRowSize)
1541 Фрагмент с неоднозначным синтаксисом — i++)
1543 Записывает в DespilledData[GGroupThreadIndex + DespillDwordOffset + (RegisterRowIndex * GetVectorDwordSize(ScalarType, RegisterRowSize) + i) * LDS_DESPILL_THREAD_COUNT] значение ResgiterRowDW[i]
```

<a id="sym-931064"></a>

## TLaneVector2D::LoadLDSSpill

Shaders/Public/LaneVectorization.ush, строка 1550 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::LoadLDSSpill(const uint DespillDwordOffset)
```

AST с фрагментами · строки 1550–1569

```
1552 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> Vector;
1553 Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1554 Операция — RegisterRowIndex < RegisterRowCount
1554 Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1556 Объявляет — uint ResgiterRowDW[GetVectorDwordSize(ScalarType, RegisterRowSize)];
1557 Объявляет — UNROLL for (uint i = 0;
1558 Операция — i < GetVectorDwordSize(ScalarType, RegisterRowSize)
1558 Фрагмент с неоднозначным синтаксисом — i++)
1560 Записывает в ResgiterRowDW[i] значение DespilledData[GGroupThreadIndex + DespillDwordOffset + (RegisterRowIndex * GetVectorDwordSize(ScalarType, RegisterRowSize) + i) * LDS_DESPILL_THREAD_COUNT]
1563 Объявляет — vector<ScalarType, RegisterRowSize> ResgiterRow;
1564 Вызывает UnpackDwordsToVector(ResgiterRowDW, /* out */ ResgiterRow)
1566 Вызывает Vector.Registers.SetRegisterRow(RegisterRowIndex, ResgiterRow)
1568 Возвращает Vector
```

<a id="sym-931065"></a>

## TLaneVector2D::operator +

Shaders/Public/LaneVectorization.ush, строка 1576 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator +(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1576–1600

```
1578 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1579 Если (RegisterRowCount == 2)
1581   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) + B.Registers.GetRegisterRow(0))
1582   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) + B.Registers.GetRegisterRow(1))
1584 Иначе
1584   Если (RegisterRowCount == 4)
1586     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) + B.Registers.GetRegisterRow(0))
1587     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) + B.Registers.GetRegisterRow(1))
1588     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) + B.Registers.GetRegisterRow(2))
1589     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) + B.Registers.GetRegisterRow(3))
1591   Иначе
1593     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1594     Операция — RegisterRowIndex < RegisterRowCount
1594     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1596     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) + B.Registers.GetRegisterRow(RegisterRowIndex))
1599 Возвращает R
```

<a id="sym-931066"></a>

## TLaneVector2D::operator +

Shaders/Public/LaneVectorization.ush, строка 1603 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator +(vector<ScalarType,VectorSize> B)
```

AST с фрагментами · строки 1603–1630

```
1605 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> BV;
1606 Вызывает BV.SetAllElements(B)
1608 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1609 Если (RegisterRowCount == 2)
1611   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) + BV.Registers.GetRegisterRow(0))
1612   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) + BV.Registers.GetRegisterRow(1))
1614 Иначе
1614   Если (RegisterRowCount == 4)
1616     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) + BV.Registers.GetRegisterRow(0))
1617     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) + BV.Registers.GetRegisterRow(1))
1618     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) + BV.Registers.GetRegisterRow(2))
1619     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) + BV.Registers.GetRegisterRow(3))
1621   Иначе
1623     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1624     Операция — RegisterRowIndex < RegisterRowCount
1624     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1626     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) + BV.Registers.GetRegisterRow(RegisterRowIndex))
1629 Возвращает R
```

<a id="sym-931067"></a>

## TLaneVector2D::operator -

Shaders/Public/LaneVectorization.ush, строка 1635 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator -()
```

AST с фрагментами · строки 1635–1659

```
1637 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1638 Если (RegisterRowCount == 2)
1640   Вызывает R.Registers.SetRegisterRow(0, -Registers.GetRegisterRow(0))
1641   Вызывает R.Registers.SetRegisterRow(1, -Registers.GetRegisterRow(1))
1643 Иначе
1643   Если (RegisterRowCount == 4)
1645     Вызывает R.Registers.SetRegisterRow(0, -Registers.GetRegisterRow(0))
1646     Вызывает R.Registers.SetRegisterRow(1, -Registers.GetRegisterRow(1))
1647     Вызывает R.Registers.SetRegisterRow(2, -Registers.GetRegisterRow(2))
1648     Вызывает R.Registers.SetRegisterRow(3, -Registers.GetRegisterRow(3))
1650   Иначе
1652     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1653     Операция — RegisterRowIndex < RegisterRowCount
1653     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1655     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, -Registers.GetRegisterRow(RegisterRowIndex))
1658 Возвращает R
```

<a id="sym-931068"></a>

## TLaneVector2D::operator -

Shaders/Public/LaneVectorization.ush, строка 1663 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator -(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1663–1687

```
1665 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1666 Если (RegisterRowCount == 2)
1668   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) - B.Registers.GetRegisterRow(0))
1669   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) - B.Registers.GetRegisterRow(1))
1671 Иначе
1671   Если (RegisterRowCount == 4)
1673     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) - B.Registers.GetRegisterRow(0))
1674     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) - B.Registers.GetRegisterRow(1))
1675     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) - B.Registers.GetRegisterRow(2))
1676     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) - B.Registers.GetRegisterRow(3))
1678   Иначе
1680     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1681     Операция — RegisterRowIndex < RegisterRowCount
1681     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1683     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) - B.Registers.GetRegisterRow(RegisterRowIndex))
1686 Возвращает R
```

<a id="sym-931069"></a>

## TLaneVector2D::operator -

Shaders/Public/LaneVectorization.ush, строка 1690 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator -(vector<ScalarType,VectorSize> B)
```

AST с фрагментами · строки 1690–1717

```
1692 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> BV;
1693 Вызывает BV.SetAllElements(B)
1695 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1696 Если (RegisterRowCount == 2)
1698   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) - BV.Registers.GetRegisterRow(0))
1699   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) - BV.Registers.GetRegisterRow(1))
1701 Иначе
1701   Если (RegisterRowCount == 4)
1703     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) - BV.Registers.GetRegisterRow(0))
1704     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) - BV.Registers.GetRegisterRow(1))
1705     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) - BV.Registers.GetRegisterRow(2))
1706     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) - BV.Registers.GetRegisterRow(3))
1708   Иначе
1710     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1711     Операция — RegisterRowIndex < RegisterRowCount
1711     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1713     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) - BV.Registers.GetRegisterRow(RegisterRowIndex))
1716 Возвращает R
```

<a id="sym-931070"></a>

## TLaneVector2D::operator *

Shaders/Public/LaneVectorization.ush, строка 1722 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator *(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1722–1746

```
1724 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1725 Если (RegisterRowCount == 2)
1727   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) * B.Registers.GetRegisterRow(0))
1728   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) * B.Registers.GetRegisterRow(1))
1730 Иначе
1730   Если (RegisterRowCount == 4)
1732     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) * B.Registers.GetRegisterRow(0))
1733     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) * B.Registers.GetRegisterRow(1))
1734     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) * B.Registers.GetRegisterRow(2))
1735     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) * B.Registers.GetRegisterRow(3))
1737   Иначе
1739     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1740     Операция — RegisterRowIndex < RegisterRowCount
1740     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1742     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) * B.Registers.GetRegisterRow(RegisterRowIndex))
1745 Возвращает R
```

<a id="sym-931071"></a>

## TLaneVector2D::operator *

Shaders/Public/LaneVectorization.ush, строка 1749 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator *(vector<ScalarType,VectorSize> B)
```

AST с фрагментами · строки 1749–1776

```
1751 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> BV;
1752 Вызывает BV.SetAllElements(B)
1754 Объявляет — TLaneVector2D<ScalarType, VectorSize, SimdSizeX, SimdSizeY> R;
1755 Если (RegisterRowCount == 2)
1757   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) * BV.Registers.GetRegisterRow(0))
1758   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) * BV.Registers.GetRegisterRow(1))
1760 Иначе
1760   Если (RegisterRowCount == 4)
1762     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) * BV.Registers.GetRegisterRow(0))
1763     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) * BV.Registers.GetRegisterRow(1))
1764     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) * BV.Registers.GetRegisterRow(2))
1765     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) * BV.Registers.GetRegisterRow(3))
1767   Иначе
1769     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1770     Операция — RegisterRowIndex < RegisterRowCount
1770     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1772     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) * BV.Registers.GetRegisterRow(RegisterRowIndex))
1775 Возвращает R
```

<a id="sym-931072"></a>

## TLaneVector2D::operator >

Shaders/Public/LaneVectorization.ush, строка 1780 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator >(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1780–1804

```
1782 Объявляет — TLaneVector2D<bool, VectorSize, SimdSizeX, SimdSizeY> R;
1783 Если (RegisterRowCount == 2)
1785   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) > B.Registers.GetRegisterRow(0))
1786   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) > B.Registers.GetRegisterRow(1))
1788 Иначе
1788   Если (RegisterRowCount == 4)
1790     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) > B.Registers.GetRegisterRow(0))
1791     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) > B.Registers.GetRegisterRow(1))
1792     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) > B.Registers.GetRegisterRow(2))
1793     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) > B.Registers.GetRegisterRow(3))
1795   Иначе
1797     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1798     Операция — RegisterRowIndex < RegisterRowCount
1798     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1800     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) > B.Registers.GetRegisterRow(RegisterRowIndex))
1803 Возвращает R
```

<a id="sym-931073"></a>

## TLaneVector2D::operator <

Shaders/Public/LaneVectorization.ush, строка 1807 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator <(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1807–1832

```
1809 Объявляет — TLaneVector2D<bool, VectorSize, SimdSizeX, SimdSizeY> R;
1811 Если (RegisterRowCount == 2)
1813   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) < B.Registers.GetRegisterRow(0))
1814   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) < B.Registers.GetRegisterRow(1))
1816 Иначе
1816   Если (RegisterRowCount == 4)
1818     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) < B.Registers.GetRegisterRow(0))
1819     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) < B.Registers.GetRegisterRow(1))
1820     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) < B.Registers.GetRegisterRow(2))
1821     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) < B.Registers.GetRegisterRow(3))
1823   Иначе
1825     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1826     Операция — RegisterRowIndex < RegisterRowCount
1826     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1828     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) < B.Registers.GetRegisterRow(RegisterRowIndex))
1831 Возвращает R
```

<a id="sym-931074"></a>

## TLaneVector2D::operator !=

Shaders/Public/LaneVectorization.ush, строка 1835 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator !=(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1835–1860

```
1837 Объявляет — TLaneVector2D<bool, VectorSize, SimdSizeX, SimdSizeY> R;
1839 Если (RegisterRowCount == 2)
1841   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) != B.Registers.GetRegisterRow(0))
1842   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) != B.Registers.GetRegisterRow(1))
1844 Иначе
1844   Если (RegisterRowCount == 4)
1846     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) != B.Registers.GetRegisterRow(0))
1847     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) != B.Registers.GetRegisterRow(1))
1848     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) != B.Registers.GetRegisterRow(2))
1849     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) != B.Registers.GetRegisterRow(3))
1851   Иначе
1853     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1854     Операция — RegisterRowIndex < RegisterRowCount
1854     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1856     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) != B.Registers.GetRegisterRow(RegisterRowIndex))
1859 Возвращает R
```

<a id="sym-931075"></a>

## TLaneVector2D::operator ==

Shaders/Public/LaneVectorization.ush, строка 1863 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> TLaneVector2D::operator ==(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1863–1888

```
1865 Объявляет — TLaneVector2D<bool, VectorSize, SimdSizeX, SimdSizeY> R;
1867 Если (RegisterRowCount == 2)
1869   Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) == B.Registers.GetRegisterRow(0))
1870   Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) == B.Registers.GetRegisterRow(1))
1872 Иначе
1872   Если (RegisterRowCount == 4)
1874     Вызывает R.Registers.SetRegisterRow(0, Registers.GetRegisterRow(0) == B.Registers.GetRegisterRow(0))
1875     Вызывает R.Registers.SetRegisterRow(1, Registers.GetRegisterRow(1) == B.Registers.GetRegisterRow(1))
1876     Вызывает R.Registers.SetRegisterRow(2, Registers.GetRegisterRow(2) == B.Registers.GetRegisterRow(2))
1877     Вызывает R.Registers.SetRegisterRow(3, Registers.GetRegisterRow(3) == B.Registers.GetRegisterRow(3))
1879   Иначе
1881     Объявляет — UNROLL for (uint RegisterRowIndex = 0;
1882     Операция — RegisterRowIndex < RegisterRowCount
1882     Фрагмент с неоднозначным синтаксисом — RegisterRowIndex++)
1884     Вызывает R.Registers.SetRegisterRow(RegisterRowIndex, Registers.GetRegisterRow(RegisterRowIndex) == B.Registers.GetRegisterRow(RegisterRowIndex))
1887 Возвращает R
```

<a id="sym-931076"></a>

## ResizeChannels

Shaders/Public/LaneVectorization.ush, строка 1895 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,DestVectorSize,SimdSizeX,SimdSizeY> ResizeChannels(TLaneVector2D<ScalarType,VectorSize,SimdSizeX,SimdSizeY> A)
```

AST с фрагментами · строки 1895–1910

```
1898 Объявляет — TLaneVector2D<ScalarType, DestVectorSize, SimdSizeX, SimdSizeY> R;
1899 Вызывает R.SetAllElements(ScalarType(0))
1900 Объявляет — UNROLL for (uint ElementIndex = 0;
1901 Операция — ElementIndex < SimdSizeX * SimdSizeY
1901 Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1903 Объявляет — UNROLL for (uint ComponentIndex = 0;
1904 Операция — ComponentIndex < min(VectorSize, DestVectorSize)
1904 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1906 Вызывает R.Registers.SetElementComponent(ElementIndex, ComponentIndex, A.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1909 Возвращает R
```

<a id="sym-931077"></a>

## Concatenate

Shaders/Public/LaneVectorization.ush, строка 1914 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSizeA+VectorSizeB,SimdSizeX,SimdSizeY> Concatenate(TLaneVector2D<ScalarType,VectorSizeA,SimdSizeX,SimdSizeY> A,TLaneVector2D<ScalarType,VectorSizeB,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1914–1935

```
1918 Объявляет — TLaneVector2D<ScalarType, VectorSizeA + VectorSizeB, SimdSizeX, SimdSizeY> R;
1919 Объявляет — UNROLL for (uint ElementIndex = 0;
1920 Операция — ElementIndex < SimdSizeX * SimdSizeY
1920 Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1922 Объявляет — UNROLL for (uint ComponentIndex = 0;
1923 Операция — ComponentIndex < VectorSizeA
1923 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1925 Вызывает R.Registers.SetElementComponent(ElementIndex, ComponentIndex, A.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1928 Объявляет — UNROLL for (uint ComponentIndex = 0;
1929 Операция — ComponentIndex < VectorSizeB
1929 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1931 Вызывает R.Registers.SetElementComponent(ElementIndex, VectorSizeA + ComponentIndex, B.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1934 Возвращает R
```

<a id="sym-931078"></a>

## Concatenate

Shaders/Public/LaneVectorization.ush, строка 1939 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<ScalarType,VectorSizeA+VectorSizeB+VectorSizeC,SimdSizeX,SimdSizeY> Concatenate(TLaneVector2D<ScalarType,VectorSizeA,SimdSizeX,SimdSizeY> A,TLaneVector2D<ScalarType,VectorSizeB,SimdSizeX,SimdSizeY> B,TLaneVector2D<ScalarType,VectorSizeC,SimdSizeX,SimdSizeY> C)
```

AST с фрагментами · строки 1939–1967

```
1944 Объявляет — TLaneVector2D<ScalarType, VectorSizeA + VectorSizeB + VectorSizeC, SimdSizeX, SimdSizeY> R;
1945 Объявляет — UNROLL for (uint ElementIndex = 0;
1946 Операция — ElementIndex < SimdSizeX * SimdSizeY
1946 Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1948 Объявляет — UNROLL for (uint ComponentIndex = 0;
1949 Операция — ComponentIndex < VectorSizeA
1949 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1951 Вызывает R.Registers.SetElementComponent(ElementIndex, ComponentIndex, A.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1954 Объявляет — UNROLL for (uint ComponentIndex = 0;
1955 Операция — ComponentIndex < VectorSizeB
1955 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1957 Вызывает R.Registers.SetElementComponent(ElementIndex, VectorSizeA + ComponentIndex, B.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1960 Объявляет — UNROLL for (uint ComponentIndex = 0;
1961 Операция — ComponentIndex < VectorSizeC
1961 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1963 Вызывает R.Registers.SetElementComponent(ElementIndex, VectorSizeA + VectorSizeB + ComponentIndex, C.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1966 Возвращает R
```

<a id="sym-931079"></a>

## Deconcatenate

Shaders/Public/LaneVectorization.ush, строка 1971 · function

```
CALL_SITE_DEBUGLOC void Deconcatenate(TLaneVector2D<ScalarType,VectorSizeA+VectorSizeB,SimdSizeX,SimdSizeY> M,out TLaneVector2D<ScalarType,VectorSizeA,SimdSizeX,SimdSizeY> A,out TLaneVector2D<ScalarType,VectorSizeB,SimdSizeX,SimdSizeY> B)
```

AST с фрагментами · строки 1971–1991

```
1976 Объявляет — UNROLL for (uint ElementIndex = 0;
1977 Операция — ElementIndex < SimdSizeX * SimdSizeY
1977 Фрагмент с неоднозначным синтаксисом — ElementIndex++)
1979 Объявляет — UNROLL for (uint ComponentIndex = 0;
1980 Операция — ComponentIndex < VectorSizeA
1980 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1982 Вызывает A.Registers.SetElementComponent(ElementIndex, ComponentIndex, M.Registers.GetElementComponent(ElementIndex, ComponentIndex))
1985 Объявляет — UNROLL for (uint ComponentIndex = 0;
1986 Операция — ComponentIndex < VectorSizeB
1986 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
1988 Вызывает B.Registers.SetElementComponent(ElementIndex, ComponentIndex, M.Registers.GetElementComponent(ElementIndex, VectorSizeA + ComponentIndex))
```

<a id="sym-931080"></a>

## Deconcatenate

Shaders/Public/LaneVectorization.ush, строка 1995 · function

```
CALL_SITE_DEBUGLOC void Deconcatenate(TLaneVector2D<ScalarType,VectorSizeA+VectorSizeB+VectorSizeC,SimdSizeX,SimdSizeY> M,out TLaneVector2D<ScalarType,VectorSizeA,SimdSizeX,SimdSizeY> A,out TLaneVector2D<ScalarType,VectorSizeB,SimdSizeX,SimdSizeY> B,out TLaneVector2D<ScalarType,VectorSizeC,SimdSizeX,SimdSizeY> C)
```

AST с фрагментами · строки 1995–2022

```
2001 Объявляет — UNROLL for (uint ElementIndex = 0;
2002 Операция — ElementIndex < SimdSizeX * SimdSizeY
2002 Фрагмент с неоднозначным синтаксисом — ElementIndex++)
2004 Объявляет — UNROLL for (uint ComponentIndex = 0;
2005 Операция — ComponentIndex < VectorSizeA
2005 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
2007 Вызывает A.Registers.SetElementComponent(ElementIndex, ComponentIndex, M.Registers.GetElementComponent(ElementIndex, ComponentIndex))
2010 Объявляет — UNROLL for (uint ComponentIndex = 0;
2011 Операция — ComponentIndex < VectorSizeB
2011 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
2013 Вызывает B.Registers.SetElementComponent(ElementIndex, ComponentIndex, M.Registers.GetElementComponent(ElementIndex, VectorSizeA + ComponentIndex))
2016 Объявляет — UNROLL for (uint ComponentIndex = 0;
2017 Операция — ComponentIndex < VectorSizeC
2017 Фрагмент с неоднозначным синтаксисом — ComponentIndex++)
2019 Вызывает C.Registers.SetElementComponent(ElementIndex, ComponentIndex, M.Registers.GetElementComponent(ElementIndex, VectorSizeA + VectorSizeB + ComponentIndex))
```

<a id="sym-931081"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2057 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,log)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931082"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2058 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,log2)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931083"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2059 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,sqrt)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931084"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2060 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,rsqrt)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931085"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2061 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,exp)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931086"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2062 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,rcp)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931087"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2063 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,saturate)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931088"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2064 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,abs)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931089"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2065 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,floor)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931090"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2066 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,ceil)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931091"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2067 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,round)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931092"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2068 · prototype

```
TVECTOR_FUNCTION_1PARAMS(ScalarType,fast_sign)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931093"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2069 · prototype

```
TVECTOR_FUNCTION_1PARAMS(bool,not)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931094"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2070 · prototype

```
TVECTOR_FUNCTION_1PARAMS(uint,bit_not)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931095"></a>

## TVECTOR_FUNCTION_1PARAMS

Shaders/Public/LaneVectorization.ush, строка 2072 · prototype

```
TVECTOR_FUNCTION_1PARAMS(uint16_t,asuint16)
```

[Одноимённые определения макроса](macros.md#macro-1882)

<a id="sym-931096"></a>

## TVECTOR_FUNCTION_1PARAMS_ALIASE_FUNCTION_NAME

Shaders/Public/LaneVectorization.ush, строка 2075 · prototype

```
TVECTOR_FUNCTION_1PARAMS_ALIASE_FUNCTION_NAME(uint,asuint,azuint)
```

[Одноимённые определения макроса](macros.md#macro-1883)

Комментарий исходника

```
Work around: cannot use keyword asuint and asfloat on struct.
```

<a id="sym-931097"></a>

## TVECTOR_FUNCTION_1PARAMS_ALIASE_FUNCTION_NAME

Shaders/Public/LaneVectorization.ush, строка 2076 · prototype

```
TVECTOR_FUNCTION_1PARAMS_ALIASE_FUNCTION_NAME(float,asfloat,azfloat)
```

[Одноимённые определения макроса](macros.md#macro-1883)

<a id="sym-931098"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2109 · prototype

```
TVECTOR_FUNCTION_2PARAMS(pow)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931099"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2110 · prototype

```
TVECTOR_FUNCTION_2PARAMS(min)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931100"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2111 · prototype

```
TVECTOR_FUNCTION_2PARAMS(max)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931101"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2112 · prototype

```
TVECTOR_FUNCTION_2PARAMS(and_internal)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931102"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2113 · prototype

```
TVECTOR_FUNCTION_2PARAMS(or_internal)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931103"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2114 · prototype

```
TVECTOR_FUNCTION_2PARAMS(bit_and)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931104"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2115 · prototype

```
TVECTOR_FUNCTION_2PARAMS(bit_or)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931105"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2116 · prototype

```
TVECTOR_FUNCTION_2PARAMS(bit_shift_left)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931106"></a>

## TVECTOR_FUNCTION_2PARAMS

Shaders/Public/LaneVectorization.ush, строка 2117 · prototype

```
TVECTOR_FUNCTION_2PARAMS(bit_shift_right)
```

[Одноимённые определения макроса](macros.md#macro-1884)

<a id="sym-931107"></a>

## TVECTOR_FUNCTION_3PARAMS

Shaders/Public/LaneVectorization.ush, строка 2185 · prototype

```
TVECTOR_FUNCTION_3PARAMS(select_internal,bool)
```

[Одноимённые определения макроса](macros.md#macro-1885)

<a id="sym-931108"></a>

## TVECTOR_FUNCTION_3PARAMS

Shaders/Public/LaneVectorization.ush, строка 2186 · prototype

```
TVECTOR_FUNCTION_3PARAMS(clamp,ScalarType)
```

[Одноимённые определения макроса](macros.md#macro-1885)

<a id="sym-931109"></a>

## TVECTOR_FUNCTION_3PARAMS

Shaders/Public/LaneVectorization.ush, строка 2187 · prototype

```
TVECTOR_FUNCTION_3PARAMS(lerp,ScalarType)
```

[Одноимённые определения макроса](macros.md#macro-1885)

<a id="sym-931110"></a>

## TVECTOR_FUNCTION_3PARAMS

Shaders/Public/LaneVectorization.ush, строка 2188 · prototype

```
TVECTOR_FUNCTION_3PARAMS(min3,ScalarType)
```

[Одноимённые определения макроса](macros.md#macro-1885)

<a id="sym-931111"></a>

## TVECTOR_FUNCTION_3PARAMS

Shaders/Public/LaneVectorization.ush, строка 2189 · prototype

```
TVECTOR_FUNCTION_3PARAMS(max3,ScalarType)
```

[Одноимённые определения макроса](macros.md#macro-1885)

<a id="sym-931112"></a>

## TVECTOR_FUNCTION_3PARAMS

Shaders/Public/LaneVectorization.ush, строка 2191 · prototype

```
TVECTOR_FUNCTION_3PARAMS(med3,ScalarType)
```

[Одноимённые определения макроса](macros.md#macro-1885)

<a id="sym-931113"></a>

## AnyElement

Shaders/Public/LaneVectorization.ush, строка 2199 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<bool,1,SimdSizeX,SimdSizeY> AnyElement(TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> A)
```

AST с фрагментами · строки 2199–2220

```
2201 Объявляет — TLaneVector2D<bool, 1, SimdSizeX, SimdSizeY> R;
2202 Вызывает R.SetElement(0, any(A.GetElement(0)))
2204 Если (SimdSizeX * SimdSizeY == 2)
2206   Вызывает R.SetElement(1, any(A.GetElement(1)))
2208 Иначе
2208   Если (SimdSizeX * SimdSizeY == 4)
2210     Вызывает R.SetElement(1, any(A.GetElement(1)))
2211     Вызывает R.SetElement(2, any(A.GetElement(2)))
2212     Вызывает R.SetElement(3, any(A.GetElement(3)))
2214   Иначе
2216     Объявляет — UNROLL for (uint SimdIndex = 1;
2216     Операция — SimdIndex < SimdSizeX * SimdSizeY
2216     Фрагмент с неоднозначным синтаксисом — SimdIndex++)
2216     Вызывает R.SetElement(SimdIndex, any(A.GetElement(SimdIndex)))
2219 Возвращает R
```

<a id="sym-931114"></a>

## AllElement

Shaders/Public/LaneVectorization.ush, строка 2224 · function

```
CALL_SITE_DEBUGLOC TLaneVector2D<bool,1,SimdSizeX,SimdSizeY> AllElement(TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> A)
```

AST с фрагментами · строки 2224–2245

```
2226 Объявляет — TLaneVector2D<bool, 1, SimdSizeX, SimdSizeY> R;
2227 Вызывает R.SetElement(0, all(A.GetElement(0)))
2229 Если (SimdSizeX * SimdSizeY == 2)
2231   Вызывает R.SetElement(1, all(A.GetElement(1)))
2233 Иначе
2233   Если (SimdSizeX * SimdSizeY == 4)
2235     Вызывает R.SetElement(1, all(A.GetElement(1)))
2236     Вызывает R.SetElement(2, all(A.GetElement(2)))
2237     Вызывает R.SetElement(3, all(A.GetElement(3)))
2239   Иначе
2241     Объявляет — UNROLL for (uint SimdIndex = 1;
2241     Операция — SimdIndex < SimdSizeX * SimdSizeY
2241     Фрагмент с неоднозначным синтаксисом — SimdIndex++)
2241     Вызывает R.SetElement(SimdIndex, all(A.GetElement(SimdIndex)))
2244 Возвращает R
```

<a id="sym-931115"></a>

## AnyComponent

Shaders/Public/LaneVectorization.ush, строка 2249 · function

```
CALL_SITE_DEBUGLOC bool AnyComponent(TLaneVector2D<bool,VectorSize,SimdSizeX,SimdSizeY> A)
```

AST с фрагментами · строки 2249–2268

```
2251 Объявляет — bool R = any(A.GetElement(0));
2253 Если (SimdSizeX * SimdSizeY == 2)
2255   Записывает в R значение R || any(A.GetElement(1))
2257 Иначе
2257   Если (SimdSizeX * SimdSizeY == 4)
2259     Записывает в R значение R || any(A.GetElement(1))
2260     Записывает в R значение R || any(A.GetElement(2))
2261     Записывает в R значение R || any(A.GetElement(3))
2263   Иначе
2265     Объявляет — UNROLL for (uint SimdIndex = 1;
2265     Операция — SimdIndex < SimdSizeX * SimdSizeY
2265     Фрагмент с неоднозначным синтаксисом — SimdIndex++)
2265     Записывает в R значение R || any(A.GetElement(SimdIndex))
2267 Возвращает R
```

<a id="sym-931116"></a>

## GetShaderTimestamp

Shaders/Public/Platform.ush, строка 641 · function

```
FTimestamp GetShaderTimestamp()
```

Возвращает результат NvGetSpecial с аргументами  NV_SPECIALOP_GLOBAL_TIMER_LO . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает NvGetSpecial( NV_SPECIALOP_GLOBAL_TIMER_LO )
```

<a id="sym-931117"></a>

## ShaderTimestampDiff

Shaders/Public/Platform.ush, строка 646 · function

```
uint ShaderTimestampDiff(FTimestamp TimeBegin,FTimestamp TimeEnd)
```

AST · строки 646–650

```
649 Возвращает TimeEnd >= TimeBegin ? (TimeEnd - TimeBegin) : (~0u - (TimeBegin - TimeEnd))
```

<a id="sym-931118"></a>

## ShaderYield

Shaders/Public/Platform.ush, строка 746 · function

```
void ShaderYield()
```

AST · строки 746–749

```
747 Пустое тело функции.
```

<a id="sym-931119"></a>

## MakePrecise

Shaders/Public/Platform.ush, строка 836 · function

```
precise float MakePrecise(in precise float v)
```

AST с фрагментами · строки 836–836

```
836 Объявляет — precise float pv = v;
836 Возвращает pv
```

<a id="sym-931120"></a>

## MakePrecise

Shaders/Public/Platform.ush, строка 837 · function

```
precise float2 MakePrecise(in precise float2 v)
```

AST с фрагментами · строки 837–837

```
837 Объявляет — precise float2 pv = v;
837 Возвращает pv
```

<a id="sym-931121"></a>

## MakePrecise

Shaders/Public/Platform.ush, строка 838 · function

```
precise float3 MakePrecise(in precise float3 v)
```

AST с фрагментами · строки 838–838

```
838 Объявляет — precise float3 pv = v;
838 Возвращает pv
```

<a id="sym-931122"></a>

## MakePrecise

Shaders/Public/Platform.ush, строка 839 · function

```
precise float4 MakePrecise(in precise float4 v)
```

AST с фрагментами · строки 839–839

```
839 Объявляет — precise float4 pv = v;
839 Возвращает pv
```

<a id="sym-931123"></a>

## WriteDispatchIndirectArgs

Shaders/Public/Platform.ush, строка 1034 · function

```
void WriteDispatchIndirectArgs(RWBuffer<uint> RWIndirectDispatchArgsBuffer,in uint InIndex,in uint InIndirectArgX,in uint InIndirectArgY,in uint InIndirectArgZ)
```

AST · строки 1034–1039

```
1036 Записывает в RWIndirectDispatchArgsBuffer[DISPATCH_INDIRECT_UINT_COUNT * InIndex + 0] значение InIndirectArgX
1037 Записывает в RWIndirectDispatchArgsBuffer[DISPATCH_INDIRECT_UINT_COUNT * InIndex + 1] значение InIndirectArgY
1038 Записывает в RWIndirectDispatchArgsBuffer[DISPATCH_INDIRECT_UINT_COUNT * InIndex + 2] значение InIndirectArgZ
```

<a id="sym-931124"></a>

## WriteDispatchIndirectArgs

Shaders/Public/Platform.ush, строка 1042 · function

```
void WriteDispatchIndirectArgs(RWBuffer<uint> RWIndirectDispatchArgsBuffer,in uint InIndex,in uint3 InIndirectArg)
```

Передаёт управление WriteDispatchIndirectArgs с аргументами RWIndirectDispatchArgsBuffer, InIndex, InIndirectArg.x, InIndirectArg.y, InIndirectArg.z. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1045

```
1044 Вызывает WriteDispatchIndirectArgs(RWIndirectDispatchArgsBuffer, InIndex, InIndirectArg.x, InIndirectArg.y, InIndirectArg.z)
```

<a id="sym-931125"></a>

## WriteIndirectDrawArgs

Shaders/Public/Platform.ush, строка 1050 · function

```
void WriteIndirectDrawArgs(RWBuffer<uint> OutIndirectArgsBuffer,in uint InIndex,in uint InVertexCount,in uint InInstanceCount,in uint StartVertexLocation=0,in uint StartInstanceLocation=0)
```

AST · строки 1050–1056

```
1052 Записывает в OutIndirectArgsBuffer[DRAW_INDIRECT_UINT_COUNT * InIndex + 0] значение InVertexCount
1053 Записывает в OutIndirectArgsBuffer[DRAW_INDIRECT_UINT_COUNT * InIndex + 1] значение InInstanceCount
1054 Записывает в OutIndirectArgsBuffer[DRAW_INDIRECT_UINT_COUNT * InIndex + 2] значение StartVertexLocation
1055 Записывает в OutIndirectArgsBuffer[DRAW_INDIRECT_UINT_COUNT * InIndex + 3] значение StartInstanceLocation
```

<a id="sym-931126"></a>

## WriteIndirectIndexedDrawArgs

Shaders/Public/Platform.ush, строка 1061 · function

```
void WriteIndirectIndexedDrawArgs(RWBuffer<uint> OutIndirectArgsBuffer,in uint InIndex,in uint InIndexCount,in uint InInstanceCount,in uint InStartIndexLocation=0,in uint InBaseVertexLocation=0,in uint InStartInstanceLocation=0)
```

AST · строки 1061–1068

```
1063 Записывает в OutIndirectArgsBuffer[DRAW_INDEXED_INDIRECT_UINT_COUNT * InIndex + 0] значение InIndexCount
1064 Записывает в OutIndirectArgsBuffer[DRAW_INDEXED_INDIRECT_UINT_COUNT * InIndex + 1] значение InInstanceCount
1065 Записывает в OutIndirectArgsBuffer[DRAW_INDEXED_INDIRECT_UINT_COUNT * InIndex + 2] значение InStartIndexLocation
1066 Записывает в OutIndirectArgsBuffer[DRAW_INDEXED_INDIRECT_UINT_COUNT * InIndex + 3] значение InBaseVertexLocation
1067 Записывает в OutIndirectArgsBuffer[DRAW_INDEXED_INDIRECT_UINT_COUNT * InIndex + 4] значение InStartInstanceLocation
```

<a id="sym-931127"></a>

## determinant

Shaders/Public/Platform.ush, строка 1074 · function

```
float determinant(float3x3 M)
```

AST · строки 1074–1080

```
1076 Возвращает M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) - M[1][0] * (M[0][1] * M[2][2] - M[0][2] * M[2][1]) + M[2][0] * (M[0][1] * M[1][2] - M[0][2] * M[1][1])
```

<a id="sym-931128"></a>

## min3

Shaders/Public/Platform.ush, строка 1091 · function

```
float min3(float a,float b,float c)
```

AST · строки 1091–1094

```
1093 Возвращает min(a, min(b, c))
```

<a id="sym-931129"></a>

## min3

Shaders/Public/Platform.ush, строка 1096 · function

```
int min3(int a,int b,int c)
```

AST · строки 1096–1099

```
1098 Возвращает min(a, min(b, c))
```

<a id="sym-931130"></a>

## min3

Shaders/Public/Platform.ush, строка 1101 · function

```
uint min3(uint a,uint b,uint c)
```

AST · строки 1101–1104

```
1103 Возвращает min(a, min(b, c))
```

<a id="sym-931131"></a>

## DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM

Shaders/Public/Platform.ush, строка 1106 · function

```
DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM(min3,float)
```

Границы Ctags · строки 1106–1113

```
1112 Возвращает max(a, max(b, c))
```

<a id="sym-931132"></a>

## max3

Shaders/Public/Platform.ush, строка 1115 · function

```
int max3(int a,int b,int c)
```

AST · строки 1115–1118

```
1117 Возвращает max(a, max(b, c))
```

<a id="sym-931133"></a>

## max3

Shaders/Public/Platform.ush, строка 1120 · function

```
uint max3(uint a,uint b,uint c)
```

AST · строки 1120–1123

```
1122 Возвращает max(a, max(b, c))
```

<a id="sym-931134"></a>

## DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM

Shaders/Public/Platform.ush, строка 1125 · function

```
DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM(max3,float)
```

Границы Ctags · строки 1125–1134

```
1133 Возвращает min(a, min(b, c))
```

<a id="sym-931135"></a>

## min3

Shaders/Public/Platform.ush, строка 1136 · function

```
int16_t min3(int16_t a,int16_t b,int16_t c)
```

AST · строки 1136–1139

```
1138 Возвращает min(a, min(b, c))
```

<a id="sym-931136"></a>

## min3

Shaders/Public/Platform.ush, строка 1141 · function

```
uint16_t min3(uint16_t a,uint16_t b,uint16_t c)
```

AST · строки 1141–1144

```
1143 Возвращает min(a, min(b, c))
```

<a id="sym-931137"></a>

## DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM

Shaders/Public/Platform.ush, строка 1146 · function

```
DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM(min3,half)
```

Границы Ctags · строки 1146–1153

```
1152 Возвращает max(a, max(b, c))
```

<a id="sym-931138"></a>

## max3

Shaders/Public/Platform.ush, строка 1155 · function

```
int16_t max3(int16_t a,int16_t b,int16_t c)
```

AST · строки 1155–1158

```
1157 Возвращает max(a, max(b, c))
```

<a id="sym-931139"></a>

## max3

Shaders/Public/Platform.ush, строка 1160 · function

```
uint16_t max3(uint16_t a,uint16_t b,uint16_t c)
```

AST · строки 1160–1163

```
1162 Возвращает max(a, max(b, c))
```

<a id="sym-931140"></a>

## DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM

Shaders/Public/Platform.ush, строка 1165 · function

```
DECLARE_VECTOR_FUNCTION_OVERLOAD_3_PARAM(max3,half)
```

Возвращает результат bool с аргументами a && b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1165–1222

```
1222 Возвращает bool(a && b)
```

<a id="sym-931141"></a>

## and_internal

Shaders/Public/Platform.ush, строка 1223 · function

```
bool2 and_internal(bool2 a,bool2 b)
```

Возвращает результат bool2 с аргументами a.x && b.x, a.y && b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1223

```
1223 Возвращает bool2(a.x && b.x, a.y && b.y)
```

<a id="sym-931142"></a>

## and_internal

Shaders/Public/Platform.ush, строка 1224 · function

```
bool3 and_internal(bool3 a,bool3 b)
```

Возвращает результат bool3 с аргументами a.x && b.x, a.y && b.y, a.z && b.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1224

```
1224 Возвращает bool3(a.x && b.x, a.y && b.y, a.z && b.z)
```

<a id="sym-931143"></a>

## and_internal

Shaders/Public/Platform.ush, строка 1225 · function

```
bool4 and_internal(bool4 a,bool4 b)
```

Возвращает результат bool4 с аргументами a.x && b.x, a.y && b.y, a.z && b.z, a.w && b.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1225

```
1225 Возвращает bool4(a.x && b.x, a.y && b.y, a.z && b.z, a.w && b.w)
```

<a id="sym-931144"></a>

## or_internal

Shaders/Public/Platform.ush, строка 1227 · function

```
bool or_internal(bool a,bool b)
```

Возвращает результат bool с аргументами a || b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1227

```
1227 Возвращает bool(a || b)
```

<a id="sym-931145"></a>

## or_internal

Shaders/Public/Platform.ush, строка 1228 · function

```
bool2 or_internal(bool2 a,bool2 b)
```

Возвращает результат bool2 с аргументами a.x || b.x, a.y || b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает bool2(a.x || b.x, a.y || b.y)
```

<a id="sym-931146"></a>

## or_internal

Shaders/Public/Platform.ush, строка 1229 · function

```
bool3 or_internal(bool3 a,bool3 b)
```

Возвращает результат bool3 с аргументами a.x || b.x, a.y || b.y, a.z || b.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1229

```
1229 Возвращает bool3(a.x || b.x, a.y || b.y, a.z || b.z)
```

<a id="sym-931147"></a>

## or_internal

Shaders/Public/Platform.ush, строка 1230 · function

```
bool4 or_internal(bool4 a,bool4 b)
```

Возвращает результат bool4 с аргументами a.x || b.x, a.y || b.y, a.z || b.z, a.w || b.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1230

```
1230 Возвращает bool4(a.x || b.x, a.y || b.y, a.z || b.z, a.w || b.w)
```

<a id="sym-931148"></a>

## v_pack_b32_b16

Shaders/Public/Platform.ush, строка 1239 · function

```
half2 v_pack_b32_b16(half a,half b)
```

Возвращает результат half2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1242

```
1241 Возвращает half2(a, b)
```

<a id="sym-931149"></a>

## v_pack_b32_b16

Shaders/Public/Platform.ush, строка 1244 · function

```
int16_t2 v_pack_b32_b16(int16_t a,int16_t b)
```

Возвращает результат int16_t2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1247

```
1246 Возвращает int16_t2(a, b)
```

<a id="sym-931150"></a>

## v_pack_b32_b16

Shaders/Public/Platform.ush, строка 1249 · function

```
uint16_t2 v_pack_b32_b16(uint16_t a,uint16_t b)
```

Возвращает результат uint16_t2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает uint16_t2(a, b)
```

<a id="sym-931151"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1258 · function

```
float CondMask(bool Cond,float Src0,float Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1258–1258

```
1258 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931152"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1259 · function

```
float2 CondMask(bool Cond,float2 Src0,float2 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1259–1259

```
1259 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931153"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1260 · function

```
float3 CondMask(bool Cond,float3 Src0,float3 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1260–1260

```
1260 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931154"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1261 · function

```
float4 CondMask(bool Cond,float4 Src0,float4 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1261–1261

```
1261 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931155"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1263 · function

```
int CondMask(bool Cond,int Src0,int Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1263–1263

```
1263 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931156"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1264 · function

```
int2 CondMask(bool Cond,int2 Src0,int2 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1264–1264

```
1264 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931157"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1265 · function

```
int3 CondMask(bool Cond,int3 Src0,int3 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1265–1265

```
1265 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931158"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1266 · function

```
int4 CondMask(bool Cond,int4 Src0,int4 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1266–1266

```
1266 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931159"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1268 · function

```
uint CondMask(bool Cond,uint Src0,uint Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1268–1268

```
1268 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931160"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1269 · function

```
uint2 CondMask(bool Cond,uint2 Src0,uint2 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1269–1269

```
1269 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931161"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1270 · function

```
uint3 CondMask(bool Cond,uint3 Src0,uint3 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1270–1270

```
1270 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931162"></a>

## CondMask

Shaders/Public/Platform.ush, строка 1271 · function

```
uint4 CondMask(bool Cond,uint4 Src0,uint4 Src1)
```

Выбирает возвращаемое выражение по условию Cond. При истинном условии вычисляется Src0, при ложном — Src1.

AST · строки 1271–1271

```
1271 Возвращает Cond ? Src0 : Src1
```

<a id="sym-931163"></a>

## UnpackByte0

Shaders/Public/Platform.ush, строка 1276 · function

```
float UnpackByte0(uint v)
```

Возвращает результат float с аргументами v & 0xff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1276–1276

```
1276 Возвращает float(v & 0xff)
```

<a id="sym-931164"></a>

## UnpackByte1

Shaders/Public/Platform.ush, строка 1277 · function

```
float UnpackByte1(uint v)
```

AST · строки 1277–1277

```
1277 Возвращает float((v >> 8) & 0xff)
```

<a id="sym-931165"></a>

## UnpackByte2

Shaders/Public/Platform.ush, строка 1278 · function

```
float UnpackByte2(uint v)
```

AST · строки 1278–1278

```
1278 Возвращает float((v >> 16) & 0xff)
```

<a id="sym-931166"></a>

## UnpackByte3

Shaders/Public/Platform.ush, строка 1279 · function

```
float UnpackByte3(uint v)
```

Возвращает результат float с аргументами v >> 24. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1279

```
1279 Возвращает float(v >> 24)
```

<a id="sym-931167"></a>

## BitFieldInsertU32

Shaders/Public/Platform.ush, строка 1289 · function

```
uint BitFieldInsertU32(uint Mask,uint Preserve,uint Enable)
```

AST · строки 1289–1292

```
1291 Возвращает (Preserve & Mask) | (Enable & ~Mask)
```

<a id="sym-931168"></a>

## BitFieldExtractU32

Shaders/Public/Platform.ush, строка 1294 · function

```
uint BitFieldExtractU32(uint Data,uint Size,uint Offset)
```

AST · строки 1294–1301

```
1298 Обновляет Size операцией &= с 31
1299 Обновляет Offset операцией &= с 31
1300 Возвращает (Data >> Offset) & ((1u << Size) - 1u)
```

<a id="sym-931169"></a>

## BitFieldExtractI32

Shaders/Public/Platform.ush, строка 1303 · function

```
int BitFieldExtractI32(int Data,uint Size,uint Offset)
```

AST · строки 1303–1310

```
1305 Обновляет Size операцией &= с 31u
1306 Обновляет Offset операцией &= с 31u
1307 Объявляет — const uint Shift = (32u - Size) & 31u;
1308 Объявляет — const int Value = (Data >> Offset) & int((1u << Size) - 1u);
1309 Возвращает (Value << Shift) >> Shift
```

<a id="sym-931170"></a>

## BitFieldMaskU32

Shaders/Public/Platform.ush, строка 1312 · function

```
uint BitFieldMaskU32(uint MaskWidth,uint MaskLocation)
```

AST · строки 1312–1318

```
1314 Обновляет MaskWidth операцией &= с 31u
1315 Обновляет MaskLocation операцией &= с 31u
1317 Возвращает ((1u << MaskWidth) - 1u) << MaskLocation
```

<a id="sym-931171"></a>

## MulI24

Shaders/Public/Platform.ush, строка 1324 · function

```
int MulI24(int I1,int I2)
```

AST · строки 1324–1328

```
1327 Возвращает (I1 * I2)
```

<a id="sym-931172"></a>

## MulU24

Shaders/Public/Platform.ush, строка 1330 · function

```
uint MulU24(uint U1,uint U2)
```

AST · строки 1330–1334

```
1333 Возвращает U1 * U2
```

<a id="sym-931173"></a>

## MadI24

Shaders/Public/Platform.ush, строка 1336 · function

```
int MadI24(int I1,int I2,int I3)
```

AST · строки 1336–1340

```
1339 Возвращает I1 * I2 + I3
```

<a id="sym-931174"></a>

## MadU24

Shaders/Public/Platform.ush, строка 1342 · function

```
uint MadU24(uint U1,uint U2,uint U3)
```

AST · строки 1342–1346

```
1345 Возвращает U1 * U2 + U3
```

<a id="sym-931175"></a>

## Padding

Shaders/Public/Platform.ush, строка 1350 · function

```
uint Padding(uint Value,uint Pow2)
```

AST · строки 1350–1353

```
1352 Возвращает (Value + Pow2 - 1u) & ~(Pow2 - 1u)
```

<a id="sym-931176"></a>

## CeilLog2

Shaders/Public/Platform.ush, строка 1355 · function

```
uint CeilLog2(uint Value)
```

AST · строки 1355–1358

```
1357 Возвращает Value < 2u ? 0u : firstbithigh(Value - 1u) + 1u
```

<a id="sym-931177"></a>

## BitFieldExtractFloat

Shaders/Public/Platform.ush, строка 1360 · function

```
float BitFieldExtractFloat(uint Bits,uint Count,uint Offset)
```

AST · строки 1360–1363

```
1362 Возвращает BitFieldExtractU32(Bits, Count, Offset) / (float)BitFieldMaskU32(Count, 0u)
```

<a id="sym-931178"></a>

## BitAlignU32

Shaders/Public/Platform.ush, строка 1367 · function

```
uint BitAlignU32(uint High,uint Low,uint Shift)
```

AST · строки 1367–1374

```
1369 Обновляет Shift операцией &= с 31u
1371 Объявляет — uint Result = Low >> Shift;
1372 Обновляет Result операцией |= с Shift > 0u ? (High << (32u - Shift)) : 0u
1373 Возвращает Result
```

<a id="sym-931179"></a>

## ByteAlignU32

Shaders/Public/Platform.ush, строка 1379 · function

```
uint ByteAlignU32(uint High,uint Low,uint Shift)
```

Возвращает результат BitAlignU32 с аргументами High, Low, Shift * 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1379–1382

```
1381 Возвращает BitAlignU32(High, Low, Shift * 8)
```

<a id="sym-931180"></a>

## PackUlongType

Shaders/Public/Platform.ush, строка 1394 · function

```
UlongType PackUlongType(uint2 Value)
```

AST · строки 1394–1397

```
1396 Возвращает Value
```

<a id="sym-931181"></a>

## UnpackUlongType

Shaders/Public/Platform.ush, строка 1399 · function

```
uint2 UnpackUlongType(UlongType Value)
```

AST · строки 1399–1402

```
1401 Возвращает Value
```

<a id="sym-931182"></a>

## MaskedBitCount

Shaders/Public/Platform.ush, строка 1407 · function

```
uint MaskedBitCount(uint2 Bits,uint Index)
```

AST · строки 1407–1418

```
1409 Объявляет — bool bLow = Index < 32;
1411 Объявляет — uint Mask = 1u << ( Index - ( bLow ? 0 : 32 ) );
1412 Обновляет Mask операцией -= с 1
1414 Объявляет — uint Offset;
1415 Записывает в Offset значение countbits( Bits.x & ( bLow ? Mask : ~0u ) )
1416 Обновляет Offset операцией += с countbits( Bits.y & ( bLow ? 0 : Mask ) )
1417 Возвращает Offset
```

<a id="sym-931183"></a>

## MaskedBitCount

Shaders/Public/Platform.ush, строка 1439 · function

```
uint MaskedBitCount(uint2 Bits)
```

AST · строки 1439–1442

```
1441 Возвращает MaskedBitCount( Bits, WaveGetLaneIndex() )
```

<a id="sym-931184"></a>

## WaveBallot

Shaders/Public/Platform.ush, строка 1446 · function

```
uint2 WaveBallot(bool Expr)
```

AST · строки 1446–1449

```
1448 Возвращает WaveActiveBallot( Expr ).xy
```

<a id="sym-931185"></a>

## WaveGetActiveLaneIndexLast

Shaders/Public/Platform.ush, строка 1453 · function

```
uint WaveGetActiveLaneIndexLast()
```

AST · строки 1453–1479

```
1455 Объявляет — uint4 ActiveMask = WaveActiveBallot(true);
1456 Объявляет — uint Value, Offset;
1457 Если (ActiveMask.w)
1459   Записывает в Value значение ActiveMask.w
1460   Записывает в Offset значение 96
1462 Иначе
1462   Если (ActiveMask.z)
1464     Записывает в Value значение ActiveMask.z
1465     Записывает в Offset значение 64
1467   Иначе
1467     Если (ActiveMask.y)
1469       Записывает в Value значение ActiveMask.y
1470       Записывает в Offset значение 32
1472     Иначе
1474       Записывает в Value значение ActiveMask.x
1475       Записывает в Offset значение 0
1478 Возвращает WaveReadLaneFirst(firstbithigh(Value)) + Offset
```

<a id="sym-931186"></a>

## UEReportAssertWithPayload

Shaders/Public/Platform/D3D/D3DCommon.ush, строка 42 · function

```
void UEReportAssertWithPayload(uint AssertID,uint4 Payload)
```

AST · строки 42–75

```
45 Объявляет — static const uint UEDiagnosticMaxLanes = 64;
46 Объявляет — static const uint NumUints = 6;
48 Объявляет — uint LaneIndex = WaveGetLaneIndex();
49 Если (LaneIndex < UEDiagnosticMaxLanes)
52   Объявляет — uint OldValue = 0;
53   Вызывает InterlockedAdd(UEDiagnosticBuffer[LaneIndex * NumUints], 1, OldValue)
55   Если (OldValue == 0)
57     Записывает в UEDiagnosticBuffer[(LaneIndex * NumUints) + 1] значение AssertID
58     Записывает в UEDiagnosticBuffer[(LaneIndex * NumUints) + 2] значение Payload.x
59     Записывает в UEDiagnosticBuffer[(LaneIndex * NumUints) + 3] значение Payload.y
60     Записывает в UEDiagnosticBuffer[(LaneIndex * NumUints) + 4] значение Payload.z
61     Записывает в UEDiagnosticBuffer[(LaneIndex * NumUints) + 5] значение Payload.w
66   Цикл — for (;;)
68     Вызывает InterlockedAdd(UEDiagnosticBuffer[LaneIndex * NumUints], 0, OldValue)
69     Если (OldValue == 0)
71       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-931187"></a>

## PackUlongType

Shaders/Public/Platform/D3D/D3DCommon.ush, строка 122 · function

```
UlongType PackUlongType(uint2 Value)
```

AST · строки 122–125

```
124 Возвращает ((UlongType)Value.y << 32) | Value.x
```

<a id="sym-931188"></a>

## UnpackUlongType

Shaders/Public/Platform/D3D/D3DCommon.ush, строка 127 · function

```
uint2 UnpackUlongType(UlongType Value)
```

AST · строки 127–130

```
129 Возвращает uint2(uint(Value), uint(Value >> 32))
```

<a id="sym-931189"></a>

## ImageInterlockedMaxUInt64

Shaders/Public/Platform/D3D/D3DCommon.ush, строка 134 · function

```
void ImageInterlockedMaxUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedMax с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает InterlockedMax(Dest[Coord], Value)
```

<a id="sym-931190"></a>

## ImageInterlockedAddUInt64

Shaders/Public/Platform/D3D/D3DCommon.ush, строка 139 · function

```
void ImageInterlockedAddUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedAdd с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает InterlockedAdd(Dest[Coord], Value)
```

<a id="sym-931191"></a>

## ImageInterlockedOrUInt64

Shaders/Public/Platform/D3D/D3DCommon.ush, строка 144 · function

```
void ImageInterlockedOrUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedOr с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает InterlockedOr(Dest[Coord], Value)
```

<a id="sym-931192"></a>

## GetAllRootConstants

Shaders/Public/Platform/D3D/D3DRootConstants.ush, строка 14 · function

```
uint4 GetAllRootConstants()
```

AST · строки 14–14

```
14 Возвращает UERootConstants.Values
```

<a id="sym-931193"></a>

## GetRootConstant0

Shaders/Public/Platform/D3D/D3DRootConstants.ush, строка 16 · function

```
uint GetRootConstant0()
```

AST · строки 16–16

```
16 Возвращает UERootConstants.Values.x
```

<a id="sym-931194"></a>

## GetRootConstant1

Shaders/Public/Platform/D3D/D3DRootConstants.ush, строка 17 · function

```
uint GetRootConstant1()
```

AST · строки 17–17

```
17 Возвращает UERootConstants.Values.y
```

<a id="sym-931195"></a>

## GetRootConstant2

Shaders/Public/Platform/D3D/D3DRootConstants.ush, строка 18 · function

```
uint GetRootConstant2()
```

AST · строки 18–18

```
18 Возвращает UERootConstants.Values.z
```

<a id="sym-931196"></a>

## GetRootConstant3

Shaders/Public/Platform/D3D/D3DRootConstants.ush, строка 19 · function

```
uint GetRootConstant3()
```

AST · строки 19–19

```
19 Возвращает UERootConstants.Values.w
```

<a id="sym-931197"></a>

## PackUlongType

Shaders/Public/Platform/Metal/MetalCommon.ush, строка 112 · function

```
UlongType PackUlongType(uint2 Value)
```

AST · строки 112–115

```
114 Возвращает ((UlongType)Value.y << 32) | Value.x
```

<a id="sym-931198"></a>

## UnpackUlongType

Shaders/Public/Platform/Metal/MetalCommon.ush, строка 117 · function

```
uint2 UnpackUlongType(UlongType Value)
```

AST · строки 117–120

```
119 Возвращает uint2(uint(Value), uint(Value >> 32))
```

<a id="sym-931199"></a>

## ImageInterlockedMaxUInt64

Shaders/Public/Platform/Metal/MetalCommon.ush, строка 124 · function

```
void ImageInterlockedMaxUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedMax с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает InterlockedMax(Dest[Coord], Value)
```

<a id="sym-931200"></a>

## ImageInterlockedAddUInt64

Shaders/Public/Platform/Metal/MetalCommon.ush, строка 129 · function

```
void ImageInterlockedAddUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedAdd с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает InterlockedAdd(Dest[Coord], Value)
```

<a id="sym-931201"></a>

## ImageInterlockedOrUInt64

Shaders/Public/Platform/Metal/MetalCommon.ush, строка 134 · function

```
void ImageInterlockedOrUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedOr с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает InterlockedOr(Dest[Coord], Value)
```

<a id="sym-931202"></a>

## PackUlongType

Shaders/Public/Platform/Vulkan/VulkanCommon.ush, строка 19 · function

```
UlongType PackUlongType(uint2 Value)
```

AST · строки 19–22

```
21 Возвращает ((UlongType)Value.y << 32) | Value.x
```

<a id="sym-931203"></a>

## UnpackUlongType

Shaders/Public/Platform/Vulkan/VulkanCommon.ush, строка 24 · function

```
uint2 UnpackUlongType(UlongType Value)
```

AST · строки 24–27

```
26 Возвращает uint2(uint(Value), uint(Value >> 32))
```

<a id="sym-931204"></a>

## ImageInterlockedMaxUInt64

Shaders/Public/Platform/Vulkan/VulkanCommon.ush, строка 32 · function

```
void ImageInterlockedMaxUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedMax с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает InterlockedMax(Dest[Coord], Value)
```

<a id="sym-931205"></a>

## ImageInterlockedAddUInt64

Shaders/Public/Platform/Vulkan/VulkanCommon.ush, строка 37 · function

```
void ImageInterlockedAddUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedAdd с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает InterlockedAdd(Dest[Coord], Value)
```

<a id="sym-931206"></a>

## ImageInterlockedOrUInt64

Shaders/Public/Platform/Vulkan/VulkanCommon.ush, строка 42 · function

```
void ImageInterlockedOrUInt64(RWTexture2D<UlongType> Dest,uint2 Coord,UlongType Value)
```

Передаёт управление InterlockedOr с аргументами Dest[Coord], Value. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает InterlockedOr(Dest[Coord], Value)
```

<a id="sym-931207"></a>

## VULKAN_SAMPLER_HEAP

Shaders/Public/Platform/Vulkan/VulkanCommon.ush, строка 151 · prototype

```
SafeTypeGlobalSamplers VULKAN_SAMPLER_HEAP(GlobalSamplers)
```

[Одноимённые определения макроса](macros.md#macro-2030)

<a id="sym-931208"></a>

## GetAllRootConstants

Shaders/Public/RootConstants.ush, строка 14 · function

```
uint4 GetAllRootConstants()
```

AST · строки 14–14

```
14 Возвращает PassData
```

<a id="sym-931209"></a>

## GetRootConstant0

Shaders/Public/RootConstants.ush, строка 16 · function

```
uint GetRootConstant0()
```

AST · строки 16–16

```
16 Возвращает PassData.x
```

<a id="sym-931210"></a>

## GetRootConstant1

Shaders/Public/RootConstants.ush, строка 17 · function

```
uint GetRootConstant1()
```

AST · строки 17–17

```
17 Возвращает PassData.y
```

<a id="sym-931211"></a>

## GetRootConstant2

Shaders/Public/RootConstants.ush, строка 18 · function

```
uint GetRootConstant2()
```

AST · строки 18–18

```
18 Возвращает PassData.z
```

<a id="sym-931212"></a>

## GetRootConstant3

Shaders/Public/RootConstants.ush, строка 19 · function

```
uint GetRootConstant3()
```

AST · строки 19–19

```
19 Возвращает PassData.w
```

<a id="sym-931213"></a>

## SubstratePublic_GetSubstrateGBufferFromFirstBSDF

Shaders/Public/SubstratePublic.ush, строка 45 · function

```
FSubstrateGBuffer SubstratePublic_GetSubstrateGBufferFromFirstBSDF(uint2 PixelCoord,bool bGetNormalizedNormal=true)
```

AST с фрагментами · строки 45–119

```
47 Объявляет — FSubstrateGBuffer Out = (FSubstrateGBuffer)0;
48 Записывает в Out.bIsValid значение false
50 Ветка препроцессора — #if SUBSTRATE_ALLOWS_GBUFFER_SAMPLING
51   Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
52     Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelCoord, uint2(View.BufferSizeAndInvSize.xy), SubstratePublicStruct.MaxBytesPerPixel);
53     Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(SubstratePublicStruct.MaterialTextureArray, SubstrateAddressing, SubstratePublicStruct.TopLayerTexture);
55     Объявляет — BRANCH if (SubstratePixelHeader.ClosureCount > 0)
58     Объявляет — const FSubstrateSubsurfaceHeader SSSHeader = SubstrateLoadSubsurfaceHeader(SubstratePublicStruct.MaterialTextureArray, SubstratePublicStruct.FirstSliceStoringSubstrateSSSData, SubstrateAddressing.PixelCoords);
60     Объявляет — const bool bSkipSSSMaterialOverride = true;
61     Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDFIn(SubstratePublicStruct.MaterialTextureArray, SubstrateAddressing, SubstratePixelHeader, bSkipSSSMaterialOverride);
63     Записывает в Out.bIsValid значение true
64     Записывает в Out.DiffuseColor значение SubstrateGetBSDFDiffuseColor(BSDF)
65     Записывает в Out.SpecularColor значение SubstrateGetBSDFSpecularF0(BSDF)
66     Записывает в Out.SubsurfaceColor значение SubstrateGetBSDFSubSurfaceColor(BSDF)
67     Записывает в Out.BaseColor значение SubstrateGetBSDFBaseColor(BSDF)
68     Записывает в Out.Specular значение SubstrateGetBSDFSpecular(BSDF)
69     Записывает в Out.Metallic значение SubstrateGetBSDFMetallic(BSDF)
70     Записывает в Out.WorldNormal значение SubstrateGetWorldNormal(SubstratePixelHeader, BSDF, SubstrateAddressing)
71     Записывает в Out.Roughness значение SubstrateGetBSDFRoughness(BSDF)
72     Записывает в Out.MaterialAO значение SubstrateGetAO(SubstratePixelHeader)
73     Записывает в Out.ShadingModelID значение SubstrateGetLegacyShadingModels(BSDF)
74     Записывает в Out.ShadingModelColor значение GetShadingModelColor(Out.ShadingModelID)
75     Записывает в Out.StoredBaseColor значение SubstrateGetBSDFBaseColor(BSDF)
76     Записывает в Out.StoredSpecular значение SubstrateGetBSDFSpecular(BSDF).rrr
77     Записывает в Out.WorldTangent значение SubstrateGetWorldTangent(SubstratePixelHeader, BSDF, SubstrateAddressing)
78     Записывает в Out.Anisotropy значение SubstrateGetBSDFAnisotropy(BSDF)
79     Записывает в Out.bIsFirstPerson значение SubstratePixelHeader.IsFirstPerson()
80     Записывает в Out.Opacity значение SubstrateGetBSDFOpacity(BSDF)
83     Объявляет — const uint SSSType = SubstrateSubSurfaceHeaderGetSSSType(SSSHeader);
84     Если (SSSType != SSS_TYPE_NONE && SSSType != SSS_TYPE_TRANSMITTANCE_SHADOW)
86       Записывает в Out.Opacity значение SubstrateSubSurfaceHeaderGetOpacity(SSSHeader)
89     Объявляет — else if (SubstratePixelHeader.State == 0) // Only Unlit and non written pixels have a state of 0. Those pixels should show up as unlit to respect the legacy behavior.
91     Записывает в Out.bIsValid значение true
92     Записывает в Out.ShadingModelID значение SHADINGMODELID_UNLIT
93     Записывает в Out.ShadingModelColor значение GetShadingModelColor(Out.ShadingModelID)
95     Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT == 0
96       Объявляет — const float2 UV = (float2(PixelCoord) + 0.5) * View.BufferSizeAndInvSize.zw;
97       Объявляет — const FGBufferData GBuffer = GetScreenSpaceData(UV, bGetNormalizedNormal).GBuffer;
98       Записывает в Out.bIsValid значение GBuffer.ShadingModelID != SHADINGMODELID_UNLIT
99       Записывает в Out.DiffuseColor значение GBuffer.DiffuseColor
100       Записывает в Out.SpecularColor значение GBuffer.SpecularColor
101       Записывает в Out.SubsurfaceColor значение IsSubsurfaceModel(GBuffer.ShadingModelID) ? ExtractSubsurfaceColor(GBuffer) : GBuffer.CustomData.xyz
102       Записывает в Out.BaseColor значение GBuffer.BaseColor
103       Записывает в Out.Specular значение GBuffer.Specular
104       Записывает в Out.Metallic значение GBuffer.Metallic
105       Записывает в Out.WorldNormal значение GBuffer.WorldNormal
106       Записывает в Out.Opacity значение GBuffer.CustomData.a
107       Записывает в Out.Roughness значение GBuffer.Roughness
108       Записывает в Out.MaterialAO значение GBuffer.GBufferAO
109       Записывает в Out.ShadingModelColor значение GetShadingModelColor(GBuffer.ShadingModelID)
110       Записывает в Out.ShadingModelID значение GBuffer.ShadingModelID
111       Записывает в Out.StoredBaseColor значение GBuffer.StoredBaseColor
112       Записывает в Out.StoredSpecular значение GBuffer.StoredSpecular
113       Записывает в Out.WorldTangent значение GBuffer.WorldTangent
114       Записывает в Out.Anisotropy значение GBuffer.Anisotropy
115       Записывает в Out.bIsFirstPerson значение IsFirstPerson(GBuffer)
118 Возвращает Out
```

<a id="sym-931214"></a>

## SubstratePublic_GetWorldNormal

Shaders/Public/SubstratePublic.ush, строка 122 · function

```
float3 SubstratePublic_GetWorldNormal(uint2 PixelCoord)
```

AST · строки 122–134

```
124 Объявляет — float3 Out = float3(0, 0, 1);
125 Ветка препроцессора — #if SUBSTRATE_ALLOWS_GBUFFER_SAMPLING
126   Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
127     Записывает в Out значение SubstrateUnpackTopLayerData(SubstratePublicStruct.TopLayerTexture.Load(uint3(PixelCoord, 0))).WorldNormal
128     Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT == 0
129       Объявляет — const float2 UV = (float2(PixelCoord) + 0.5) * View.BufferSizeAndInvSize.zw;
130       Записывает в Out значение GetScreenSpaceData(UV).GBuffer.WorldNormal
133 Возвращает Out
```

<a id="sym-931215"></a>

## SubstratePublic_GetRoughness

Shaders/Public/SubstratePublic.ush, строка 135 · function

```
float SubstratePublic_GetRoughness(uint2 PixelCoord)
```

AST · строки 135–147

```
137 Объявляет — float Out = 0;
138 Ветка препроцессора — #if SUBSTRATE_ALLOWS_GBUFFER_SAMPLING
139   Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
140     Записывает в Out значение SubstrateUnpackTopLayerData(SubstratePublicStruct.TopLayerTexture.Load(uint3(PixelCoord, 0))).Roughness
141     Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT == 0
142       Объявляет — const float2 UV = (float2(PixelCoord) + 0.5) * View.BufferSizeAndInvSize.zw;
143       Записывает в Out значение GetScreenSpaceData(UV).GBuffer.Roughness
146 Возвращает Out
```

<a id="sym-931216"></a>

## GetWaveBroadcastSourceLaneIndex

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 74 · function

```
CALL_SITE_DEBUGLOC uint GetWaveBroadcastSourceLaneIndex(const FWaveBroadcastSettings Settings,uint DestLaneIndex)
```

AST · строки 74–97

```
76 Если (0)
78   Возвращает DestLaneIndex
80 Иначе
80   Если (Settings.Operation == WAVE_BROADCAST_READ_LANE_AT)
82     Возвращает Settings.SourceLaneIndex
84   Иначе
84     Если (Settings.Operation == WAVE_BROADCAST_READ_LDS_AT)
86       Возвращает Settings.SourceLaneIndex
88     Иначе
88       Если (Settings.Operation == WAVE_BROADCAST_GCN_SWIZZLE)
90         Возвращает (((DestLaneIndex & Settings.SwizzleAnd) | Settings.SwizzleOr) ^ Settings.SwizzleXor) % 32
92       Иначе
92         Если (Settings.Operation == WAVE_BROADCAST_ROTATE)
94           Возвращает (Settings.RotateFixMask & DestLaneIndex) | ((~Settings.RotateFixMask) & uint(DestLaneIndex + Settings.Rotate))
96 Возвращает DestLaneIndex
```

<a id="sym-931217"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 101 · function

```
CALL_SITE_DEBUGLOC uint WaveBroadcast(const FWaveBroadcastSettings Settings,uint x)
```

AST с фрагментами · строки 101–169

```
103 Если (0)
105   Возвращает x
108 Ветка препроцессора — #if PLATFORM_SUPPORTS_WAVE_READ_AT
109   Объявляет — else if (Settings.Operation == WAVE_BROADCAST_READ_LANE_AT)
111   Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
113     Возвращает WaveReadLaneAt(x, Settings.SourceLaneIndex)
115     Ветка препроцессора — #else
116       Операция — #error Unimplemented
121 Ветка препроцессора — #if defined(WAVE_BROADCAST_GROUPSIZE)
122   Объявляет — else if (Settings.Operation == WAVE_BROADCAST_READ_LDS_AT)
124   Вызывает GroupMemoryBarrierWithGroupSync()
126   Записывает в SharedBroadcastLDS[Settings.GroupThreadIndex] значение x
128   Вызывает GroupMemoryBarrierWithGroupSync()
130   Возвращает SharedBroadcastLDS[Settings.SourceLaneIndex]
134 Ветка препроцессора — #if PLATFORM_SUPPORTS_WAVE_BROADCAST
135   Объявляет — else if (Settings.Operation == WAVE_BROADCAST_GCN_SWIZZLE)
137   Ветка препроцессора — #if COMPILER_SUPPORTS_WAVE_SWIZZLE_GCN
139     Возвращает WaveLaneSwizzleGCN(x, Settings.SwizzleAnd, Settings.SwizzleOr, Settings.SwizzleXor)
141     Ветка препроцессора — #elif FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
143       Возвращает WaveReadLaneAt(x, GetWaveBroadcastSourceLaneIndex(Settings, WaveGetLaneIndex()))
145       Ветка препроцессора — #else
146         Операция — #error Unimplemented
151 Ветка препроцессора — #if PLATFORM_SUPPORTS_WAVE_ROTATE
152   Объявляет — else if (Settings.Operation == WAVE_BROADCAST_ROTATE)
154   Ветка препроцессора — #if defined(COMPILER_SUPPORTS_WAVE_SWIZZLE_RDNA) && COMPILER_SUPPORTS_WAVE_SWIZZLE_RDNA
156     Возвращает WaveLaneRotateSwizzleRDNA(x, /* rotate_amount = */ Settings.Rotate, Settings.RotateFixMask & 0x1F)
158     Ветка препроцессора — #elif FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
160       Возвращает WaveReadLaneAt(x, GetWaveBroadcastSourceLaneIndex(Settings, WaveGetLaneIndex()))
162       Ветка препроцессора — #else
163         Операция — #error Unimplemented
168 Возвращает x
```

<a id="sym-931218"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 172 · function

```
CALL_SITE_DEBUGLOC uint2 WaveBroadcast(const FWaveBroadcastSettings Settings,uint2 v)
```

AST · строки 172–177

```
174 Возвращает uint2( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y))
```

<a id="sym-931219"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 180 · function

```
CALL_SITE_DEBUGLOC uint3 WaveBroadcast(const FWaveBroadcastSettings Settings,uint3 v)
```

AST · строки 180–186

```
182 Возвращает uint3( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z))
```

<a id="sym-931220"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 189 · function

```
CALL_SITE_DEBUGLOC uint4 WaveBroadcast(const FWaveBroadcastSettings Settings,uint4 v)
```

AST · строки 189–196

```
191 Возвращает uint4( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z), WaveBroadcast(Settings, v.w))
```

<a id="sym-931221"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 200 · function

```
CALL_SITE_DEBUGLOC int WaveBroadcast(const FWaveBroadcastSettings Settings,int x)
```

AST · строки 200–203

```
202 Возвращает asint(WaveBroadcast(Settings, asuint(x)))
```

<a id="sym-931222"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 206 · function

```
CALL_SITE_DEBUGLOC int2 WaveBroadcast(const FWaveBroadcastSettings Settings,int2 v)
```

AST · строки 206–211

```
208 Возвращает int2( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y))
```

<a id="sym-931223"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 214 · function

```
CALL_SITE_DEBUGLOC int3 WaveBroadcast(const FWaveBroadcastSettings Settings,int3 v)
```

AST · строки 214–220

```
216 Возвращает int3( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z))
```

<a id="sym-931224"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 223 · function

```
CALL_SITE_DEBUGLOC int4 WaveBroadcast(const FWaveBroadcastSettings Settings,int4 v)
```

AST · строки 223–230

```
225 Возвращает int4( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z), WaveBroadcast(Settings, v.w))
```

<a id="sym-931225"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 234 · function

```
CALL_SITE_DEBUGLOC float WaveBroadcast(const FWaveBroadcastSettings Settings,float x)
```

AST · строки 234–237

```
236 Возвращает asfloat(WaveBroadcast(Settings, asuint(x)))
```

<a id="sym-931226"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 240 · function

```
CALL_SITE_DEBUGLOC float2 WaveBroadcast(const FWaveBroadcastSettings Settings,float2 v)
```

AST · строки 240–245

```
242 Возвращает float2( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y))
```

<a id="sym-931227"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 248 · function

```
CALL_SITE_DEBUGLOC float3 WaveBroadcast(const FWaveBroadcastSettings Settings,float3 v)
```

AST · строки 248–254

```
250 Возвращает float3( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z))
```

<a id="sym-931228"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 257 · function

```
CALL_SITE_DEBUGLOC float4 WaveBroadcast(const FWaveBroadcastSettings Settings,float4 v)
```

AST · строки 257–264

```
259 Возвращает float4( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z), WaveBroadcast(Settings, v.w))
```

<a id="sym-931229"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 268 · function

```
CALL_SITE_DEBUGLOC bool WaveBroadcast(const FWaveBroadcastSettings Settings,bool x)
```

AST · строки 268–271

```
270 Возвращает bool(WaveBroadcast(Settings, uint(x)))
```

<a id="sym-931230"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 274 · function

```
CALL_SITE_DEBUGLOC bool2 WaveBroadcast(const FWaveBroadcastSettings Settings,bool2 v)
```

AST · строки 274–279

```
276 Возвращает bool2( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y))
```

<a id="sym-931231"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 282 · function

```
CALL_SITE_DEBUGLOC bool3 WaveBroadcast(const FWaveBroadcastSettings Settings,bool3 v)
```

AST · строки 282–288

```
284 Возвращает bool3( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z))
```

<a id="sym-931232"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 291 · function

```
CALL_SITE_DEBUGLOC bool4 WaveBroadcast(const FWaveBroadcastSettings Settings,bool4 v)
```

AST · строки 291–298

```
293 Возвращает bool4( WaveBroadcast(Settings, v.x), WaveBroadcast(Settings, v.y), WaveBroadcast(Settings, v.z), WaveBroadcast(Settings, v.w))
```

<a id="sym-931233"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 304 · function

```
CALL_SITE_DEBUGLOC uint16_t WaveBroadcast(const FWaveBroadcastSettings Settings,uint16_t x)
```

AST · строки 304–307

```
306 Возвращает uint16_t(WaveBroadcast(Settings, uint(x)))
```

<a id="sym-931234"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 310 · function

```
CALL_SITE_DEBUGLOC uint16_t2 WaveBroadcast(const FWaveBroadcastSettings Settings,uint16_t2 v)
```

Границы Ctags · строки 310–316

```
313 Объявляет — uint vu = bit_cast_uint(v);
314 Объявляет — uint bvu = WaveBroadcast(Settings, vu);
315 Возвращает bit_cast_uint16_t2(bvu)
```

<a id="sym-931235"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 332 · function

```
CALL_SITE_DEBUGLOC uint16_t3 WaveBroadcast(const FWaveBroadcastSettings Settings,uint16_t3 v)
```

AST · строки 332–337

```
334 Возвращает uint16_t3( WaveBroadcast(Settings, v.xy), WaveBroadcast(Settings, v.z))
```

<a id="sym-931236"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 340 · function

```
CALL_SITE_DEBUGLOC uint16_t4 WaveBroadcast(const FWaveBroadcastSettings Settings,uint16_t4 v)
```

AST · строки 340–345

```
342 Возвращает uint16_t4( WaveBroadcast(Settings, v.xy), WaveBroadcast(Settings, v.zw))
```

<a id="sym-931237"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 349 · function

```
CALL_SITE_DEBUGLOC int16_t WaveBroadcast(const FWaveBroadcastSettings Settings,int16_t x)
```

AST · строки 349–352

```
351 Возвращает asint16(WaveBroadcast(Settings, asuint16(x)))
```

<a id="sym-931238"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 355 · function

```
CALL_SITE_DEBUGLOC int16_t2 WaveBroadcast(const FWaveBroadcastSettings Settings,int16_t2 v)
```

AST · строки 355–358

```
357 Возвращает asint16(WaveBroadcast(Settings, asuint16(v)))
```

<a id="sym-931239"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 361 · function

```
CALL_SITE_DEBUGLOC int16_t3 WaveBroadcast(const FWaveBroadcastSettings Settings,int16_t3 v)
```

AST · строки 361–364

```
363 Возвращает asint16(WaveBroadcast(Settings, asuint16(v)))
```

<a id="sym-931240"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 367 · function

```
CALL_SITE_DEBUGLOC int16_t4 WaveBroadcast(const FWaveBroadcastSettings Settings,int16_t4 v)
```

AST · строки 367–370

```
369 Возвращает asint16(WaveBroadcast(Settings, asuint16(v)))
```

<a id="sym-931241"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 374 · function

```
CALL_SITE_DEBUGLOC half WaveBroadcast(const FWaveBroadcastSettings Settings,half x)
```

AST · строки 374–377

```
376 Возвращает asfloat16(WaveBroadcast(Settings, asuint16(x)))
```

<a id="sym-931242"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 380 · function

```
CALL_SITE_DEBUGLOC half2 WaveBroadcast(const FWaveBroadcastSettings Settings,half2 v)
```

AST · строки 380–383

```
382 Возвращает asfloat16(WaveBroadcast(Settings, asuint16(v)))
```

<a id="sym-931243"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 386 · function

```
CALL_SITE_DEBUGLOC half3 WaveBroadcast(const FWaveBroadcastSettings Settings,half3 v)
```

AST · строки 386–389

```
388 Возвращает asfloat16(WaveBroadcast(Settings, asuint16(v)))
```

<a id="sym-931244"></a>

## WaveBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 392 · function

```
CALL_SITE_DEBUGLOC half4 WaveBroadcast(const FWaveBroadcastSettings Settings,half4 v)
```

AST · строки 392–395

```
394 Возвращает asfloat16(WaveBroadcast(Settings, asuint16(v)))
```

<a id="sym-931245"></a>

## InitNopBroadcast

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 403 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitNopBroadcast()
```

AST · строки 403–415

```
405 Объявляет — FWaveBroadcastSettings Settings;
406 Записывает в Settings.Operation значение WAVE_BROADCAST_NOP
407 Записывает в Settings.SourceLaneIndex значение 0
408 Записывает в Settings.GroupThreadIndex значение 0
409 Записывает в Settings.SwizzleAnd значение 0x00
410 Записывает в Settings.SwizzleOr значение 0x00
411 Записывает в Settings.SwizzleXor значение 0x00
412 Записывает в Settings.Rotate значение +0
413 Записывает в Settings.RotateFixMask значение 0x00
414 Возвращает Settings
```

<a id="sym-931246"></a>

## InitWaveReadLaneAt

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 427 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitWaveReadLaneAt(uint SourceLaneIndex)
```

AST · строки 427–433

```
429 Объявляет — FWaveBroadcastSettings Settings = InitNopBroadcast();
430 Записывает в Settings.Operation значение WAVE_BROADCAST_READ_LANE_AT
431 Записывает в Settings.SourceLaneIndex значение SourceLaneIndex
432 Возвращает Settings
```

<a id="sym-931247"></a>

## InitWaveReadLDS

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 443 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitWaveReadLDS(uint SourceLaneIndex,uint GroupThreadIndex)
```

AST · строки 443–450

```
445 Объявляет — FWaveBroadcastSettings Settings = InitNopBroadcast();
446 Записывает в Settings.Operation значение WAVE_BROADCAST_READ_LDS_AT
447 Записывает в Settings.SourceLaneIndex значение SourceLaneIndex
448 Записывает в Settings.GroupThreadIndex значение GroupThreadIndex
449 Возвращает Settings
```

<a id="sym-931248"></a>

## ConvertWaveBroadcastToLDS

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 467 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings ConvertWaveBroadcastToLDS(const FWaveBroadcastSettings Settings,uint GroupThreadIndex)
```

AST · строки 467–470

```
469 Возвращает InitWaveReadLDS(GetWaveBroadcastSourceLaneIndex(Settings, /* DestLaneIndex = */ GroupThreadIndex), GroupThreadIndex)
```

<a id="sym-931249"></a>

## InitWaveXorButterfly

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 479 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitWaveXorButterfly(const uint XorButterFly)
```

AST · строки 479–487

```
481 Объявляет — FWaveBroadcastSettings Settings = InitNopBroadcast();
482 Записывает в Settings.Operation значение WAVE_BROADCAST_GCN_SWIZZLE
483 Записывает в Settings.SwizzleAnd значение 0x1F
484 Записывает в Settings.SwizzleOr значение 0x00
485 Записывает в Settings.SwizzleXor значение XorButterFly
486 Возвращает Settings
```

<a id="sym-931250"></a>

## InitWaveSwapWithinLaneGroup

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 504 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitWaveSwapWithinLaneGroup(const uint LaneGroupSize)
```

Возвращает результат InitWaveXorButterfly с аргументами /* XorButterFly = */ LaneGroupSize >> 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает InitWaveXorButterfly(/* XorButterFly = */ LaneGroupSize >> 1)
```

<a id="sym-931251"></a>

## InitWaveBroadcastLaneGroup

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 525 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitWaveBroadcastLaneGroup(const uint LaneGroupSize,const uint InnerLaneGroupSize,const uint InnerLaneGroupId)
```

AST · строки 525–535

```
527 Объявляет — const uint InnerGroupCount = LaneGroupSize / InnerLaneGroupSize;
529 Объявляет — FWaveBroadcastSettings Settings = InitNopBroadcast();
530 Записывает в Settings.Operation значение WAVE_BROADCAST_GCN_SWIZZLE
531 Записывает в Settings.SwizzleAnd значение ~((InnerGroupCount - 1) * InnerLaneGroupSize)
532 Записывает в Settings.SwizzleOr значение InnerLaneGroupId * InnerLaneGroupSize
533 Записывает в Settings.SwizzleXor значение 0x00
534 Возвращает Settings
```

<a id="sym-931252"></a>

## InitWaveRotateLaneGroup

Shaders/Public/WaveBroadcastIntrinsics.ush, строка 554 · function

```
CALL_SITE_DEBUGLOC FWaveBroadcastSettings InitWaveRotateLaneGroup(const uint LaneGroupSize,const int LaneRotation)
```

AST · строки 554–561

```
556 Объявляет — FWaveBroadcastSettings Settings;
557 Записывает в Settings.Operation значение WAVE_BROADCAST_ROTATE
558 Записывает в Settings.Rotate значение LaneRotation
559 Записывает в Settings.RotateFixMask значение ~(LaneGroupSize - 1)
560 Возвращает Settings
```

<a id="sym-931253"></a>

## UE::HLSL::log2

Shaders/Shared/HLSLMathAliases.h, строка 14 · function

```
float UE::HLSL::log2(float Value)
```

Возвращает результат FMath::Log2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FMath::Log2(Value)
```

<a id="sym-931254"></a>

## UE::HLSL::floor

Shaders/Shared/HLSLMathAliases.h, строка 19 · function

```
float UE::HLSL::floor(float Value)
```

Возвращает результат FMath::Floor с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FMath::Floor(Value)
```

<a id="sym-931255"></a>

## UE::HLSL::max

Shaders/Shared/HLSLMathAliases.h, строка 25 · function

```
float UE::HLSL::max(ValueType A,ValueType B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FMath::Max(A, B)
```

<a id="sym-931256"></a>

## UE::HLSL::min

Shaders/Shared/HLSLMathAliases.h, строка 30 · function

```
float UE::HLSL::min(ValueType A,ValueType B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FMath::Min(A, B)
```

<a id="sym-931257"></a>

## HasHairFlags

Shaders/Shared/HairStrandsDefinitions.h, строка 119 · function

```
bool HasHairFlags(uint In,uint Flags)
```

AST · строки 119–125

```
124 Возвращает (In & Flags) != 0
```

<a id="sym-931258"></a>

## UnpackNaniteMaterialFlags

Shaders/Shared/NaniteDefinitions.h, строка 397 · function

```
INLINE_ATTR FNaniteMaterialFlags UnpackNaniteMaterialFlags(UINT_TYPE Packed)
```

AST · строки 397–418

```
399 Объявляет — FNaniteMaterialFlags MaterialFlags;
400 Записывает в MaterialFlags.bWorldPositionOffset значение (Packed & NANITE_MATERIAL_FLAG_WORLD_POSITION_OFFSET) != 0u
401 Записывает в MaterialFlags.bPixelDepthOffset значение (Packed & NANITE_MATERIAL_FLAG_PIXEL_DEPTH_OFFSET) != 0u
402 Записывает в MaterialFlags.bPixelDiscard значение (Packed & NANITE_MATERIAL_FLAG_PIXEL_DISCARD) != 0u
403 Записывает в MaterialFlags.bDisplacement значение (Packed & NANITE_MATERIAL_FLAG_DISPLACEMENT) != 0u
404 Записывает в MaterialFlags.bSplineMesh значение (Packed & NANITE_MATERIAL_FLAG_SPLINE_MESH) != 0u
405 Записывает в MaterialFlags.bSkinnedMesh значение (Packed & NANITE_MATERIAL_FLAG_SKINNED_MESH) != 0u
406 Записывает в MaterialFlags.bTwoSided значение (Packed & NANITE_MATERIAL_FLAG_TWO_SIDED) != 0u
407 Записывает в MaterialFlags.bAllowVRS значение (Packed & NANITE_MATERIAL_FLAG_ALLOW_VRS) != 0u
408 Записывает в MaterialFlags.bNoDerivativeOps значение (Packed & NANITE_MATERIAL_FLAG_NO_DERIVATIVE_OPS) != 0u
409 Записывает в MaterialFlags.bCastShadow значение (Packed & NANITE_MATERIAL_FLAG_CAST_SHADOW) != 0u
410 Записывает в MaterialFlags.bVertexUVs значение (Packed & NANITE_MATERIAL_FLAG_VERTEX_UVS) != 0u
411 Записывает в MaterialFlags.bVoxel значение (Packed & NANITE_MATERIAL_FLAG_VOXEL) != 0u
412 Записывает в MaterialFlags.bCurve значение (Packed & NANITE_MATERIAL_FLAG_CURVE) != 0u
413 Записывает в MaterialFlags.bFirstPersonLerp значение (Packed & NANITE_MATERIAL_FLAG_FIRST_PERSON_LERP) != 0u
414 Записывает в MaterialFlags.bTranslucent значение (Packed & NANITE_MATERIAL_FLAG_TRANSLUCENT) != 0u
415 Записывает в MaterialFlags.bVertexProgrammable значение (Packed & NANITE_MATERIAL_VERTEX_PROGRAMMABLE_FLAGS) != 0u
416 Записывает в MaterialFlags.bPixelProgrammable значение (Packed & NANITE_MATERIAL_PIXEL_PROGRAMMABLE_FLAGS) != 0u
417 Возвращает MaterialFlags
```

<a id="sym-931259"></a>

## IsNaniteMaterialVertexProgrammable

Shaders/Shared/NaniteDefinitions.h, строка 420 · function

```
INLINE_ATTR bool IsNaniteMaterialVertexProgrammable(FNaniteMaterialFlags MaterialFlags)
```

AST · строки 420–423

```
422 Возвращает MaterialFlags.bWorldPositionOffset || MaterialFlags.bDisplacement || MaterialFlags.bVertexUVs || MaterialFlags.bFirstPersonLerp
```

<a id="sym-931260"></a>

## IsNaniteMaterialPixelProgrammable

Shaders/Shared/NaniteDefinitions.h, строка 425 · function

```
INLINE_ATTR bool IsNaniteMaterialPixelProgrammable(FNaniteMaterialFlags MaterialFlags)
```

AST · строки 425–428

```
427 Возвращает MaterialFlags.bPixelDepthOffset || MaterialFlags.bPixelDiscard
```

<a id="sym-931261"></a>

## IsNaniteMaterialProgrammable

Shaders/Shared/NaniteDefinitions.h, строка 430 · function

```
INLINE_ATTR bool IsNaniteMaterialProgrammable(FNaniteMaterialFlags MaterialFlags)
```

AST · строки 430–433

```
432 Возвращает IsNaniteMaterialVertexProgrammable(MaterialFlags) || IsNaniteMaterialPixelProgrammable(MaterialFlags)
```

<a id="sym-931262"></a>

## PackNaniteMaterialBitFlags

Shaders/Shared/NaniteDefinitions.h, строка 435 · function

```
INLINE_ATTR UINT_TYPE PackNaniteMaterialBitFlags(FNaniteMaterialFlags Flags)
```

AST · строки 435–515

```
437 Объявляет — UINT_TYPE MaterialBitFlags = 0x00000000u;
439 Если (Flags.bPixelDiscard)
441   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_PIXEL_DISCARD
444 Если (Flags.bPixelDepthOffset)
446   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_PIXEL_DEPTH_OFFSET
449 Если (Flags.bWorldPositionOffset)
451   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_WORLD_POSITION_OFFSET
454 Если (Flags.bDisplacement)
456   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_DISPLACEMENT
459 Если (Flags.bSplineMesh)
461   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_SPLINE_MESH
464 Если (Flags.bSkinnedMesh)
466   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_SKINNED_MESH
469 Если (Flags.bTwoSided)
471   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_TWO_SIDED
474 Если (Flags.bAllowVRS)
476   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_ALLOW_VRS
479 Если (Flags.bNoDerivativeOps)
481   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_NO_DERIVATIVE_OPS
484 Если (Flags.bCastShadow)
486   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_CAST_SHADOW
489 Если (Flags.bVertexUVs)
491   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_VERTEX_UVS
494 Если (Flags.bVoxel)
496   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_VOXEL
499 Если (Flags.bCurve)
501   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_CURVE
504 Если (Flags.bFirstPersonLerp)
506   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_FIRST_PERSON_LERP
509 Если (Flags.bTranslucent)
511   Обновляет MaterialBitFlags операцией |= с NANITE_MATERIAL_FLAG_TRANSLUCENT
514 Возвращает MaterialBitFlags
```

<a id="sym-931263"></a>

## FHitGroupSystemRootConstants::GetIndexStride

Shaders/Shared/RayTracingBuiltInResources.h, строка 47 · function

```
UINT_TYPE FHitGroupSystemRootConstants::GetIndexStride()
```

AST · строки 47–50

```
49 Возвращает Config & 0xFF
```

<a id="sym-931264"></a>

## FHitGroupSystemRootConstants::GetVertexStride

Shaders/Shared/RayTracingBuiltInResources.h, строка 52 · function

```
UINT_TYPE FHitGroupSystemRootConstants::GetVertexStride()
```

AST · строки 52–55

```
54 Возвращает (Config >> 8) & 0xFF
```

<a id="sym-931265"></a>

## FHitGroupSystemRootConstants::SetVertexAndIndexStride

Shaders/Shared/RayTracingBuiltInResources.h, строка 58 · function

```
void FHitGroupSystemRootConstants::SetVertexAndIndexStride(UINT_TYPE Vertex,UINT_TYPE Index)
```

AST · строки 58–61

```
60 Записывает в Config значение (Index & 0xFF) | ((Vertex & 0xFF) << 8)
```

<a id="sym-931266"></a>

## FRayTracingInstanceDebugData::FRayTracingInstanceDebugData

Shaders/Shared/RayTracingDebugTypes.h, строка 25 · function

```
FRayTracingInstanceDebugData::FRayTracingInstanceDebugData()
```

AST · строки 25–29

```
26 Инициализирует — : Flags(0) , ProxyHash(0) , GeometryAddress(0)
29 Пустое тело функции.
```

<a id="sym-931267"></a>

## FRayTracingInstanceExtraData::FRayTracingInstanceExtraData

Shaders/Shared/RayTracingDebugTypes.h, строка 39 · function

```
FRayTracingInstanceExtraData::FRayTracingInstanceExtraData()
```

AST · строки 39–42

```
40 Инициализирует — : SceneInstanceIndex(-1) , GPUSceneInstanceId(-1)
42 Пустое тело функции.
```

<a id="sym-931268"></a>

## FRayTracingPickingFeedback::FRayTracingPickingFeedback

Shaders/Shared/RayTracingDebugTypes.h, строка 63 · function

```
FRayTracingPickingFeedback::FRayTracingPickingFeedback()
```

AST · строки 63–66

```
64 Инициализирует — : InstanceIndex(0xFFFFFFFF) , GeometryAddress(0xFFFFFFFFFFFFFFFF)
66 Пустое тело функции.
```

<a id="sym-931269"></a>

## FRayTracingHitStatsEntry::FRayTracingHitStatsEntry

Shaders/Shared/RayTracingDebugTypes.h, строка 76 · function

```
FRayTracingHitStatsEntry::FRayTracingHitStatsEntry()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-931270"></a>

## RequiresRayTracingDebugCHS

Shaders/Shared/RaytracingDebugDefinitions.h, строка 73 · function

```
INLINE_ATTR bool RequiresRayTracingDebugCHS(UINT_TYPE DebugVisualizationMode)
```

AST · строки 73–84

```
75 Возвращает DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_INSTANCES || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRIANGLES || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_CLUSTERS || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_DYNAMIC_INSTANCES || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_PROXY_TYPE || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_PICKER || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_INSTANCE_OVERLAP || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRIANGLE_HITCOUNT || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_HITCOUNT_PER_INSTANCE
```

<a id="sym-931271"></a>

## IsRayTracingDebugTraversalMode

Shaders/Shared/RaytracingDebugDefinitions.h, строка 86 · function

```
INLINE_ATTR bool IsRayTracingDebugTraversalMode(UINT_TYPE DebugVisualizationMode)
```

AST · строки 86–98

```
88 Возвращает DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_NODE || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_CLUSTER || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_TRIANGLE || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_ALL || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_STATISTICS || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_NODE || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_CLUSTER || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_TRIANGLE || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_ALL || DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_STATISTICS
```

<a id="sym-931272"></a>

## RayTracingDebugModeSupportsInline

Shaders/Shared/RaytracingDebugDefinitions.h, строка 100 · function

```
INLINE_ATTR bool RayTracingDebugModeSupportsInline(UINT_TYPE DebugVisualizationMode)
```

AST · строки 100–112

```
102 Объявляет — const bool bIsBarycentricsMode = DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_BARYCENTRICS;
103 Объявляет — const bool bIsWorldNormalMode = DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_WORLD_NORMAL;
104 Объявляет — const bool bUsesDebugCHSAndNotHitCount = RequiresRayTracingDebugCHS(DebugVisualizationMode) && (DebugVisualizationMode != RAY_TRACING_DEBUG_VIZ_TRIANGLE_HITCOUNT) && (DebugVisualizationMode != RAY_TRACING_DEBUG_VIZ_HITCOUNT_PER_INSTANCE);
107 Объявляет — const bool bIsTraversalMode = IsRayTracingDebugTraversalMode(DebugVisualizationMode);
108 Объявляет — const bool bIsPickingMode = DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_PICKER;
109 Объявляет — const bool bIsHitKind = DebugVisualizationMode == RAY_TRACING_DEBUG_VIZ_HITKIND;
111 Возвращает bIsBarycentricsMode || bIsWorldNormalMode || bIsPickingMode || bUsesDebugCHSAndNotHitCount || bIsTraversalMode || bIsHitKind
```

<a id="sym-931273"></a>

## UE::HLSL::SetBoneMaskAndSampleCounts

Shaders/Shared/SkinningDefinitions.h, строка 99 · function

```
void UE::HLSL::SetBoneMaskAndSampleCounts(FEvaluateLayerHeader & H,uint32 BoneMask,uint32 NumSource,uint32 NumTarget)
```

AST · строки 99–102

```
101 Записывает в H.BoneMaskAndSampleCounts значение (BoneMask & 0x3FFFFFF) | (NumSource << 26) | (NumTarget << 29)
```

<a id="sym-931274"></a>

## UE::HLSL::GetBoneMaskOffset

Shaders/Shared/SkinningDefinitions.h, строка 104 · function

```
uint UE::HLSL::GetBoneMaskOffset(FEvaluateLayerHeader H)
```

AST · строки 104–104

```
104 Возвращает H.BoneMaskAndSampleCounts & 0x3FFFFFF
```

<a id="sym-931275"></a>

## UE::HLSL::GetNumSourceSamples

Shaders/Shared/SkinningDefinitions.h, строка 105 · function

```
uint UE::HLSL::GetNumSourceSamples(FEvaluateLayerHeader H)
```

AST · строки 105–105

```
105 Возвращает (H.BoneMaskAndSampleCounts >> 26) & 0x7
```

<a id="sym-931276"></a>

## UE::HLSL::GetNumTargetSamples

Shaders/Shared/SkinningDefinitions.h, строка 106 · function

```
uint UE::HLSL::GetNumTargetSamples(FEvaluateLayerHeader H)
```

AST · строки 106–106

```
106 Возвращает (H.BoneMaskAndSampleCounts >> 29) & 0x7
```

<a id="sym-931277"></a>

## UE::HLSL::HasBoneMask

Shaders/Shared/SkinningDefinitions.h, строка 107 · function

```
bool UE::HLSL::HasBoneMask(FEvaluateLayerHeader H)
```

AST · строки 107–107

```
107 Возвращает GetBoneMaskOffset(H) != SKINNING_INVALID_BONE_MASK_OFFSET
```

<a id="sym-931278"></a>

## UE::HLSL::SetMaxTransformCount

Shaders/Shared/SkinningDefinitions.h, строка 126 · function

```
void UE::HLSL::SetMaxTransformCount(FResolveAttachmentBlockHeader & H,uint32 V)
```

AST · строки 126–126

```
126 Записывает в H.ParentMaxTransformCountAndBoneIndex значение (H.ParentMaxTransformCountAndBoneIndex & 0xFFFF0000) | (V & 0xFFFF)
```

<a id="sym-931279"></a>

## UE::HLSL::SetBoneIndex

Shaders/Shared/SkinningDefinitions.h, строка 127 · function

```
void UE::HLSL::SetBoneIndex(FResolveAttachmentBlockHeader & H,uint32 V)
```

AST · строки 127–127

```
127 Записывает в H.ParentMaxTransformCountAndBoneIndex значение (H.ParentMaxTransformCountAndBoneIndex & 0x0000FFFF) | (V << 16)
```

<a id="sym-931280"></a>

## UE::HLSL::SetCurrentTransformSlot

Shaders/Shared/SkinningDefinitions.h, строка 128 · function

```
void UE::HLSL::SetCurrentTransformSlot(FResolveAttachmentBlockHeader & H,uint32 V)
```

AST · строки 128–128

```
128 Записывает в H.ParentCurrentTransformSlotAndInstanceId значение (H.ParentCurrentTransformSlotAndInstanceId & 0xFFFFFF00) | (V & 0xFF)
```

<a id="sym-931281"></a>

## UE::HLSL::SetParentInstanceId

Shaders/Shared/SkinningDefinitions.h, строка 129 · function

```
void UE::HLSL::SetParentInstanceId(FResolveAttachmentBlockHeader & H,uint32 V)
```

AST · строки 129–129

```
129 Записывает в H.ParentCurrentTransformSlotAndInstanceId значение (H.ParentCurrentTransformSlotAndInstanceId & 0x000000FF) | (V << 8)
```

<a id="sym-931282"></a>

## UE::HLSL::GetMaxTransformCount

Shaders/Shared/SkinningDefinitions.h, строка 130 · function

```
uint32 UE::HLSL::GetMaxTransformCount(const FResolveAttachmentBlockHeader & H)
```

AST · строки 130–130

```
130 Возвращает H.ParentMaxTransformCountAndBoneIndex & 0xFFFF
```

<a id="sym-931283"></a>

## UE::HLSL::GetBoneIndex

Shaders/Shared/SkinningDefinitions.h, строка 131 · function

```
uint32 UE::HLSL::GetBoneIndex(const FResolveAttachmentBlockHeader & H)
```

AST · строки 131–131

```
131 Возвращает H.ParentMaxTransformCountAndBoneIndex >> 16
```

<a id="sym-931284"></a>

## UE::HLSL::GetCurrentTransformSlot

Shaders/Shared/SkinningDefinitions.h, строка 132 · function

```
uint32 UE::HLSL::GetCurrentTransformSlot(const FResolveAttachmentBlockHeader & H)
```

AST · строки 132–132

```
132 Возвращает H.ParentCurrentTransformSlotAndInstanceId & 0xFF
```

<a id="sym-931285"></a>

## UE::HLSL::GetParentInstanceId

Shaders/Shared/SkinningDefinitions.h, строка 133 · function

```
uint32 UE::HLSL::GetParentInstanceId(const FResolveAttachmentBlockHeader & H)
```

AST · строки 133–133

```
133 Возвращает H.ParentCurrentTransformSlotAndInstanceId >> 8
```

<a id="sym-931286"></a>

## UE::HLSL::GetMaxTransformCount

Shaders/Shared/SkinningDefinitions.h, строка 135 · function

```
uint UE::HLSL::GetMaxTransformCount(FResolveAttachmentBlockHeader H)
```

AST · строки 135–135

```
135 Возвращает H.ParentMaxTransformCountAndBoneIndex & 0xFFFF
```

<a id="sym-931287"></a>

## UE::HLSL::GetBoneIndex

Shaders/Shared/SkinningDefinitions.h, строка 136 · function

```
uint UE::HLSL::GetBoneIndex(FResolveAttachmentBlockHeader H)
```

AST · строки 136–136

```
136 Возвращает H.ParentMaxTransformCountAndBoneIndex >> 16
```

<a id="sym-931288"></a>

## UE::HLSL::GetCurrentTransformSlot

Shaders/Shared/SkinningDefinitions.h, строка 137 · function

```
uint UE::HLSL::GetCurrentTransformSlot(FResolveAttachmentBlockHeader H)
```

AST · строки 137–137

```
137 Возвращает H.ParentCurrentTransformSlotAndInstanceId & 0xFF
```

<a id="sym-931289"></a>

## UE::HLSL::GetParentInstanceId

Shaders/Shared/SkinningDefinitions.h, строка 138 · function

```
uint UE::HLSL::GetParentInstanceId(FResolveAttachmentBlockHeader H)
```

AST · строки 138–138

```
138 Возвращает H.ParentCurrentTransformSlotAndInstanceId >> 8
```

<a id="sym-931290"></a>

## StoreCompressedBoneTransform

Shaders/Shared/SkinningDefinitions.h, строка 238 · function

```
void StoreCompressedBoneTransform(FCompressedBoneTransform & CompressedTransform,const FMatrix44f & Transform)
```

AST · строки 238–256

```
240 Ветка препроцессора — #if USE_COMPRESSED_BONE_TRANSFORM
242   Записывает в *(FVector3f*)&CompressedTransform.Data[0] значение Transform.GetOrigin()
244   Объявляет — float Tmp[8] = { Transform.M[0][0], Transform.M[0][1], Transform.M[0][2], Transform.M[1][0], Transform.M[1][1], Transform.M[1][2], Transform.M[2][0], Transform.M[2][1] };
247   Объявляет — uint16* Ptr = (uint16*)&CompressedTransform.Data[3];
249   Вызывает FPlatformMath::VectorStoreHalf(&Ptr[0], &Tmp[0])
250   Вызывает FPlatformMath::VectorStoreHalf(&Ptr[4], &Tmp[4])
251   Вызывает FPlatformMath::StoreHalf(&Ptr[8], Transform.M[2][2])
252   Записывает в Ptr[9] значение 0
253   Ветка препроцессора — #else
254     Вызывает Transform.To3x4MatrixTranspose((float*)&CompressedTransform)
```

<a id="sym-931291"></a>

## StoreCompressedBoneTransform

Shaders/Shared/SkinningDefinitions.h, строка 258 · function

```
void StoreCompressedBoneTransform(FCompressedBoneTransform * CompressedTransform,const FMatrix44f & Transform)
```

Передаёт управление StoreCompressedBoneTransform с аргументами *CompressedTransform, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает StoreCompressedBoneTransform(*CompressedTransform, Transform)
```

<a id="sym-931292"></a>

## StoreCompressedBoneTransform

Shaders/Shared/SkinningDefinitions.h, строка 263 · function

```
void StoreCompressedBoneTransform(FCompressedBoneTransform & CompressedTransform,const FMatrix3x4 & Transform)
```

AST · строки 263–280

```
265 Ветка препроцессора — #if USE_COMPRESSED_BONE_TRANSFORM
266   Записывает в *(FVector3f*)&CompressedTransform.Data[0] значение FVector3f(Transform.M[0][3], Transform.M[1][3], Transform.M[2][3])
268   Объявляет — float Tmp[8] = { Transform.M[0][0], Transform.M[1][0], Transform.M[2][0], Transform.M[0][1], Transform.M[1][1], Transform.M[2][1], Transform.M[0][2], Transform.M[1][2] };
271   Объявляет — uint16* Ptr = (uint16*)&CompressedTransform.Data[3];
273   Вызывает FPlatformMath::VectorStoreHalf(&Ptr[0], &Tmp[0])
274   Вызывает FPlatformMath::VectorStoreHalf(&Ptr[4], &Tmp[4])
275   Вызывает FPlatformMath::StoreHalf(&Ptr[8], Transform.M[2][2])
276   Записывает в Ptr[9] значение 0
277   Ветка препроцессора — #else
278     Записывает в CompressedTransform значение Transform
```

<a id="sym-931293"></a>

## SetCompressedBoneTransformIdentity

Shaders/Shared/SkinningDefinitions.h, строка 282 · function

```
void SetCompressedBoneTransformIdentity(FCompressedBoneTransform & Transform)
```

AST · строки 282–296

```
284 Ветка препроцессора — #if USE_COMPRESSED_BONE_TRANSFORM
285   Записывает в Transform.Data[0] значение 0
286   Записывает в Transform.Data[1] значение 0
287   Записывает в Transform.Data[2] значение 0
288   Записывает в Transform.Data[3] значение 0x3C00u
289   Записывает в Transform.Data[4] значение 0
290   Записывает в Transform.Data[5] значение 0x3C00u
291   Записывает в Transform.Data[6] значение 0
292   Записывает в Transform.Data[7] значение 0x3C00u
293   Ветка препроцессора — #else
294     Вызывает Transform.SetIdentity()
```

<a id="sym-931294"></a>

## UnpackSplineMeshParams

Shaders/Shared/SplineMeshShaderParams.h, строка 63 · function

```
FSplineMeshShaderParams UnpackSplineMeshParams(float4 PackedParams[SPLINE_MESH_PARAMS_FLOAT4_SIZE])
```

AST · строки 63–101

```
65 Объявляет — FSplineMeshShaderParams Output;
66 Записывает в Output.StartPos значение PackedParams[0].xyz
67 Записывает в Output.EndPos значение PackedParams[1].xyz
68 Записывает в Output.StartTangent значение PackedParams[2].xyz
69 Записывает в Output.EndTangent значение float3(PackedParams[0].w, PackedParams[1].w, PackedParams[2].w)
70 Записывает в Output.StartOffset значение PackedParams[3].xy
71 Записывает в Output.EndOffset значение PackedParams[3].zw
72 Записывает в Output.StartRoll значение f16tof32(asuint(PackedParams[4].x))
73 Записывает в Output.EndRoll значение f16tof32(asuint(PackedParams[4].x) >> 16u)
74 Записывает в Output.StartScale значение half2(f16tof32(asuint(PackedParams[4].y)), f16tof32(asuint(PackedParams[4].y) >> 16u))
76 Записывает в Output.EndScale значение half2(f16tof32(asuint(PackedParams[4].z)), f16tof32(asuint(PackedParams[4].z) >> 16u))
78 Записывает в Output.TextureCoord значение uint2(asuint(PackedParams[4].w) & 0xFFFFu, asuint(PackedParams[4].w) >> 16u)
80 Записывает в Output.MeshZScale значение PackedParams[5].x
81 Записывает в Output.MeshZOffset значение PackedParams[5].y
82 Записывает в Output.MeshDeformScaleMinMax значение half2(f16tof32(asuint(PackedParams[5].z)), f16tof32(asuint(PackedParams[5].z) >> 16u))
84 Записывает в Output.SplineDistToTexelScale значение f16tof32(asuint(PackedParams[5].w))
85 Записывает в Output.SplineDistToTexelOffset значение f16tof32(asuint(PackedParams[5].w) >> 16u)
86 Записывает в Output.SplineUpDir значение half3(SNorm16ToF32(asuint(PackedParams[6].x)), SNorm16ToF32(asuint(PackedParams[6].x) >> 16u), SNorm16ToF32(asuint(PackedParams[6].y)))
89 Записывает в Output.NaniteClusterBoundsScale значение f16tof32((asuint(PackedParams[6].y) >> 16u) & 0x7FFFu)
90 Записывает в Output.bSmoothInterpRollScale значение (asuint(PackedParams[6].y) >> 31u) != 0
91 Объявляет — FQuat MeshQuat = FQuat(SNorm16ToF32(asuint(PackedParams[6].z)), SNorm16ToF32(asuint(PackedParams[6].z) >> 16u), SNorm16ToF32(asuint(PackedParams[6].w)), SNorm16ToF32(asuint(PackedParams[6].w) >> 16u));
95 Объявляет — half3x3 MeshRot = QuatToMatrix(MeshQuat);
96 Записывает в Output.MeshDir значение MeshRot[0]
97 Записывает в Output.MeshX значение MeshRot[1]
98 Записывает в Output.MeshY значение MeshRot[2]
100 Возвращает Output
```

<a id="sym-931295"></a>

## FSubstrateDebugDataSerializer::Serialize

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 124 · function

```
void FSubstrateDebugDataSerializer::Serialize(int Data)
```

AST · строки 124–130

```
126 Если (WriteIndex < SubstrateDebugDataSizeInUints)
128   Записывает в SubstrateDebugDataUAV[WriteIndex++] значение Data
```

<a id="sym-931296"></a>

## FSubstrateDebugDataSerializer::Serialize

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 132 · function

```
void FSubstrateDebugDataSerializer::Serialize(float Data)
```

AST · строки 132–138

```
134 Если (WriteIndex < SubstrateDebugDataSizeInUints)
136   Записывает в SubstrateDebugDataUAV[WriteIndex++] значение asuint(Data)
```

<a id="sym-931297"></a>

## FSubstrateDebugDataSerializer::Serialize

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 146 · function

```
void FSubstrateDebugDataSerializer::Serialize(int & Data)
```

AST · строки 146–149

```
148 Записывает в Data значение SubstratePixelDebugData[ReadIndex++]
```

<a id="sym-931298"></a>

## FSubstrateDebugDataSerializer::Serialize

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 151 · function

```
void FSubstrateDebugDataSerializer::Serialize(float & Data)
```

AST · строки 151–154

```
153 Записывает в Data значение ((float*)SubstratePixelDebugData)[ReadIndex++]
```

<a id="sym-931299"></a>

## SerializeSubstratePixelDebugData

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 159 · function

```
void SerializeSubstratePixelDebugData(in FSubstrateDebugDataSerializer S,in FSubstratePixelDebugData D)
```

AST · строки 159–266

```
164 Вызывает S.Serialize(D.ClosureCount)
165 Ветка препроцессора — #ifdef __cplusplus
167   Записывает в D.ClosureCount значение FMath::Min(D.ClosureCount, int(SUBSTRATE_VIS_CLOSURE_COUNT))
168   Ветка препроцессора — #else
169     Записывает в D.ClosureCount значение min(D.ClosureCount, int(SUBSTRATE_VIS_CLOSURE_COUNT))
172 Вызывает S.Serialize(D.MaterialMode)
173 Вызывает S.Serialize(D.bIsComplexSpecialMaterial)
174 Вызывает S.Serialize(D.OptimisedLegacyMode)
176 Вызывает S.Serialize(D.MaterialAO)
177 Вызывает S.Serialize(D.IndirectIrradiance)
178 Вызывает S.Serialize(D.TopLayerRoughness)
179 Вызывает S.Serialize(D.HasPrecShadowMask)
180 Вызывает S.Serialize(D.HasZeroPrecShadowMask)
181 Вызывает S.Serialize(D.DoesCastContactShadow)
182 Вызывает S.Serialize(D.HasDynamicIndirectShadowCasterRepresentation)
183 Вызывает S.Serialize(D.HasSubsurface)
184 Вызывает S.Serialize(D.LocalBasesCount)
186 Цикл — for (int i = 0; i < D.ClosureCount; ++i)
188   Вызывает S.Serialize(D.Closures[i].Type)
190   Вызывает S.Serialize(D.Closures[i].bHasWeightL)
191   Вызывает S.Serialize(D.Closures[i].bHasGreyWeightV)
192   Вызывает S.Serialize(D.Closures[i].Address)
194   Вызывает S.Serialize(D.Closures[i].NormalID)
195   Вызывает S.Serialize(D.Closures[i].BasisType)
197   Вызывает S.Serialize(D.Closures[i].bIsTopLayer)
198   Вызывает S.Serialize(D.Closures[i].SSSType)
199   Вызывает S.Serialize(D.Closures[i].bIsThin)
200   Вызывает S.Serialize(D.Closures[i].LuminanceWeightR)
201   Вызывает S.Serialize(D.Closures[i].LuminanceWeightG)
202   Вызывает S.Serialize(D.Closures[i].LuminanceWeightB)
203   Вызывает S.Serialize(D.Closures[i].TransmittanceAboveAlongNR)
204   Вызывает S.Serialize(D.Closures[i].TransmittanceAboveAlongNG)
205   Вызывает S.Serialize(D.Closures[i].TransmittanceAboveAlongNB)
206   Вызывает S.Serialize(D.Closures[i].CoverageAboveAlongN)
208   Вызывает S.Serialize(D.Closures[i].DiffuseR)
209   Вызывает S.Serialize(D.Closures[i].DiffuseG)
210   Вызывает S.Serialize(D.Closures[i].DiffuseB)
211   Вызывает S.Serialize(D.Closures[i].F0R)
212   Вызывает S.Serialize(D.Closures[i].F0G)
213   Вызывает S.Serialize(D.Closures[i].F0B)
214   Вызывает S.Serialize(D.Closures[i].Roughness)
216   Вызывает S.Serialize(D.Closures[i].bHasF90)
217   Вызывает S.Serialize(D.Closures[i].F90R)
218   Вызывает S.Serialize(D.Closures[i].F90G)
219   Вызывает S.Serialize(D.Closures[i].F90B)
221   Вызывает S.Serialize(D.Closures[i].bHasAnisotropy)
222   Вызывает S.Serialize(D.Closures[i].Anisotropy)
224   Вызывает S.Serialize(D.Closures[i].bHasHaziness)
225   Вызывает S.Serialize(D.Closures[i].HazeRoughness)
226   Вызывает S.Serialize(D.Closures[i].HazeWeight)
227   Вызывает S.Serialize(D.Closures[i].HazeSimpleClearCoatMode)
228   Вызывает S.Serialize(D.Closures[i].HasBottomNormal)
230   Вызывает S.Serialize(D.Closures[i].SSSOpacity)
231   Вызывает S.Serialize(D.Closures[i].SSSMFPR)
232   Вызывает S.Serialize(D.Closures[i].SSSMFPG)
233   Вызывает S.Serialize(D.Closures[i].SSSMFPB)
234   Вызывает S.Serialize(D.Closures[i].SSSRescaledMFPR)
235   Вызывает S.Serialize(D.Closures[i].SSSRescaledMFPG)
236   Вызывает S.Serialize(D.Closures[i].SSSRescaledMFPB)
237   Вызывает S.Serialize(D.Closures[i].SSSPhase)
238   Вызывает S.Serialize(D.Closures[i].SSSThickness)
239   Вызывает S.Serialize(D.Closures[i].SSSProfileRadius)
240   Вызывает S.Serialize(D.Closures[i].SSSPRofileID)
242   Вызывает S.Serialize(D.Closures[i].FuzzAmount)
243   Вызывает S.Serialize(D.Closures[i].FuzzColorR)
244   Вызывает S.Serialize(D.Closures[i].FuzzColorG)
245   Вызывает S.Serialize(D.Closures[i].FuzzColorB)
246   Вызывает S.Serialize(D.Closures[i].FuzzRoughness)
248   Вызывает S.Serialize(D.Closures[i].GlintValue)
249   Вызывает S.Serialize(D.Closures[i].GlintUVDDXx)
250   Вызывает S.Serialize(D.Closures[i].GlintUVDDXy)
251   Вызывает S.Serialize(D.Closures[i].GlintUVDDYx)
252   Вызывает S.Serialize(D.Closures[i].GlintUVDDYy)
254   Вызывает S.Serialize(D.Closures[i].SpecProfileID)
255   Вызывает S.Serialize(D.Closures[i].SpecProfileParameterization)
258 Вызывает S.Serialize(D.MemoryDisplayMode)
259 Вызывает S.Serialize(D.MemorySlotA)
260 Вызывает S.Serialize(D.MemorySlotB)
261 Вызывает S.Serialize(D.MemorySlotC)
262 Вызывает S.Serialize(D.MemorySSSData)
263 Вызывает S.Serialize(D.MemoryTotal)
265 Вызывает S.Serialize(D.GPUFrameNumber)
```

<a id="sym-931300"></a>

## UnpackSubstrateHeaderIn

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 276 · function

```
FSubstratePixelHeader UnpackSubstrateHeaderIn(inout FSubstrateAddressing SubstrateAddressing)
```

AST · строки 276–331

```
278 Объявляет — const FGBufferData GBufferData = GetScreenSpaceDataUint(SubstrateAddressing.PixelCoords).GBuffer;
280 Объявляет — FSubstratePixelHeader Out = InitialiseSubstratePixelHeader();
281 Если (GBufferData.ShadingModelID != SHADINGMODELID_UNLIT)
283   Объявляет — uint Mode = HEADER_MATERIALMODE_NONE;
284   Если (GBufferData.ShadingModelID == SHADINGMODELID_SINGLELAYERWATER)
286     Записывает в Mode значение HEADER_MATERIALMODE_SLWATER
288   Иначе
288     Если (GBufferData.ShadingModelID == SHADINGMODELID_HAIR)
290       Записывает в Mode значение HEADER_MATERIALMODE_HAIR
292     Иначе
292       Если (GBufferData.ShadingModelID == SHADINGMODELID_EYE)
294         Записывает в Mode значение HEADER_MATERIALMODE_EYE
296       Иначе
298         Объявляет — const bool bHasAnisotropy = abs(GBufferData.Anisotropy) > 0;
299         Объявляет — const bool bComplexMaterial = bHasAnisotropy;
300         Объявляет — const bool bSimpleMaterial = !bComplexMaterial && GBufferData.ShadingModelID == SHADINGMODELID_DEFAULT_LIT;
301         Объявляет — const bool bSingleMaterial = !bComplexMaterial && !bSimpleMaterial;
302         Объявляет — const bool bScreenSpaceSubsurfaceScattering = GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE || GBufferData.ShadingModelID == SHADINGMODELID_EYE;
304         Записывает в Mode значение bSimpleMaterial ? HEADER_MATERIALMODE_SLAB_SIMPLE : bSingleMaterial ? HEADER_MATERIALMODE_SLAB_SINGLE : HEADER_MATERIALMODE_SLAB_COMPLEX
307   Объявляет — const bool bHasSSS = GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBufferData.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN || GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE || GBufferData.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE || GBufferData.ShadingModelID == SHADINGMODELID_EYE;
314   Записывает в Out.ClosureCount значение 1
315   Вызывает Out.SetMaterialMode(Mode)
316   Вызывает Out.SetHasSubsurface(bHasSSS)
317   Вызывает Out.SetHasPrecShadowMask(HasPrecShadowMask(GBufferData))
318   Вызывает Out.SetZeroPrecShadowMask(HasZeroPrecShadowMask(GBufferData))
319   Вызывает Out.SetIsFirstPerson(IsFirstPerson(GBufferData))
320   Вызывает Out.SetCastContactShadow(CastContactShadow(GBufferData))
321   Вызывает Out.SetDynamicIndirectShadowCasterRepresentation(HasDynamicIndirectShadowCasterRepresentation(GBufferData))
323   Ветка препроцессора — #if SUBSTRATE_INLINE_SHADING
324     Записывает в Out.IrradianceAO значение SubstrateGetIrradianceAndAO(GBufferData)
328 Записывает в SubstrateAddressing.CurrentIndex значение 0
329 Записывает в SubstrateAddressing.ReadBytes значение 0
330 Возвращает Out
```

<a id="sym-931301"></a>

## SubstrateLoadSubsurfaceHeader

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 333 · function

```
FSubstrateSubsurfaceHeader SubstrateLoadSubsurfaceHeader(inout FSubstrateAddressing SubstrateAddressing)
```

AST · строки 333–370

```
335 Объявляет — const FGBufferData GBufferData = GetScreenSpaceDataUint(SubstrateAddressing.PixelCoords).GBuffer;
337 Объявляет — FSubstrateSubsurfaceHeader Out = (FSubstrateSubsurfaceHeader)0;
339 Объявляет — uint Mode = SSS_TYPE_WRAP;
340 Если (GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBufferData.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN)
342   Записывает в Mode значение SSS_TYPE_WRAP
343   Вызывает SubstrateSubSurfaceHeaderSetWrapOpacity(Out, GBufferData.CustomData.a)
345 Иначе
345   Если (GBufferData.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
347     Записывает в Mode значение SSS_TYPE_TWO_SIDED_WRAP
348     Вызывает SubstrateSubSurfaceHeaderSetWrapOpacity(Out, GBufferData.CustomData.a)
351   Иначе
351     Если (GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE || GBufferData.ShadingModelID == SHADINGMODELID_EYE)
354       Записывает в Mode значение SSS_TYPE_DIFFUSION_PROFILE
355       Вызывает SubstrateSubSurfaceHeaderSetProfile(Out, GBufferData.CustomData.a, ExtractSubsurfaceProfileInt(GBufferData))
357     Иначе
357       Если (GBufferData.ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON)
359         Записывает в Mode значение SSS_TYPE_TRANSMITTANCE_SHADOW
361         Объявляет — float2 PatternUVs = 0.0f;
362         Объявляет — float ToonProfileId = 0.0f;
363         Вызывает UnpackToonCustomData(PackRGBA8(GBufferData.CustomData), PatternUVs, ToonProfileId)
365         Вызывает SubstrateSubSurfaceHeaderSetTransmittanceShadowMFPInMeters(Out, GetToonProfileShadowSettings(ToonProfileId).ShadowMFPInMeters.xxx)
368 Вызывает SubstrateSubSurfaceHeaderSetSSSType(Out, Mode)
369 Возвращает Out
```

<a id="sym-931302"></a>

## SubstrateUnpackTopLayerData

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 372 · function

```
FSubstrateTopLayerData SubstrateUnpackTopLayerData(inout FSubstrateAddressing SubstrateAddressing)
```

AST · строки 372–384

```
374 Объявляет — const FGBufferData GBufferData = GetScreenSpaceDataUint(SubstrateAddressing.PixelCoords).GBuffer;
376 Объявляет — FSubstrateTopLayerData Out = (FSubstrateTopLayerData)0;
377 Если (GBufferData.ShadingModelID != SHADINGMODELID_UNLIT)
379   Записывает в Out.WorldNormal значение GBufferData.WorldNormal
380   Записывает в Out.Roughness значение GBufferData.Roughness
381   Записывает в Out.Material значение 1
383 Возвращает Out
```

<a id="sym-931303"></a>

## ConvertToSerializableSubstratePixelDebugData

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 390 · function

```
FSubstratePixelDebugData ConvertToSerializableSubstratePixelDebugData(uint2 InCoord,uint GPUFrameNumber)
```

AST с фрагментами · строки 390–781

```
395 Объявляет — FSubstratePixelDebugData Data = (FSubstratePixelDebugData)0;
397 Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(InCoord, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
398 Объявляет — const uint FootPrint_Start = SubstrateAddressing.ReadBytes;
400 Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE && SUBSTRATE_GBUFFER_FORMAT == 1
401   Объявляет — FSubstratePixelHeader Header = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
402   Ветка препроцессора — #elif SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE && SUBSTRATE_GBUFFER_FORMAT == 0
403     Объявляет — FSubstratePixelHeader Header = UnpackSubstrateHeaderIn(SubstrateAddressing);
404     Ветка препроцессора — #else
405       Объявляет — FSubstratePixelHeader Header = UnpackSubstrateHeaderIn(Payload, SubstrateAddressing, Payload);
407 Объявляет — const uint FootPrint_PostHeader = SubstrateAddressing.ReadBytes;
409 Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE && SUBSTRATE_GBUFFER_FORMAT == 1
410   Объявляет — FSubstrateSubsurfaceHeader SSSHeader = SubstrateLoadSubsurfaceHeader(Substrate.MaterialTextureArray, Substrate.FirstSliceStoringSubstrateSSSData, SubstrateAddressing.PixelCoords);
411   Объявляет — FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(InCoord, 0)));
412   Ветка препроцессора — #elif SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE && SUBSTRATE_GBUFFER_FORMAT == 0
413     Объявляет — FSubstrateSubsurfaceHeader SSSHeader = SubstrateLoadSubsurfaceHeader(SubstrateAddressing);
414     Объявляет — FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(SubstrateAddressing);
415     Ветка препроцессора — #else
416       Объявляет — FSubstrateSubsurfaceHeader SSSHeader = (FSubstrateSubsurfaceHeader)0;
417       Объявляет — FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Payload.PackedTopLayerData);
419 Записывает в Data.TopLayerRoughness значение TopLayerData.Roughness
421 Объявляет — const bool bSubstrateMaterial = Header.ClosureCount > 0;
422 Объявляет — const bool bIsSimpleMaterial = Header.IsSimpleMaterial() || Header.ClosureCount == 0;
423 Объявляет — const bool bIsSingleMaterial = !Header.IsSimpleMaterial() && Header.IsSingleMaterial();
425 Объявляет — FSubstrateIrradianceAndOcclusion IrradianceAndOcclusion = SubstrateGetIrradianceAndAO(Header);
427 Объявляет — const uint ClampedClosureCount = clamp(Header.ClosureCount, 0, SUBSTRATE_VIS_CLOSURE_COUNT);
428 Записывает в Data.ClosureCount значение ClampedClosureCount
430 Записывает в Data.MaterialMode значение Header.GetMaterialMode()
431 Записывает в Data.OptimisedLegacyMode значение HEADER_MATERIALMODE_NONE
432 Если (bIsSingleMaterial)
434   Ветка препроцессора — #if SUBSTRATE_DEFERRED_SHADING
435     Записывает в Data.OptimisedLegacyMode значение (Header.PackedHeader >> (HEADER_SINGLEENCODING_BIT_COUNT)) & HEADER_SINGLE_OPTLEGACYMODE_BIT_MASK
438 Записывает в Data.bIsComplexSpecialMaterial значение Header.IsComplexSpecialMaterial()
440 Записывает в Data.MaterialAO значение IrradianceAndOcclusion.MaterialAO
441 Записывает в Data.IndirectIrradiance значение IrradianceAndOcclusion.IndirectIrradiance
442 Записывает в Data.HasPrecShadowMask значение Header.HasPrecShadowMask() ? 1 : 0
443 Записывает в Data.HasZeroPrecShadowMask значение Header.HasZeroPrecShadowMask() ? 1 : 0
444 Записывает в Data.DoesCastContactShadow значение Header.DoesCastContactShadow() ? 1 : 0
445 Записывает в Data.HasDynamicIndirectShadowCasterRepresentation значение Header.HasDynamicIndirectShadowCasterRepresentation() ? 1 : 0
446 Записывает в Data.HasSubsurface значение Header.HasSubsurface() ? 1 : 0
447 Ветка препроцессора — #if SUBSTRATE_DEFERRED_SHADING
448   Записывает в Data.LocalBasesCount значение Header.GetLocalBasesCount()
452 Ветка препроцессора — #if COMPILER_PSSL
453   Вызывает SUBSTRATE_UNROLL_N(SUBSTRATE_VIS_CLOSURE_COUNT)
454   Цикл — for(uint i = 0; i < ClampedClosureCount; ++i)
454     Операция — 
455   Ветка препроцессора — #else
456     Объявляет — LOOP for(uint i = 0;
457     Операция — i < ClampedClosureCount
457   Фрагмент с неоднозначным синтаксисом — ++i)
461 Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE && SUBSTRATE_GBUFFER_FORMAT == 1
462   Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDF(Substrate.MaterialTextureArray, SubstrateAddressing, Header);
463   Ветка препроцессора — #elif SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE && SUBSTRATE_GBUFFER_FORMAT == 0
464     Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDFIn(SubstrateAddressing);
465     Ветка препроцессора — #else
466       Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDFIn(Payload, SubstrateAddressing, Header);
469 Записывает в Data.Closures[i].Address значение SubstrateAddressing.CurrentIndex
470 Записывает в Data.Closures[i].Type значение BSDF_GETTYPE(BSDF)
472 Ветка препроцессора — #if SUBSTRATE_DEFERRED_SHADING
473   Записывает в Data.Closures[i].NormalID значение BSDF_GETSHAREDLOCALBASISID(BSDF)
474   Записывает в Data.Closures[i].BasisType значение SubstrateGetBSDFBasisType(Header, BSDF)
477 Записывает в Data.Closures[i].bIsTopLayer значение BSDF_GETISTOPLAYER(BSDF)
478 Записывает в Data.Closures[i].bHasWeightL значение BSDF_GETHASTRANSABOVE(BSDF)
479 Записывает в Data.Closures[i].bHasGreyWeightV значение BSDF_GETHASGREYWEIGHT_V(BSDF)
481 Записывает в Data.Closures[i].LuminanceWeightR значение BSDF.LuminanceWeightV.r
482 Записывает в Data.Closures[i].LuminanceWeightG значение BSDF.LuminanceWeightV.g
483 Записывает в Data.Closures[i].LuminanceWeightB значение BSDF.LuminanceWeightV.b
484 Записывает в Data.Closures[i].TransmittanceAboveAlongNR значение BSDF.TransmittanceAboveAlongN.r
485 Записывает в Data.Closures[i].TransmittanceAboveAlongNG значение BSDF.TransmittanceAboveAlongN.g
486 Записывает в Data.Closures[i].TransmittanceAboveAlongNB значение BSDF.TransmittanceAboveAlongN.b
487 Записывает в Data.Closures[i].CoverageAboveAlongN значение BSDF.CoverageAboveAlongN
489 Записывает в Data.Closures[i].SSSType значение BSDF_GETSSSTYPE(BSDF)
490 Записывает в Data.Closures[i].bIsThin значение BSDF_GETISTHIN(BSDF)
492 Выбор ветви — switch (Data.Closures[i].Type)
494   Ветка SUBSTRATE_BSDF_TYPE_SLAB
496     Записывает в Data.Closures[i].DiffuseR значение SLAB_DIFFUSEALBEDO(BSDF).r
497     Записывает в Data.Closures[i].DiffuseG значение SLAB_DIFFUSEALBEDO(BSDF).g
498     Записывает в Data.Closures[i].DiffuseB значение SLAB_DIFFUSEALBEDO(BSDF).b
499     Записывает в Data.Closures[i].F0R значение SLAB_F0(BSDF).r
500     Записывает в Data.Closures[i].F0G значение SLAB_F0(BSDF).g
501     Записывает в Data.Closures[i].F0B значение SLAB_F0(BSDF).b
502     Записывает в Data.Closures[i].Roughness значение SLAB_ROUGHNESS(BSDF)
504     Записывает в Data.Closures[i].bHasF90 значение BSDF_GETHASF90(BSDF)
505     Если (Data.Closures[i].bHasF90)
507       Записывает в Data.Closures[i].F90R значение SLAB_F90(BSDF).r
508       Записывает в Data.Closures[i].F90G значение SLAB_F90(BSDF).g
509       Записывает в Data.Closures[i].F90B значение SLAB_F90(BSDF).b
511     Иначе
513       Записывает в Data.Closures[i].F90R значение 1.0f
514       Записывает в Data.Closures[i].F90G значение 1.0f
515       Записывает в Data.Closures[i].F90B значение 1.0f
518     Записывает в Data.Closures[i].bHasAnisotropy значение BSDF_GETHASANISOTROPY(BSDF)
519     Если (Data.Closures[i].bHasAnisotropy)
521       Записывает в Data.Closures[i].Anisotropy значение SLAB_ANISOTROPY(BSDF)
524     Записывает в Data.Closures[i].bHasHaziness значение BSDF_GETHASHAZINESS(BSDF)
525     Если (Data.Closures[i].bHasHaziness)
527       Объявляет — FHaziness Haziness = UnpackHaziness(SLAB_HAZINESS(BSDF));
528       Записывает в Data.Closures[i].HazeRoughness значение Haziness.Roughness
529       Записывает в Data.Closures[i].HazeWeight значение Haziness.Weight
530       Записывает в Data.Closures[i].HazeSimpleClearCoatMode значение Haziness.bSimpleClearCoat ? 1u : 0u
531       Записывает в Data.Closures[i].HasBottomNormal значение Haziness.HasBottomNormal() ? 1u : 0u
534     Если (Data.Closures[i].SSSType != SSS_TYPE_NONE || Data.Closures[i].bIsThin)
536       Если (Data.Closures[i].SSSType == SSS_TYPE_WRAP || Data.Closures[i].SSSType == SSS_TYPE_TWO_SIDED_WRAP)
538         Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
539           Записывает в Data.Closures[i].SSSOpacity значение SubstrateSubSurfaceHeaderGetWrapOpacity(SSSHeader)
541         Записывает в Data.Closures[i].SSSMFPR значение SLAB_SSSMFP(BSDF).r
542         Записывает в Data.Closures[i].SSSMFPG значение SLAB_SSSMFP(BSDF).g
543         Записывает в Data.Closures[i].SSSMFPB значение SLAB_SSSMFP(BSDF).b
544         Записывает в Data.Closures[i].SSSPhase значение SLAB_SSSPHASEANISOTROPY(BSDF)
545         Записывает в Data.Closures[i].SSSThickness значение BSDF_GETTHICKNESSCM(BSDF)
547       Иначе
547         Если (Data.Closures[i].SSSType == SSS_TYPE_SIMPLEVOLUME)
549           Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
550             Записывает в Data.Closures[i].SSSOpacity значение SubstrateSubSurfaceHeaderGetWrapOpacity(SSSHeader)
552           Записывает в Data.Closures[i].SSSMFPR значение SLAB_SSSMFP(BSDF).r
553           Записывает в Data.Closures[i].SSSMFPG значение SLAB_SSSMFP(BSDF).g
554           Записывает в Data.Closures[i].SSSMFPB значение SLAB_SSSMFP(BSDF).b
555           Записывает в Data.Closures[i].SSSPhase значение SLAB_SSSPHASEANISOTROPY(BSDF)
556           Записывает в Data.Closures[i].SSSThickness значение BSDF_GETTHICKNESSCM(BSDF)
558         Иначе
558           Если (Data.Closures[i].SSSType == SSS_TYPE_DIFFUSION_PROFILE)
560             Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
561               Объявляет — const uint ProfileId = SubstrateSubSurfaceHeaderGetProfileId(SSSHeader);
562               Объявляет — const float RadiusScale = SubstrateSubSurfaceHeaderGetProfileRadiusScale(SSSHeader);
563               Объявляет — const float3 DiffuseMFP = GetSubsurfaceProfileMFPInCm(ProfileId).xyz * RadiusScale;
564               Объявляет — const float Phase = GetTransmissionProfileParams(ProfileId).ScatteringDistribution;
566               Записывает в Data.Closures[i].SSSPRofileID значение ProfileId
567               Записывает в Data.Closures[i].SSSProfileRadius значение RadiusScale
568               Записывает в Data.Closures[i].SSSMFPR значение DiffuseMFP.r
569               Записывает в Data.Closures[i].SSSMFPG значение DiffuseMFP.g
570               Записывает в Data.Closures[i].SSSMFPB значение DiffuseMFP.b
571               Записывает в Data.Closures[i].SSSPhase значение Phase
573             Если (Data.Closures[i].bIsThin)
575               Записывает в Data.Closures[i].SSSThickness значение SLAB_SSSPROFILETHICKNESSCM(BSDF)
578           Иначе
578             Если (Data.Closures[i].SSSType == SSS_TYPE_DIFFUSION)
580               Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
581                 Объявляет — const float3 OriginalMFP = SubstrateSubSurfaceHeaderGetMFP(SSSHeader);
582                 Объявляет — const float3 RescaledMFP = SLAB_SSSMFP(BSDF);
585                 Записывает в Data.Closures[i].SSSMFPR значение OriginalMFP.r
586                 Записывает в Data.Closures[i].SSSMFPG значение OriginalMFP.g
587                 Записывает в Data.Closures[i].SSSMFPB значение OriginalMFP.b
589                 Если (Data.Closures[i].bIsThin)
591                   Записывает в Data.Closures[i].SSSRescaledMFPR значение RescaledMFP.r
592                   Записывает в Data.Closures[i].SSSRescaledMFPG значение RescaledMFP.g
593                   Записывает в Data.Closures[i].SSSRescaledMFPB значение RescaledMFP.b
594                   Записывает в Data.Closures[i].SSSThickness значение BSDF_GETTHICKNESSCM(BSDF)
598               Записывает в Data.Closures[i].SSSPhase значение SLAB_SSSPHASEANISOTROPY(BSDF)
602     Если (BSDF_GETHASFUZZ(BSDF))
604       Записывает в Data.Closures[i].FuzzAmount значение SLAB_FUZZ_AMOUNT(BSDF)
605       Записывает в Data.Closures[i].FuzzColorR значение SLAB_FUZZ_COLOR(BSDF).r
606       Записывает в Data.Closures[i].FuzzColorG значение SLAB_FUZZ_COLOR(BSDF).g
607       Записывает в Data.Closures[i].FuzzColorB значение SLAB_FUZZ_COLOR(BSDF).b
608       Записывает в Data.Closures[i].FuzzRoughness значение SLAB_FUZZ_ROUGHNESS(BSDF)
611     Если (BSDF_GETHASGLINT(BSDF))
613       Записывает в Data.Closures[i].GlintValue значение SLAB_GLINT_VALUE(BSDF)
614       Записывает в Data.Closures[i].GlintUVDDXx значение SLAB_GLINT_UVDDX(BSDF).x
615       Записывает в Data.Closures[i].GlintUVDDXy значение SLAB_GLINT_UVDDX(BSDF).y
616       Записывает в Data.Closures[i].GlintUVDDYx значение SLAB_GLINT_UVDDY(BSDF).x
617       Записывает в Data.Closures[i].GlintUVDDYy значение SLAB_GLINT_UVDDY(BSDF).y
619     Иначе
621       Записывает в Data.Closures[i].GlintValue значение 1.0
624     Записывает в Data.Closures[i].SpecProfileID значение -1
625     Если (BSDF_GETHASSPECPROFILE(BSDF))
627       Записывает в Data.Closures[i].SpecProfileID значение GetSpecularProfileId(SLAB_SPECPROFILEID(BSDF))
628       Записывает в Data.Closures[i].SpecProfileParameterization значение GetSpecularProfileParameterization(SLAB_SPECPROFILEID(BSDF))
631     Выходит из ближайшего цикла или switch — break;
633   Ветка SUBSTRATE_BSDF_TYPE_HAIR
636     Записывает в Data.Closures[i].DiffuseR значение HAIR_BASECOLOR(BSDF).r
637     Записывает в Data.Closures[i].DiffuseG значение HAIR_BASECOLOR(BSDF).g
638     Записывает в Data.Closures[i].DiffuseB значение HAIR_BASECOLOR(BSDF).b
639     Записывает в Data.Closures[i].F0R значение HAIR_SPECULAR(BSDF)
640     Записывает в Data.Closures[i].Roughness значение HAIR_ROUGHNESS(BSDF)
641     Записывает в Data.Closures[i].F90R значение HAIR_SCATTER(BSDF)
642     Записывает в Data.Closures[i].F90G значение HAIR_BACKLIT(BSDF)
643     Записывает в Data.Closures[i].F90B значение HAIR_COMPLEXTRANSMITTANCE(BSDF)
645     Выходит из ближайшего цикла или switch — break;
647   Ветка SUBSTRATE_BSDF_TYPE_EYE
650     Записывает в Data.Closures[i].DiffuseR значение EYE_DIFFUSEALBEDO(BSDF).r
651     Записывает в Data.Closures[i].DiffuseG значение EYE_DIFFUSEALBEDO(BSDF).g
652     Записывает в Data.Closures[i].DiffuseB значение EYE_DIFFUSEALBEDO(BSDF).b
653     Записывает в Data.Closures[i].F0R значение EYE_F0(BSDF).r
654     Записывает в Data.Closures[i].Roughness значение EYE_ROUGHNESS(BSDF)
655     Записывает в Data.Closures[i].F90R значение EYE_IRISMASK(BSDF)
656     Записывает в Data.Closures[i].F90G значение EYE_IRISDISTANCE(BSDF)
658     Записывает в Data.Closures[i].SSSMFPR значение EYE_IRISNORMAL(BSDF).x
659     Записывает в Data.Closures[i].SSSMFPG значение EYE_IRISNORMAL(BSDF).y
660     Записывает в Data.Closures[i].SSSMFPB значение EYE_IRISNORMAL(BSDF).z
661     Записывает в Data.Closures[i].SSSRescaledMFPR значение EYE_IRISPLANENORMAL(BSDF).x
662     Записывает в Data.Closures[i].SSSRescaledMFPG значение EYE_IRISPLANENORMAL(BSDF).y
663     Записывает в Data.Closures[i].SSSRescaledMFPB значение EYE_IRISPLANENORMAL(BSDF).z
665     Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
666       Объявляет — const bool bHasSSS = Header.HasSubsurface();
667       Объявляет — const bool bIsValid = SubstrateSubSurfaceHeaderGetIsValid(SSSHeader);
668       Объявляет — const bool bIsProfile = SubstrateSubSurfaceHeaderGetIsProfile(SSSHeader);
669       Записывает в Data.Closures[i].SSSPRofileID значение -1
670       Если (bHasSSS && bIsValid && bIsProfile)
672         Записывает в Data.Closures[i].SSSPRofileID значение SubstrateSubSurfaceHeaderGetProfileId(SSSHeader)
676     Выходит из ближайшего цикла или switch — break;
678   Ветка SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
681     Записывает в Data.Closures[i].DiffuseR значение SLW_BASECOLOR(BSDF).r
682     Записывает в Data.Closures[i].DiffuseG значение SLW_BASECOLOR(BSDF).g
683     Записывает в Data.Closures[i].DiffuseB значение SLW_BASECOLOR(BSDF).b
684     Записывает в Data.Closures[i].F0R значение SLW_SPECULAR(BSDF).r
685     Записывает в Data.Closures[i].F0G значение SLW_METALLIC(BSDF).r
686     Записывает в Data.Closures[i].Roughness значение SLW_ROUGHNESS(BSDF)
687     Записывает в Data.Closures[i].SSSOpacity значение SLW_TOPMATERIALOPACITY(BSDF)
689     Выходит из ближайшего цикла или switch — break;
691   Ветка SUBSTRATE_BSDF_TYPE_TOON
693     Объявляет — const float3 DiffuseColor = ComputeDiffuseAlbedo(TOON_BASECOLOR(BSDF), TOON_METALLIC(BSDF));
694     Объявляет — const float3 SpecularColor = ComputeF0(TOON_SPECULAR(BSDF), TOON_BASECOLOR(BSDF), TOON_METALLIC(BSDF));
696     Записывает в Data.Closures[i].DiffuseR значение DiffuseColor.r
697     Записывает в Data.Closures[i].DiffuseG значение DiffuseColor.g
698     Записывает в Data.Closures[i].DiffuseB значение DiffuseColor.b
699     Записывает в Data.Closures[i].F0R значение SpecularColor.r
700     Записывает в Data.Closures[i].F0G значение SpecularColor.g
701     Записывает в Data.Closures[i].F0B значение SpecularColor.b
702     Записывает в Data.Closures[i].Roughness значение TOON_ROUGHNESS(BSDF)
703     Записывает в Data.Closures[i].SSSPRofileID значение TOON_PROFILEID(BSDF)
705     Записывает в Data.Closures[i].bHasAnisotropy значение BSDF_GETHASANISOTROPY(BSDF)
706     Если (Data.Closures[i].bHasAnisotropy)
708       Записывает в Data.Closures[i].Anisotropy значение TOON_ANISOTROPY(BSDF)
711     Записывает в Data.Closures[i].GlintUVDDXx значение TOON_PATTERNUVS(BSDF).x
712     Записывает в Data.Closures[i].GlintUVDDXy значение TOON_PATTERNUVS(BSDF).y
714     Если (Data.Closures[i].SSSType == SSS_TYPE_TRANSMITTANCE_SHADOW)
716       Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
717         Объявляет — const float ShadowMFPInMeters = GetToonProfileShadowSettings(TOON_PROFILEID(BSDF)).ShadowMFPInMeters;
718         Записывает в Data.Closures[i].SSSMFPR значение ShadowMFPInMeters
719         Записывает в Data.Closures[i].SSSMFPG значение ShadowMFPInMeters
720         Записывает в Data.Closures[i].SSSMFPB значение ShadowMFPInMeters
724     Выходит из ближайшего цикла или switch — break;
726   Ветка default
730     Выходит из ближайшего цикла или switch — break;
734 Объявляет — const uint FootPrint_PostBSDFs = SUBSTRATE_GBUFFER_FORMAT == 1 ? SubstrateAddressing.ReadBytes : 16u;
737 Записывает в Data.MemoryDisplayMode значение 0
739 Объявляет — const bool bHasSSSData = SUBSTRATE_GBUFFER_FORMAT == 1 && SubstrateSubSurfaceHeaderGetIsValid(SSSHeader);
740 Объявляет — const uint TopLayerDataBytes = SUBSTRATE_GBUFFER_FORMAT == 1 ? 4 : 0;
741 Объявляет — const uint SSSDataBytes = 8;
743 Объявляет — const uint HeaderSize = FootPrint_PostHeader - FootPrint_Start;
744 Объявляет — const uint BSDFsSize = FootPrint_PostBSDFs - FootPrint_PostHeader;
745 Объявляет — const uint TotalSize = (FootPrint_PostBSDFs - FootPrint_Start) + (bHasSSSData ? SSSDataBytes : 0);
747 Если (ClampedClosureCount > 0)
749   Если (bIsSimpleMaterial || Header.IsSingleLayerWater())
751     Записывает в Data.MemoryDisplayMode значение 1
752     Записывает в Data.MemorySlotA значение HeaderSize + BSDFsSize - TopLayerDataBytes
753     Записывает в Data.MemorySlotB значение TopLayerDataBytes
755   Иначе
755     Если (bIsSingleMaterial || Header.IsEye() || Header.IsHair())
757       Записывает в Data.MemoryDisplayMode значение 2
758       Записывает в Data.MemorySlotA значение HeaderSize - TopLayerDataBytes
759       Записывает в Data.MemorySlotB значение TopLayerDataBytes
760       Записывает в Data.MemorySlotC значение BSDFsSize
762     Иначе
764       Записывает в Data.MemoryDisplayMode значение 3
765       Записывает в Data.MemorySlotA значение HeaderSize
766       Записывает в Data.MemorySlotB значение BSDFsSize
769   Если (bHasSSSData)
771     Записывает в Data.MemorySSSData значение SSSDataBytes
775 Записывает в Data.MemoryTotal значение TotalSize
778 Записывает в Data.GPUFrameNumber значение asint(GPUFrameNumber)
780 Возвращает Data
```

<a id="sym-931304"></a>

## SerializeSubstratePixelDebugDataEntry

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 784 · function

```
void SerializeSubstratePixelDebugDataEntry(uint2 InCoord,uint GPUFrameNumber)
```

AST · строки 784–799

```
790 Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
791   Объявляет — FSubstratePixelDebugData Data = ConvertToSerializableSubstratePixelDebugData(InCoord, GPUFrameNumber);
792   Ветка препроцессора — #else
793     Объявляет — FSubstratePixelDebugData Data = ConvertToSerializableSubstratePixelDebugData(InCoord, Payload, GPUFrameNumber);
797 Объявляет — FSubstrateDebugDataSerializer S = (FSubstrateDebugDataSerializer)0;
798 Вызывает SerializeSubstratePixelDebugData(S, Data)
```

<a id="sym-931305"></a>

## SerializeNullPixelDebugDataEntry

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 801 · function

```
void SerializeNullPixelDebugDataEntry()
```

AST · строки 801–806

```
803 Объявляет — FSubstratePixelDebugData Data = (FSubstratePixelDebugData)0;
804 Объявляет — FSubstrateDebugDataSerializer S = (FSubstrateDebugDataSerializer)0;
805 Вызывает SerializeSubstratePixelDebugData(S, Data)
```

<a id="sym-931306"></a>

## SerializeSubstrateSystemInfoDebugData

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 822 · function

```
void SerializeSubstrateSystemInfoDebugData(in FSubstrateDebugDataSerializer S,in FSubstrateSystemInfoData D)
```

AST · строки 822–831

```
827 Цикл — for (int i = 0; i < SUBSTRATE_TILE_TYPE_COUNT; ++i)
829   Вызывает S.Serialize(D.TileCount[i])
```

<a id="sym-931307"></a>

## GetTileCount

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 835 · prototype

```
uint GetTileCount(uint InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-931308"></a>

## ConvertToSerializableSubstratePixelDebugData

Shaders/Shared/SubstrateVisualizeDefinitions.h, строка 837 · function

```
void ConvertToSerializableSubstratePixelDebugData()
```

AST · строки 837–850

```
839 Объявляет — FSubstrateSystemInfoData Data = (FSubstrateSystemInfoData)0;
842 Цикл — for (int i = 0; i < SUBSTRATE_TILE_TYPE_COUNT; ++i)
844   Записывает в Data.TileCount[i] значение GetTileCount(i)
848 Объявляет — FSubstrateDebugDataSerializer S = (FSubstrateDebugDataSerializer)0;
849 Вызывает SerializeSubstrateSystemInfoDebugData(S, Data)
```

<a id="sym-931309"></a>

## MakeAmdShaderIntrinsicsInstruction

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 284 · function

```
uint MakeAmdShaderIntrinsicsInstruction(uint opcode,uint opcodePhase,uint immediateData)
```

AST · строки 284–290

```
286 Возвращает ((AmdDxExtShaderIntrinsics_MagicCode << AmdDxExtShaderIntrinsics_MagicCodeShift) | (immediateData << AmdDxExtShaderIntrinsics_DataShift) | (opcodePhase << AmdDxExtShaderIntrinsics_OpcodePhaseShift) | (opcode << AmdDxExtShaderIntrinsics_OpcodeShift))
```

<a id="sym-931310"></a>

## AmdDxExtShaderIntrinsics_ReadfirstlaneF

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 303 · function

```
float AmdDxExtShaderIntrinsics_ReadfirstlaneF(float src)
```

AST · строки 303–311

```
305 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Readfirstlane, 0, 0);
308 Объявляет — uint retVal;
309 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
310 Возвращает asfloat(retVal)
```

<a id="sym-931311"></a>

## AmdDxExtShaderIntrinsics_ReadfirstlaneU

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 324 · function

```
uint AmdDxExtShaderIntrinsics_ReadfirstlaneU(uint src)
```

AST · строки 324–332

```
326 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Readfirstlane, 0, 0);
329 Объявляет — uint retVal;
330 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
331 Возвращает retVal
```

<a id="sym-931312"></a>

## AmdDxExtShaderIntrinsics_ReadlaneF

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 344 · function

```
float AmdDxExtShaderIntrinsics_ReadlaneF(float src,uint laneId)
```

AST · строки 344–352

```
346 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Readlane, 0, laneId);
349 Объявляет — uint retVal;
350 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
351 Возвращает asfloat(retVal)
```

<a id="sym-931313"></a>

## AmdDxExtShaderIntrinsics_ReadlaneU

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 364 · function

```
uint AmdDxExtShaderIntrinsics_ReadlaneU(uint src,uint laneId)
```

AST · строки 364–372

```
366 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Readlane, 0, laneId);
369 Объявляет — uint retVal;
370 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
371 Возвращает retVal
```

<a id="sym-931314"></a>

## AmdDxExtShaderIntrinsics_LaneId

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 384 · function

```
uint AmdDxExtShaderIntrinsics_LaneId()
```

AST · строки 384–391

```
386 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_LaneId, 0, 0);
388 Объявляет — uint retVal;
389 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
390 Возвращает retVal
```

<a id="sym-931315"></a>

## AmdDxExtShaderIntrinsics_GetWaveSize

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 403 · function

```
uint AmdDxExtShaderIntrinsics_GetWaveSize()
```

AST · строки 403–410

```
405 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_GetWaveSize, 0, 0);
407 Объявляет — uint retVal;
408 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
409 Возвращает retVal
```

<a id="sym-931316"></a>

## AmdDxExtShaderIntrinsics_SwizzleF

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 424 · function

```
float AmdDxExtShaderIntrinsics_SwizzleF(float src,uint operation)
```

AST · строки 424–432

```
426 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Swizzle, 0, operation);
429 Объявляет — uint retVal;
430 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
431 Возвращает asfloat(retVal)
```

<a id="sym-931317"></a>

## AmdDxExtShaderIntrinsics_SwizzleU

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 446 · function

```
uint AmdDxExtShaderIntrinsics_SwizzleU(uint src,uint operation)
```

AST · строки 446–454

```
448 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Swizzle, 0, operation);
451 Объявляет — uint retVal;
452 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
453 Возвращает retVal
```

<a id="sym-931318"></a>

## AmdDxExtShaderIntrinsics_Ballot

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 468 · function

```
uint2 AmdDxExtShaderIntrinsics_Ballot(bool predicate)
```

AST · строки 468–483

```
470 Объявляет — uint instruction;
472 Объявляет — uint retVal1;
473 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Ballot, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0)
475 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, predicate, 0, retVal1)
477 Объявляет — uint retVal2;
478 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Ballot, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0)
480 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, predicate, 0, retVal2)
482 Возвращает uint2(retVal1, retVal2)
```

<a id="sym-931319"></a>

## AmdDxExtShaderIntrinsics_BallotAny

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 497 · function

```
bool AmdDxExtShaderIntrinsics_BallotAny(bool predicate)
```

AST · строки 497–502

```
499 Объявляет — uint2 retVal = AmdDxExtShaderIntrinsics_Ballot(predicate);
501 Возвращает ((retVal.x | retVal.y) != 0 ? true : false)
```

<a id="sym-931320"></a>

## AmdDxExtShaderIntrinsics_BallotAll

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 516 · function

```
bool AmdDxExtShaderIntrinsics_BallotAll(bool predicate)
```

AST · строки 516–523

```
518 Объявляет — uint2 ballot = AmdDxExtShaderIntrinsics_Ballot(predicate);
520 Объявляет — uint2 execMask = AmdDxExtShaderIntrinsics_Ballot(true);
522 Возвращает ((ballot.x == execMask.x) && (ballot.y == execMask.y))
```

<a id="sym-931321"></a>

## AmdDxExtShaderIntrinsics_MBCnt

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 537 · function

```
uint AmdDxExtShaderIntrinsics_MBCnt(uint2 src)
```

AST · строки 537–546

```
539 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_MBCnt, 0, 0);
541 Объявляет — uint retVal;
543 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, src.y, retVal)
545 Возвращает retVal
```

<a id="sym-931322"></a>

## AmdDxExtShaderIntrinsics_Min3F

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 558 · function

```
float AmdDxExtShaderIntrinsics_Min3F(float src0,float src1,float src2)
```

AST · строки 558–573

```
560 Объявляет — uint minimum;
562 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Min3F, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
565 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, asuint(src0), asuint(src1), minimum)
567 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Min3F, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0);
570 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, asuint(src2), minimum, minimum)
572 Возвращает asfloat(minimum)
```

<a id="sym-931323"></a>

## AmdDxExtShaderIntrinsics_Min3U

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 585 · function

```
uint AmdDxExtShaderIntrinsics_Min3U(uint src0,uint src1,uint src2)
```

AST · строки 585–600

```
587 Объявляет — uint minimum;
589 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Min3U, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
592 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, src0, src1, minimum)
594 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Min3U, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0);
597 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, src2, minimum, minimum)
599 Возвращает minimum
```

<a id="sym-931324"></a>

## AmdDxExtShaderIntrinsics_Med3F

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 612 · function

```
float AmdDxExtShaderIntrinsics_Med3F(float src0,float src1,float src2)
```

AST · строки 612–627

```
614 Объявляет — uint median;
616 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Med3F, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
619 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, asuint(src0), asuint(src1), median)
621 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Med3F, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0);
624 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, asuint(src2), median, median)
626 Возвращает asfloat(median)
```

<a id="sym-931325"></a>

## AmdDxExtShaderIntrinsics_Med3U

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 639 · function

```
uint AmdDxExtShaderIntrinsics_Med3U(uint src0,uint src1,uint src2)
```

AST · строки 639–654

```
641 Объявляет — uint median;
643 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Med3U, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
646 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, src0, src1, median)
648 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Med3U, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0);
651 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, src2, median, median)
653 Возвращает median
```

<a id="sym-931326"></a>

## AmdDxExtShaderIntrinsics_Max3F

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 666 · function

```
float AmdDxExtShaderIntrinsics_Max3F(float src0,float src1,float src2)
```

AST · строки 666–681

```
668 Объявляет — uint maximum;
670 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Max3F, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
673 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, asuint(src0), asuint(src1), maximum)
675 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Max3F, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0);
678 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, asuint(src2), maximum, maximum)
680 Возвращает asfloat(maximum)
```

<a id="sym-931327"></a>

## AmdDxExtShaderIntrinsics_Max3U

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 693 · function

```
uint AmdDxExtShaderIntrinsics_Max3U(uint src0,uint src1,uint src2)
```

AST · строки 693–708

```
695 Объявляет — uint maximum;
697 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Max3U, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
700 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, src0, src1, maximum)
702 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_Max3U, AmdDxExtShaderIntrinsicsOpcodePhase_1, 0);
705 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, src2, maximum, maximum)
707 Возвращает maximum
```

<a id="sym-931328"></a>

## AmdDxExtShaderIntrinsics_IjBarycentricCoords

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 724 · function

```
float2 AmdDxExtShaderIntrinsics_IjBarycentricCoords(uint interpMode)
```

AST · строки 724–739

```
726 Объявляет — uint2 retVal;
728 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaryCoord, AmdDxExtShaderIntrinsicsOpcodePhase_0, interpMode);
731 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, 0, 0, retVal.x)
733 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaryCoord, AmdDxExtShaderIntrinsicsOpcodePhase_1, interpMode);
736 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, retVal.x, 0, retVal.y)
738 Возвращает float2(asfloat(retVal.x), asfloat(retVal.y))
```

<a id="sym-931329"></a>

## AmdDxExtShaderIntrinsics_PullModelBarycentricCoords

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 754 · function

```
float3 AmdDxExtShaderIntrinsics_PullModelBarycentricCoords()
```

AST · строки 754–774

```
756 Объявляет — uint3 retVal;
758 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaryCoord, AmdDxExtShaderIntrinsicsOpcodePhase_0, AmdDxExtShaderIntrinsicsBarycentric_PerspPullModel);
761 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, 0, 0, retVal.x)
763 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaryCoord, AmdDxExtShaderIntrinsicsOpcodePhase_1, AmdDxExtShaderIntrinsicsBarycentric_PerspPullModel);
766 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, retVal.x, 0, retVal.y)
768 Объявляет — uint instruction3 = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaryCoord, AmdDxExtShaderIntrinsicsOpcodePhase_2, AmdDxExtShaderIntrinsicsBarycentric_PerspPullModel);
771 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction3, retVal.y, 0, retVal.z)
773 Возвращает float3(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z))
```

<a id="sym-931330"></a>

## AmdDxExtShaderIntrinsics_VertexParameter

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 789 · function

```
float4 AmdDxExtShaderIntrinsics_VertexParameter(uint vertexIdx,uint parameterIdx)
```

AST · строки 789–823

```
791 Объявляет — uint4 retVal;
792 Объявляет — uint4 instruction;
794 Записывает в instruction.x значение MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_VtxParam, AmdDxExtShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdDxExtShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdDxExtShaderIntrinsicsBarycentric_ParamShift) | (AmdDxExtShaderIntrinsicsBarycentric_ComponentX << AmdDxExtShaderIntrinsicsBarycentric_ComponentShift)))
799 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.x, 0, 0, retVal.x)
801 Записывает в instruction.y значение MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_VtxParam, AmdDxExtShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdDxExtShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdDxExtShaderIntrinsicsBarycentric_ParamShift) | (AmdDxExtShaderIntrinsicsBarycentric_ComponentY << AmdDxExtShaderIntrinsicsBarycentric_ComponentShift)))
806 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.y, 0, 0, retVal.y)
808 Записывает в instruction.z значение MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_VtxParam, AmdDxExtShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdDxExtShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdDxExtShaderIntrinsicsBarycentric_ParamShift) | (AmdDxExtShaderIntrinsicsBarycentric_ComponentZ << AmdDxExtShaderIntrinsicsBarycentric_ComponentShift)))
813 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.z, 0, 0, retVal.z)
815 Записывает в instruction.w значение MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_VtxParam, AmdDxExtShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdDxExtShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdDxExtShaderIntrinsicsBarycentric_ParamShift) | (AmdDxExtShaderIntrinsicsBarycentric_ComponentW << AmdDxExtShaderIntrinsicsBarycentric_ComponentShift)))
820 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.w, 0, 0, retVal.w)
822 Возвращает float4(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z), asfloat(retVal.w))
```

<a id="sym-931331"></a>

## AmdDxExtShaderIntrinsics_VertexParameterComponent

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 838 · function

```
float AmdDxExtShaderIntrinsics_VertexParameterComponent(uint vertexIdx,uint parameterIdx,uint componentIdx)
```

AST · строки 838–849

```
840 Объявляет — uint retVal;
841 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_VtxParam, AmdDxExtShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdDxExtShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdDxExtShaderIntrinsicsBarycentric_ParamShift) | (componentIdx << AmdDxExtShaderIntrinsicsBarycentric_ComponentShift)));
846 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
848 Возвращает asfloat(retVal)
```

<a id="sym-931332"></a>

## AmdDxExtShaderIntrinsics_GetViewportIndex

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 864 · function

```
uint AmdDxExtShaderIntrinsics_GetViewportIndex()
```

AST · строки 864–873

```
866 Объявляет — uint retVal;
867 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_ViewportIndex, 0, 0);
869 Записывает в retVal значение asuint(AmdDxExtShaderIntrinsicsResource.SampleLevel(AmdDxExtShaderIntrinsicsSamplerState, float3(0, 0, 0), asfloat(instruction)).x)
872 Возвращает retVal
```

<a id="sym-931333"></a>

## AmdDxExtShaderIntrinsics_GetViewportIndexPsOnly

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 888 · function

```
uint AmdDxExtShaderIntrinsics_GetViewportIndexPsOnly()
```

AST · строки 888–896

```
890 Объявляет — uint retVal;
891 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_ViewportIndex, 0, 0);
893 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
895 Возвращает retVal
```

<a id="sym-931334"></a>

## AmdDxExtShaderIntrinsics_GetRTArraySlice

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 911 · function

```
uint AmdDxExtShaderIntrinsics_GetRTArraySlice()
```

AST · строки 911–920

```
913 Объявляет — uint retVal;
914 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_RtArraySlice, 0, 0);
916 Записывает в retVal значение asuint(AmdDxExtShaderIntrinsicsResource.SampleLevel(AmdDxExtShaderIntrinsicsSamplerState, float3(0, 0, 0), asfloat(instruction)).x)
919 Возвращает retVal
```

<a id="sym-931335"></a>

## AmdDxExtShaderIntrinsics_GetRTArraySlicePsOnly

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 935 · function

```
uint AmdDxExtShaderIntrinsics_GetRTArraySlicePsOnly()
```

AST · строки 935–943

```
937 Объявляет — uint retVal;
938 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_RtArraySlice, 0, 0);
940 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
942 Возвращает retVal
```

<a id="sym-931336"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 963 · function

```
float AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,float src)
```

AST · строки 963–973

```
965 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
968 Объявляет — uint retVal;
970 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
972 Возвращает asfloat(retVal)
```

<a id="sym-931337"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 980 · function

```
float2 AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,float2 src)
```

AST · строки 980–991

```
982 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
985 Объявляет — uint2 retVal;
987 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
988 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
990 Возвращает float2(asfloat(retVal.x), asfloat(retVal.y))
```

<a id="sym-931338"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 998 · function

```
float3 AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,float3 src)
```

AST · строки 998–1010

```
1000 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
1003 Объявляет — uint3 retVal;
1005 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1006 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1007 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1009 Возвращает float3(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z))
```

<a id="sym-931339"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1017 · function

```
float4 AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,float4 src)
```

AST · строки 1017–1030

```
1019 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
1022 Объявляет — uint4 retVal;
1024 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1025 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1026 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1027 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.w), 0, retVal.w)
1029 Возвращает float4(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z), asfloat(retVal.w))
```

<a id="sym-931340"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1037 · function

```
int AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,int src)
```

AST · строки 1037–1047

```
1039 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
1042 Объявляет — uint retVal;
1044 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
1046 Возвращает retVal
```

<a id="sym-931341"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1054 · function

```
int2 AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,int2 src)
```

AST · строки 1054–1065

```
1056 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
1059 Объявляет — uint2 retVal;
1061 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1062 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1064 Возвращает retVal
```

<a id="sym-931342"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1072 · function

```
int3 AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,int3 src)
```

AST · строки 1072–1084

```
1074 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
1077 Объявляет — uint3 retVal;
1079 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1080 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1081 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1083 Возвращает retVal
```

<a id="sym-931343"></a>

## AmdDxExtShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1091 · function

```
int4 AmdDxExtShaderIntrinsics_WaveReduce(uint waveOp,int4 src)
```

AST · строки 1091–1104

```
1093 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveReduce, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift));
1096 Объявляет — uint4 retVal;
1098 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1099 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1100 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1101 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.w), 0, retVal.w)
1103 Возвращает retVal
```

<a id="sym-931344"></a>

## AmdDxExtShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1126 · function

```
float AmdDxExtShaderIntrinsics_WaveScan(uint waveOp,uint flags,float src)
```

AST · строки 1126–1136

```
1128 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveScan, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdDxExtShaderIntrinsicsWaveOp_FlagShift));
1132 Объявляет — uint retVal;
1133 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
1135 Возвращает asfloat(retVal)
```

<a id="sym-931345"></a>

## AmdDxExtShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1143 · function

```
float2 AmdDxExtShaderIntrinsics_WaveScan(uint waveOp,uint flags,float2 src)
```

AST · строки 1143–1154

```
1145 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveScan, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdDxExtShaderIntrinsicsWaveOp_FlagShift));
1149 Объявляет — uint2 retVal;
1150 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1151 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1153 Возвращает float2(asfloat(retVal.x), asfloat(retVal.y))
```

<a id="sym-931346"></a>

## AmdDxExtShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1161 · function

```
float3 AmdDxExtShaderIntrinsics_WaveScan(uint waveOp,uint flags,float3 src)
```

AST · строки 1161–1173

```
1163 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveScan, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdDxExtShaderIntrinsicsWaveOp_FlagShift));
1167 Объявляет — uint3 retVal;
1168 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1169 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1170 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1172 Возвращает float3(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z))
```

<a id="sym-931347"></a>

## AmdDxExtShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1180 · function

```
float4 AmdDxExtShaderIntrinsics_WaveScan(uint waveOp,uint flags,float4 src)
```

AST · строки 1180–1193

```
1182 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_WaveScan, AmdDxExtShaderIntrinsicsOpcodePhase_0, (waveOp << AmdDxExtShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdDxExtShaderIntrinsicsWaveOp_FlagShift));
1186 Объявляет — uint4 retVal;
1187 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1188 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1189 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1190 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.w), 0, retVal.w)
1192 Возвращает float4(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z), asfloat(retVal.w))
```

<a id="sym-931348"></a>

## AmdDxExtShaderIntrinsics_GetDrawIndex

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1207 · function

```
uint AmdDxExtShaderIntrinsics_GetDrawIndex()
```

AST · строки 1207–1216

```
1209 Объявляет — uint retVal;
1210 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_DrawIndex, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
1213 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
1215 Возвращает retVal
```

<a id="sym-931349"></a>

## AmdDxExtShaderIntrinsics_GetBaseInstance

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1230 · function

```
uint AmdDxExtShaderIntrinsics_GetBaseInstance()
```

AST · строки 1230–1239

```
1232 Объявляет — uint retVal;
1233 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaseInstance, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
1236 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
1238 Возвращает retVal
```

<a id="sym-931350"></a>

## AmdDxExtShaderIntrinsics_GetBaseVertex

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1254 · function

```
uint AmdDxExtShaderIntrinsics_GetBaseVertex()
```

AST · строки 1254–1263

```
1256 Объявляет — uint retVal;
1257 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdDxExtShaderIntrinsicsOpcode_BaseVertex, AmdDxExtShaderIntrinsicsOpcodePhase_0, 0);
1260 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
1262 Возвращает retVal
```

<a id="sym-931351"></a>

## AmdDxExtShaderIntrinsics_MakeAtomicInstructions

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1274 · function

```
uint4 AmdDxExtShaderIntrinsics_MakeAtomicInstructions(uint op)
```

AST · строки 1274–1286

```
1276 Объявляет — uint4 instructions;
1277 Записывает в instructions.x значение MakeAmdShaderIntrinsicsInstruction( AmdDxExtShaderIntrinsicsOpcode_AtomicU64, AmdDxExtShaderIntrinsicsOpcodePhase_0, op)
1279 Записывает в instructions.y значение MakeAmdShaderIntrinsicsInstruction( AmdDxExtShaderIntrinsicsOpcode_AtomicU64, AmdDxExtShaderIntrinsicsOpcodePhase_1, op)
1281 Записывает в instructions.z значение MakeAmdShaderIntrinsicsInstruction( AmdDxExtShaderIntrinsicsOpcode_AtomicU64, AmdDxExtShaderIntrinsicsOpcodePhase_2, op)
1283 Записывает в instructions.w значение MakeAmdShaderIntrinsicsInstruction( AmdDxExtShaderIntrinsicsOpcode_AtomicU64, AmdDxExtShaderIntrinsicsOpcodePhase_3, op)
1285 Возвращает instructions
```

<a id="sym-931352"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1297 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWByteAddressBuffer uav,uint3 address,uint2 value,uint op)
```

AST · строки 1297–1308

```
1299 Объявляет — uint2 retVal;
1301 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1302 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1303 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1304 Вызывает uav.Store(retVal.x, retVal.y)
1305 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1307 Возвращает retVal
```

<a id="sym-931353"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1310 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWTexture1D<uint2> uav,uint3 address,uint2 value,uint op)
```

AST · строки 1310–1321

```
1312 Объявляет — uint2 retVal;
1314 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1315 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1316 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1317 Записывает в uav[retVal.x] значение retVal.y
1318 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1320 Возвращает retVal
```

<a id="sym-931354"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1323 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWTexture2D<uint2> uav,uint3 address,uint2 value,uint op)
```

AST · строки 1323–1334

```
1325 Объявляет — uint2 retVal;
1327 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1328 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1329 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1330 Записывает в uav[uint2(retVal.x, retVal.x)] значение retVal.y
1331 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1333 Возвращает retVal
```

<a id="sym-931355"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1336 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWTexture3D<uint2> uav,uint3 address,uint2 value,uint op)
```

AST · строки 1336–1347

```
1338 Объявляет — uint2 retVal;
1340 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1341 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1342 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1343 Записывает в uav[uint3(retVal.x, retVal.x, retVal.x)] значение retVal.y
1344 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1346 Возвращает retVal
```

<a id="sym-931356"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1349 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWByteAddressBuffer uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1349–1362

```
1352 Объявляет — uint2 retVal;
1354 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1355 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1356 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1357 Вызывает uav.Store(retVal.x, retVal.y)
1358 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1359 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1361 Возвращает retVal
```

<a id="sym-931357"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1364 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWTexture1D<uint2> uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1364–1377

```
1367 Объявляет — uint2 retVal;
1369 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1370 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1371 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1372 Записывает в uav[retVal.x] значение retVal.y
1373 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1374 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1376 Возвращает retVal
```

<a id="sym-931358"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1379 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWTexture2D<uint2> uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1379–1392

```
1382 Объявляет — uint2 retVal;
1384 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1385 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1386 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1387 Записывает в uav[uint2(retVal.x, retVal.x)] значение retVal.y
1388 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1389 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1391 Возвращает retVal
```

<a id="sym-931359"></a>

## AmdDxExtShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1394 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOp(RWTexture3D<uint2> uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1394–1407

```
1397 Объявляет — uint2 retVal;
1399 Объявляет — const uint4 instructions = AmdDxExtShaderIntrinsics_MakeAtomicInstructions(op);
1400 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1401 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1402 Записывает в uav[uint3(retVal.x, retVal.x, retVal.x)] значение retVal.y
1403 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1404 Вызывает AmdDxExtShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1406 Возвращает retVal
```

<a id="sym-931360"></a>

## AmdDxExtShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1421 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMinU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1421–1425

```
1423 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MinU64;
1424 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931361"></a>

## AmdDxExtShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1427 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMinU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1427–1431

```
1429 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MinU64;
1430 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931362"></a>

## AmdDxExtShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1433 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMinU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1433–1437

```
1435 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MinU64;
1436 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931363"></a>

## AmdDxExtShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1439 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMinU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1439–1443

```
1441 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MinU64;
1442 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931364"></a>

## AmdDxExtShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1457 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMaxU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1457–1461

```
1459 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MaxU64;
1460 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931365"></a>

## AmdDxExtShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1463 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMaxU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1463–1467

```
1465 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MaxU64;
1466 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931366"></a>

## AmdDxExtShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1469 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMaxU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1469–1473

```
1471 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MaxU64;
1472 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931367"></a>

## AmdDxExtShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1475 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicMaxU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1475–1479

```
1477 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_MaxU64;
1478 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931368"></a>

## AmdDxExtShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1493 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAndU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1493–1497

```
1495 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AndU64;
1496 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931369"></a>

## AmdDxExtShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1499 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAndU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1499–1503

```
1501 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AndU64;
1502 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931370"></a>

## AmdDxExtShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1505 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAndU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1505–1509

```
1507 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AndU64;
1508 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931371"></a>

## AmdDxExtShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1511 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAndU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1511–1515

```
1513 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AndU64;
1514 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931372"></a>

## AmdDxExtShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1529 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOrU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1529–1533

```
1531 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_OrU64;
1532 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931373"></a>

## AmdDxExtShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1535 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOrU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1535–1539

```
1537 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_OrU64;
1538 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931374"></a>

## AmdDxExtShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1541 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOrU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1541–1545

```
1543 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_OrU64;
1544 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931375"></a>

## AmdDxExtShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1547 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicOrU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1547–1551

```
1549 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_OrU64;
1550 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931376"></a>

## AmdDxExtShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1565 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXorU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1565–1569

```
1567 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XorU64;
1568 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931377"></a>

## AmdDxExtShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1571 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXorU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1571–1575

```
1573 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XorU64;
1574 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931378"></a>

## AmdDxExtShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1577 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXorU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1577–1581

```
1579 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XorU64;
1580 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931379"></a>

## AmdDxExtShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1583 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXorU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1583–1587

```
1585 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XorU64;
1586 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931380"></a>

## AmdDxExtShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1601 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAddU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1601–1605

```
1603 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AddU64;
1604 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931381"></a>

## AmdDxExtShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1607 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAddU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1607–1611

```
1609 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AddU64;
1610 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931382"></a>

## AmdDxExtShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1613 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAddU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1613–1617

```
1615 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AddU64;
1616 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931383"></a>

## AmdDxExtShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1619 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicAddU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1619–1623

```
1621 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_AddU64;
1622 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931384"></a>

## AmdDxExtShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1637 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXchgU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1637–1641

```
1639 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XchgU64;
1640 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931385"></a>

## AmdDxExtShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1643 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXchgU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1643–1647

```
1645 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XchgU64;
1646 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931386"></a>

## AmdDxExtShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1649 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXchgU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1649–1653

```
1651 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XchgU64;
1652 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931387"></a>

## AmdDxExtShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1655 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicXchgU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1655–1659

```
1657 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_XchgU64;
1658 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931388"></a>

## AmdDxExtShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1674 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicCmpXchgU64(RWByteAddressBuffer uav,uint address,uint2 compare_value,uint2 value)
```

AST · строки 1674–1679

```
1677 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_CmpXchgU64;
1678 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), compare_value, value, op)
```

<a id="sym-931389"></a>

## AmdDxExtShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1681 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicCmpXchgU64(RWTexture1D<uint2> uav,uint address,uint2 compare_value,uint2 value)
```

AST · строки 1681–1686

```
1684 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_CmpXchgU64;
1685 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), compare_value, value, op)
```

<a id="sym-931390"></a>

## AmdDxExtShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1688 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicCmpXchgU64(RWTexture2D<uint2> uav,uint2 address,uint2 compare_value,uint2 value)
```

AST · строки 1688–1693

```
1691 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_CmpXchgU64;
1692 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), compare_value, value, op)
```

<a id="sym-931391"></a>

## AmdDxExtShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1695 · function

```
uint2 AmdDxExtShaderIntrinsics_AtomicCmpXchgU64(RWTexture3D<uint2> uav,uint3 address,uint2 compare_value,uint2 value)
```

AST · строки 1695–1700

```
1698 Объявляет — const uint op = AmdDxExtShaderIntrinsicsAtomicOp_CmpXchgU64;
1699 Возвращает AmdDxExtShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), compare_value, value, op)
```

<a id="sym-931392"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1716 · function

```
float AmdDxExtShaderIntrinsics_WaveActiveSum(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1716–1719

```
1718 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931393"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1726 · function

```
float2 AmdDxExtShaderIntrinsics_WaveActiveSum(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1726–1729

```
1728 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931394"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1736 · function

```
float3 AmdDxExtShaderIntrinsics_WaveActiveSum(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1736–1739

```
1738 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931395"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1746 · function

```
float4 AmdDxExtShaderIntrinsics_WaveActiveSum(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1749

```
1748 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931396"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1756 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveSum(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1756–1759

```
1758 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931397"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1766 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveSum(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1766–1769

```
1768 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931398"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1776 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveSum(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1776–1779

```
1778 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931399"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1786 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveSum(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1786–1789

```
1788 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931400"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1796 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveSum(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1796–1799

```
1798 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931401"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1806 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveSum(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1806–1809

```
1808 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931402"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1816 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveSum(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1816–1819

```
1818 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931403"></a>

## AmdDxExtShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1826 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveSum(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1826–1829

```
1828 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931404"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1844 · function

```
float AmdDxExtShaderIntrinsics_WaveActiveProduct(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1844–1847

```
1846 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931405"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1854 · function

```
float2 AmdDxExtShaderIntrinsics_WaveActiveProduct(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1854–1857

```
1856 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931406"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1864 · function

```
float3 AmdDxExtShaderIntrinsics_WaveActiveProduct(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1864–1867

```
1866 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931407"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1874 · function

```
float4 AmdDxExtShaderIntrinsics_WaveActiveProduct(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1874–1877

```
1876 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931408"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1884 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveProduct(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1884–1887

```
1886 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931409"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1894 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveProduct(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1894–1897

```
1896 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931410"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1904 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveProduct(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1904–1907

```
1906 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931411"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1914 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveProduct(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1914–1917

```
1916 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931412"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1924 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveProduct(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1924–1927

```
1926 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931413"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1934 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveProduct(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1934–1937

```
1936 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931414"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1944 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveProduct(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1944–1947

```
1946 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931415"></a>

## AmdDxExtShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1954 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveProduct(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1954–1957

```
1956 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931416"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1972 · function

```
float AmdDxExtShaderIntrinsics_WaveActiveMin(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1972–1975

```
1974 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931417"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1982 · function

```
float2 AmdDxExtShaderIntrinsics_WaveActiveMin(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1982–1985

```
1984 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931418"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 1992 · function

```
float3 AmdDxExtShaderIntrinsics_WaveActiveMin(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1992–1995

```
1994 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931419"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2002 · function

```
float4 AmdDxExtShaderIntrinsics_WaveActiveMin(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2002–2005

```
2004 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931420"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2012 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveMin(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2012–2015

```
2014 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931421"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2022 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveMin(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2022–2025

```
2024 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931422"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2032 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveMin(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2032–2035

```
2034 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931423"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2042 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveMin(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2042–2045

```
2044 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931424"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2052 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveMin(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2052–2055

```
2054 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931425"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2062 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveMin(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2062–2065

```
2064 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931426"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2072 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveMin(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2072–2075

```
2074 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931427"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2082 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveMin(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2082–2085

```
2084 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931428"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2100 · function

```
float AmdDxExtShaderIntrinsics_WaveActiveMax(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2100–2103

```
2102 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931429"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2110 · function

```
float2 AmdDxExtShaderIntrinsics_WaveActiveMax(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2110–2113

```
2112 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931430"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2120 · function

```
float3 AmdDxExtShaderIntrinsics_WaveActiveMax(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2120–2123

```
2122 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931431"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2130 · function

```
float4 AmdDxExtShaderIntrinsics_WaveActiveMax(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2130–2133

```
2132 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931432"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2140 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveMax(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2140–2143

```
2142 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931433"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2150 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveMax(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2150–2153

```
2152 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931434"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2160 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveMax(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2160–2163

```
2162 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931435"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2170 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveMax(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2170–2173

```
2172 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931436"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2180 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveMax(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2180–2183

```
2182 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931437"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2190 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveMax(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2190–2193

```
2192 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931438"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2200 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveMax(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2200–2203

```
2202 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931439"></a>

## AmdDxExtShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2210 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveMax(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2210–2213

```
2212 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931440"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2234 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveBitAnd(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2234–2237

```
2236 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931441"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2244 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveBitAnd(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2244–2247

```
2246 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931442"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2254 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveBitAnd(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2254–2257

```
2256 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931443"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2264 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveBitAnd(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2264–2267

```
2266 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931444"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2274 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveBitAnd(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2274–2277

```
2276 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931445"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2284 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveBitAnd(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2284–2287

```
2286 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931446"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2294 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveBitAnd(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2294–2297

```
2296 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931447"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2304 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveBitAnd(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2304–2307

```
2306 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931448"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2328 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveBitOr(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами  AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2328–2331

```
2330 Возвращает AmdDxExtShaderIntrinsics_WaveReduce( AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931449"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2338 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveBitOr(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2338–2341

```
2340 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931450"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2348 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveBitOr(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2348–2351

```
2350 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931451"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2358 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveBitOr(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2358–2361

```
2360 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931452"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2368 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveBitOr(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2368–2371

```
2370 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931453"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2378 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveBitOr(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2378–2381

```
2380 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931454"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2388 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveBitOr(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2388–2391

```
2390 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931455"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2398 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveBitOr(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2398–2401

```
2400 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931456"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2422 · function

```
int AmdDxExtShaderIntrinsics_WaveActiveBitXor(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2422–2425

```
2424 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931457"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2432 · function

```
int2 AmdDxExtShaderIntrinsics_WaveActiveBitXor(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2432–2435

```
2434 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931458"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2442 · function

```
int3 AmdDxExtShaderIntrinsics_WaveActiveBitXor(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2442–2445

```
2444 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931459"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2452 · function

```
int4 AmdDxExtShaderIntrinsics_WaveActiveBitXor(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2452–2455

```
2454 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931460"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2462 · function

```
uint AmdDxExtShaderIntrinsics_WaveActiveBitXor(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2462–2465

```
2464 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931461"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2472 · function

```
uint2 AmdDxExtShaderIntrinsics_WaveActiveBitXor(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2472–2475

```
2474 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931462"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2482 · function

```
uint3 AmdDxExtShaderIntrinsics_WaveActiveBitXor(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2482–2485

```
2484 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931463"></a>

## AmdDxExtShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2492 · function

```
uint4 AmdDxExtShaderIntrinsics_WaveActiveBitXor(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveReduce с аргументами AmdDxExtShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2492–2495

```
2494 Возвращает AmdDxExtShaderIntrinsics_WaveReduce(AmdDxExtShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931464"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2509 · function

```
float AmdDxExtShaderIntrinsics_WavePrefixSum(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2509–2514

```
2511 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931465"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2521 · function

```
float2 AmdDxExtShaderIntrinsics_WavePrefixSum(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2521–2526

```
2523 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931466"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2533 · function

```
float3 AmdDxExtShaderIntrinsics_WavePrefixSum(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2533–2538

```
2535 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931467"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2545 · function

```
float4 AmdDxExtShaderIntrinsics_WavePrefixSum(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2545–2550

```
2547 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931468"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2557 · function

```
int AmdDxExtShaderIntrinsics_WavePrefixSum(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами  AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2557–2563

```
2559 Возвращает AmdDxExtShaderIntrinsics_WaveScan( AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931469"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2570 · function

```
int2 AmdDxExtShaderIntrinsics_WavePrefixSum(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2570–2575

```
2572 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931470"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2582 · function

```
int3 AmdDxExtShaderIntrinsics_WavePrefixSum(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2582–2587

```
2584 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931471"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2594 · function

```
int4 AmdDxExtShaderIntrinsics_WavePrefixSum(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2594–2599

```
2596 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931472"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2606 · function

```
uint AmdDxExtShaderIntrinsics_WavePrefixSum(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2606–2611

```
2608 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931473"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2618 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePrefixSum(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2618–2623

```
2620 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931474"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2630 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePrefixSum(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2630–2635

```
2632 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931475"></a>

## AmdDxExtShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2642 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePrefixSum(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2642–2647

```
2644 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931476"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2661 · function

```
float AmdDxExtShaderIntrinsics_WavePrefixProduct(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2661–2666

```
2663 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931477"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2673 · function

```
float2 AmdDxExtShaderIntrinsics_WavePrefixProduct(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2673–2678

```
2675 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931478"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2685 · function

```
float3 AmdDxExtShaderIntrinsics_WavePrefixProduct(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2685–2690

```
2687 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931479"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2697 · function

```
float4 AmdDxExtShaderIntrinsics_WavePrefixProduct(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2697–2702

```
2699 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931480"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2709 · function

```
int AmdDxExtShaderIntrinsics_WavePrefixProduct(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2709–2714

```
2711 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931481"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2721 · function

```
int2 AmdDxExtShaderIntrinsics_WavePrefixProduct(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2721–2726

```
2723 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931482"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2733 · function

```
int3 AmdDxExtShaderIntrinsics_WavePrefixProduct(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2733–2738

```
2735 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931483"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2745 · function

```
int4 AmdDxExtShaderIntrinsics_WavePrefixProduct(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2745–2750

```
2747 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931484"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2757 · function

```
uint AmdDxExtShaderIntrinsics_WavePrefixProduct(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2757–2762

```
2759 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931485"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2769 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePrefixProduct(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2769–2774

```
2771 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931486"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2781 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePrefixProduct(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2781–2786

```
2783 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931487"></a>

## AmdDxExtShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2793 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePrefixProduct(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2793–2798

```
2795 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931488"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2812 · function

```
float AmdDxExtShaderIntrinsics_WavePrefixMin(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2812–2817

```
2814 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931489"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2824 · function

```
float2 AmdDxExtShaderIntrinsics_WavePrefixMin(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2824–2829

```
2826 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931490"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2836 · function

```
float3 AmdDxExtShaderIntrinsics_WavePrefixMin(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2836–2841

```
2838 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931491"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2848 · function

```
float4 AmdDxExtShaderIntrinsics_WavePrefixMin(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2848–2853

```
2850 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931492"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2860 · function

```
int AmdDxExtShaderIntrinsics_WavePrefixMin(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2860–2865

```
2862 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931493"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2872 · function

```
int2 AmdDxExtShaderIntrinsics_WavePrefixMin(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2872–2877

```
2874 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931494"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2884 · function

```
int3 AmdDxExtShaderIntrinsics_WavePrefixMin(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2884–2889

```
2886 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931495"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2896 · function

```
int4 AmdDxExtShaderIntrinsics_WavePrefixMin(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2896–2901

```
2898 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931496"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2908 · function

```
uint AmdDxExtShaderIntrinsics_WavePrefixMin(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2908–2913

```
2910 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931497"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2920 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePrefixMin(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2920–2925

```
2922 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931498"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2932 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePrefixMin(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2932–2937

```
2934 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931499"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2944 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePrefixMin(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2944–2949

```
2946 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931500"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2963 · function

```
float AmdDxExtShaderIntrinsics_WavePrefixMax(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2963–2968

```
2965 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931501"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2975 · function

```
float2 AmdDxExtShaderIntrinsics_WavePrefixMax(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2975–2980

```
2977 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931502"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2987 · function

```
float3 AmdDxExtShaderIntrinsics_WavePrefixMax(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2987–2992

```
2989 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931503"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 2999 · function

```
float4 AmdDxExtShaderIntrinsics_WavePrefixMax(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2999–3004

```
3001 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931504"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3011 · function

```
int AmdDxExtShaderIntrinsics_WavePrefixMax(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3011–3016

```
3013 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931505"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3023 · function

```
int2 AmdDxExtShaderIntrinsics_WavePrefixMax(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3023–3028

```
3025 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931506"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3035 · function

```
int3 AmdDxExtShaderIntrinsics_WavePrefixMax(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3035–3040

```
3037 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931507"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3047 · function

```
int4 AmdDxExtShaderIntrinsics_WavePrefixMax(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3047–3052

```
3049 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931508"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3059 · function

```
uint AmdDxExtShaderIntrinsics_WavePrefixMax(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3059–3064

```
3061 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931509"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3071 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePrefixMax(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3071–3076

```
3073 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931510"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3083 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePrefixMax(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3083–3088

```
3085 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931511"></a>

## AmdDxExtShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3095 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePrefixMax(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3095–3100

```
3097 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931512"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3114 · function

```
float AmdDxExtShaderIntrinsics_WavePostfixSum(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3114–3119

```
3116 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931513"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3126 · function

```
float2 AmdDxExtShaderIntrinsics_WavePostfixSum(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3126–3131

```
3128 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931514"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3138 · function

```
float3 AmdDxExtShaderIntrinsics_WavePostfixSum(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3138–3143

```
3140 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931515"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3150 · function

```
float4 AmdDxExtShaderIntrinsics_WavePostfixSum(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3150–3155

```
3152 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931516"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3162 · function

```
int AmdDxExtShaderIntrinsics_WavePostfixSum(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3162–3167

```
3164 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931517"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3174 · function

```
int2 AmdDxExtShaderIntrinsics_WavePostfixSum(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3174–3179

```
3176 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931518"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3186 · function

```
int3 AmdDxExtShaderIntrinsics_WavePostfixSum(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3186–3191

```
3188 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931519"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3198 · function

```
int4 AmdDxExtShaderIntrinsics_WavePostfixSum(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3198–3203

```
3200 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931520"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3210 · function

```
uint AmdDxExtShaderIntrinsics_WavePostfixSum(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3210–3215

```
3212 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931521"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3222 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePostfixSum(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3222–3227

```
3224 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931522"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3234 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePostfixSum(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3234–3239

```
3236 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931523"></a>

## AmdDxExtShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3246 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePostfixSum(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3246–3251

```
3248 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_AddU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931524"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3265 · function

```
float AmdDxExtShaderIntrinsics_WavePostfixProduct(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3265–3270

```
3267 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931525"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3277 · function

```
float2 AmdDxExtShaderIntrinsics_WavePostfixProduct(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3277–3282

```
3279 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931526"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3289 · function

```
float3 AmdDxExtShaderIntrinsics_WavePostfixProduct(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3289–3294

```
3291 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931527"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3301 · function

```
float4 AmdDxExtShaderIntrinsics_WavePostfixProduct(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3301–3306

```
3303 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931528"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3313 · function

```
int AmdDxExtShaderIntrinsics_WavePostfixProduct(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3313–3318

```
3315 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931529"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3325 · function

```
int2 AmdDxExtShaderIntrinsics_WavePostfixProduct(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3325–3330

```
3327 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931530"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3337 · function

```
int3 AmdDxExtShaderIntrinsics_WavePostfixProduct(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3337–3342

```
3339 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931531"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3349 · function

```
int4 AmdDxExtShaderIntrinsics_WavePostfixProduct(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3349–3354

```
3351 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931532"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3361 · function

```
uint AmdDxExtShaderIntrinsics_WavePostfixProduct(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3361–3366

```
3363 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931533"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3373 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePostfixProduct(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3373–3378

```
3375 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931534"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3385 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePostfixProduct(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3385–3390

```
3387 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931535"></a>

## AmdDxExtShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3397 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePostfixProduct(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3397–3402

```
3399 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MulU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931536"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3416 · function

```
float AmdDxExtShaderIntrinsics_WavePostfixMin(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3416–3421

```
3418 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931537"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3428 · function

```
float2 AmdDxExtShaderIntrinsics_WavePostfixMin(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3428–3433

```
3430 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931538"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3440 · function

```
float3 AmdDxExtShaderIntrinsics_WavePostfixMin(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3440–3445

```
3442 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931539"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3452 · function

```
float4 AmdDxExtShaderIntrinsics_WavePostfixMin(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3452–3457

```
3454 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931540"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3464 · function

```
int AmdDxExtShaderIntrinsics_WavePostfixMin(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3464–3469

```
3466 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931541"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3476 · function

```
int2 AmdDxExtShaderIntrinsics_WavePostfixMin(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3476–3481

```
3478 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931542"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3488 · function

```
int3 AmdDxExtShaderIntrinsics_WavePostfixMin(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3488–3493

```
3490 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931543"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3500 · function

```
int4 AmdDxExtShaderIntrinsics_WavePostfixMin(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3500–3505

```
3502 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931544"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3512 · function

```
uint AmdDxExtShaderIntrinsics_WavePostfixMin(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3512–3517

```
3514 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931545"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3524 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePostfixMin(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3524–3529

```
3526 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931546"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3536 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePostfixMin(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3536–3541

```
3538 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931547"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3548 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePostfixMin(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3548–3553

```
3550 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MinU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931548"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3567 · function

```
float AmdDxExtShaderIntrinsics_WavePostfixMax(float src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3567–3572

```
3569 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931549"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3579 · function

```
float2 AmdDxExtShaderIntrinsics_WavePostfixMax(float2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3579–3584

```
3581 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931550"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3591 · function

```
float3 AmdDxExtShaderIntrinsics_WavePostfixMax(float3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3591–3596

```
3593 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931551"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3603 · function

```
float4 AmdDxExtShaderIntrinsics_WavePostfixMax(float4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3603–3608

```
3605 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxF, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931552"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3615 · function

```
int AmdDxExtShaderIntrinsics_WavePostfixMax(int src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3615–3620

```
3617 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931553"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3627 · function

```
int2 AmdDxExtShaderIntrinsics_WavePostfixMax(int2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3627–3632

```
3629 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931554"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3639 · function

```
int3 AmdDxExtShaderIntrinsics_WavePostfixMax(int3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3639–3644

```
3641 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931555"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3651 · function

```
int4 AmdDxExtShaderIntrinsics_WavePostfixMax(int4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3651–3656

```
3653 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxI, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931556"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3663 · function

```
uint AmdDxExtShaderIntrinsics_WavePostfixMax(uint src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3663–3668

```
3665 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931557"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3675 · function

```
uint2 AmdDxExtShaderIntrinsics_WavePostfixMax(uint2 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3675–3680

```
3677 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931558"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3687 · function

```
uint3 AmdDxExtShaderIntrinsics_WavePostfixMax(uint3 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3687–3692

```
3689 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931559"></a>

## AmdDxExtShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx11.h, строка 3699 · function

```
uint4 AmdDxExtShaderIntrinsics_WavePostfixMax(uint4 src)
```

Возвращает результат AmdDxExtShaderIntrinsics_WaveScan с аргументами AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3699–3704

```
3701 Возвращает AmdDxExtShaderIntrinsics_WaveScan(AmdDxExtShaderIntrinsicsWaveOp_MaxU, AmdDxExtShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931560"></a>

## MakeAmdShaderIntrinsicsInstruction

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 278 · function

```
uint MakeAmdShaderIntrinsicsInstruction(uint opcode,uint opcodePhase,uint immediateData)
```

AST · строки 278–284

```
280 Возвращает ((AmdExtD3DShaderIntrinsics_MagicCode << AmdExtD3DShaderIntrinsics_MagicCodeShift) | (immediateData << AmdExtD3DShaderIntrinsics_DataShift) | (opcodePhase << AmdExtD3DShaderIntrinsics_OpcodePhaseShift) | (opcode << AmdExtD3DShaderIntrinsics_OpcodeShift))
```

<a id="sym-931561"></a>

## AmdExtD3DShaderIntrinsics_ReadfirstlaneF

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 297 · function

```
float AmdExtD3DShaderIntrinsics_ReadfirstlaneF(float src)
```

AST · строки 297–304

```
299 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Readfirstlane, 0, 0);
301 Объявляет — uint retVal;
302 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
303 Возвращает asfloat(retVal)
```

<a id="sym-931562"></a>

## AmdExtD3DShaderIntrinsics_ReadfirstlaneU

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 317 · function

```
uint AmdExtD3DShaderIntrinsics_ReadfirstlaneU(uint src)
```

AST · строки 317–324

```
319 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Readfirstlane, 0, 0);
321 Объявляет — uint retVal;
322 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
323 Возвращает retVal
```

<a id="sym-931563"></a>

## AmdExtD3DShaderIntrinsics_ReadlaneF

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 336 · function

```
float AmdExtD3DShaderIntrinsics_ReadlaneF(float src,uint laneId)
```

AST · строки 336–343

```
338 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Readlane, 0, laneId);
340 Объявляет — uint retVal;
341 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
342 Возвращает asfloat(retVal)
```

<a id="sym-931564"></a>

## AmdExtD3DShaderIntrinsics_ReadlaneU

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 356 · function

```
uint AmdExtD3DShaderIntrinsics_ReadlaneU(uint src,uint laneId)
```

AST · строки 356–363

```
358 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Readlane, 0, laneId);
360 Объявляет — uint retVal;
361 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
362 Возвращает retVal
```

<a id="sym-931565"></a>

## AmdExtD3DShaderIntrinsics_LaneId

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 375 · function

```
uint AmdExtD3DShaderIntrinsics_LaneId()
```

AST · строки 375–382

```
377 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_LaneId, 0, 0);
379 Объявляет — uint retVal;
380 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
381 Возвращает retVal
```

<a id="sym-931566"></a>

## AmdExtD3DShaderIntrinsics_GetWaveSize

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 394 · function

```
uint AmdExtD3DShaderIntrinsics_GetWaveSize()
```

AST · строки 394–401

```
396 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_GetWaveSize, 0, 0);
398 Объявляет — uint retVal;
399 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
400 Возвращает retVal
```

<a id="sym-931567"></a>

## AmdExtD3DShaderIntrinsics_SwizzleF

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 414 · function

```
float AmdExtD3DShaderIntrinsics_SwizzleF(float src,uint operation)
```

AST · строки 414–422

```
416 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Swizzle, 0, operation);
418 Объявляет — uint retVal;
420 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
421 Возвращает asfloat(retVal)
```

<a id="sym-931568"></a>

## AmdExtD3DShaderIntrinsics_SwizzleU

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 435 · function

```
uint AmdExtD3DShaderIntrinsics_SwizzleU(uint src,uint operation)
```

AST · строки 435–442

```
437 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Swizzle, 0, operation);
439 Объявляет — uint retVal;
440 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
441 Возвращает retVal
```

<a id="sym-931569"></a>

## AmdExtD3DShaderIntrinsics_Ballot

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 455 · function

```
uint2 AmdExtD3DShaderIntrinsics_Ballot(bool predicate)
```

AST · строки 455–470

```
457 Объявляет — uint instruction;
459 Объявляет — uint retVal1;
460 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Ballot, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
462 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, predicate, 0, retVal1)
464 Объявляет — uint retVal2;
465 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Ballot, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0)
467 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, predicate, 0, retVal2)
469 Возвращает uint2(retVal1, retVal2)
```

<a id="sym-931570"></a>

## AmdExtD3DShaderIntrinsics_BallotAny

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 483 · function

```
bool AmdExtD3DShaderIntrinsics_BallotAny(bool predicate)
```

AST · строки 483–488

```
485 Объявляет — uint2 retVal = AmdExtD3DShaderIntrinsics_Ballot(predicate);
487 Возвращает ((retVal.x | retVal.y) != 0 ? true : false)
```

<a id="sym-931571"></a>

## AmdExtD3DShaderIntrinsics_BallotAll

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 501 · function

```
bool AmdExtD3DShaderIntrinsics_BallotAll(bool predicate)
```

AST · строки 501–508

```
503 Объявляет — uint2 ballot = AmdExtD3DShaderIntrinsics_Ballot(predicate);
505 Объявляет — uint2 execMask = AmdExtD3DShaderIntrinsics_Ballot(true);
507 Возвращает ((ballot.x == execMask.x) && (ballot.y == execMask.y))
```

<a id="sym-931572"></a>

## AmdExtD3DShaderIntrinsics_MBCnt

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 522 · function

```
uint AmdExtD3DShaderIntrinsics_MBCnt(uint2 src)
```

AST · строки 522–531

```
524 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_MBCnt, 0, 0);
526 Объявляет — uint retVal;
528 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, src.y, retVal)
530 Возвращает retVal
```

<a id="sym-931573"></a>

## AmdExtD3DShaderIntrinsics_Min3F

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 543 · function

```
float AmdExtD3DShaderIntrinsics_Min3F(float src0,float src1,float src2)
```

AST · строки 543–558

```
545 Объявляет — uint minimum;
547 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Min3F, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0);
550 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, asuint(src0), asuint(src1), minimum)
552 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Min3F, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0);
555 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, asuint(src2), minimum, minimum)
557 Возвращает asfloat(minimum)
```

<a id="sym-931574"></a>

## AmdExtD3DShaderIntrinsics_Min3U

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 570 · function

```
uint AmdExtD3DShaderIntrinsics_Min3U(uint src0,uint src1,uint src2)
```

AST · строки 570–585

```
572 Объявляет — uint minimum;
574 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Min3U, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0);
577 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, src0, src1, minimum)
579 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Min3U, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0);
582 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, src2, minimum, minimum)
584 Возвращает minimum
```

<a id="sym-931575"></a>

## AmdExtD3DShaderIntrinsics_Med3F

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 597 · function

```
float AmdExtD3DShaderIntrinsics_Med3F(float src0,float src1,float src2)
```

AST · строки 597–612

```
599 Объявляет — uint median;
601 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Med3F, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0);
604 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, asuint(src0), asuint(src1), median)
606 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Med3F, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0);
609 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, asuint(src2), median, median)
611 Возвращает asfloat(median)
```

<a id="sym-931576"></a>

## AmdExtD3DShaderIntrinsics_Med3U

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 624 · function

```
uint AmdExtD3DShaderIntrinsics_Med3U(uint src0,uint src1,uint src2)
```

AST · строки 624–639

```
626 Объявляет — uint median;
628 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Med3U, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0);
631 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, src0, src1, median)
633 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Med3U, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0);
636 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, src2, median, median)
638 Возвращает median
```

<a id="sym-931577"></a>

## AmdExtD3DShaderIntrinsics_Max3F

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 651 · function

```
float AmdExtD3DShaderIntrinsics_Max3F(float src0,float src1,float src2)
```

AST · строки 651–666

```
653 Объявляет — uint maximum;
655 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Max3F, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0);
658 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, asuint(src0), asuint(src1), maximum)
660 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Max3F, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0);
663 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, asuint(src2), maximum, maximum)
665 Возвращает asfloat(maximum)
```

<a id="sym-931578"></a>

## AmdExtD3DShaderIntrinsics_Max3U

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 678 · function

```
uint AmdExtD3DShaderIntrinsics_Max3U(uint src0,uint src1,uint src2)
```

AST · строки 678–693

```
680 Объявляет — uint maximum;
682 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Max3U, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0);
685 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, src0, src1, maximum)
687 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_Max3U, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0);
690 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, src2, maximum, maximum)
692 Возвращает maximum
```

<a id="sym-931579"></a>

## AmdExtD3DShaderIntrinsics_IjBarycentricCoords

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 709 · function

```
float2 AmdExtD3DShaderIntrinsics_IjBarycentricCoords(uint interpMode)
```

AST · строки 709–724

```
711 Объявляет — uint2 retVal;
713 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaryCoord, AmdExtD3DShaderIntrinsicsOpcodePhase_0, interpMode);
716 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, 0, 0, retVal.x)
718 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaryCoord, AmdExtD3DShaderIntrinsicsOpcodePhase_1, interpMode);
721 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, retVal.x, 0, retVal.y)
723 Возвращает float2(asfloat(retVal.x), asfloat(retVal.y))
```

<a id="sym-931580"></a>

## AmdExtD3DShaderIntrinsics_PullModelBarycentricCoords

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 739 · function

```
float3 AmdExtD3DShaderIntrinsics_PullModelBarycentricCoords()
```

AST · строки 739–759

```
741 Объявляет — uint3 retVal;
743 Объявляет — uint instruction1 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaryCoord, AmdExtD3DShaderIntrinsicsOpcodePhase_0, AmdExtD3DShaderIntrinsicsBarycentric_PerspPullModel);
746 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction1, 0, 0, retVal.x)
748 Объявляет — uint instruction2 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaryCoord, AmdExtD3DShaderIntrinsicsOpcodePhase_1, AmdExtD3DShaderIntrinsicsBarycentric_PerspPullModel);
751 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction2, retVal.x, 0, retVal.y)
753 Объявляет — uint instruction3 = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaryCoord, AmdExtD3DShaderIntrinsicsOpcodePhase_2, AmdExtD3DShaderIntrinsicsBarycentric_PerspPullModel);
756 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction3, retVal.y, 0, retVal.z)
758 Возвращает float3(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z))
```

<a id="sym-931581"></a>

## AmdExtD3DShaderIntrinsics_VertexParameter

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 774 · function

```
float4 AmdExtD3DShaderIntrinsics_VertexParameter(uint vertexIdx,uint parameterIdx)
```

AST · строки 774–812

```
776 Объявляет — uint4 retVal;
777 Объявляет — uint4 instruction;
779 Записывает в instruction.x значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_VtxParam, AmdExtD3DShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdExtD3DShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdExtD3DShaderIntrinsicsBarycentric_ParamShift) | (AmdExtD3DShaderIntrinsicsBarycentric_ComponentX << AmdExtD3DShaderIntrinsicsBarycentric_ComponentShift)))
785 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.x, 0, 0, retVal.x)
787 Записывает в instruction.y значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_VtxParam, AmdExtD3DShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdExtD3DShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdExtD3DShaderIntrinsicsBarycentric_ParamShift) | (AmdExtD3DShaderIntrinsicsBarycentric_ComponentY << AmdExtD3DShaderIntrinsicsBarycentric_ComponentShift)))
793 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.y, 0, 0, retVal.y)
795 Записывает в instruction.z значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_VtxParam, AmdExtD3DShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdExtD3DShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdExtD3DShaderIntrinsicsBarycentric_ParamShift) | (AmdExtD3DShaderIntrinsicsBarycentric_ComponentZ << AmdExtD3DShaderIntrinsicsBarycentric_ComponentShift)))
801 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.z, 0, 0, retVal.z)
803 Записывает в instruction.w значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_VtxParam, AmdExtD3DShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdExtD3DShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdExtD3DShaderIntrinsicsBarycentric_ParamShift) | (AmdExtD3DShaderIntrinsicsBarycentric_ComponentW << AmdExtD3DShaderIntrinsicsBarycentric_ComponentShift)))
809 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction.w, 0, 0, retVal.w)
811 Возвращает float4(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z), asfloat(retVal.w))
```

<a id="sym-931582"></a>

## AmdExtD3DShaderIntrinsics_VertexParameterComponent

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 827 · function

```
float AmdExtD3DShaderIntrinsics_VertexParameterComponent(uint vertexIdx,uint parameterIdx,uint componentIdx)
```

AST · строки 827–839

```
829 Объявляет — uint retVal;
830 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_VtxParam, AmdExtD3DShaderIntrinsicsOpcodePhase_0, ((vertexIdx << AmdExtD3DShaderIntrinsicsBarycentric_VtxShift) | (parameterIdx << AmdExtD3DShaderIntrinsicsBarycentric_ParamShift) | (componentIdx << AmdExtD3DShaderIntrinsicsBarycentric_ComponentShift)));
836 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
838 Возвращает asfloat(retVal)
```

<a id="sym-931583"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 859 · function

```
float AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,float src)
```

AST · строки 859–868

```
861 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
864 Объявляет — uint retVal;
865 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
867 Возвращает asfloat(retVal)
```

<a id="sym-931584"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 875 · function

```
float2 AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,float2 src)
```

AST · строки 875–886

```
877 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
881 Объявляет — uint2 retVal;
882 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
883 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
885 Возвращает float2(asfloat(retVal.x), asfloat(retVal.y))
```

<a id="sym-931585"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 893 · function

```
float3 AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,float3 src)
```

AST · строки 893–905

```
895 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
899 Объявляет — uint3 retVal;
900 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
901 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
902 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
904 Возвращает float3(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z))
```

<a id="sym-931586"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 912 · function

```
float4 AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,float4 src)
```

AST · строки 912–925

```
914 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
918 Объявляет — uint4 retVal;
919 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
920 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
921 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
922 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.w), 0, retVal.w)
924 Возвращает float4(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z), asfloat(retVal.w))
```

<a id="sym-931587"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 932 · function

```
int AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,int src)
```

AST · строки 932–942

```
934 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
938 Объявляет — int retVal;
939 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
941 Возвращает retVal
```

<a id="sym-931588"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 949 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,int2 src)
```

AST · строки 949–960

```
951 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
955 Объявляет — int2 retVal;
956 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, 0, retVal.x)
957 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.y, 0, retVal.y)
959 Возвращает retVal
```

<a id="sym-931589"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 967 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,int3 src)
```

AST · строки 967–979

```
969 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
973 Объявляет — int3 retVal;
974 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, 0, retVal.x)
975 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.y, 0, retVal.y)
976 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.z, 0, retVal.z)
978 Возвращает retVal
```

<a id="sym-931590"></a>

## AmdExtD3DShaderIntrinsics_WaveReduce

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 986 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveReduce(uint waveOp,int4 src)
```

AST · строки 986–999

```
988 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveReduce, AmdExtD3DShaderIntrinsicsOpcodePhase_0, (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift));
992 Объявляет — int4 retVal;
993 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, 0, retVal.x)
994 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.y, 0, retVal.y)
995 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.z, 0, retVal.z)
996 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.w, 0, retVal.w)
998 Возвращает retVal
```

<a id="sym-931591"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1019 · function

```
float AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,float src)
```

AST · строки 1019–1031

```
1021 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1024 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1027 Объявляет — uint retVal;
1028 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), 0, retVal)
1030 Возвращает asfloat(retVal)
```

<a id="sym-931592"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1038 · function

```
float2 AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,float2 src)
```

AST · строки 1038–1052

```
1040 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1043 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1047 Объявляет — uint2 retVal;
1048 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1049 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1051 Возвращает float2(asfloat(retVal.x), asfloat(retVal.y))
```

<a id="sym-931593"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1059 · function

```
float3 AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,float3 src)
```

AST · строки 1059–1074

```
1061 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1064 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1068 Объявляет — uint3 retVal;
1069 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1070 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1071 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1073 Возвращает float3(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z))
```

<a id="sym-931594"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1081 · function

```
float4 AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,float4 src)
```

AST · строки 1081–1097

```
1083 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1086 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1090 Объявляет — uint4 retVal;
1091 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.x), 0, retVal.x)
1092 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.y), 0, retVal.y)
1093 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.z), 0, retVal.z)
1094 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src.w), 0, retVal.w)
1096 Возвращает float4(asfloat(retVal.x), asfloat(retVal.y), asfloat(retVal.z), asfloat(retVal.w))
```

<a id="sym-931595"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1104 · function

```
int AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,int src)
```

AST · строки 1104–1117

```
1106 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1109 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1113 Объявляет — int retVal;
1114 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, 0, retVal)
1116 Возвращает retVal
```

<a id="sym-931596"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1124 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,int2 src)
```

AST · строки 1124–1138

```
1126 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1129 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1133 Объявляет — int2 retVal;
1134 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, 0, retVal.x)
1135 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.y, 0, retVal.y)
1137 Возвращает retVal
```

<a id="sym-931597"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1145 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,int3 src)
```

AST · строки 1145–1160

```
1147 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1150 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1154 Объявляет — int3 retVal;
1155 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, 0, retVal.x)
1156 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.y, 0, retVal.y)
1157 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.z, 0, retVal.z)
1159 Возвращает retVal
```

<a id="sym-931598"></a>

## AmdExtD3DShaderIntrinsics_WaveScan

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1167 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveScan(uint waveOp,uint flags,int4 src)
```

AST · строки 1167–1183

```
1169 Объявляет — const uint waveScanOp = (waveOp << AmdExtD3DShaderIntrinsicsWaveOp_OpcodeShift) | (flags << AmdExtD3DShaderIntrinsicsWaveOp_FlagShift);
1172 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_WaveScan, AmdExtD3DShaderIntrinsicsOpcodePhase_0, waveScanOp);
1176 Объявляет — int4 retVal;
1177 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.x, 0, retVal.x)
1178 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.y, 0, retVal.y)
1179 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.z, 0, retVal.z)
1180 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src.w, 0, retVal.w)
1182 Возвращает retVal
```

<a id="sym-931599"></a>

## AmdExtD3DShaderIntrinsics_LoadDwordAtAddr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1203 · function

```
uint AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(uint gpuVaLoBits,uint gpuVaHiBits,uint offset)
```

AST · строки 1203–1220

```
1205 Объявляет — uint retVal;
1207 Объявляет — uint instruction;
1208 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_LoadDwAtAddr, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1211 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, gpuVaLoBits, gpuVaHiBits, retVal)
1213 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_LoadDwAtAddr, AmdExtD3DShaderIntrinsicsOpcodePhase_1, 0)
1217 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, offset, 0, retVal)
1219 Возвращает retVal
```

<a id="sym-931600"></a>

## AmdExtD3DShaderIntrinsics_LoadDwordAtAddrx2

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1227 · function

```
uint2 AmdExtD3DShaderIntrinsics_LoadDwordAtAddrx2(uint gpuVaLoBits,uint gpuVaHiBits,uint offset)
```

AST · строки 1227–1235

```
1229 Объявляет — uint2 retVal;
1231 Записывает в retVal.x значение AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(gpuVaLoBits, gpuVaHiBits, offset)
1232 Записывает в retVal.y значение AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(gpuVaLoBits, gpuVaHiBits, offset + 0x4)
1234 Возвращает retVal
```

<a id="sym-931601"></a>

## AmdExtD3DShaderIntrinsics_LoadDwordAtAddrx4

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1242 · function

```
uint4 AmdExtD3DShaderIntrinsics_LoadDwordAtAddrx4(uint gpuVaLoBits,uint gpuVaHiBits,uint offset)
```

AST · строки 1242–1252

```
1244 Объявляет — uint4 retVal;
1246 Записывает в retVal.x значение AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(gpuVaLoBits, gpuVaHiBits, offset)
1247 Записывает в retVal.y значение AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(gpuVaLoBits, gpuVaHiBits, offset + 0x4)
1248 Записывает в retVal.z значение AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(gpuVaLoBits, gpuVaHiBits, offset + 0x8)
1249 Записывает в retVal.w значение AmdExtD3DShaderIntrinsics_LoadDwordAtAddr(gpuVaLoBits, gpuVaHiBits, offset + 0xC)
1251 Возвращает retVal
```

<a id="sym-931602"></a>

## AmdExtD3DShaderIntrinsics_GetDrawIndex

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1267 · function

```
uint AmdExtD3DShaderIntrinsics_GetDrawIndex()
```

AST · строки 1267–1278

```
1269 Объявляет — uint retVal;
1271 Объявляет — uint instruction;
1272 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_DrawIndex, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1275 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
1277 Возвращает retVal
```

<a id="sym-931603"></a>

## AmdExtD3DShaderIntrinsics_GetBaseInstance

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1292 · function

```
uint AmdExtD3DShaderIntrinsics_GetBaseInstance()
```

AST · строки 1292–1303

```
1294 Объявляет — uint retVal;
1296 Объявляет — uint instruction;
1297 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaseInstance, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1300 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
1302 Возвращает retVal
```

<a id="sym-931604"></a>

## AmdExtD3DShaderIntrinsics_GetBaseVertex

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1318 · function

```
uint AmdExtD3DShaderIntrinsics_GetBaseVertex()
```

AST · строки 1318–1329

```
1320 Объявляет — uint retVal;
1322 Объявляет — uint instruction;
1323 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_BaseVertex, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1326 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, 0, 0, retVal)
1328 Возвращает retVal
```

<a id="sym-931605"></a>

## AmdExtD3DShaderIntrinsics_ReadlaneAt

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1344 · function

```
uint AmdExtD3DShaderIntrinsics_ReadlaneAt(uint src,uint laneId)
```

AST · строки 1344–1355

```
1346 Объявляет — uint retVal;
1348 Объявляет — uint instruction;
1349 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_ReadlaneAt, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1352 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, src, laneId, retVal)
1354 Возвращает retVal
```

<a id="sym-931606"></a>

## AmdExtD3DShaderIntrinsics_ReadlaneAt

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1362 · function

```
int AmdExtD3DShaderIntrinsics_ReadlaneAt(int src,uint laneId)
```

AST · строки 1362–1373

```
1364 Объявляет — uint retVal;
1366 Объявляет — uint instruction;
1367 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_ReadlaneAt, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1370 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), laneId, retVal)
1372 Возвращает asint(retVal)
```

<a id="sym-931607"></a>

## AmdExtD3DShaderIntrinsics_ReadlaneAt

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1380 · function

```
float AmdExtD3DShaderIntrinsics_ReadlaneAt(float src,uint laneId)
```

AST · строки 1380–1391

```
1382 Объявляет — uint retVal;
1384 Объявляет — uint instruction;
1385 Записывает в instruction значение MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_ReadlaneAt, AmdExtD3DShaderIntrinsicsOpcodePhase_0, 0)
1388 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(src), laneId, retVal)
1390 Возвращает asfloat(retVal)
```

<a id="sym-931608"></a>

## AmdExtD3DShaderIntrinsics_ConvertF32toF16

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1412 · function

```
uint3 AmdExtD3DShaderIntrinsics_ConvertF32toF16(in uint convOp,in float3 val)
```

AST · строки 1412–1424

```
1414 Объявляет — uint instruction = MakeAmdShaderIntrinsicsInstruction(AmdExtD3DShaderIntrinsicsOpcode_FloatConversion, AmdExtD3DShaderIntrinsicsOpcodePhase_0, convOp);
1418 Объявляет — uint3 retVal;
1419 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(val.x), 0, retVal.x)
1420 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(val.y), 0, retVal.y)
1421 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instruction, asuint(val.z), 0, retVal.z)
1423 Возвращает retVal
```

<a id="sym-931609"></a>

## AmdExtD3DShaderIntrinsics_ConvertF32toF16Near

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1431 · function

```
uint3 AmdExtD3DShaderIntrinsics_ConvertF32toF16Near(in float3 inVec)
```

Возвращает результат AmdExtD3DShaderIntrinsics_ConvertF32toF16 с аргументами AmdExtD3DShaderIntrinsicsFloatConversionOp_FToF16Near, inVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1434

```
1433 Возвращает AmdExtD3DShaderIntrinsics_ConvertF32toF16(AmdExtD3DShaderIntrinsicsFloatConversionOp_FToF16Near, inVec)
```

<a id="sym-931610"></a>

## AmdExtD3DShaderIntrinsics_ConvertF32toF16NegInf

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1441 · function

```
uint3 AmdExtD3DShaderIntrinsics_ConvertF32toF16NegInf(in float3 inVec)
```

Возвращает результат AmdExtD3DShaderIntrinsics_ConvertF32toF16 с аргументами AmdExtD3DShaderIntrinsicsFloatConversionOp_FToF16NegInf, inVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1441–1444

```
1443 Возвращает AmdExtD3DShaderIntrinsics_ConvertF32toF16(AmdExtD3DShaderIntrinsicsFloatConversionOp_FToF16NegInf, inVec)
```

<a id="sym-931611"></a>

## AmdExtD3DShaderIntrinsics_ConvertF32toF16PosInf

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1451 · function

```
uint3 AmdExtD3DShaderIntrinsics_ConvertF32toF16PosInf(in float3 inVec)
```

Возвращает результат AmdExtD3DShaderIntrinsics_ConvertF32toF16 с аргументами AmdExtD3DShaderIntrinsicsFloatConversionOp_FToF16PlusInf, inVec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1451–1454

```
1453 Возвращает AmdExtD3DShaderIntrinsics_ConvertF32toF16(AmdExtD3DShaderIntrinsicsFloatConversionOp_FToF16PlusInf, inVec)
```

<a id="sym-931612"></a>

## AmdExtD3DShaderIntrinsics_MakeAtomicInstructions

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1467 · function

```
uint4 AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(uint op)
```

AST · строки 1467–1479

```
1469 Объявляет — uint4 instructions;
1470 Записывает в instructions.x значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_AtomicU64, AmdExtD3DShaderIntrinsicsOpcodePhase_0, op)
1472 Записывает в instructions.y значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_AtomicU64, AmdExtD3DShaderIntrinsicsOpcodePhase_1, op)
1474 Записывает в instructions.z значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_AtomicU64, AmdExtD3DShaderIntrinsicsOpcodePhase_2, op)
1476 Записывает в instructions.w значение MakeAmdShaderIntrinsicsInstruction( AmdExtD3DShaderIntrinsicsOpcode_AtomicU64, AmdExtD3DShaderIntrinsicsOpcodePhase_3, op)
1478 Возвращает instructions
```

<a id="sym-931613"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1490 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWByteAddressBuffer uav,uint3 address,uint2 value,uint op)
```

AST · строки 1490–1501

```
1492 Объявляет — uint2 retVal;
1494 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1495 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1496 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1497 Вызывает uav.Store(retVal.x, retVal.y)
1498 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1500 Возвращает retVal
```

<a id="sym-931614"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1503 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWTexture1D<uint2> uav,uint3 address,uint2 value,uint op)
```

AST · строки 1503–1514

```
1505 Объявляет — uint2 retVal;
1507 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1508 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1509 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1510 Записывает в uav[retVal.x] значение retVal.y
1511 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1513 Возвращает retVal
```

<a id="sym-931615"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1516 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWTexture2D<uint2> uav,uint3 address,uint2 value,uint op)
```

AST · строки 1516–1527

```
1518 Объявляет — uint2 retVal;
1520 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1521 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1522 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1523 Записывает в uav[uint2(retVal.x, retVal.x)] значение retVal.y
1524 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1526 Возвращает retVal
```

<a id="sym-931616"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1529 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWTexture3D<uint2> uav,uint3 address,uint2 value,uint op)
```

AST · строки 1529–1540

```
1531 Объявляет — uint2 retVal;
1533 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1534 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1535 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1536 Записывает в uav[uint3(retVal.x, retVal.x, retVal.x)] значение retVal.y
1537 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, retVal.y, retVal.y)
1539 Возвращает retVal
```

<a id="sym-931617"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1542 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWByteAddressBuffer uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1542–1555

```
1545 Объявляет — uint2 retVal;
1547 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1548 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1549 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1550 Вызывает uav.Store(retVal.x, retVal.y)
1551 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1552 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1554 Возвращает retVal
```

<a id="sym-931618"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1557 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWTexture1D<uint2> uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1557–1570

```
1560 Объявляет — uint2 retVal;
1562 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1563 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1564 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1565 Записывает в uav[retVal.x] значение retVal.y
1566 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1567 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1569 Возвращает retVal
```

<a id="sym-931619"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1572 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWTexture2D<uint2> uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1572–1585

```
1575 Объявляет — uint2 retVal;
1577 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1578 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1579 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1580 Записывает в uav[uint2(retVal.x, retVal.x)] значение retVal.y
1581 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1582 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1584 Возвращает retVal
```

<a id="sym-931620"></a>

## AmdExtD3DShaderIntrinsics_AtomicOp

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1587 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOp(RWTexture3D<uint2> uav,uint3 address,uint2 compare_value,uint2 value,uint op)
```

AST · строки 1587–1600

```
1590 Объявляет — uint2 retVal;
1592 Объявляет — const uint4 instructions = AmdExtD3DShaderIntrinsics_MakeAtomicInstructions(op);
1593 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.x, address.x, address.y, retVal.x)
1594 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.y, address.z, value.x, retVal.y)
1595 Записывает в uav[uint3(retVal.x, retVal.x, retVal.x)] значение retVal.y
1596 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.z, value.y, compare_value.x, retVal.y)
1597 Вызывает AmdExtD3DShaderIntrinsicsUAV.InterlockedCompareExchange(instructions.w, compare_value.y, retVal.y, retVal.y)
1599 Возвращает retVal
```

<a id="sym-931621"></a>

## AmdExtD3DShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1614 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMinU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1614–1618

```
1616 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MinU64;
1617 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931622"></a>

## AmdExtD3DShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1620 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMinU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1620–1624

```
1622 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MinU64;
1623 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931623"></a>

## AmdExtD3DShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1626 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMinU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1626–1630

```
1628 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MinU64;
1629 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931624"></a>

## AmdExtD3DShaderIntrinsics_AtomicMinU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1632 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMinU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1632–1636

```
1634 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MinU64;
1635 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931625"></a>

## AmdExtD3DShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1650 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMaxU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1650–1654

```
1652 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MaxU64;
1653 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931626"></a>

## AmdExtD3DShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1656 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMaxU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1656–1660

```
1658 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MaxU64;
1659 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931627"></a>

## AmdExtD3DShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1662 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMaxU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1662–1666

```
1664 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MaxU64;
1665 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931628"></a>

## AmdExtD3DShaderIntrinsics_AtomicMaxU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1668 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicMaxU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1668–1672

```
1670 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_MaxU64;
1671 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931629"></a>

## AmdExtD3DShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1686 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAndU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1686–1690

```
1688 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AndU64;
1689 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931630"></a>

## AmdExtD3DShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1692 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAndU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1692–1696

```
1694 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AndU64;
1695 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931631"></a>

## AmdExtD3DShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1698 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAndU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1698–1702

```
1700 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AndU64;
1701 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931632"></a>

## AmdExtD3DShaderIntrinsics_AtomicAndU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1704 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAndU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1704–1708

```
1706 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AndU64;
1707 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931633"></a>

## AmdExtD3DShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1722 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOrU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1722–1726

```
1724 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_OrU64;
1725 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931634"></a>

## AmdExtD3DShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1728 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOrU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1728–1732

```
1730 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_OrU64;
1731 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931635"></a>

## AmdExtD3DShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1734 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOrU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1734–1738

```
1736 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_OrU64;
1737 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931636"></a>

## AmdExtD3DShaderIntrinsics_AtomicOrU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1740 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicOrU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1740–1744

```
1742 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_OrU64;
1743 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931637"></a>

## AmdExtD3DShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1758 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXorU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1758–1762

```
1760 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XorU64;
1761 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931638"></a>

## AmdExtD3DShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1764 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXorU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1764–1768

```
1766 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XorU64;
1767 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931639"></a>

## AmdExtD3DShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1770 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXorU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1770–1774

```
1772 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XorU64;
1773 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931640"></a>

## AmdExtD3DShaderIntrinsics_AtomicXorU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1776 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXorU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1776–1780

```
1778 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XorU64;
1779 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931641"></a>

## AmdExtD3DShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1794 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAddU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1794–1798

```
1796 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AddU64;
1797 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931642"></a>

## AmdExtD3DShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1800 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAddU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1800–1804

```
1802 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AddU64;
1803 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931643"></a>

## AmdExtD3DShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1806 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAddU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1806–1810

```
1808 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AddU64;
1809 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931644"></a>

## AmdExtD3DShaderIntrinsics_AtomicAddU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1812 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicAddU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1812–1816

```
1814 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_AddU64;
1815 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931645"></a>

## AmdExtD3DShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1830 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXchgU64(RWByteAddressBuffer uav,uint address,uint2 value)
```

AST · строки 1830–1834

```
1832 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XchgU64;
1833 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931646"></a>

## AmdExtD3DShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1836 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXchgU64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

AST · строки 1836–1840

```
1838 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XchgU64;
1839 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), value, op)
```

<a id="sym-931647"></a>

## AmdExtD3DShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1842 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXchgU64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 1842–1846

```
1844 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XchgU64;
1845 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), value, op)
```

<a id="sym-931648"></a>

## AmdExtD3DShaderIntrinsics_AtomicXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1848 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicXchgU64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

AST · строки 1848–1852

```
1850 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_XchgU64;
1851 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), value, op)
```

<a id="sym-931649"></a>

## AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1867 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64(RWByteAddressBuffer uav,uint address,uint2 compare_value,uint2 value)
```

AST · строки 1867–1872

```
1870 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_CmpXchgU64;
1871 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), compare_value, value, op)
```

<a id="sym-931650"></a>

## AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1874 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64(RWTexture1D<uint2> uav,uint address,uint2 compare_value,uint2 value)
```

AST · строки 1874–1879

```
1877 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_CmpXchgU64;
1878 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address, 0, 0), compare_value, value, op)
```

<a id="sym-931651"></a>

## AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1881 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64(RWTexture2D<uint2> uav,uint2 address,uint2 compare_value,uint2 value)
```

AST · строки 1881–1886

```
1884 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_CmpXchgU64;
1885 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, 0), compare_value, value, op)
```

<a id="sym-931652"></a>

## AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1888 · function

```
uint2 AmdExtD3DShaderIntrinsics_AtomicCmpXchgU64(RWTexture3D<uint2> uav,uint3 address,uint2 compare_value,uint2 value)
```

AST · строки 1888–1893

```
1891 Объявляет — const uint op = AmdExtD3DShaderIntrinsicsAtomicOp_CmpXchgU64;
1892 Возвращает AmdExtD3DShaderIntrinsics_AtomicOp(uav, uint3(address.x, address.y, address.z), compare_value, value, op)
```

<a id="sym-931653"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1909 · function

```
float AmdExtD3DShaderIntrinsics_WaveActiveSum(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1909–1912

```
1911 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931654"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1919 · function

```
float2 AmdExtD3DShaderIntrinsics_WaveActiveSum(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1919–1922

```
1921 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931655"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1929 · function

```
float3 AmdExtD3DShaderIntrinsics_WaveActiveSum(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1929–1932

```
1931 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931656"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1939 · function

```
float4 AmdExtD3DShaderIntrinsics_WaveActiveSum(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1939–1942

```
1941 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddF, src)
```

<a id="sym-931657"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1949 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveSum(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1949–1952

```
1951 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931658"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1959 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveSum(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1959–1962

```
1961 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931659"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1969 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveSum(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1969–1972

```
1971 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931660"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1979 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveSum(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1979–1982

```
1981 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddI, src)
```

<a id="sym-931661"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1989 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveSum(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1989–1992

```
1991 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931662"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 1999 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveSum(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1999–2002

```
2001 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931663"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2009 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveSum(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2009–2012

```
2011 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931664"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2019 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveSum(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2019–2022

```
2021 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_AddU, src)
```

<a id="sym-931665"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2037 · function

```
float AmdExtD3DShaderIntrinsics_WaveActiveProduct(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2037–2040

```
2039 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931666"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2047 · function

```
float2 AmdExtD3DShaderIntrinsics_WaveActiveProduct(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2047–2050

```
2049 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931667"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2057 · function

```
float3 AmdExtD3DShaderIntrinsics_WaveActiveProduct(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2057–2060

```
2059 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931668"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2067 · function

```
float4 AmdExtD3DShaderIntrinsics_WaveActiveProduct(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2067–2070

```
2069 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulF, src)
```

<a id="sym-931669"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2077 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveProduct(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2077–2080

```
2079 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931670"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2087 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveProduct(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2087–2090

```
2089 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931671"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2097 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveProduct(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2097–2100

```
2099 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931672"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2107 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveProduct(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2107–2110

```
2109 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulI, src)
```

<a id="sym-931673"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2117 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveProduct(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2117–2120

```
2119 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931674"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2127 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveProduct(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2127–2130

```
2129 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931675"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2137 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveProduct(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2137–2140

```
2139 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931676"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2147 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveProduct(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2147–2150

```
2149 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MulU, src)
```

<a id="sym-931677"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2165 · function

```
float AmdExtD3DShaderIntrinsics_WaveActiveMin(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2165–2168

```
2167 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931678"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2175 · function

```
float2 AmdExtD3DShaderIntrinsics_WaveActiveMin(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2175–2178

```
2177 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931679"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2185 · function

```
float3 AmdExtD3DShaderIntrinsics_WaveActiveMin(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2185–2188

```
2187 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931680"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2195 · function

```
float4 AmdExtD3DShaderIntrinsics_WaveActiveMin(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2195–2198

```
2197 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinF, src)
```

<a id="sym-931681"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2205 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveMin(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2205–2208

```
2207 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931682"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2215 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveMin(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2215–2218

```
2217 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931683"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2225 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveMin(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2225–2228

```
2227 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931684"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2235 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveMin(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2235–2238

```
2237 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinI, src)
```

<a id="sym-931685"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2245 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveMin(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2245–2248

```
2247 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931686"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2255 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveMin(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2255–2258

```
2257 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931687"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2265 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveMin(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2265–2268

```
2267 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931688"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2275 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveMin(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2278

```
2277 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MinU, src)
```

<a id="sym-931689"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2293 · function

```
float AmdExtD3DShaderIntrinsics_WaveActiveMax(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2293–2296

```
2295 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931690"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2303 · function

```
float2 AmdExtD3DShaderIntrinsics_WaveActiveMax(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2303–2306

```
2305 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931691"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2313 · function

```
float3 AmdExtD3DShaderIntrinsics_WaveActiveMax(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2313–2316

```
2315 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931692"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2323 · function

```
float4 AmdExtD3DShaderIntrinsics_WaveActiveMax(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2323–2326

```
2325 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, src)
```

<a id="sym-931693"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2333 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveMax(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2333–2336

```
2335 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931694"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2343 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveMax(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2343–2346

```
2345 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931695"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2353 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveMax(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2353–2356

```
2355 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931696"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2363 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveMax(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2363–2366

```
2365 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, src)
```

<a id="sym-931697"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2373 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveMax(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2373–2376

```
2375 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931698"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2383 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveMax(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2383–2386

```
2385 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931699"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2393 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveMax(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2393–2396

```
2395 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931700"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2403 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveMax(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2403–2406

```
2405 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, src)
```

<a id="sym-931701"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2427 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2427–2430

```
2429 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931702"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2437 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2437–2440

```
2439 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931703"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2447 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2447–2450

```
2449 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931704"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2457 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2457–2460

```
2459 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931705"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2467 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2467–2470

```
2469 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931706"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2477 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2477–2480

```
2479 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931707"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2487 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2487–2490

```
2489 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931708"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitAnd

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2497 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveBitAnd(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_And, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2497–2500

```
2499 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_And, src)
```

<a id="sym-931709"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2521 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveBitOr(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2521–2524

```
2523 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931710"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2531 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveBitOr(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2531–2534

```
2533 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931711"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2541 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveBitOr(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2541–2544

```
2543 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931712"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2551 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveBitOr(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2551–2554

```
2553 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931713"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2561 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveBitOr(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2561–2564

```
2563 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931714"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2571 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveBitOr(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2571–2574

```
2573 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931715"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2581 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveBitOr(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2581–2584

```
2583 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931716"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitOr

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2591 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveBitOr(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Or, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2591–2594

```
2593 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Or, src)
```

<a id="sym-931717"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2615 · function

```
int AmdExtD3DShaderIntrinsics_WaveActiveBitXor(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2615–2618

```
2617 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931718"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2625 · function

```
int2 AmdExtD3DShaderIntrinsics_WaveActiveBitXor(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2625–2628

```
2627 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931719"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2635 · function

```
int3 AmdExtD3DShaderIntrinsics_WaveActiveBitXor(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2635–2638

```
2637 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931720"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2645 · function

```
int4 AmdExtD3DShaderIntrinsics_WaveActiveBitXor(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2645–2648

```
2647 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931721"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2655 · function

```
uint AmdExtD3DShaderIntrinsics_WaveActiveBitXor(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2655–2658

```
2657 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931722"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2665 · function

```
uint2 AmdExtD3DShaderIntrinsics_WaveActiveBitXor(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2665–2668

```
2667 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931723"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2675 · function

```
uint3 AmdExtD3DShaderIntrinsics_WaveActiveBitXor(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2675–2678

```
2677 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931724"></a>

## AmdExtD3DShaderIntrinsics_WaveActiveBitXor

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2685 · function

```
uint4 AmdExtD3DShaderIntrinsics_WaveActiveBitXor(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveReduce с аргументами AmdExtD3DShaderIntrinsicsWaveOp_Xor, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2685–2688

```
2687 Возвращает AmdExtD3DShaderIntrinsics_WaveReduce(AmdExtD3DShaderIntrinsicsWaveOp_Xor, src)
```

<a id="sym-931725"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2702 · function

```
float AmdExtD3DShaderIntrinsics_WavePrefixSum(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2702–2707

```
2704 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931726"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2714 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePrefixSum(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2714–2719

```
2716 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931727"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2726 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePrefixSum(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2726–2731

```
2728 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931728"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2738 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePrefixSum(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2738–2743

```
2740 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931729"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2750 · function

```
int AmdExtD3DShaderIntrinsics_WavePrefixSum(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2750–2755

```
2752 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931730"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2762 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePrefixSum(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2762–2767

```
2764 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931731"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2774 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePrefixSum(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2774–2779

```
2776 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931732"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2786 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePrefixSum(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2786–2791

```
2788 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931733"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2798 · function

```
uint AmdExtD3DShaderIntrinsics_WavePrefixSum(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2798–2803

```
2800 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931734"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2810 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePrefixSum(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2810–2815

```
2812 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931735"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2822 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePrefixSum(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2822–2827

```
2824 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931736"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2834 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePrefixSum(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2834–2839

```
2836 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931737"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2853 · function

```
float AmdExtD3DShaderIntrinsics_WavePrefixProduct(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2853–2858

```
2855 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931738"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2865 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePrefixProduct(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2865–2870

```
2867 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931739"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2877 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePrefixProduct(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2877–2882

```
2879 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931740"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2889 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePrefixProduct(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2889–2894

```
2891 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931741"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2901 · function

```
int AmdExtD3DShaderIntrinsics_WavePrefixProduct(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2901–2906

```
2903 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931742"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2913 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePrefixProduct(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2913–2918

```
2915 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931743"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2925 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePrefixProduct(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2925–2930

```
2927 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931744"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2937 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePrefixProduct(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2937–2942

```
2939 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931745"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2949 · function

```
uint AmdExtD3DShaderIntrinsics_WavePrefixProduct(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2949–2954

```
2951 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931746"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2961 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePrefixProduct(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2961–2966

```
2963 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931747"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2973 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePrefixProduct(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2973–2978

```
2975 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931748"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 2985 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePrefixProduct(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2985–2990

```
2987 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931749"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3004 · function

```
float AmdExtD3DShaderIntrinsics_WavePrefixMin(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3004–3009

```
3006 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931750"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3016 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePrefixMin(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3016–3021

```
3018 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931751"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3028 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePrefixMin(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3028–3033

```
3030 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931752"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3040 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePrefixMin(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3040–3045

```
3042 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931753"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3052 · function

```
int AmdExtD3DShaderIntrinsics_WavePrefixMin(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3052–3057

```
3054 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931754"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3064 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePrefixMin(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3064–3069

```
3066 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931755"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3076 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePrefixMin(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3076–3081

```
3078 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931756"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3088 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePrefixMin(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3088–3093

```
3090 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931757"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3100 · function

```
uint AmdExtD3DShaderIntrinsics_WavePrefixMin(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3100–3105

```
3102 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931758"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3112 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePrefixMin(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3112–3117

```
3114 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931759"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3124 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePrefixMin(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3124–3129

```
3126 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931760"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3136 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePrefixMin(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3136–3141

```
3138 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931761"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3155 · function

```
float AmdExtD3DShaderIntrinsics_WavePrefixMax(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3155–3160

```
3157 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931762"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3167 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePrefixMax(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3167–3172

```
3169 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931763"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3179 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePrefixMax(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3179–3184

```
3181 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931764"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3191 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePrefixMax(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3191–3196

```
3193 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931765"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3203 · function

```
int AmdExtD3DShaderIntrinsics_WavePrefixMax(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3203–3208

```
3205 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931766"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3215 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePrefixMax(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3215–3220

```
3217 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931767"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3227 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePrefixMax(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3227–3232

```
3229 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931768"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3239 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePrefixMax(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3239–3244

```
3241 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931769"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3251 · function

```
uint AmdExtD3DShaderIntrinsics_WavePrefixMax(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3251–3256

```
3253 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931770"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3263 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePrefixMax(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3263–3268

```
3265 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931771"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3275 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePrefixMax(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3275–3280

```
3277 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931772"></a>

## AmdExtD3DShaderIntrinsics_WavePrefixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3287 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePrefixMax(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3287–3292

```
3289 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Exclusive, src)
```

<a id="sym-931773"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3306 · function

```
float AmdExtD3DShaderIntrinsics_WavePostfixSum(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3306–3311

```
3308 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931774"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3318 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePostfixSum(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3318–3323

```
3320 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931775"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3330 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePostfixSum(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3330–3335

```
3332 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931776"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3342 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePostfixSum(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3342–3347

```
3344 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931777"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3354 · function

```
int AmdExtD3DShaderIntrinsics_WavePostfixSum(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3354–3359

```
3356 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931778"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3366 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePostfixSum(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3366–3371

```
3368 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931779"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3378 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePostfixSum(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3378–3383

```
3380 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931780"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3390 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePostfixSum(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3390–3395

```
3392 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931781"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3402 · function

```
uint AmdExtD3DShaderIntrinsics_WavePostfixSum(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3402–3407

```
3404 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931782"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3414 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePostfixSum(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3414–3419

```
3416 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931783"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3426 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePostfixSum(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3426–3431

```
3428 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931784"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixSum

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3438 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePostfixSum(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3438–3443

```
3440 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_AddU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931785"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3457 · function

```
float AmdExtD3DShaderIntrinsics_WavePostfixProduct(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3457–3462

```
3459 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931786"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3469 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePostfixProduct(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3469–3474

```
3471 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931787"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3481 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePostfixProduct(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3481–3486

```
3483 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931788"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3493 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePostfixProduct(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3493–3498

```
3495 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931789"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3505 · function

```
int AmdExtD3DShaderIntrinsics_WavePostfixProduct(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3505–3510

```
3507 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931790"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3517 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePostfixProduct(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3517–3522

```
3519 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931791"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3529 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePostfixProduct(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3529–3534

```
3531 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931792"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3541 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePostfixProduct(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3541–3546

```
3543 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931793"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3553 · function

```
uint AmdExtD3DShaderIntrinsics_WavePostfixProduct(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3553–3558

```
3555 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931794"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3565 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePostfixProduct(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3565–3570

```
3567 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931795"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3577 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePostfixProduct(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3577–3582

```
3579 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931796"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixProduct

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3589 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePostfixProduct(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3589–3594

```
3591 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MulU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931797"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3608 · function

```
float AmdExtD3DShaderIntrinsics_WavePostfixMin(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3608–3613

```
3610 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931798"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3620 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePostfixMin(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3620–3625

```
3622 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931799"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3632 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePostfixMin(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3632–3637

```
3634 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931800"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3644 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePostfixMin(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3644–3649

```
3646 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931801"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3656 · function

```
int AmdExtD3DShaderIntrinsics_WavePostfixMin(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3656–3661

```
3658 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931802"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3668 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePostfixMin(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3668–3673

```
3670 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931803"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3680 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePostfixMin(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3680–3685

```
3682 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931804"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3692 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePostfixMin(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3692–3697

```
3694 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931805"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3704 · function

```
uint AmdExtD3DShaderIntrinsics_WavePostfixMin(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3704–3709

```
3706 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931806"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3716 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePostfixMin(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3716–3721

```
3718 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931807"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3728 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePostfixMin(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3728–3733

```
3730 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931808"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMin

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3740 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePostfixMin(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3740–3745

```
3742 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MinU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931809"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3759 · function

```
float AmdExtD3DShaderIntrinsics_WavePostfixMax(float src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3759–3764

```
3761 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931810"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3771 · function

```
float2 AmdExtD3DShaderIntrinsics_WavePostfixMax(float2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3771–3776

```
3773 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931811"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3783 · function

```
float3 AmdExtD3DShaderIntrinsics_WavePostfixMax(float3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3783–3788

```
3785 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931812"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3795 · function

```
float4 AmdExtD3DShaderIntrinsics_WavePostfixMax(float4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3795–3800

```
3797 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxF, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931813"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3807 · function

```
int AmdExtD3DShaderIntrinsics_WavePostfixMax(int src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3807–3812

```
3809 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931814"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3819 · function

```
int2 AmdExtD3DShaderIntrinsics_WavePostfixMax(int2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3819–3824

```
3821 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931815"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3831 · function

```
int3 AmdExtD3DShaderIntrinsics_WavePostfixMax(int3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3831–3836

```
3833 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931816"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3843 · function

```
int4 AmdExtD3DShaderIntrinsics_WavePostfixMax(int4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3843–3848

```
3845 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxI, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931817"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3855 · function

```
uint AmdExtD3DShaderIntrinsics_WavePostfixMax(uint src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3855–3860

```
3857 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931818"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3867 · function

```
uint2 AmdExtD3DShaderIntrinsics_WavePostfixMax(uint2 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3867–3872

```
3869 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931819"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3879 · function

```
uint3 AmdExtD3DShaderIntrinsics_WavePostfixMax(uint3 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3879–3884

```
3881 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931820"></a>

## AmdExtD3DShaderIntrinsics_WavePostfixMax

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3891 · function

```
uint4 AmdExtD3DShaderIntrinsics_WavePostfixMax(uint4 src)
```

Возвращает результат AmdExtD3DShaderIntrinsics_WaveScan с аргументами AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3891–3896

```
3893 Возвращает AmdExtD3DShaderIntrinsics_WaveScan(AmdExtD3DShaderIntrinsicsWaveOp_MaxU, AmdExtD3DShaderIntrinsicsWaveOp_Inclusive, src)
```

<a id="sym-931821"></a>

## AmdGetLastHitToken

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3945 · function

```
uint2 AmdGetLastHitToken()
```

Возвращает результат uint2 с аргументами AmdHitToken.dword[0], AmdHitToken.dword[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3945–3948

```
3947 Возвращает uint2(AmdHitToken.dword[0], AmdHitToken.dword[1])
```

<a id="sym-931822"></a>

## AmdSetHitToken

Shaders/Shared/ThirdParty/AMD/ags_shader_intrinsics_dx12.h, строка 3959 · function

```
void AmdSetHitToken(uint2 token)
```

AST · строки 3959–3963

```
3961 Записывает в AmdHitToken.dword[0] значение token.x
3962 Записывает в AmdHitToken.dword[1] значение token.y
```

<a id="sym-931823"></a>

## IntelExt_Init

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 64 · function

```
void IntelExt_Init()
```

AST · строки 64–68

```
66 Объявляет — uint4 init = { 0x63746e69, 0x6c736c68, 0x6e747865, 0x0 };
67 Записывает в g_IntelExt[0].src0u значение init
```

<a id="sym-931824"></a>

## IntelExt_WaveReadLaneAt

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 98 · function

```
float IntelExt_WaveReadLaneAt(float input,uint lane)
```

AST · строки 98–105

```
100 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
101 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_SHUFFLE
102 Записывает в g_IntelExt[opcode].src0f.x значение input
103 Записывает в g_IntelExt[opcode].src1u.x значение lane
104 Возвращает g_IntelExt[opcode].dst0f.x
```

<a id="sym-931825"></a>

## IntelExt_WaveReadLaneAt

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 107 · function

```
int IntelExt_WaveReadLaneAt(int input,uint lane)
```

AST · строки 107–114

```
109 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
110 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_SHUFFLE
111 Записывает в g_IntelExt[opcode].src0u.x значение input
112 Записывает в g_IntelExt[opcode].src1u.x значение lane
113 Возвращает g_IntelExt[opcode].dst0u.x
```

<a id="sym-931826"></a>

## IntelExt_WaveGetLaneIndex

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 116 · function

```
uint IntelExt_WaveGetLaneIndex()
```

AST · строки 116–121

```
118 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
119 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_LANEINDEX
120 Возвращает g_IntelExt[opcode].dst0u.x
```

<a id="sym-931827"></a>

## IntelExt_QuadReadAcrossDiagonal

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 123 · function

```
float IntelExt_QuadReadAcrossDiagonal(float localValue)
```

AST · строки 123–127

```
125 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
126 Возвращает IntelExt_WaveReadLaneAt(localValue, (laneID & 0xFC) + ((laneID & 3) ^ 3))
```

<a id="sym-931828"></a>

## IntelExt_QuadReadAcrossDiagonal

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 129 · function

```
int IntelExt_QuadReadAcrossDiagonal(int localValue)
```

AST · строки 129–133

```
131 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
132 Возвращает IntelExt_WaveReadLaneAt(localValue, (laneID & 0xFC) + ((laneID & 3) ^ 3))
```

<a id="sym-931829"></a>

## IntelExt_QuadReadLaneAt

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 135 · function

```
float IntelExt_QuadReadLaneAt(float sourceValue,uint quadLaneID)
```

AST · строки 135–139

```
137 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
138 Возвращает IntelExt_WaveReadLaneAt(sourceValue, (laneID & 0xFC) + quadLaneID)
```

<a id="sym-931830"></a>

## IntelExt_QuadReadLaneAt

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 141 · function

```
int IntelExt_QuadReadLaneAt(int sourceValue,uint quadLaneID)
```

AST · строки 141–145

```
143 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
144 Возвращает IntelExt_WaveReadLaneAt(sourceValue, (laneID & 0xFC) + quadLaneID)
```

<a id="sym-931831"></a>

## IntelExt_QuadReadAcrossX

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 147 · function

```
float IntelExt_QuadReadAcrossX(float localValue)
```

AST · строки 147–151

```
149 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
150 Возвращает IntelExt_WaveReadLaneAt(localValue, (laneID & 0xFC) + ((laneID & 3) ^ 1))
```

<a id="sym-931832"></a>

## IntelExt_QuadReadAcrossX

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 153 · function

```
int IntelExt_QuadReadAcrossX(int localValue)
```

AST · строки 153–157

```
155 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
156 Возвращает IntelExt_WaveReadLaneAt(localValue, (laneID & 0xFC) + ((laneID & 3) ^ 1))
```

<a id="sym-931833"></a>

## IntelExt_QuadReadAcrossY

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 159 · function

```
float IntelExt_QuadReadAcrossY(float localValue)
```

AST · строки 159–163

```
161 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
162 Возвращает IntelExt_WaveReadLaneAt(localValue, (laneID & 0xFC) + ((laneID & 3) ^ 2))
```

<a id="sym-931834"></a>

## IntelExt_QuadReadAcrossY

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 165 · function

```
int IntelExt_QuadReadAcrossY(int localValue)
```

AST · строки 165–169

```
167 Объявляет — uint laneID = IntelExt_WaveGetLaneIndex();
168 Возвращает IntelExt_WaveReadLaneAt(localValue, (laneID & 0xFC) + ((laneID & 3) ^ 2))
```

<a id="sym-931835"></a>

## IntelExt_WaveActiveBallot

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 171 · function

```
uint4 IntelExt_WaveActiveBallot(bool localValue)
```

AST · строки 171–177

```
173 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
174 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEACTIVEBALLOT
175 Записывает в g_IntelExt[opcode].src1u.x значение localValue
176 Возвращает uint4(g_IntelExt[opcode].dst0u.x, 0, 0, 0)
```

<a id="sym-931836"></a>

## IntelExt_WaveReadLaneFirst

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 179 · function

```
float IntelExt_WaveReadLaneFirst(float input)
```

AST · строки 179–183

```
181 Объявляет — uint firstLaneID = firstbitlow(IntelExt_WaveActiveBallot(true).x);
182 Возвращает IntelExt_WaveReadLaneAt(input, firstLaneID)
```

<a id="sym-931837"></a>

## IntelExt_WaveReadLaneFirst

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 185 · function

```
int IntelExt_WaveReadLaneFirst(int input)
```

AST · строки 185–189

```
187 Объявляет — uint firstLaneID = firstbitlow(IntelExt_WaveActiveBallot(true).x);
188 Возвращает IntelExt_WaveReadLaneAt(input, firstLaneID)
```

<a id="sym-931838"></a>

## IntelExt_WaveActiveAllTrue

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 191 · function

```
bool IntelExt_WaveActiveAllTrue(bool expr)
```

AST · строки 191–194

```
193 Возвращает (IntelExt_WaveActiveBallot(expr).x == IntelExt_WaveActiveBallot(true).x)
```

<a id="sym-931839"></a>

## IntelExt_WaveActiveAllEqual

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 196 · function

```
bool IntelExt_WaveActiveAllEqual(float localValue)
```

AST · строки 196–199

```
198 Возвращает IntelExt_WaveActiveAllTrue(IntelExt_WaveReadLaneFirst(localValue) == localValue)
```

<a id="sym-931840"></a>

## IntelExt_WaveActiveAllEqual

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 201 · function

```
bool IntelExt_WaveActiveAllEqual(int localValue)
```

AST · строки 201–204

```
203 Возвращает IntelExt_WaveActiveAllTrue(IntelExt_WaveReadLaneFirst(localValue) == localValue)
```

<a id="sym-931841"></a>

## IntelExt_WaveAll

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 206 · function

```
float IntelExt_WaveAll(float localValue,uint opType)
```

AST · строки 206–213

```
208 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
209 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEALL
210 Записывает в g_IntelExt[opcode].src0f.x значение localValue
211 Записывает в g_IntelExt[opcode].src1u.x значение opType
212 Возвращает g_IntelExt[opcode].dst0f.x
```

<a id="sym-931842"></a>

## IntelExt_WaveAll

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 215 · function

```
int IntelExt_WaveAll(int localValue,uint opType)
```

AST · строки 215–222

```
217 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
218 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEALL
219 Записывает в g_IntelExt[opcode].src0u.x значение localValue
220 Записывает в g_IntelExt[opcode].src1u.x значение opType
221 Возвращает g_IntelExt[opcode].dst0u.x
```

<a id="sym-931843"></a>

## IntelExt_WaveActiveBitAnd

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 224 · function

```
int IntelExt_WaveActiveBitAnd(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_AND)
```

<a id="sym-931844"></a>

## IntelExt_WaveActiveBitOr

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 229 · function

```
int IntelExt_WaveActiveBitOr(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_OR)
```

<a id="sym-931845"></a>

## IntelExt_WaveActiveBitXor

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 234 · function

```
int IntelExt_WaveActiveBitXor(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_XOR)
```

<a id="sym-931846"></a>

## IntelExt_WaveActiveCountBits

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 239 · function

```
uint IntelExt_WaveActiveCountBits(bool bBit)
```

AST · строки 239–242

```
241 Возвращает countbits(IntelExt_WaveActiveBallot(bBit).x)
```

<a id="sym-931847"></a>

## IntelExt_WaveActiveMax

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 244 · function

```
float IntelExt_WaveActiveMax(float localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_FMAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_FMAX)
```

<a id="sym-931848"></a>

## IntelExt_WaveActiveMax

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 249 · function

```
int IntelExt_WaveActiveMax(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_IMAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_IMAX)
```

<a id="sym-931849"></a>

## IntelExt_WaveActiveMax

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 254 · function

```
uint IntelExt_WaveActiveMax(uint localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_UMAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_UMAX)
```

<a id="sym-931850"></a>

## IntelExt_WaveActiveMin

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 259 · function

```
float IntelExt_WaveActiveMin(float localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_FMIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_FMIN)
```

<a id="sym-931851"></a>

## IntelExt_WaveActiveMin

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 264 · function

```
int IntelExt_WaveActiveMin(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_IMIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_IMIN)
```

<a id="sym-931852"></a>

## IntelExt_WaveActiveMin

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 269 · function

```
uint IntelExt_WaveActiveMin(uint localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_UMIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_UMIN)
```

<a id="sym-931853"></a>

## IntelExt_WaveActiveProduct

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 274 · function

```
float IntelExt_WaveActiveProduct(float localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_FPROD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_FPROD)
```

<a id="sym-931854"></a>

## IntelExt_WaveActiveProduct

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 279 · function

```
int IntelExt_WaveActiveProduct(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_PROD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_PROD)
```

<a id="sym-931855"></a>

## IntelExt_WaveActiveSum

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 284 · function

```
float IntelExt_WaveActiveSum(float localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_FSUM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_FSUM)
```

<a id="sym-931856"></a>

## IntelExt_WaveActiveSum

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 289 · function

```
int IntelExt_WaveActiveSum(int localValue)
```

Возвращает результат IntelExt_WaveAll с аргументами localValue, INTEL_EXT_WAVEOPS_SUM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает IntelExt_WaveAll(localValue, INTEL_EXT_WAVEOPS_SUM)
```

<a id="sym-931857"></a>

## IntelExt_WaveActiveAnyTrue

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 294 · function

```
bool IntelExt_WaveActiveAnyTrue(bool expr)
```

AST · строки 294–297

```
296 Возвращает (IntelExt_WaveActiveBallot(expr).x != 0)
```

<a id="sym-931858"></a>

## IntelExt_WaveGetLaneCount

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 299 · function

```
uint IntelExt_WaveGetLaneCount()
```

AST · строки 299–304

```
301 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
302 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_SIMDSIZE
303 Возвращает g_IntelExt[opcode].dst0u.x
```

<a id="sym-931859"></a>

## IntelExt_WaveIsFirstLane

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 306 · function

```
bool IntelExt_WaveIsFirstLane()
```

AST · строки 306–311

```
308 Объявляет — uint firstLaneID = firstbitlow(IntelExt_WaveActiveBallot(true).x);
309 Объявляет — uint index = IntelExt_WaveGetLaneIndex();
310 Возвращает (firstLaneID == index)
```

<a id="sym-931860"></a>

## IntelExt_WavePrefixCountBits

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 313 · function

```
uint IntelExt_WavePrefixCountBits(bool bBit)
```

AST · строки 313–318

```
315 Объявляет — uint ballot = IntelExt_WaveActiveBallot(bBit).x;
316 Объявляет — uint index = IntelExt_WaveGetLaneIndex();
317 Возвращает countbits(ballot & ((1 << index) - 1))
```

<a id="sym-931861"></a>

## IntelExt_WavePrefixProduct

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 320 · function

```
float IntelExt_WavePrefixProduct(float value)
```

AST · строки 320–327

```
322 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
323 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEPREFIXOP
324 Записывает в g_IntelExt[opcode].src0f.x значение value
325 Записывает в g_IntelExt[opcode].src1u.x значение INTEL_EXT_WAVEOPS_FPROD
326 Возвращает g_IntelExt[opcode].dst0f.x
```

<a id="sym-931862"></a>

## IntelExt_WavePrefixProduct

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 329 · function

```
int IntelExt_WavePrefixProduct(int value)
```

AST · строки 329–336

```
331 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
332 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEPREFIXOP
333 Записывает в g_IntelExt[opcode].src0u.x значение value
334 Записывает в g_IntelExt[opcode].src1u.x значение INTEL_EXT_WAVEOPS_PROD
335 Возвращает g_IntelExt[opcode].dst0u.x
```

<a id="sym-931863"></a>

## IntelExt_WavePrefixSum

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 338 · function

```
float IntelExt_WavePrefixSum(float value)
```

AST · строки 338–345

```
340 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
341 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEPREFIXOP
342 Записывает в g_IntelExt[opcode].src0f.x значение value
343 Записывает в g_IntelExt[opcode].src1u.x значение INTEL_EXT_WAVEOPS_FSUM
344 Возвращает g_IntelExt[opcode].dst0f.x
```

<a id="sym-931864"></a>

## IntelExt_WavePrefixSum

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 347 · function

```
int IntelExt_WavePrefixSum(int value)
```

AST · строки 347–354

```
349 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
350 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_WAVE_WAVEPREFIXOP
351 Записывает в g_IntelExt[opcode].src0u.x значение value
352 Записывает в g_IntelExt[opcode].src1u.x значение INTEL_EXT_WAVEOPS_SUM
353 Возвращает g_IntelExt[opcode].dst0u.x
```

<a id="sym-931865"></a>

## IntelExt_InterlockedMaxUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 358 · function

```
uint2 IntelExt_InterlockedMaxUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 358–368

```
360 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
361 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
362 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
363 Записывает в g_IntelExt[opcode].src0u.xy значение address
364 Записывает в g_IntelExt[opcode].src1u.xy значение value
365 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_MAX
367 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931866"></a>

## IntelExt_InterlockedMinUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 371 · function

```
uint2 IntelExt_InterlockedMinUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 371–381

```
373 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
374 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
375 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
376 Записывает в g_IntelExt[opcode].src0u.xy значение address
377 Записывает в g_IntelExt[opcode].src1u.xy значение value
378 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_MIN
380 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931867"></a>

## IntelExt_InterlockedAndUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 384 · function

```
uint2 IntelExt_InterlockedAndUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 384–394

```
386 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
387 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
388 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
389 Записывает в g_IntelExt[opcode].src0u.xy значение address
390 Записывает в g_IntelExt[opcode].src1u.xy значение value
391 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_AND
393 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931868"></a>

## IntelExt_InterlockedOrUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 397 · function

```
uint2 IntelExt_InterlockedOrUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 397–407

```
399 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
400 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
401 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
402 Записывает в g_IntelExt[opcode].src0u.xy значение address
403 Записывает в g_IntelExt[opcode].src1u.xy значение value
404 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_OR
406 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931869"></a>

## IntelExt_InterlockedAddUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 410 · function

```
uint2 IntelExt_InterlockedAddUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 410–420

```
412 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
413 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
414 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
415 Записывает в g_IntelExt[opcode].src0u.xy значение address
416 Записывает в g_IntelExt[opcode].src1u.xy значение value
417 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_ADD
419 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931870"></a>

## IntelExt_InterlockedXorUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 423 · function

```
uint2 IntelExt_InterlockedXorUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 423–433

```
425 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
426 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
427 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
428 Записывает в g_IntelExt[opcode].src0u.xy значение address
429 Записывает в g_IntelExt[opcode].src1u.xy значение value
430 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_XOR
432 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931871"></a>

## IntelExt_InterlockedExchangeUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 436 · function

```
uint2 IntelExt_InterlockedExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 436–446

```
438 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
439 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
440 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
441 Записывает в g_IntelExt[opcode].src0u.xy значение address
442 Записывает в g_IntelExt[opcode].src1u.xy значение value
443 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_XCHG
445 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931872"></a>

## IntelExt_InterlockedCompareExchangeUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions.h, строка 449 · function

```
uint2 IntelExt_InterlockedCompareExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 cmp_value,uint2 xchg_value)
```

AST · строки 449–460

```
451 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
452 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
453 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
454 Записывает в g_IntelExt[opcode].src0u.xy значение address
455 Записывает в g_IntelExt[opcode].src1u.xy значение cmp_value
456 Записывает в g_IntelExt[opcode].src1u.zw значение xchg_value
457 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_CMPXCHG
459 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931873"></a>

## IntelExt_Init

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 68 · function

```
void IntelExt_Init()
```

AST · строки 68–72

```
70 Объявляет — uint4 init = { 0x63746e69, 0x6c736c68, 0x6e747865, 0x32313030 };
71 Записывает в g_IntelExt[0].src0u значение init
```

<a id="sym-931874"></a>

## IntelExt_InterlockedMaxUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 77 · function

```
uint2 IntelExt_InterlockedMaxUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 77–87

```
79 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
80 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
81 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
82 Записывает в g_IntelExt[opcode].src0u.xy значение address
83 Записывает в g_IntelExt[opcode].src1u.xy значение value
84 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_MAX
86 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931875"></a>

## IntelExt_InterlockedMinUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 90 · function

```
uint2 IntelExt_InterlockedMinUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 90–100

```
92 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
93 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
94 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
95 Записывает в g_IntelExt[opcode].src0u.xy значение address
96 Записывает в g_IntelExt[opcode].src1u.xy значение value
97 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_MIN
99 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931876"></a>

## IntelExt_InterlockedAndUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 103 · function

```
uint2 IntelExt_InterlockedAndUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 103–113

```
105 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
106 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
107 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
108 Записывает в g_IntelExt[opcode].src0u.xy значение address
109 Записывает в g_IntelExt[opcode].src1u.xy значение value
110 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_AND
112 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931877"></a>

## IntelExt_InterlockedOrUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 116 · function

```
uint2 IntelExt_InterlockedOrUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 116–126

```
118 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
119 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
120 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
121 Записывает в g_IntelExt[opcode].src0u.xy значение address
122 Записывает в g_IntelExt[opcode].src1u.xy значение value
123 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_OR
125 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931878"></a>

## IntelExt_InterlockedAddUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 129 · function

```
uint2 IntelExt_InterlockedAddUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 129–139

```
131 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
132 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
133 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
134 Записывает в g_IntelExt[opcode].src0u.xy значение address
135 Записывает в g_IntelExt[opcode].src1u.xy значение value
136 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_ADD
138 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931879"></a>

## IntelExt_InterlockedXorUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 142 · function

```
uint2 IntelExt_InterlockedXorUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 142–152

```
144 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
145 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
146 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
147 Записывает в g_IntelExt[opcode].src0u.xy значение address
148 Записывает в g_IntelExt[opcode].src1u.xy значение value
149 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_XOR
151 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931880"></a>

## IntelExt_InterlockedExchangeUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 155 · function

```
uint2 IntelExt_InterlockedExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

AST · строки 155–165

```
157 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
158 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
159 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
160 Записывает в g_IntelExt[opcode].src0u.xy значение address
161 Записывает в g_IntelExt[opcode].src1u.xy значение value
162 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_XCHG
164 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931881"></a>

## IntelExt_InterlockedCompareExchangeUint64

Shaders/Shared/ThirdParty/Intel/IntelExtensions12.h, строка 168 · function

```
uint2 IntelExt_InterlockedCompareExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 cmp_value,uint2 xchg_value)
```

AST · строки 168–179

```
170 Объявляет — uint opcode = g_IntelExt.IncrementCounter();
171 Записывает в uav[uint2(opcode, opcode)] значение uint2(0, 0)
172 Записывает в g_IntelExt[opcode].opcode значение INTEL_EXT_UINT64_ATOMIC
173 Записывает в g_IntelExt[opcode].src0u.xy значение address
174 Записывает в g_IntelExt[opcode].src1u.xy значение cmp_value
175 Записывает в g_IntelExt[opcode].src1u.zw значение xchg_value
176 Записывает в g_IntelExt[opcode].src2u.x значение INTEL_EXT_ATOMIC_CMPXCHG
178 Возвращает g_IntelExt[opcode].dst0u.xy
```

<a id="sym-931882"></a>

## NvShfl

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 53 · function

```
int NvShfl(int val,uint srcLane,int width=NV_WARP_SIZE)
```

AST · строки 53–63

```
55 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
56 Записывает в g_NvidiaExt[index].src0u.x значение val
57 Записывает в g_NvidiaExt[index].src0u.y значение srcLane
58 Записывает в g_NvidiaExt[index].src0u.z значение __NvGetShflMaskFromWidth(width)
59 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL
62 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931883"></a>

## NvShfl

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 65 · function

```
int2 NvShfl(int2 val,uint srcLane,int width=NV_WARP_SIZE)
```

AST · строки 65–70

```
67 Объявляет — int x = NvShfl(val.x, srcLane, width);
68 Объявляет — int y = NvShfl(val.y, srcLane, width);
69 Возвращает int2(x, y)
```

<a id="sym-931884"></a>

## NvShfl

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 72 · function

```
int4 NvShfl(int4 val,uint srcLane,int width=NV_WARP_SIZE)
```

AST · строки 72–79

```
74 Объявляет — int x = NvShfl(val.x, srcLane, width);
75 Объявляет — int y = NvShfl(val.y, srcLane, width);
76 Объявляет — int z = NvShfl(val.z, srcLane, width);
77 Объявляет — int w = NvShfl(val.w, srcLane, width);
78 Возвращает int4(x, y, z, w)
```

<a id="sym-931885"></a>

## NvShflUp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 84 · function

```
int NvShflUp(int val,uint delta,int width=NV_WARP_SIZE)
```

AST · строки 84–92

```
86 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
87 Записывает в g_NvidiaExt[index].src0u.x значение val
88 Записывает в g_NvidiaExt[index].src0u.y значение delta
89 Записывает в g_NvidiaExt[index].src0u.z значение (NV_WARP_SIZE - width) << 8
90 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_UP
91 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931886"></a>

## NvShflDown

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 97 · function

```
int NvShflDown(int val,uint delta,int width=NV_WARP_SIZE)
```

AST · строки 97–105

```
99 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
100 Записывает в g_NvidiaExt[index].src0u.x значение val
101 Записывает в g_NvidiaExt[index].src0u.y значение delta
102 Записывает в g_NvidiaExt[index].src0u.z значение __NvGetShflMaskFromWidth(width)
103 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_DOWN
104 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931887"></a>

## NvShflXor

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 110 · function

```
int NvShflXor(int val,uint laneMask,int width=NV_WARP_SIZE)
```

AST · строки 110–118

```
112 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
113 Записывает в g_NvidiaExt[index].src0u.x значение val
114 Записывает в g_NvidiaExt[index].src0u.y значение laneMask
115 Записывает в g_NvidiaExt[index].src0u.z значение __NvGetShflMaskFromWidth(width)
116 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_XOR
117 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931888"></a>

## NvAny

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 126 · function

```
uint NvAny(int predicate)
```

AST · строки 126–132

```
128 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
129 Записывает в g_NvidiaExt[index].src0u.x значение predicate
130 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_VOTE_ANY
131 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931889"></a>

## NvAll

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 135 · function

```
uint NvAll(int predicate)
```

AST · строки 135–141

```
137 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
138 Записывает в g_NvidiaExt[index].src0u.x значение predicate
139 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_VOTE_ALL
140 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931890"></a>

## NvBallot

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 144 · function

```
uint NvBallot(int predicate)
```

AST · строки 144–150

```
146 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
147 Записывает в g_NvidiaExt[index].src0u.x значение predicate
148 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_VOTE_BALLOT
149 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931891"></a>

## NvGetLaneId

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 158 · function

```
int NvGetLaneId()
```

AST · строки 158–163

```
160 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
161 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_GET_LANE_ID
162 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931892"></a>

## NvGetSpecial

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 166 · function

```
uint NvGetSpecial(uint subOpCode)
```

Возвращает результат __NvGetSpecial с аргументами subOpCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает __NvGetSpecial(subOpCode)
```

<a id="sym-931893"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 180 · function

```
uint NvInterlockedAddFp16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931894"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 185 · function

```
uint NvInterlockedMinFp16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931895"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 190 · function

```
uint NvInterlockedMaxFp16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931896"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 197 · function

```
uint NvInterlockedAddFp16x2(RWByteAddressBuffer uav,uint byteAddress,float2 val)
```

AST · строки 197–200

```
199 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931897"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 202 · function

```
uint NvInterlockedMinFp16x2(RWByteAddressBuffer uav,uint byteAddress,float2 val)
```

AST · строки 202–205

```
204 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931898"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 207 · function

```
uint NvInterlockedMaxFp16x2(RWByteAddressBuffer uav,uint byteAddress,float2 val)
```

AST · строки 207–210

```
209 Возвращает __NvAtomicOpFP16x2(uav, byteAddress, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931899"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 221 · function

```
uint NvInterlockedAddFp16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931900"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 226 · function

```
uint NvInterlockedMinFp16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931901"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 231 · function

```
uint NvInterlockedMaxFp16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931902"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 236 · function

```
uint NvInterlockedAddFp16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931903"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 241 · function

```
uint NvInterlockedMinFp16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931904"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 246 · function

```
uint NvInterlockedMaxFp16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931905"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 251 · function

```
uint NvInterlockedAddFp16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931906"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 256 · function

```
uint NvInterlockedMinFp16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931907"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 261 · function

```
uint NvInterlockedMaxFp16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931908"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 268 · function

```
uint NvInterlockedAddFp16x2(RWTexture1D<float2> uav,uint address,float2 val)
```

AST · строки 268–271

```
270 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931909"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 273 · function

```
uint NvInterlockedMinFp16x2(RWTexture1D<float2> uav,uint address,float2 val)
```

AST · строки 273–276

```
275 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931910"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 278 · function

```
uint NvInterlockedMaxFp16x2(RWTexture1D<float2> uav,uint address,float2 val)
```

AST · строки 278–281

```
280 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931911"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 283 · function

```
uint NvInterlockedAddFp16x2(RWTexture2D<float2> uav,uint2 address,float2 val)
```

AST · строки 283–286

```
285 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931912"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 288 · function

```
uint NvInterlockedMinFp16x2(RWTexture2D<float2> uav,uint2 address,float2 val)
```

AST · строки 288–291

```
290 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931913"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 293 · function

```
uint NvInterlockedMaxFp16x2(RWTexture2D<float2> uav,uint2 address,float2 val)
```

AST · строки 293–296

```
295 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931914"></a>

## NvInterlockedAddFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 298 · function

```
uint NvInterlockedAddFp16x2(RWTexture3D<float2> uav,uint3 address,float2 val)
```

AST · строки 298–301

```
300 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931915"></a>

## NvInterlockedMinFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 303 · function

```
uint NvInterlockedMinFp16x2(RWTexture3D<float2> uav,uint3 address,float2 val)
```

AST · строки 303–306

```
305 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931916"></a>

## NvInterlockedMaxFp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 308 · function

```
uint NvInterlockedMaxFp16x2(RWTexture3D<float2> uav,uint3 address,float2 val)
```

AST · строки 308–311

```
310 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x2Tofp16x2(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931917"></a>

## NvInterlockedAddFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 323 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931918"></a>

## NvInterlockedMinFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 328 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931919"></a>

## NvInterlockedMaxFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 333 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931920"></a>

## NvInterlockedAddFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 338 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931921"></a>

## NvInterlockedMinFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 343 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931922"></a>

## NvInterlockedMaxFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 348 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931923"></a>

## NvInterlockedAddFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 353 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_ADD)
```

<a id="sym-931924"></a>

## NvInterlockedMinFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 358 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MIN)
```

<a id="sym-931925"></a>

## NvInterlockedMaxFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 363 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val)
```

Возвращает результат __NvAtomicOpFP16x2 с аргументами uav, address, fp16x2Val, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает __NvAtomicOpFP16x2(uav, address, fp16x2Val, NV_EXTN_ATOM_MAX)
```

<a id="sym-931926"></a>

## NvInterlockedAddFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 369 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture1D<float4> uav,uint address,float4 val)
```

AST · строки 369–372

```
371 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931927"></a>

## NvInterlockedMinFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 374 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture1D<float4> uav,uint address,float4 val)
```

AST · строки 374–377

```
376 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931928"></a>

## NvInterlockedMaxFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 379 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture1D<float4> uav,uint address,float4 val)
```

AST · строки 379–382

```
381 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931929"></a>

## NvInterlockedAddFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 384 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture2D<float4> uav,uint2 address,float4 val)
```

AST · строки 384–387

```
386 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931930"></a>

## NvInterlockedMinFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 389 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture2D<float4> uav,uint2 address,float4 val)
```

AST · строки 389–392

```
391 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931931"></a>

## NvInterlockedMaxFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 394 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture2D<float4> uav,uint2 address,float4 val)
```

AST · строки 394–397

```
396 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931932"></a>

## NvInterlockedAddFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 399 · function

```
uint2 NvInterlockedAddFp16x4(RWTexture3D<float4> uav,uint3 address,float4 val)
```

AST · строки 399–402

```
401 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_ADD)
```

<a id="sym-931933"></a>

## NvInterlockedMinFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 404 · function

```
uint2 NvInterlockedMinFp16x4(RWTexture3D<float4> uav,uint3 address,float4 val)
```

AST · строки 404–407

```
406 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MIN)
```

<a id="sym-931934"></a>

## NvInterlockedMaxFp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 409 · function

```
uint2 NvInterlockedMaxFp16x4(RWTexture3D<float4> uav,uint3 address,float4 val)
```

AST · строки 409–412

```
411 Возвращает __NvAtomicOpFP16x2(uav, address, __fp32x4Tofp16x4(val), NV_EXTN_ATOM_MAX)
```

<a id="sym-931935"></a>

## NvInterlockedAddFp32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 423 · function

```
float NvInterlockedAddFp32(RWByteAddressBuffer uav,uint byteAddress,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, byteAddress, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает __NvAtomicAddFP32(uav, byteAddress, val)
```

<a id="sym-931936"></a>

## NvInterlockedAddFp32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 435 · function

```
float NvInterlockedAddFp32(RWTexture1D<float> uav,uint address,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает __NvAtomicAddFP32(uav, address, val)
```

<a id="sym-931937"></a>

## NvInterlockedAddFp32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 440 · function

```
float NvInterlockedAddFp32(RWTexture2D<float> uav,uint2 address,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает __NvAtomicAddFP32(uav, address, val)
```

<a id="sym-931938"></a>

## NvInterlockedAddFp32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 445 · function

```
float NvInterlockedAddFp32(RWTexture3D<float> uav,uint3 address,float val)
```

Возвращает результат __NvAtomicAddFP32 с аргументами uav, address, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает __NvAtomicAddFP32(uav, address, val)
```

<a id="sym-931939"></a>

## NvInterlockedAddUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 460 · function

```
uint2 NvInterlockedAddUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-931940"></a>

## NvInterlockedMaxUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 465 · function

```
uint2 NvInterlockedMaxUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-931941"></a>

## NvInterlockedMinUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 470 · function

```
uint2 NvInterlockedMinUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-931942"></a>

## NvInterlockedAndUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 475 · function

```
uint2 NvInterlockedAndUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_AND)
```

<a id="sym-931943"></a>

## NvInterlockedOrUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 480 · function

```
uint2 NvInterlockedOrUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_OR)
```

<a id="sym-931944"></a>

## NvInterlockedXorUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 485 · function

```
uint2 NvInterlockedXorUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-931945"></a>

## NvInterlockedCompareExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 490 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, byteAddress, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает __NvAtomicCompareExchangeUINT64(uav, byteAddress, compare_value, value)
```

<a id="sym-931946"></a>

## NvInterlockedExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 495 · function

```
uint2 NvInterlockedExchangeUint64(RWByteAddressBuffer uav,uint byteAddress,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, byteAddress, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает __NvAtomicOpUINT64(uav, byteAddress, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-931947"></a>

## NvInterlockedAddUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 507 · function

```
uint2 NvInterlockedAddUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-931948"></a>

## NvInterlockedMaxUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 512 · function

```
uint2 NvInterlockedMaxUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-931949"></a>

## NvInterlockedMinUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 517 · function

```
uint2 NvInterlockedMinUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-931950"></a>

## NvInterlockedAndUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 522 · function

```
uint2 NvInterlockedAndUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_AND)
```

<a id="sym-931951"></a>

## NvInterlockedOrUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 527 · function

```
uint2 NvInterlockedOrUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_OR)
```

<a id="sym-931952"></a>

## NvInterlockedXorUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 532 · function

```
uint2 NvInterlockedXorUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-931953"></a>

## NvInterlockedCompareExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 537 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWTexture1D<uint2> uav,uint address,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, address, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает __NvAtomicCompareExchangeUINT64(uav, address, compare_value, value)
```

<a id="sym-931954"></a>

## NvInterlockedExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 542 · function

```
uint2 NvInterlockedExchangeUint64(RWTexture1D<uint2> uav,uint address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-931955"></a>

## NvInterlockedAddUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 547 · function

```
uint2 NvInterlockedAddUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-931956"></a>

## NvInterlockedMaxUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 552 · function

```
uint2 NvInterlockedMaxUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-931957"></a>

## NvInterlockedMinUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 557 · function

```
uint2 NvInterlockedMinUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-931958"></a>

## NvInterlockedAndUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 562 · function

```
uint2 NvInterlockedAndUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_AND)
```

<a id="sym-931959"></a>

## NvInterlockedOrUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 567 · function

```
uint2 NvInterlockedOrUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_OR)
```

<a id="sym-931960"></a>

## NvInterlockedXorUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 572 · function

```
uint2 NvInterlockedXorUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-931961"></a>

## NvInterlockedCompareExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 577 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, address, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает __NvAtomicCompareExchangeUINT64(uav, address, compare_value, value)
```

<a id="sym-931962"></a>

## NvInterlockedExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 582 · function

```
uint2 NvInterlockedExchangeUint64(RWTexture2D<uint2> uav,uint2 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-931963"></a>

## NvInterlockedAddUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 587 · function

```
uint2 NvInterlockedAddUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_ADD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_ADD)
```

<a id="sym-931964"></a>

## NvInterlockedMaxUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 592 · function

```
uint2 NvInterlockedMaxUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MAX)
```

<a id="sym-931965"></a>

## NvInterlockedMinUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 597 · function

```
uint2 NvInterlockedMinUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_MIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_MIN)
```

<a id="sym-931966"></a>

## NvInterlockedAndUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 602 · function

```
uint2 NvInterlockedAndUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_AND. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_AND)
```

<a id="sym-931967"></a>

## NvInterlockedOrUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 607 · function

```
uint2 NvInterlockedOrUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_OR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_OR)
```

<a id="sym-931968"></a>

## NvInterlockedXorUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 612 · function

```
uint2 NvInterlockedXorUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_XOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_XOR)
```

<a id="sym-931969"></a>

## NvInterlockedCompareExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 617 · function

```
uint2 NvInterlockedCompareExchangeUint64(RWTexture3D<uint2> uav,uint3 address,uint2 compare_value,uint2 value)
```

Возвращает результат __NvAtomicCompareExchangeUINT64 с аргументами uav, address, compare_value, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает __NvAtomicCompareExchangeUINT64(uav, address, compare_value, value)
```

<a id="sym-931970"></a>

## NvInterlockedExchangeUint64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 622 · function

```
uint2 NvInterlockedExchangeUint64(RWTexture3D<uint2> uav,uint3 address,uint2 value)
```

Возвращает результат __NvAtomicOpUINT64 с аргументами uav, address, value, NV_EXTN_ATOM_SWAP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает __NvAtomicOpUINT64(uav, address, value, NV_EXTN_ATOM_SWAP)
```

<a id="sym-931971"></a>

## NvGetShadingRate

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 632 · function

```
uint3 NvGetShadingRate()
```

AST · строки 632–642

```
634 Объявляет — uint3 shadingRate = (uint3)0;
635 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
636 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_GET_SHADING_RATE
637 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 3
638 Записывает в shadingRate.x значение g_NvidiaExt.IncrementCounter()
639 Записывает в shadingRate.y значение g_NvidiaExt.IncrementCounter()
640 Записывает в shadingRate.z значение g_NvidiaExt.IncrementCounter()
641 Возвращает shadingRate
```

<a id="sym-931972"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 644 · function

```
float NvEvaluateAttributeAtSampleForVPRS(float attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 644–655

```
646 Объявляет — float value = (float)0;
647 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
648 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
649 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
650 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
651 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
652 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
653 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
654 Возвращает value
```

<a id="sym-931973"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 657 · function

```
float2 NvEvaluateAttributeAtSampleForVPRS(float2 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 657–669

```
659 Объявляет — float2 value = (float2)0;
660 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
661 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
662 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
663 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
664 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
665 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
666 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
667 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
668 Возвращает value
```

<a id="sym-931974"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 671 · function

```
float3 NvEvaluateAttributeAtSampleForVPRS(float3 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 671–684

```
673 Объявляет — float3 value = (float3)0;
674 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
675 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
676 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
677 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
678 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
679 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
680 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
681 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
682 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
683 Возвращает value
```

<a id="sym-931975"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 686 · function

```
float4 NvEvaluateAttributeAtSampleForVPRS(float4 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 686–700

```
688 Объявляет — float4 value = (float4)0;
689 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
690 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
691 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
692 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
693 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
694 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
695 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
696 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
697 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
698 Записывает в value.w значение asfloat(g_NvidiaExt.IncrementCounter())
699 Возвращает value
```

<a id="sym-931976"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 702 · function

```
int NvEvaluateAttributeAtSampleForVPRS(int attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 702–713

```
704 Объявляет — int value = (int)0;
705 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
706 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
707 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
708 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
709 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
710 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
711 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
712 Возвращает value
```

<a id="sym-931977"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 715 · function

```
int2 NvEvaluateAttributeAtSampleForVPRS(int2 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 715–727

```
717 Объявляет — int2 value = (int2)0;
718 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
719 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
720 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
721 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
722 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
723 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
724 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
725 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
726 Возвращает value
```

<a id="sym-931978"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 729 · function

```
int3 NvEvaluateAttributeAtSampleForVPRS(int3 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 729–742

```
731 Объявляет — int3 value = (int3)0;
732 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
733 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
734 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
735 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
736 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
737 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
738 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
739 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
740 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
741 Возвращает value
```

<a id="sym-931979"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 744 · function

```
int4 NvEvaluateAttributeAtSampleForVPRS(int4 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 744–758

```
746 Объявляет — int4 value = (int4)0;
747 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
748 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
749 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
750 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
751 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
752 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
753 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
754 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
755 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
756 Записывает в value.w значение asint(g_NvidiaExt.IncrementCounter())
757 Возвращает value
```

<a id="sym-931980"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 760 · function

```
uint NvEvaluateAttributeAtSampleForVPRS(uint attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 760–771

```
762 Объявляет — uint value = (uint)0;
763 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
764 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
765 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
766 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
767 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
768 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
769 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
770 Возвращает value
```

<a id="sym-931981"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 773 · function

```
uint2 NvEvaluateAttributeAtSampleForVPRS(uint2 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 773–785

```
775 Объявляет — uint2 value = (uint2)0;
776 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
777 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
778 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
779 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
780 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
781 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
782 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
783 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
784 Возвращает value
```

<a id="sym-931982"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 787 · function

```
uint3 NvEvaluateAttributeAtSampleForVPRS(uint3 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 787–800

```
789 Объявляет — uint3 value = (uint3)0;
790 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
791 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
792 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
793 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
794 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
795 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
796 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
797 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
798 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
799 Возвращает value
```

<a id="sym-931983"></a>

## NvEvaluateAttributeAtSampleForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 802 · function

```
uint4 NvEvaluateAttributeAtSampleForVPRS(uint4 attrib,uint sampleIndex,int2 pixelOffset)
```

AST · строки 802–816

```
804 Объявляет — uint4 value = (uint4)0;
805 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
806 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_AT_SAMPLE
807 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
808 Записывает в g_NvidiaExt[ext].src1u.x значение sampleIndex
809 Записывает в g_NvidiaExt[ext].src2u.xy значение pixelOffset
810 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
811 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
812 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
813 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
814 Записывает в value.w значение asuint(g_NvidiaExt.IncrementCounter())
815 Возвращает value
```

<a id="sym-931984"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 819 · function

```
float NvEvaluateAttributeSnappedForVPRS(float attrib,uint2 offset)
```

AST · строки 819–829

```
821 Объявляет — float value = (float)0;
822 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
823 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
824 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
825 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
826 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
827 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
828 Возвращает value
```

<a id="sym-931985"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 831 · function

```
float2 NvEvaluateAttributeSnappedForVPRS(float2 attrib,uint2 offset)
```

AST · строки 831–842

```
833 Объявляет — float2 value = (float2)0;
834 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
835 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
836 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
837 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
838 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
839 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
840 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
841 Возвращает value
```

<a id="sym-931986"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 844 · function

```
float3 NvEvaluateAttributeSnappedForVPRS(float3 attrib,uint2 offset)
```

AST · строки 844–856

```
846 Объявляет — float3 value = (float3)0;
847 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
848 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
849 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
850 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
851 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
852 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
853 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
854 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
855 Возвращает value
```

<a id="sym-931987"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 858 · function

```
float4 NvEvaluateAttributeSnappedForVPRS(float4 attrib,uint2 offset)
```

AST · строки 858–871

```
860 Объявляет — float4 value = (float4)0;
861 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
862 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
863 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
864 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
865 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
866 Записывает в value.x значение asfloat(g_NvidiaExt.IncrementCounter())
867 Записывает в value.y значение asfloat(g_NvidiaExt.IncrementCounter())
868 Записывает в value.z значение asfloat(g_NvidiaExt.IncrementCounter())
869 Записывает в value.w значение asfloat(g_NvidiaExt.IncrementCounter())
870 Возвращает value
```

<a id="sym-931988"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 873 · function

```
int NvEvaluateAttributeSnappedForVPRS(int attrib,uint2 offset)
```

AST · строки 873–883

```
875 Объявляет — int value = (int)0;
876 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
877 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
878 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
879 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
880 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
881 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
882 Возвращает value
```

<a id="sym-931989"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 885 · function

```
int2 NvEvaluateAttributeSnappedForVPRS(int2 attrib,uint2 offset)
```

AST · строки 885–896

```
887 Объявляет — int2 value = (int2)0;
888 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
889 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
890 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
891 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
892 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
893 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
894 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
895 Возвращает value
```

<a id="sym-931990"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 898 · function

```
int3 NvEvaluateAttributeSnappedForVPRS(int3 attrib,uint2 offset)
```

AST · строки 898–910

```
900 Объявляет — int3 value = (int3)0;
901 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
902 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
903 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
904 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
905 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
906 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
907 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
908 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
909 Возвращает value
```

<a id="sym-931991"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 912 · function

```
int4 NvEvaluateAttributeSnappedForVPRS(int4 attrib,uint2 offset)
```

AST · строки 912–925

```
914 Объявляет — int4 value = (int4)0;
915 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
916 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
917 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
918 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
919 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
920 Записывает в value.x значение asint(g_NvidiaExt.IncrementCounter())
921 Записывает в value.y значение asint(g_NvidiaExt.IncrementCounter())
922 Записывает в value.z значение asint(g_NvidiaExt.IncrementCounter())
923 Записывает в value.w значение asint(g_NvidiaExt.IncrementCounter())
924 Возвращает value
```

<a id="sym-931992"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 927 · function

```
uint NvEvaluateAttributeSnappedForVPRS(uint attrib,uint2 offset)
```

AST · строки 927–937

```
929 Объявляет — uint value = (uint)0;
930 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
931 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
932 Записывает в g_NvidiaExt[ext].src0u.x значение asuint(attrib.x)
933 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
934 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 1
935 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
936 Возвращает value
```

<a id="sym-931993"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 939 · function

```
uint2 NvEvaluateAttributeSnappedForVPRS(uint2 attrib,uint2 offset)
```

AST · строки 939–950

```
941 Объявляет — uint2 value = (uint2)0;
942 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
943 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
944 Записывает в g_NvidiaExt[ext].src0u.xy значение asuint(attrib.xy)
945 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
946 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 2
947 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
948 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
949 Возвращает value
```

<a id="sym-931994"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 952 · function

```
uint3 NvEvaluateAttributeSnappedForVPRS(uint3 attrib,uint2 offset)
```

AST · строки 952–964

```
954 Объявляет — uint3 value = (uint3)0;
955 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
956 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
957 Записывает в g_NvidiaExt[ext].src0u.xyz значение asuint(attrib.xyz)
958 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
959 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 3
960 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
961 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
962 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
963 Возвращает value
```

<a id="sym-931995"></a>

## NvEvaluateAttributeSnappedForVPRS

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 966 · function

```
uint4 NvEvaluateAttributeSnappedForVPRS(uint4 attrib,uint2 offset)
```

AST · строки 966–979

```
968 Объявляет — uint4 value = (uint4)0;
969 Объявляет — uint ext = g_NvidiaExt.IncrementCounter();
970 Записывает в g_NvidiaExt[ext].opcode значение NV_EXTN_OP_VPRS_EVAL_ATTRIB_SNAPPED
971 Записывает в g_NvidiaExt[ext].src0u.xyzw значение asuint(attrib.xyzw)
972 Записывает в g_NvidiaExt[ext].src1u.xy значение offset
973 Записывает в g_NvidiaExt[ext].numOutputsForIncCounter значение 4
974 Записывает в value.x значение asuint(g_NvidiaExt.IncrementCounter())
975 Записывает в value.y значение asuint(g_NvidiaExt.IncrementCounter())
976 Записывает в value.z значение asuint(g_NvidiaExt.IncrementCounter())
977 Записывает в value.w значение asuint(g_NvidiaExt.IncrementCounter())
978 Возвращает value
```

<a id="sym-931996"></a>

## NvWaveMatch

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 982 · function

```
uint NvWaveMatch(uint value)
```

AST · строки 982–990

```
984 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
985 Записывает в g_NvidiaExt[index].src0u.x значение value
986 Записывает в g_NvidiaExt[index].src1u.x значение 1
987 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
989 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931997"></a>

## NvWaveMatch

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 992 · function

```
uint NvWaveMatch(uint2 value)
```

AST · строки 992–1000

```
994 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
995 Записывает в g_NvidiaExt[index].src0u.xy значение value.xy
996 Записывает в g_NvidiaExt[index].src1u.x значение 2
997 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
999 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931998"></a>

## NvWaveMatch

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1002 · function

```
uint NvWaveMatch(uint4 value)
```

AST · строки 1002–1010

```
1004 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1005 Записывает в g_NvidiaExt[index].src0u значение value
1006 Записывает в g_NvidiaExt[index].src1u.x значение 4
1007 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1009 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-931999"></a>

## NvWaveMatch

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1012 · function

```
uint NvWaveMatch(float value)
```

AST · строки 1012–1020

```
1014 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1015 Записывает в g_NvidiaExt[index].src0u.x значение asuint(value)
1016 Записывает в g_NvidiaExt[index].src1u.x значение 1
1017 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1019 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932000"></a>

## NvWaveMatch

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1022 · function

```
uint NvWaveMatch(float2 value)
```

AST · строки 1022–1030

```
1024 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1025 Записывает в g_NvidiaExt[index].src0u.xy значение asuint(value)
1026 Записывает в g_NvidiaExt[index].src1u.x значение 2
1027 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1029 Возвращает g_NvidiaExt.IncrementCounter()
```

