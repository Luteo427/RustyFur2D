# Записи 1417001–1418000

[По модулям](README.md) · [Предыдущий том](symbols-1417.md) · [Следующий том](symbols-1419.md)

<a id="sym-1417001"></a>

## Chaos::TParticlePropertyBuffer::ClearEntryAndFuture

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 804 · function

```
void Chaos::TParticlePropertyBuffer::ClearEntryAndFuture(const FFrameAndPhase FrameAndPhase)
```

AST · строки 804–819

```
807 Цикл с условием — while (NumValid)
809   Объявляет — const int32 PotentialNext = Next - 1 >= 0 ? Next - 1 : Buffer.Num() - 1;
811   Если (Buffer[PotentialNext].FrameAndPhase < FrameAndPhase)
813     Выходит из ближайшего цикла или switch — break;
816   Записывает в Next значение PotentialNext
817   Операция — --NumValid
```

<a id="sym-1417002"></a>

## Chaos::TParticlePropertyBuffer::ExtractBufferState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 821 · function

```
void Chaos::TParticlePropertyBuffer::ExtractBufferState(int32 & ValidCount,int32 & NextIterator) const
```

AST · строки 821–825

```
823 Записывает в ValidCount значение NumValid
824 Записывает в NextIterator значение Next
```

<a id="sym-1417003"></a>

## Chaos::TParticlePropertyBuffer::RestoreBufferState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 827 · function

```
void Chaos::TParticlePropertyBuffer::RestoreBufferState(const int32 & ValidCount,const int32 & NextIterator)
```

AST · строки 827–831

```
829 Записывает в NumValid значение ValidCount
830 Записывает в Next значение NextIterator
```

<a id="sym-1417004"></a>

## Chaos::TParticlePropertyBuffer::IsClean

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 833 · function

```
bool Chaos::TParticlePropertyBuffer::IsClean(const FFrameAndPhase FrameAndPhase) const
```

AST · строки 833–836

```
835 Возвращает FindIdx(FrameAndPhase) == INDEX_NONE
```

<a id="sym-1417005"></a>

## Chaos::TParticlePropertyBuffer::IsInSync

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 839 · function

```
bool Chaos::TParticlePropertyBuffer::IsInSync(const THandle & Handle,const FFrameAndPhase FrameAndPhase,const FDirtyPropertiesPool & Pool) const
```

AST · строки 839–849

```
841 Если (const T* Val = Read(FrameAndPhase, Pool))
843   Объявляет — T HeadVal;
844   Вызывает CopyDataFromObject(HeadVal, Handle)
845   Возвращает Val->IsNearlyEqual(HeadVal, ResimulationCVars::DesyncLeniencyValue)
848 Возвращает NoEntryInSync<THandle, T, bNoEntryIsHead>::Helper(Handle)
```

<a id="sym-1417006"></a>

## Chaos::TParticlePropertyBuffer::Insert

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 851 · function

```
T & Chaos::TParticlePropertyBuffer::Insert(const FFrameAndPhase FrameAndPhase,FDirtyPropertiesPool & Manager)
```

Границы Ctags · строки 851–909

```
853 Объявляет — T* Result = nullptr;
855 Объявляет — int32 FrameIndex = FindIdx(FrameAndPhase);
856 Если (FrameIndex != INDEX_NONE)
858   Записывает в Result значение &GetPool(Manager).GetElement(Buffer[FrameIndex].Ref)
860 Иначе
862   Объявляет — FPropertyIdx ElementRef;
863   Если (Next >= Buffer.Num())
865     Вызывает GetPool(Manager).AddElement(ElementRef)
866     Вызывает Buffer.Add({ ElementRef, FrameAndPhase })
868   Иначе
870     Записывает в ElementRef значение Buffer[Next].Ref
872   Записывает в Result значение &GetPool(Manager).GetElement(ElementRef)
874   Объявляет — int32 PrevFrame = Next;
875   Объявляет — int32 NextFrame = PrevFrame;
876   Цикл — for (int32 Count = 0; Count < NumValid; ++Count)
878     Записывает в NextFrame значение PrevFrame
880     Операция — --PrevFrame
881     Если (PrevFrame < 0)
881       Записывает в PrevFrame значение Buffer.Num() - 1
883     Объявляет — const FPropertyInterval& PrevInterval = Buffer[PrevFrame];
884     Если (PrevInterval.FrameAndPhase < FrameAndPhase)
886       Записывает в Buffer[NextFrame].FrameAndPhase значение FrameAndPhase
887       Записывает в Buffer[NextFrame].Ref значение ElementRef
888       Выходит из ближайшего цикла или switch — break;
890     Иначе
892       Записывает в Buffer[NextFrame] значение Buffer[PrevFrame]
894       Если (Count == NumValid - 1)
897         Записывает в Buffer[PrevFrame].FrameAndPhase значение FrameAndPhase
898         Записывает в Buffer[PrevFrame].Ref значение ElementRef
903   Операция — ++Next
904   Если (Next == Capacity)
904     Записывает в Next значение 0
906   Записывает в NumValid значение FMath::Min(++NumValid, Capacity)
908 Возвращает *Result
```

<a id="sym-1417007"></a>

## Chaos::TParticlePropertyBuffer::FindIdx

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 913 · function

```
const int32 Chaos::TParticlePropertyBuffer::FindIdx(const FFrameAndPhase FrameAndPhase) const
```

AST · строки 913–946

```
915 Объявляет — int32 Cur = Next;
916 Объявляет — int32 Result = INDEX_NONE;
917 Цикл — for (int32 Count = 0; Count < NumValid; ++Count)
919   Операция — --Cur
920   Если (Cur < 0)
920     Записывает в Cur значение Buffer.Num() - 1
922   Объявляет — const FPropertyInterval& Interval = Buffer[Cur];
924   Если (Interval.FrameAndPhase < FrameAndPhase)
927     Выходит из ближайшего цикла или switch — break;
929   Иначе
931     Записывает в Result значение Cur
935 Если (bNoEntryIsHead || Result == INDEX_NONE)
938   Возвращает Result
940 Иначе
944   Возвращает Buffer[Result].FrameAndPhase == FrameAndPhase ? Result : INDEX_NONE
```

<a id="sym-1417008"></a>

## Chaos::TParticlePropertyBuffer::GetPool

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 948 · function

```
TPropertyPool<T> & Chaos::TParticlePropertyBuffer::GetPool(FDirtyPropertiesPool & Manager)
```

Границы Ctags · строки 948–948

```
948 Возвращает Manager.GetPool<T, PropName>()
```

<a id="sym-1417009"></a>

## Chaos::TParticlePropertyBuffer::GetPool

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 949 · function

```
const TPropertyPool<T> & Chaos::TParticlePropertyBuffer::GetPool(const FDirtyPropertiesPool & Manager) const
```

Границы Ctags · строки 949–949

```
949 Возвращает Manager.GetPool<T, PropName>()
```

<a id="sym-1417010"></a>

## Chaos::TParticlePropertyBuffer::WriteAccessImp

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 956 · function

```
T * Chaos::TParticlePropertyBuffer::WriteAccessImp(const FFrameAndPhase FrameAndPhase,FDirtyPropertiesPool & Manager)
```

AST · строки 956–1004

```
958 Если (NumValid)
960   Объявляет — const int32 Prev = Next == 0 ? Buffer.Num() - 1 : Next - 1;
961   Объявляет — const FFrameAndPhase& LatestFrameAndPhase = Buffer[Prev].FrameAndPhase;
962   Если (bEnsureMonotonic)
965     Вызывает ensureMsgf(LatestFrameAndPhase < FrameAndPhase, TEXT("WriteAccessImp<bEnsureMonotonic = true> trying to write to already written FrameAndPhase: %d/%d >= %d/%d"), LatestFrameAndPhase.Frame, LatestFrameAndPhase.Phase, FrameAndPhase.Frame, FrameAndPhase.Phase)
967   Иначе
970     Вызывает ensureMsgf(LatestFrameAndPhase <= FrameAndPhase, TEXT("WriteAccessImp<bEnsureMonotonic = false> trying to write to already written FrameAndPhase: %d/%d > %d/%d"), LatestFrameAndPhase.Frame, LatestFrameAndPhase.Phase, FrameAndPhase.Frame, FrameAndPhase.Phase)
971     Если (LatestFrameAndPhase == FrameAndPhase)
974       Возвращает nullptr
978   Вызывает ValidateOrder()
981 Объявляет — T* Result;
983 Если (Next < Buffer.Num())
986   Объявляет — FPropertyInterval& Interval = Buffer[Next];
987   Записывает в Interval.FrameAndPhase значение FrameAndPhase
988   Записывает в Result значение &GetPool(Manager).GetElement(Interval.Ref)
990 Иначе
993   Объявляет — FPropertyIdx NewIdx;
994   Записывает в Result значение &GetPool(Manager).AddElement(NewIdx)
995   Вызывает Buffer.Add({NewIdx, FrameAndPhase })
998 Операция — ++Next
999 Если (Next == Capacity)
999   Записывает в Next значение 0
1001 Записывает в NumValid значение FMath::Min(++NumValid, Capacity)
1003 Возвращает Result
```

<a id="sym-1417011"></a>

## Chaos::TParticlePropertyBuffer::ValidateOrder

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1006 · function

```
void Chaos::TParticlePropertyBuffer::ValidateOrder()
```

AST · строки 1006–1026

```
1008 Ветка препроцессора — #if VALIDATE_REWIND_DATA
1009   Объявляет — int32 Val = Next;
1010   Объявляет — FFrameAndPhase PrevVal;
1011   Цикл — for (int32 Count = 0; Count < NumValid; ++Count)
1013     Операция — --Val
1014     Если (Val < 0)
1014       Записывает в Val значение Buffer.Num() - 1
1015     Если (Count == 0)
1017       Записывает в PrevVal значение Buffer[Val].FrameAndPhase
1019     Иначе
1021       Вызывает ensureMsgf(Buffer[Val].FrameAndPhase < PrevVal, TEXT("ValidateOrder Idx: %d TailFrame: %d/%d, HeadFrame: %d/%d"), Val, Buffer[Val].FrameAndPhase.Frame, Buffer[Val].FrameAndPhase.Phase, PrevVal.Frame, PrevVal.Phase)
1022       Записывает в PrevVal значение Buffer[Val].FrameAndPhase
```

<a id="sym-1417012"></a>

## Chaos::FDirtyPropData::FDirtyPropData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1046 · function

```
Chaos::FDirtyPropData::FDirtyPropData(FDirtyPropertiesManager * InManager,int32 InDataIdx)
```

AST · строки 1046–1047

```
1047 Инициализирует — : Ptr(InManager), DataIdx(InDataIdx)
1047 Пустое тело функции.
```

<a id="sym-1417013"></a>

## Chaos::FConstDirtyPropData::FConstDirtyPropData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1055 · function

```
Chaos::FConstDirtyPropData::FConstDirtyPropData(const FDirtyPropertiesManager * InManager,int32 InDataIdx)
```

AST · строки 1055–1056

```
1056 Инициализирует — : Ptr(InManager), DataIdx(InDataIdx)
1056 Пустое тело функции.
```

<a id="sym-1417014"></a>

## Chaos::TPerShapeDataStateProperty::Read

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1066 · function

```
const T & Chaos::TPerShapeDataStateProperty::Read() const
```

Границы Ctags · строки 1066–1070

```
1068 Вызывает check(bSet)
1069 Возвращает Val
```

<a id="sym-1417015"></a>

## Chaos::TPerShapeDataStateProperty::Write

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1072 · function

```
void Chaos::TPerShapeDataStateProperty::Write(const T & InVal)
```

AST · строки 1072–1076

```
1074 Записывает в bSet значение true
1075 Записывает в Val значение InVal
```

<a id="sym-1417016"></a>

## Chaos::TPerShapeDataStateProperty::IsSet

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1078 · function

```
bool Chaos::TPerShapeDataStateProperty::IsSet() const
```

AST · строки 1078–1081

```
1080 Возвращает bSet
```

<a id="sym-1417017"></a>

## Chaos::FPerShapeDataStateBase::GetShapeCombinedFilterData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1095 · function

```
Chaos::Filter::FCombinedShapeFilterData Chaos::FPerShapeDataStateBase::GetShapeCombinedFilterData(const FPerShapeDataStateBase * State,const TParticle & Particle,int32 ShapeIdx)
```

AST · строки 1095–1098

```
1097 Возвращает State && State->CollisionData.IsSet() ? State->CollisionData.Read().GetCombinedShapeFilterData() : Particle.ShapesArray()[ShapeIdx]->GetCombinedShapeFilterData()
```

<a id="sym-1417018"></a>

## Chaos::FPerShapeDataStateBase::GetQueryData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1102 · function

```
FCollisionFilterData Chaos::FPerShapeDataStateBase::GetQueryData(const FPerShapeDataStateBase * State,const TParticle & Particle,int32 ShapeIdx)
```

AST с фрагментами · строки 1102–1107

```
1104 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return State && State->CollisionData.IsSet() ? State->CollisionData.Read().GetQueryData() : Particle.ShapesArray()[ShapeIdx]->GetQueryData();
1106 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1417019"></a>

## Chaos::FPerShapeDataState::FPerShapeDataState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1113 · function

```
Chaos::FPerShapeDataState::FPerShapeDataState(const FPerShapeDataStateBase * InState,const FGeometryParticleHandle & InParticle,const int32 InShapeIdx)
```

AST · строки 1113–1118

```
1114 Инициализирует — : State(InState) , Particle(InParticle) , ShapeIdx(InShapeIdx)
1117 Пустое тело функции.
```

<a id="sym-1417020"></a>

## Chaos::FPerShapeDataState::GetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1120 · function

```
const Chaos::Filter::FCombinedShapeFilterData Chaos::FPerShapeDataState::GetCombinedShapeFilterData() const
```

AST с фрагментами · строки 1120–1125

```
1122 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FPerShapeDataStateBase::GetShapeCombinedFilterData(State, Particle, ShapeIdx);
1124 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1417021"></a>

## Chaos::FPerShapeDataState::GetQueryData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1129 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCollisionFilterData Chaos::FPerShapeDataState::GetQueryData() const
```

Возвращает результат FPerShapeDataStateBase::GetQueryData с аргументами State, Particle, ShapeIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1129

```
1129 Возвращает FPerShapeDataStateBase::GetQueryData(State, Particle, ShapeIdx)
```

<a id="sym-1417022"></a>

## Chaos::FShapesArrayStateBase::FindOrAdd

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1142 · function

```
FPerShapeDataStateBase & Chaos::FShapesArrayStateBase::FindOrAdd(const int32 ShapeIdx)
```

Границы Ctags · строки 1142–1151

```
1144 Если (ShapeIdx >= PerShapeData.Num())
1146   Объявляет — const int32 NumNeededToAdd = ShapeIdx + 1 - PerShapeData.Num();
1147   Вызывает PerShapeData.AddDefaulted(NumNeededToAdd)
1149 Возвращает PerShapeData[ShapeIdx]
```

<a id="sym-1417023"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1155 · function

```
FString Chaos::ToStringHelper(const T & Val)
```

Возвращает результат Val.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1158

```
1157 Возвращает Val.ToString()
```

<a id="sym-1417024"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1161 · function

```
FString Chaos::ToStringHelper(const TVector<T,2> & Val)
```

AST · строки 1161–1164

```
1163 Возвращает FString::Printf(TEXT("(%s, %s)"), *Val[0].ToString(), *Val[1].ToString())
```

<a id="sym-1417025"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1166 · function

```
FString Chaos::ToStringHelper(void * Val)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1166–1171

```
1170 Возвращает FString()
```

<a id="sym-1417026"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1173 · function

```
FString Chaos::ToStringHelper(const FReal Val)
```

AST · строки 1173–1176

```
1175 Возвращает FString::Printf(TEXT("%f"), Val)
```

<a id="sym-1417027"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1178 · function

```
FString Chaos::ToStringHelper(const FRealSingle Val)
```

AST · строки 1178–1181

```
1180 Возвращает FString::Printf(TEXT("%f"), Val)
```

<a id="sym-1417028"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1183 · function

```
FString Chaos::ToStringHelper(const EObjectStateType Val)
```

AST · строки 1183–1186

```
1185 Возвращает FString::Printf(TEXT("%d"), EnumToUnderlyingType(Val))
```

<a id="sym-1417029"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1188 · function

```
FString Chaos::ToStringHelper(const EPlasticityType Val)
```

AST · строки 1188–1191

```
1190 Возвращает FString::Printf(TEXT("%d"), EnumToUnderlyingType(Val))
```

<a id="sym-1417030"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1193 · function

```
FString Chaos::ToStringHelper(const EJointForceMode Val)
```

AST · строки 1193–1196

```
1195 Возвращает FString::Printf(TEXT("%d"), EnumToUnderlyingType(Val))
```

<a id="sym-1417031"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1198 · function

```
FString Chaos::ToStringHelper(const EJointMotionType Val)
```

AST · строки 1198–1201

```
1200 Возвращает FString::Printf(TEXT("%d"), EnumToUnderlyingType(Val))
```

<a id="sym-1417032"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1203 · function

```
FString Chaos::ToStringHelper(const bool Val)
```

AST · строки 1203–1206

```
1205 Возвращает FString::Printf(TEXT("%d"), Val)
```

<a id="sym-1417033"></a>

## Chaos::ToStringHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1208 · function

```
FString Chaos::ToStringHelper(const int32 Val)
```

AST · строки 1208–1211

```
1210 Возвращает FString::Printf(TEXT("%d"), Val)
```

<a id="sym-1417034"></a>

## Chaos::TShapesArrayState::TShapesArrayState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1218 · function

```
Chaos::TShapesArrayState::TShapesArrayState(const TParticle & InParticle,const FShapesArrayStateBase * InState)
```

AST · строки 1218–1221

```
1219 Инициализирует — : Particle(InParticle) , State(InState)
1221 Пустое тело функции.
```

<a id="sym-1417035"></a>

## Chaos::TShapesArrayState::operator []

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1223 · function

```
FPerShapeDataState Chaos::TShapesArrayState::operator [](const int32 ShapeIdx) const
```

AST · строки 1223–1223

```
1223 Возвращает FPerShapeDataState{ State && ShapeIdx < State->PerShapeData.Num() ? &State->PerShapeData[ShapeIdx] : nullptr, Particle, ShapeIdx }
```

<a id="sym-1417036"></a>

## Chaos::ComputeCircularSize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1272 · function

```
int32 Chaos::ComputeCircularSize(int32 NumFrames)
```

AST · строки 1272–1272

```
1272 Возвращает NumFrames * FFrameAndPhase::NumPhases
```

<a id="sym-1417037"></a>

## Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1278 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase(int32 NumFrames)
```

AST · строки 1278–1290

```
1279 Инициализирует — : ParticlePositionRotation(ComputeCircularSize(NumFrames)) , NonFrequentData(ComputeCircularSize(NumFrames)) , Velocities(ComputeCircularSize(NumFrames)) , Dynamics(ComputeCircularSize(NumFrames)) , DynamicsMisc(ComputeCircularSize(NumFrames)) , MassProps(ComputeCircularSize(NumFrames)) , KinematicTarget(ComputeCircularSize(NumFrames)) , TargetPositions(ComputeCircularSize(NumFrames)) , TargetVelocities(ComputeCircularSize(NumFrames)) , TargetStates(ComputeCircularSize(NumFrames))
1289 Пустое тело функции.
```

<a id="sym-1417038"></a>

## Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1292 · function

```
Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase(int32 NumFrames,bool bCacheOnePhase)
```

AST · строки 1292–1304

```
1293 Инициализирует — : ParticlePositionRotation(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , NonFrequentData(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , Velocities(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , Dynamics(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , DynamicsMisc(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , MassProps(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , KinematicTarget(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , TargetPositions(NumFrames) , TargetVelocities(NumFrames) , TargetStates(NumFrames)
1303 Пустое тело функции.
```

<a id="sym-1417039"></a>

## Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1306 · prototype

```
Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase(const FGeometryParticleStateBase & Other)
```

Явное объявление · строки 1306–1306

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417040"></a>

## Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1307 · prototype

```
Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase(FGeometryParticleStateBase && Other)
```

Явное объявление · строки 1307–1307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417041"></a>

## Chaos::FGeometryParticleStateBase::~FGeometryParticleStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1308 · prototype

```
Chaos::FGeometryParticleStateBase::~FGeometryParticleStateBase()
```

Явное объявление · строки 1308–1308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417042"></a>

## Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1311 · prototype

```
Chaos::FGeometryParticleStateBase::FGeometryParticleStateBase()
```

Явное объявление · строки 1311–1311

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417043"></a>

## Chaos::FGeometryParticleStateBase::operator =

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1313 · prototype

```
FGeometryParticleStateBase & Chaos::FGeometryParticleStateBase::operator =(const FGeometryParticleStateBase &)
```

Явное объявление · строки 1313–1313

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1417044"></a>

## Chaos::FGeometryParticleStateBase::operator =

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1315 · prototype

```
FGeometryParticleStateBase & Chaos::FGeometryParticleStateBase::operator =(FGeometryParticleStateBase &&)
```

Явное объявление · строки 1315–1315

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1417045"></a>

## Chaos::FGeometryParticleStateBase::Release

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1318 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void Chaos::FGeometryParticleStateBase::Release(FDirtyPropertiesPool & Manager)
```

AST · строки 1318–1330

```
1320 Вызывает ParticlePositionRotation.Release(Manager)
1321 Вызывает NonFrequentData.Release(Manager)
1322 Вызывает Velocities.Release(Manager)
1323 Вызывает Dynamics.Release(Manager)
1324 Вызывает DynamicsMisc.Release(Manager)
1325 Вызывает MassProps.Release(Manager)
1326 Вызывает KinematicTarget.Release(Manager)
1327 Вызывает TargetPositions.Release(Manager)
1328 Вызывает TargetVelocities.Release(Manager)
1329 Вызывает TargetStates.Release(Manager)
```

<a id="sym-1417046"></a>

## Chaos::FGeometryParticleStateBase::Reset

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1332 · function

```
void Chaos::FGeometryParticleStateBase::Reset()
```

AST · строки 1332–1344

```
1334 Вызывает ParticlePositionRotation.Reset()
1335 Вызывает NonFrequentData.Reset()
1336 Вызывает Velocities.Reset()
1337 Вызывает Dynamics.Reset()
1338 Вызывает DynamicsMisc.Reset()
1339 Вызывает MassProps.Reset()
1340 Вызывает KinematicTarget.Reset()
1341 Вызывает TargetVelocities.Reset()
1342 Вызывает TargetPositions.Reset()
1343 Вызывает TargetStates.Reset()
```

<a id="sym-1417047"></a>

## Chaos::FGeometryParticleStateBase::ClearEntryAndFuture

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1346 · function

```
void Chaos::FGeometryParticleStateBase::ClearEntryAndFuture(const FFrameAndPhase FrameAndPhase)
```

AST · строки 1346–1355

```
1348 Вызывает ParticlePositionRotation.ClearEntryAndFuture(FrameAndPhase)
1349 Вызывает NonFrequentData.ClearEntryAndFuture(FrameAndPhase)
1350 Вызывает Velocities.ClearEntryAndFuture(FrameAndPhase)
1351 Вызывает Dynamics.ClearEntryAndFuture(FrameAndPhase)
1352 Вызывает DynamicsMisc.ClearEntryAndFuture(FrameAndPhase)
1353 Вызывает MassProps.ClearEntryAndFuture(FrameAndPhase)
1354 Вызывает KinematicTarget.ClearEntryAndFuture(FrameAndPhase)
```

<a id="sym-1417048"></a>

## Chaos::FGeometryParticleStateBase::ExtractHistoryState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1357 · function

```
void Chaos::FGeometryParticleStateBase::ExtractHistoryState(int32 & PositionValidCount,int32 & VelocityValidCount,int32 & PositionNextIterator,int32 & VelocityNextIterator) const
```

AST · строки 1357–1361

```
1359 Вызывает ParticlePositionRotation.ExtractBufferState(PositionValidCount, PositionNextIterator)
1360 Вызывает Velocities.ExtractBufferState(VelocityValidCount, VelocityNextIterator)
```

<a id="sym-1417049"></a>

## Chaos::FGeometryParticleStateBase::RestoreHistoryState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1363 · function

```
void Chaos::FGeometryParticleStateBase::RestoreHistoryState(const int32 & PositionValidCount,const int32 & VelocityValidCount,const int32 & PositionNextIterator,const int32 & VelocityNextIterator)
```

AST · строки 1363–1367

```
1365 Вызывает ParticlePositionRotation.RestoreBufferState(PositionValidCount, PositionNextIterator)
1366 Вызывает Velocities.RestoreBufferState(VelocityValidCount, VelocityNextIterator)
```

<a id="sym-1417050"></a>

## Chaos::FGeometryParticleStateBase::IsClean

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1369 · function

```
bool Chaos::FGeometryParticleStateBase::IsClean(const FFrameAndPhase FrameAndPhase) const
```

AST · строки 1369–1372

```
1371 Возвращает IsCleanExcludingDynamics(FrameAndPhase) && Dynamics.IsClean(FrameAndPhase)
```

<a id="sym-1417051"></a>

## Chaos::FGeometryParticleStateBase::IsCleanExcludingDynamics

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1374 · function

```
bool Chaos::FGeometryParticleStateBase::IsCleanExcludingDynamics(const FFrameAndPhase FrameAndPhase) const
```

AST · строки 1374–1382

```
1376 Возвращает ParticlePositionRotation.IsClean(FrameAndPhase) && NonFrequentData.IsClean(FrameAndPhase) && Velocities.IsClean(FrameAndPhase) && DynamicsMisc.IsClean(FrameAndPhase) && MassProps.IsClean(FrameAndPhase) && KinematicTarget.IsClean(FrameAndPhase)
```

<a id="sym-1417052"></a>

## Chaos::FGeometryParticleStateBase::IsInSync

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1385 · prototype

```
bool Chaos::FGeometryParticleStateBase::IsInSync(const FGeometryParticleHandle & Handle,const FFrameAndPhase FrameAndPhase,const FDirtyPropertiesPool & Pool) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401095)

<a id="sym-1417053"></a>

## Chaos::FGeometryParticleStateBase::ShapesArray

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1388 · function

```
TShapesArrayState<TParticle> Chaos::FGeometryParticleStateBase::ShapesArray(const FGeometryParticleStateBase * State,const TParticle & Particle)
```

AST · строки 1388–1391

```
1390 Возвращает TShapesArrayState<TParticle>{ Particle, State ? &State->ShapesArrayState : nullptr }
```

<a id="sym-1417054"></a>

## Chaos::FGeometryParticleStateBase::SyncSimWritablePropsFromSim

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1393 · prototype

```
void Chaos::FGeometryParticleStateBase::SyncSimWritablePropsFromSim(FDirtyPropData Manager,const TPBDRigidParticleHandle<FReal,3> & Rigid)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401092)

<a id="sym-1417055"></a>

## Chaos::FGeometryParticleStateBase::SyncDirtyDynamics

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1394 · prototype

```
void Chaos::FGeometryParticleStateBase::SyncDirtyDynamics(FDirtyPropData & DestManager,const FDirtyChaosProperties & Dirty,const FConstDirtyPropData & SrcManager)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401093)

<a id="sym-1417056"></a>

## Chaos::FParticleSimpleState::FParticleSimpleState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1424 · function

```
Chaos::FParticleSimpleState::FParticleSimpleState(FGeometryParticleHandle & InHandle)
```

AST · строки 1424–1426

```
1424 Инициализирует — : HandlePtr(&InHandle)
1425 Пустое тело функции.
```

<a id="sym-1417057"></a>

## Chaos::FParticleSimpleState::CacheXR

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1428 · function

```
void Chaos::FParticleSimpleState::CacheXR(FVec3 InX,FQuat InR)
```

AST · строки 1428–1432

```
1430 Записывает в X значение InX
1431 Записывает в R значение InR
```

<a id="sym-1417058"></a>

## Chaos::FParticleSimpleState::CacheVW

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1433 · function

```
void Chaos::FParticleSimpleState::CacheVW(FVec3 InV,FVec3 InW)
```

AST · строки 1433–1437

```
1435 Записывает в V значение InV
1436 Записывает в W значение InW
```

<a id="sym-1417059"></a>

## Chaos::FParticleSimpleState::GetObjectPtr

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1439 · function

```
FGeometryParticleHandle * Chaos::FParticleSimpleState::GetObjectPtr() const
```

AST · строки 1439–1439

```
1439 Возвращает HandlePtr
```

<a id="sym-1417060"></a>

## Chaos::FParticleSimpleState::GetX

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1440 · function

```
FVec3 Chaos::FParticleSimpleState::GetX() const
```

AST · строки 1440–1440

```
1440 Возвращает X
```

<a id="sym-1417061"></a>

## Chaos::FParticleSimpleState::GetR

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1441 · function

```
FQuat Chaos::FParticleSimpleState::GetR() const
```

AST · строки 1441–1441

```
1441 Возвращает R
```

<a id="sym-1417062"></a>

## Chaos::FParticleSimpleState::GetV

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1442 · function

```
FVec3 Chaos::FParticleSimpleState::GetV() const
```

AST · строки 1442–1442

```
1442 Возвращает V
```

<a id="sym-1417063"></a>

## Chaos::FParticleSimpleState::GetW

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1443 · function

```
FVec3 Chaos::FParticleSimpleState::GetW() const
```

AST · строки 1443–1443

```
1443 Возвращает W
```

<a id="sym-1417064"></a>

## Chaos::FGeometryParticleState::FGeometryParticleState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1450 · function

```
Chaos::FGeometryParticleState::FGeometryParticleState(const FGeometryParticleHandle & InParticle,const FDirtyPropertiesPool & InPool)
```

AST · строки 1450–1455

```
1451 Инициализирует — : Particle(InParticle) , Pool(InPool) , FrameAndPhase{0,0}
1454 Пустое тело функции.
```

<a id="sym-1417065"></a>

## Chaos::FGeometryParticleState::FGeometryParticleState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1457 · function

```
Chaos::FGeometryParticleState::FGeometryParticleState(const FGeometryParticleStateBase * InState,const FGeometryParticleHandle & InParticle,const FDirtyPropertiesPool & InPool,const FFrameAndPhase InFrameAndPhase)
```

AST · строки 1457–1463

```
1458 Инициализирует — : Particle(InParticle) , Pool(InPool) , State(InState) , FrameAndPhase(InFrameAndPhase)
1462 Пустое тело функции.
```

<a id="sym-1417066"></a>

## Chaos::FGeometryParticleState::REWIND_PARTICLE_STATIC_PROPERTY

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1465 · function

```
Chaos::FGeometryParticleState::REWIND_PARTICLE_STATIC_PROPERTY(ParticlePositionRotation,GetX)
```

Возвращает результат FGeometryParticleStateBase::ShapesArray с аргументами State, Particle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1465–1502

```
1501 Возвращает FGeometryParticleStateBase::ShapesArray(State, Particle)
```

<a id="sym-1417067"></a>

## Chaos::FGeometryParticleState::GetHandle

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1504 · function

```
const FGeometryParticleHandle & Chaos::FGeometryParticleState::GetHandle() const
```

Границы Ctags · строки 1504–1507

```
1506 Возвращает Particle
```

<a id="sym-1417068"></a>

## Chaos::FGeometryParticleState::SetState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1509 · function

```
void Chaos::FGeometryParticleState::SetState(const FGeometryParticleStateBase * InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1509–1512

```
1511 Записывает в State значение InState
```

<a id="sym-1417069"></a>

## Chaos::FGeometryParticleState::ToString

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1514 · function

```
FString Chaos::FGeometryParticleState::ToString() const
```

AST с фрагментами · строки 1514–1559

```
1516 Операция — #undef REWIND_PARTICLE_TO_STR
1517 Операция — #define REWIND_PARTICLE_TO_STR(PropName) Out += FString::Printf(TEXT(#PropName":%s\n"), *ToStringHelper(PropName()));
1519 Объявляет — FString Out = FString::Printf(TEXT("ParticleID:[Global: %d Local: %d]\n"), Particle.ParticleID().GlobalID, Particle.ParticleID().LocalID);
1521 Вызывает REWIND_PARTICLE_TO_STR(GetX)
1522 Вызывает REWIND_PARTICLE_TO_STR(GetR)
1527 Если (Particle.CastToKinematicParticle())
1529   Вызывает REWIND_PARTICLE_TO_STR(GetV)
1530   Вызывает REWIND_PARTICLE_TO_STR(GetW)
1533 Если (Particle.CastToRigidParticle())
1535   Вызывает REWIND_PARTICLE_TO_STR(LinearEtherDrag)
1536   Вызывает REWIND_PARTICLE_TO_STR(AngularEtherDrag)
1537   Вызывает REWIND_PARTICLE_TO_STR(MaxLinearSpeedSq)
1538   Вызывает REWIND_PARTICLE_TO_STR(MaxAngularSpeedSq)
1539   Вызывает REWIND_PARTICLE_TO_STR(InitialOverlapDepenetrationVelocity)
1540   Вызывает REWIND_PARTICLE_TO_STR(SleepThresholdMultiplier)
1542   Вызывает REWIND_PARTICLE_TO_STR(ObjectState)
1543   Вызывает REWIND_PARTICLE_TO_STR(CollisionGroup)
1544   Вызывает REWIND_PARTICLE_TO_STR(ControlFlags)
1546   Вызывает REWIND_PARTICLE_TO_STR(CenterOfMass)
1547   Вызывает REWIND_PARTICLE_TO_STR(RotationOfMass)
1548   Вызывает REWIND_PARTICLE_TO_STR(I)
1549   Вызывает REWIND_PARTICLE_TO_STR(M)
1550   Вызывает REWIND_PARTICLE_TO_STR(InvM)
1552   Вызывает REWIND_PARTICLE_TO_STR(Acceleration)
1553   Вызывает REWIND_PARTICLE_TO_STR(AngularAcceleration)
1554   Вызывает REWIND_PARTICLE_TO_STR(LinearImpulseVelocity)
1555   Вызывает REWIND_PARTICLE_TO_STR(AngularImpulseVelocity)
1558 Возвращает Out
```

<a id="sym-1417070"></a>

## Chaos::FJointStateBase::FJointStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1575 · function

```
Chaos::FJointStateBase::FJointStateBase(int32 NumFrames)
```

AST · строки 1575–1579

```
1576 Инициализирует — : JointSettings(ComputeCircularSize(NumFrames)) , JointProxies(ComputeCircularSize(NumFrames))
1578 Пустое тело функции.
```

<a id="sym-1417071"></a>

## Chaos::FJointStateBase::FJointStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1581 · function

```
Chaos::FJointStateBase::FJointStateBase(int32 NumFrames,bool bCacheOnePhase)
```

AST · строки 1581–1585

```
1582 Инициализирует — : JointSettings(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames)) , JointProxies(bCacheOnePhase ? NumFrames : ComputeCircularSize(NumFrames))
1584 Пустое тело функции.
```

<a id="sym-1417072"></a>

## Chaos::FJointStateBase::FJointStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1587 · prototype

```
Chaos::FJointStateBase::FJointStateBase(const FJointStateBase & Other)
```

Явное объявление · строки 1587–1587

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417073"></a>

## Chaos::FJointStateBase::FJointStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1588 · prototype

```
Chaos::FJointStateBase::FJointStateBase(FJointStateBase && Other)
```

Явное объявление · строки 1588–1588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417074"></a>

## Chaos::FJointStateBase::~FJointStateBase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1589 · prototype

```
Chaos::FJointStateBase::~FJointStateBase()
```

Явное объявление · строки 1589–1589

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417075"></a>

## Chaos::FJointStateBase::Release

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1591 · function

```
void Chaos::FJointStateBase::Release(FDirtyPropertiesPool & Manager)
```

AST · строки 1591–1595

```
1593 Вызывает JointSettings.Release(Manager)
1594 Вызывает JointProxies.Release(Manager)
```

<a id="sym-1417076"></a>

## Chaos::FJointStateBase::Reset

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1597 · function

```
void Chaos::FJointStateBase::Reset()
```

AST · строки 1597–1601

```
1599 Вызывает JointSettings.Reset()
1600 Вызывает JointProxies.Reset()
```

<a id="sym-1417077"></a>

## Chaos::FJointStateBase::ClearEntryAndFuture

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1603 · function

```
void Chaos::FJointStateBase::ClearEntryAndFuture(const FFrameAndPhase FrameAndPhase)
```

AST · строки 1603–1607

```
1605 Вызывает JointSettings.ClearEntryAndFuture(FrameAndPhase)
1606 Вызывает JointProxies.ClearEntryAndFuture(FrameAndPhase)
```

<a id="sym-1417078"></a>

## Chaos::FJointStateBase::IsClean

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1609 · function

```
bool Chaos::FJointStateBase::IsClean(const FFrameAndPhase FrameAndPhase) const
```

AST · строки 1609–1612

```
1611 Возвращает JointSettings.IsClean(FrameAndPhase) && JointProxies.IsClean(FrameAndPhase)
```

<a id="sym-1417079"></a>

## Chaos::FJointStateBase::IsInSync

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1615 · prototype

```
bool Chaos::FJointStateBase::IsInSync(const FPBDJointConstraintHandle & Handle,const FFrameAndPhase FrameAndPhase,const FDirtyPropertiesPool & Pool) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401096)

<a id="sym-1417080"></a>

## Chaos::FJointState::FJointState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1624 · function

```
Chaos::FJointState::FJointState(const FPBDJointConstraintHandle & InJoint,const FDirtyPropertiesPool & InPool)
```

AST · строки 1624–1628

```
1625 Инициализирует — : Head(InJoint) , Pool(InPool)
1627 Пустое тело функции.
```

<a id="sym-1417081"></a>

## Chaos::FJointState::FJointState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1630 · function

```
Chaos::FJointState::FJointState(const FJointStateBase * InState,const FPBDJointConstraintHandle & InJoint,const FDirtyPropertiesPool & InPool,const FFrameAndPhase InFrameAndPhase)
```

AST · строки 1630–1636

```
1631 Инициализирует — : Head(InJoint) , Pool(InPool) , State(InState) , FrameAndPhase(InFrameAndPhase)
1635 Пустое тело функции.
```

<a id="sym-1417082"></a>

## Chaos::FJointState::ToString

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1644 · function

```
FString Chaos::FJointState::ToString() const
```

AST · строки 1644–1654

```
1646 Объявляет — TVector<FGeometryParticleHandle*, 2> Particles = Head.GetConstrainedParticles();
1647 Объявляет — FString Out = FString::Printf(TEXT("Joint: Particle0 ID:[Global: %d Local: %d] Particle1 ID:[Global: %d Local: %d]\n"), Particles[0]->ParticleID().GlobalID, Particles[0]->ParticleID().LocalID, Particles[1]->ParticleID().GlobalID, Particles[1]->ParticleID().LocalID);
1649 Операция — #define CHAOS_INNER_JOINT_PROPERTY(OuterProp, FuncName, Inner, InnerType) Out += FString::Printf(TEXT(#FuncName":%s\n"), *ToStringHelper(Get##FuncName()));
1650 Операция — #include "Chaos/JointProperties.inl"
1651 Операция — #undef CHAOS_INNER_JOINT_PROPERTY
1653 Возвращает Out
```

<a id="sym-1417083"></a>

## Chaos::ConstifyHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1664 · function

```
const T * Chaos::ConstifyHelper(T * Ptr)
```

AST · строки 1664–1664

```
1664 Возвращает Ptr
```

<a id="sym-1417084"></a>

## Chaos::NoRefHelper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1668 · function

```
T Chaos::NoRefHelper(const T & Ref)
```

AST · строки 1668–1668

```
1668 Возвращает Ref
```

<a id="sym-1417085"></a>

## Chaos::TDirtyObjects::Add

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1678 · function

```
TVal & Chaos::TDirtyObjects::Add(const TKey Key,TVal && Val)
```

Границы Ctags · строки 1678–1691

```
1680 Если (int32* ExistingIdx = KeyToIdx.Find(Key))
1682   Вызывает ensure(false)
1683   Возвращает DenseVals[*ExistingIdx]
1685 Иначе
1687   Объявляет — const int32 Idx = DenseVals.Emplace(MoveTemp(Val));
1688   Вызывает KeyToIdx.Add(Key, Idx)
1689   Возвращает DenseVals[Idx]
```

<a id="sym-1417086"></a>

## Chaos::TDirtyObjects::FindChecked

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1693 · function

```
const TVal & Chaos::TDirtyObjects::FindChecked(const TKey Key) const
```

Границы Ctags · строки 1693–1697

```
1695 Объявляет — const int32 Idx = KeyToIdx.FindChecked(Key);
1696 Возвращает DenseVals[Idx]
```

<a id="sym-1417087"></a>

## Chaos::TDirtyObjects::FindChecked

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1699 · function

```
TVal & Chaos::TDirtyObjects::FindChecked(const TKey Key)
```

Границы Ctags · строки 1699–1703

```
1701 Объявляет — const int32 Idx = KeyToIdx.FindChecked(Key);
1702 Возвращает DenseVals[Idx]
```

<a id="sym-1417088"></a>

## Chaos::TDirtyObjects::Find

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1705 · function

```
const TVal * Chaos::TDirtyObjects::Find(const TKey Key) const
```

AST · строки 1705–1713

```
1707 Если (const int32* Idx = KeyToIdx.Find(Key))
1709   Возвращает &DenseVals[*Idx]
1712 Возвращает nullptr
```

<a id="sym-1417089"></a>

## Chaos::TDirtyObjects::Find

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1715 · function

```
TVal * Chaos::TDirtyObjects::Find(const TKey Key)
```

AST · строки 1715–1723

```
1717 Если (const int32* Idx = KeyToIdx.Find(Key))
1719   Возвращает &DenseVals[*Idx]
1722 Возвращает nullptr
```

<a id="sym-1417090"></a>

## Chaos::TDirtyObjects::Remove

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1725 · function

```
void Chaos::TDirtyObjects::Remove(const TKey Key,const EAllowShrinking AllowShrinking)
```

AST · строки 1725–1740

```
1727 Если (const int32* Idx = KeyToIdx.Find(Key))
1729   Объявляет — constexpr int32 Count = 1;
1730   Вызывает DenseVals.RemoveAtSwap(*Idx, Count, AllowShrinking)
1732   Если (*Idx < DenseVals.Num())
1734     Объявляет — const TKey SwappedKey = DenseVals[*Idx].GetObjectPtr();
1735     Записывает в KeyToIdx.FindChecked(SwappedKey) значение *Idx
1738   Вызывает KeyToIdx.Remove(Key)
```

<a id="sym-1417091"></a>

## Chaos::TDirtyObjects::Shrink

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1742 · function

```
void Chaos::TDirtyObjects::Shrink()
```

Передаёт управление DenseVals.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1742–1745

```
1744 Вызывает DenseVals.Shrink()
```

<a id="sym-1417092"></a>

## Chaos::TDirtyObjects::Reset

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1747 · function

```
void Chaos::TDirtyObjects::Reset()
```

AST · строки 1747–1751

```
1749 Вызывает DenseVals.Reset()
1750 Вызывает KeyToIdx.Reset()
```

<a id="sym-1417093"></a>

## Chaos::TDirtyObjects::Num

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1753 · function

```
int32 Chaos::TDirtyObjects::Num() const
```

Возвращает результат DenseVals.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1753–1753

```
1753 Возвращает DenseVals.Num()
```

<a id="sym-1417094"></a>

## Chaos::TDirtyObjects::begin

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1755 · function

```
auto Chaos::TDirtyObjects::begin()
```

Возвращает результат DenseVals.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1755–1755

```
1755 Возвращает DenseVals.begin()
```

<a id="sym-1417095"></a>

## Chaos::TDirtyObjects::end

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1756 · function

```
auto Chaos::TDirtyObjects::end()
```

Возвращает результат DenseVals.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1756–1756

```
1756 Возвращает DenseVals.end()
```

<a id="sym-1417096"></a>

## Chaos::TDirtyObjects::cbegin

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1758 · function

```
auto Chaos::TDirtyObjects::cbegin() const
```

Возвращает результат DenseVals.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1758–1758

```
1758 Возвращает DenseVals.begin()
```

<a id="sym-1417097"></a>

## Chaos::TDirtyObjects::cend

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1759 · function

```
auto Chaos::TDirtyObjects::cend() const
```

Возвращает результат DenseVals.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1759–1759

```
1759 Возвращает DenseVals.end()
```

<a id="sym-1417098"></a>

## Chaos::TDirtyObjects::GetDenseAt

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1761 · function

```
const TVal & Chaos::TDirtyObjects::GetDenseAt(const int32 Idx) const
```

Возвращает результат индексирования DenseVals значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа DenseVals.

Границы Ctags · строки 1761–1761

```
1761 Возвращает DenseVals[Idx]
```

<a id="sym-1417099"></a>

## Chaos::TDirtyObjects::GetDenseAt

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1762 · function

```
TVal & Chaos::TDirtyObjects::GetDenseAt(const int32 Idx)
```

Возвращает результат индексирования DenseVals значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа DenseVals.

Границы Ctags · строки 1762–1762

```
1762 Возвращает DenseVals[Idx]
```

<a id="sym-1417100"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1773 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRewindDataResizeInternal,const int32)
```

Явное объявление · строки 1773–1773

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRewindDataResizeInternal,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1417101"></a>

## Chaos::FRewindData::FRewindData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1778 · prototype

```
Chaos::FRewindData::FRewindData(FPBDRigidsSolver * InSolver,int32 NumFrames,bool InRewindDataOptimization,int32 InCurrentFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401098)

<a id="sym-1417102"></a>

## Chaos::FRewindData::FRewindData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1779 · prototype

```
Chaos::FRewindData::FRewindData(FPBDRigidsSolver * InSolver,int32 NumFrames,int32 InCurrentFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401099)

<a id="sym-1417103"></a>

## Chaos::FRewindData::Init

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1781 · prototype

```
void Chaos::FRewindData::Init(FPBDRigidsSolver * InSolver,int32 NumFrames,bool InRewindDataOptimization,int32 InCurrentFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401100)

<a id="sym-1417104"></a>

## Chaos::FRewindData::Init

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1782 · prototype

```
void Chaos::FRewindData::Init(FPBDRigidsSolver * InSolver,int32 NumFrames,int32 InCurrentFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401101)

<a id="sym-1417105"></a>

## Chaos::FRewindData::RegisterEvolutionCallbacks

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1785 · prototype

```
void Chaos::FRewindData::RegisterEvolutionCallbacks()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401102)

<a id="sym-1417106"></a>

## Chaos::FRewindData::Capacity

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1790 · function

```
int32 Chaos::FRewindData::Capacity() const
```

Возвращает результат Managers.Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1790–1790

```
1790 Возвращает Managers.Capacity()
```

<a id="sym-1417107"></a>

## Chaos::FRewindData::CurrentFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1791 · function

```
int32 Chaos::FRewindData::CurrentFrame() const
```

AST · строки 1791–1791

```
1791 Возвращает CurFrame
```

<a id="sym-1417108"></a>

## Chaos::FRewindData::GetLatestFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1792 · function

```
int32 Chaos::FRewindData::GetLatestFrame() const
```

AST · строки 1792–1792

```
1792 Возвращает LatestFrame
```

<a id="sym-1417109"></a>

## Chaos::FRewindData::GetFramesSaved

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1793 · function

```
int32 Chaos::FRewindData::GetFramesSaved() const
```

AST · строки 1793–1793

```
1793 Возвращает FramesSaved
```

<a id="sym-1417110"></a>

## Chaos::FRewindData::ResizeRewindDataIfNeeded

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1796 · prototype

```
void Chaos::FRewindData::ResizeRewindDataIfNeeded()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401158)

Комментарий исходника

```
Check if we need to resize the rewind data
```

<a id="sym-1417111"></a>

## Chaos::FRewindData::GetDeltaTimeForFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1798 · function

```
FReal Chaos::FRewindData::GetDeltaTimeForFrame(int32 Frame) const
```

AST · строки 1798–1802

```
1800 Вызывает ensure(Managers[Frame].FrameCreatedFor == Frame)
1801 Возвращает Managers[Frame].DeltaTime
```

<a id="sym-1417112"></a>

## Chaos::FRewindData::RemoveObject

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1804 · function

```
void Chaos::FRewindData::RemoveObject(const FGeometryParticleHandle * Particle,const EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 1804–1809

```
1806 Вызывает DirtyParticles.Remove(Particle, AllowShrinking)
1807 Вызывает DirtyParticlePreResimState.Remove(Particle, AllowShrinking)
1808 Вызывает DirtyParticleErrors.Remove(Particle, AllowShrinking)
```

<a id="sym-1417113"></a>

## Chaos::FRewindData::RemoveObject

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1811 · function

```
void Chaos::FRewindData::RemoveObject(const FPBDJointConstraintHandle * Joint,const EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

Передаёт управление DirtyJoints.Remove с аргументами Joint, AllowShrinking. Сам вызов записан как отдельная инструкция.

AST · строки 1811–1814

```
1813 Вызывает DirtyJoints.Remove(Joint, AllowShrinking)
```

<a id="sym-1417114"></a>

## Chaos::FRewindData::GetEarliestFrame_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1816 · prototype

```
int32 Chaos::FRewindData::GetEarliestFrame_Internal() const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401212)

<a id="sym-1417115"></a>

## Chaos::FRewindData::ExtendHistoryWithFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1819 · prototype

```
void Chaos::FRewindData::ExtendHistoryWithFrame(const int32 Frame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401185)

Комментарий исходника

```
Extend the current history size to be sure to include the given frame
```

<a id="sym-1417116"></a>

## Chaos::FRewindData::ClearPhaseAndFuture

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1822 · prototype

```
void Chaos::FRewindData::ClearPhaseAndFuture(FGeometryParticleHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401184)

Комментарий исходника

```
Clear all the simulation history after Frame
```

<a id="sym-1417117"></a>

## Chaos::FRewindData::PushStateAtFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1825 · prototype

```
void Chaos::FRewindData::PushStateAtFrame(FGeometryParticleHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase,const FVector & Position,const FQuat & Quaternion,const FVector & LinVelocity,const FVector & AngVelocity,const bool bShouldSleep)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401189)

Комментарий исходника

```
Push a physics state in the rewind data at specified frame
```

<a id="sym-1417118"></a>

## Chaos::FRewindData::SetTargetStateAtFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1828 · prototype

```
void Chaos::FRewindData::SetTargetStateAtFrame(FGeometryParticleHandle & Handle,const int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase,const FVector & Position,const FQuat & Quaternion,const FVector & LinVelocity,const FVector & AngVelocity,const bool bShouldSleep)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401208)

<a id="sym-1417119"></a>

## Chaos::FRewindData::ForceResimAsFollower

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1831 · prototype

```
void Chaos::FRewindData::ForceResimAsFollower(FGeometryParticleHandle * Handle,bool bForceResim)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401209)

<a id="sym-1417120"></a>

## Chaos::FRewindData::GetLatestReceivedTargetStateFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1833 · prototype

```
int32 Chaos::FRewindData::GetLatestReceivedTargetStateFrame(FGeometryParticleHandle & Handle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1417121"></a>

## Chaos::FRewindData::ExtractHistoryState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1836 · function

```
void Chaos::FRewindData::ExtractHistoryState(FGeometryParticleHandle & Handle,int32 & PositionValidCount,int32 & VelocityValidCount,int32 & PositionNextIterator,int32 & VelocityNextIterator)
```

AST · строки 1836–1840

```
1838 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
1839 Вызывает Info.GetHistory().ExtractHistoryState(PositionValidCount, VelocityValidCount, PositionNextIterator, VelocityNextIterator)
```

<a id="sym-1417122"></a>

## Chaos::FRewindData::RestoreHistoryState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1843 · function

```
void Chaos::FRewindData::RestoreHistoryState(FGeometryParticleHandle & Handle,const int32 & PositionValidCount,const int32 & VelocityValidCount,const int32 & PositionNextIterator,const int32 & VelocityNextIterator)
```

AST · строки 1843–1847

```
1845 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
1846 Вызывает Info.GetHistory().RestoreHistoryState(PositionValidCount, VelocityValidCount, PositionNextIterator, VelocityNextIterator)
```

<a id="sym-1417123"></a>

## Chaos::FRewindData::GetPastStateAtFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1850 · prototype

```
FGeometryParticleState Chaos::FRewindData::GetPastStateAtFrame(const FGeometryParticleHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase=FFrameAndPhase::EParticleHistoryPhase::PostPushData) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401206)

Комментарий исходника

```
Query the state of particles from the past. Can only be used when not already resimming
```

<a id="sym-1417124"></a>

## Chaos::FRewindData::GetPastJointStateAtFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1853 · prototype

```
FJointState Chaos::FRewindData::GetPastJointStateAtFrame(const FPBDJointConstraintHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase=FFrameAndPhase::EParticleHistoryPhase::PostPushData) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401207)

Комментарий исходника

```
Query the state of joints from the past. Can only be used when not already resimming
```

<a id="sym-1417125"></a>

## Chaos::FRewindData::GetCurrentStepResimCache

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1855 · function

```
IResimCacheBase * Chaos::FRewindData::GetCurrentStepResimCache() const
```

AST · строки 1855–1858

```
1857 Возвращает Managers[CurFrame].ExternalResimCache.Get()
```

<a id="sym-1417126"></a>

## Chaos::FRewindData::DumpHistory_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1860 · prototype

```
void Chaos::FRewindData::DumpHistory_Internal(const int32 FramePrintOffset,const FString & Filename=FString ("Dump"))
```

[Разбор связанной реализации](symbols-1402.md#sym-1401156)

<a id="sym-1417127"></a>

## Chaos::FRewindData::GetUseCollisionResimCache

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1863 · prototype

```
bool Chaos::FRewindData::GetUseCollisionResimCache() const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401157)

Комментарий исходника

```
Check if a resim cache based on IResimCacheBase (FEvolutionResimCache by default) is being used. Read FPhysicsSolverBase.SetUseCollisionResimCache() for more info.
```

<a id="sym-1417128"></a>

## Chaos::FRewindData::AdvanceFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1867 · function

```
void Chaos::FRewindData::AdvanceFrame(FReal DeltaTime,const CreateCache & CreateCacheFunc)
```

AST · строки 1867–1902

```
1869 Вызывает QUICK_SCOPE_CYCLE_COUNTER(RewindDataAdvance)
1870 Записывает в Managers[CurFrame].DeltaTime значение DeltaTime
1871 Записывает в Managers[CurFrame].FrameCreatedFor значение CurFrame
1872 Объявляет — TUniquePtr<IResimCacheBase>& ResimCache = Managers[CurFrame].ExternalResimCache;
1874 Если (GetUseCollisionResimCache())
1876   Если (IsResim())
1878     Если (ResimCache)
1880       Вызывает ResimCache->SetResimming(true)
1883   Иначе
1885     Если (ResimCache)
1887       Вызывает ResimCache->ResetCache()
1889     Иначе
1891       Записывает в ResimCache значение CreateCacheFunc()
1893     Вызывает ResimCache->SetResimming(false)
1896 Иначе
1898   Вызывает ResimCache.Reset()
1901 Вызывает AdvanceFrameImp(ResimCache.Get())
```

<a id="sym-1417129"></a>

## Chaos::FRewindData::FinishFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1904 · prototype

```
void Chaos::FRewindData::FinishFrame()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401152)

<a id="sym-1417130"></a>

## Chaos::FRewindData::SkipFrames

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1908 · prototype

```
void Chaos::FRewindData::SkipFrames(int32 NumFramesToSkip)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401155)

Комментарий исходника

```
Advance the frame counter without running desync checks or other per-frame logic.
 Used during adaptive resim coalescing to skip intermediate frames.
```

<a id="sym-1417131"></a>

## Chaos::FRewindData::IsResim

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1910 · function

```
bool Chaos::FRewindData::IsResim() const
```

Результат определяет оператор < для левого операнда CurFrame и правого операнда LatestFrame.

AST · строки 1910–1913

```
1912 Возвращает CurFrame < LatestFrame
```

<a id="sym-1417132"></a>

## Chaos::FRewindData::IsFinalResim

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1915 · function

```
bool Chaos::FRewindData::IsFinalResim() const
```

AST · строки 1915–1918

```
1917 Возвращает (CurFrame + 1) == LatestFrame
```

<a id="sym-1417133"></a>

## Chaos::FRewindData::GetNumDirtyParticles

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1921 · function

```
int32 Chaos::FRewindData::GetNumDirtyParticles() const
```

Возвращает результат DirtyParticles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1921–1921

```
1921 Возвращает DirtyParticles.Num()
```

<a id="sym-1417134"></a>

## Chaos::FRewindData::PushGTDirtyData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1924 · prototype

```
void Chaos::FRewindData::PushGTDirtyData(const FDirtyPropertiesManager & SrcManager,const int32 SrcDataIdx,const FDirtyProxy & Dirty,const FShapeDirtyData * ShapeDirtyData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401165)

Комментарий исходника

```
Called just before Proxy::PushToPhysicsState is called
```

<a id="sym-1417135"></a>

## Chaos::FRewindData::PushPTDirtyData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1927 · prototype

```
void Chaos::FRewindData::PushPTDirtyData(TPBDRigidParticleHandle<FReal,3> & Rigid,const int32 SrcDataIdx)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401192)

Комментарий исходника

```
Called post solve but just before PQ are applied to XR
```

<a id="sym-1417136"></a>

## Chaos::FRewindData::MarkDirtyFromPT

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1930 · prototype

```
void Chaos::FRewindData::MarkDirtyFromPT(FGeometryParticleHandle & Handle)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401182)

Комментарий исходника

```
Call this to mark specific particle as dirty and cache its current data, expected to be called at the start of OnPreSimulate_Internal, it caches data in FFrameAndPhase::PostPushData
```

<a id="sym-1417137"></a>

## Chaos::FRewindData::MarkDirtyJointFromPT

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1933 · prototype

```
void Chaos::FRewindData::MarkDirtyJointFromPT(FPBDJointConstraintHandle & Handle)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401183)

Комментарий исходника

```
Call this to mark specific joint as dirty and cache its current data, expected to be called at the start of OnPreSimulate_Internal, it caches data in FFrameAndPhase::PostPushData
```

<a id="sym-1417138"></a>

## Chaos::FRewindData::SpawnProxyIfNeeded

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1935 · prototype

```
void Chaos::FRewindData::SpawnProxyIfNeeded(FSingleParticlePhysicsProxy & Proxy)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401170)

<a id="sym-1417139"></a>

## Chaos::FRewindData::DisableInHistoryFromFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1937 · prototype

```
void Chaos::FRewindData::DisableInHistoryFromFrame(IPhysicsProxyBase * PhysicsProxy,int32 DisableParticleOnFrame=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401171)

<a id="sym-1417140"></a>

## Chaos::FRewindData::AddInputHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1940 · function

```
void Chaos::FRewindData::AddInputHistory(const TSharedPtr<FBaseRewindHistory> & InputHistory)
```

AST · строки 1940–1943

```
1942 Вызывает InputHistories.AddUnique(InputHistory.ToWeakPtr())
```

<a id="sym-1417141"></a>

## Chaos::FRewindData::RemoveInputHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1946 · function

```
void Chaos::FRewindData::RemoveInputHistory(const TSharedPtr<FBaseRewindHistory> & InputHistory)
```

AST · строки 1946–1949

```
1948 Вызывает InputHistories.Remove(InputHistory.ToWeakPtr())
```

<a id="sym-1417142"></a>

## Chaos::FRewindData::AddInputHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1952 · function

```
void Chaos::FRewindData::AddInputHistory(const TSharedPtr<FBaseRewindHistory> & InputHistory,Chaos::FGeometryParticleHandle * Particle)
```

AST · строки 1952–1959

```
1954 Вызывает AddInputHistory(InputHistory)
1955 Если (Particle != nullptr)
1957   Вызывает InputParticleHistories.Add(Particle, InputHistory.ToWeakPtr())
```

<a id="sym-1417143"></a>

## Chaos::FRewindData::RemoveInputHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1962 · function

```
void Chaos::FRewindData::RemoveInputHistory(const TSharedPtr<FBaseRewindHistory> & InputHistory,Chaos::FGeometryParticleHandle * Particle)
```

AST · строки 1962–1969

```
1964 Вызывает RemoveInputHistory(InputHistory)
1965 Если (Particle != nullptr)
1967   Вызывает InputParticleHistories.Remove(Particle)
```

<a id="sym-1417144"></a>

## Chaos::FRewindData::AddStateHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1972 · function

```
void Chaos::FRewindData::AddStateHistory(const TSharedPtr<FBaseRewindHistory> & StateHistory)
```

AST · строки 1972–1975

```
1974 Вызывает StateHistories.AddUnique(StateHistory.ToWeakPtr())
```

<a id="sym-1417145"></a>

## Chaos::FRewindData::RemoveStateHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1978 · function

```
void Chaos::FRewindData::RemoveStateHistory(const TSharedPtr<FBaseRewindHistory> & StateHistory)
```

AST · строки 1978–1981

```
1980 Вызывает StateHistories.Remove(StateHistory.ToWeakPtr())
```

<a id="sym-1417146"></a>

## Chaos::FRewindData::AddStateHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1984 · function

```
void Chaos::FRewindData::AddStateHistory(const TSharedPtr<FBaseRewindHistory> & StateHistory,Chaos::FGeometryParticleHandle * Particle)
```

AST · строки 1984–1991

```
1986 Вызывает AddStateHistory(StateHistory)
1987 Если (Particle != nullptr)
1989   Вызывает StateParticleHistories.Add(Particle, StateHistory.ToWeakPtr())
```

<a id="sym-1417147"></a>

## Chaos::FRewindData::RemoveStateHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 1994 · function

```
void Chaos::FRewindData::RemoveStateHistory(const TSharedPtr<FBaseRewindHistory> & StateHistory,Chaos::FGeometryParticleHandle * Particle)
```

AST · строки 1994–2001

```
1996 Вызывает RemoveStateHistory(StateHistory)
1997 Если (Particle != nullptr)
1999   Вызывает StateParticleHistories.Remove(Particle)
```

<a id="sym-1417148"></a>

## Chaos::FRewindData::ApplyInputs

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2005 · prototype

```
void Chaos::FRewindData::ApplyInputs(const int32 ApplyFrame,const bool bResetSolver)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401105)

Комментарий исходника

```
Apply inputs for specified frame from rewind data
```

<a id="sym-1417149"></a>

## Chaos::FRewindData::RewindStates

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2009 · prototype

```
void Chaos::FRewindData::RewindStates(const int32 RewindFrame,const bool bResetSolver)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401106)

Комментарий исходника

```
Rewind to state for a specified frame from rewind data
```

<a id="sym-1417150"></a>

## Chaos::FRewindData::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2012 · prototype

```
void Chaos::FRewindData::BufferPhysicsResults(TMap<const IPhysicsProxyBase *,struct FDirtyRigidParticleReplicationErrorData> & DirtyRigidErrors)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401180)

Комментарий исходника

```
Move post-resim error correction data from RewindData to FPullPhysicsData for marshaling to GT where it can be used in render interpolation
```

<a id="sym-1417151"></a>

## Chaos::FRewindData::GetSolver

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2015 · function

```
const FPBDRigidsSolver * Chaos::FRewindData::GetSolver() const
```

AST · строки 2015–2015

```
2015 Возвращает Solver
```

<a id="sym-1417152"></a>

## Chaos::FRewindData::FindValidResimFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2018 · prototype

```
int32 Chaos::FRewindData::FindValidResimFrame(const int32 RequestedFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401186)

Комментарий исходника

```
Find the first previous valid frame having received physics target from the server
```

<a id="sym-1417153"></a>

## Chaos::FRewindData::GetResimFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2021 · function

```
const int32 Chaos::FRewindData::GetResimFrame() const
```

AST · строки 2021–2021

```
2021 Возвращает ResimFrame
```

<a id="sym-1417154"></a>

## Chaos::FRewindData::SetResimFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2022 · function

```
void Chaos::FRewindData::SetResimFrame(int32 Frame)
```

Выполняет присваивание ResimFrame из Frame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2022–2022

```
2022 Записывает в ResimFrame значение Frame
```

<a id="sym-1417155"></a>

## Chaos::FRewindData::IsResimCooldown

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2023 · function

```
const bool Chaos::FRewindData::IsResimCooldown() const
```

AST · строки 2023–2023

```
2023 Возвращает (LatestFrame < ResimCooldownUntilFrame)
```

<a id="sym-1417156"></a>

## Chaos::FRewindData::EndResim

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2026 · prototype

```
void Chaos::FRewindData::EndResim()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401139)

Комментарий исходника

```
Called at the end of resim
```

<a id="sym-1417157"></a>

## Chaos::FRewindData::IsFrameWithinRewindHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2029 · function

```
bool Chaos::FRewindData::IsFrameWithinRewindHistory(int32 Frame) const
```

AST · строки 2029–2029

```
2029 Возвращает Frame < LatestFrame && Frame >= GetEarliestFrame_Internal()
```

<a id="sym-1417158"></a>

## Chaos::FRewindData::RequestResimulation

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2033 · prototype

```
void Chaos::FRewindData::RequestResimulation(int32 RequestedFrame,Chaos::FGeometryParticleHandle * Particle=nullptr)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401211)

Комментарий исходника

```
Request a resimulation by setting a requested frame to rewind to
@param Particle can be used to mark a specific particle as the one triggering the resimulation
```

<a id="sym-1417159"></a>

## Chaos::FRewindData::BlockResim

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2036 · prototype

```
void Chaos::FRewindData::BlockResim()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401213)

Комментарий исходника

```
This blocks any future resimulation to rewind back past the frame this is called on
```

<a id="sym-1417160"></a>

## Chaos::FRewindData::GetBlockedResimFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2039 · function

```
const int32 Chaos::FRewindData::GetBlockedResimFrame() const
```

AST · строки 2039–2039

```
2039 Возвращает BlockResimFrame
```

<a id="sym-1417161"></a>

## Chaos::FRewindData::SetRewindDataOptimization

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2043 · function

```
void Chaos::FRewindData::SetRewindDataOptimization(bool InRewindDataOptimization)
```

Выполняет присваивание bRewindDataOptimization из InRewindDataOptimization. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2043–2043

```
2043 Записывает в bRewindDataOptimization значение InRewindDataOptimization
```

<a id="sym-1417162"></a>

## Chaos::FRewindData::CompareTargetsToLastFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2048 · prototype

```
const int32 Chaos::FRewindData::CompareTargetsToLastFrame()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401112)

Комментарий исходника

```
Check if we have received targets already for the last frame simulated,
if so compare those with the result of the simulation and if they desync return the frame value to request a rewind for to correct the desync
NOTE: This only happens when the client has desynced and is behind the server, so we receive server states for frames not yet simulated
```

<a id="sym-1417163"></a>

## Chaos::FRewindData::GetPreResimState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2051 · prototype

```
void Chaos::FRewindData::GetPreResimState(Chaos::FGeometryParticleHandle * GeometryParticle,FParticleSimpleState * & OutPreResimState)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401176)

Комментарий исходника

```
Get cached pre resimulation state for particle, if there is one
```

<a id="sym-1417164"></a>

## Chaos::FRewindData::RemovePreResimState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2054 · prototype

```
void Chaos::FRewindData::RemovePreResimState(Chaos::FGeometryParticleHandle * GeometryParticle)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401177)

Комментарий исходника

```
Remove cached pre resimulation state for particle
```

<a id="sym-1417165"></a>

## Chaos::FRewindData::CheckVectorThreshold

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2056 · prototype

```
bool Chaos::FRewindData::CheckVectorThreshold(FVec3 A,FVec3 B,float Threshold)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401113)

<a id="sym-1417166"></a>

## Chaos::FRewindData::CheckQuaternionThreshold

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2057 · prototype

```
bool Chaos::FRewindData::CheckQuaternionThreshold(FQuat A,FQuat B,float ThresholdDegrees)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401114)

<a id="sym-1417167"></a>

## Chaos::FRewindData::AdvanceFrameImp

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2062 · prototype

```
void Chaos::FRewindData::AdvanceFrameImp(IResimCacheBase * ResimCache)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401159)

<a id="sym-1417168"></a>

## Chaos::FRewindData::ProcessDirtyPTParticles

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2065 · prototype

```
void Chaos::FRewindData::ProcessDirtyPTParticles(const TParticleView<TPBDRigidParticles<FReal,3>> & DirtyPTParticles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401191)

Комментарий исходника

```
Called post-solve from the evolution with all particles that are dirty after solving physics. Note: Before PQ are applied to XR
```

<a id="sym-1417169"></a>

## Chaos::FRewindData::ProcessDirtyKinematicTargets

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2068 · prototype

```
void Chaos::FRewindData::ProcessDirtyKinematicTargets(const TParticleView<TPBDRigidParticles<FReal,3>> & ActiveKinematicParticles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401190)

Комментарий исходника

```
Called during integration just before KinematicTargets are processed with all active kinematic particles
```

<a id="sym-1417170"></a>

## Chaos::FRewindData::CacheKinematicTarget

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2071 · prototype

```
void Chaos::FRewindData::CacheKinematicTarget(TPBDRigidParticleHandle<FReal,3> & Rigid)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401193)

Комментарий исходника

```
Called during integration just before KinematicTargets are processed
```

<a id="sym-1417171"></a>

## Chaos::FRewindData::CacheDirtyParticleData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2075 · prototype

```
void Chaos::FRewindData::CacheDirtyParticleData(FGeometryParticleHandle * Geometry,const FFrameAndPhase::EParticleHistoryPhase & CurrentPhase,const bool & bDirty)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401194)

Комментарий исходника

```
Called to cache a particles current state into a specified phase of the current frame
@param bDirty will mark the particle as dirty in the rewind history which will continue to cache it for FRewindData::Capacity() amount of frames
```

<a id="sym-1417172"></a>

## Chaos::FRewindData::CacheDirtyJointData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2079 · prototype

```
void Chaos::FRewindData::CacheDirtyJointData(FPBDJointConstraintHandle * Joint,const FFrameAndPhase::EParticleHistoryPhase & CurrentPhase,const bool & bDirty)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401203)

Комментарий исходника

```
Called to cache a joints current state into a specified phase of the current frame
@param bDirty will mark the joint as dirty in the rewind history which will continue to cache it for FRewindData::Capacity() amount of frames
```

<a id="sym-1417173"></a>

## Chaos::FRewindData::CacheCurrentDirtyData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2083 · prototype

```
void Chaos::FRewindData::CacheCurrentDirtyData(const FFrameAndPhase::EParticleHistoryPhase & CurrentPhase)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401205)

Комментарий исходника

```
Caches data for all particles and joints marked dirty in RewindData
@param CurrentPhase Data gets cached under this phase for the current frame, be sure to call this from the corresponding phase during physics
```

<a id="sym-1417174"></a>

## Chaos::FRewindData::TDirtyObjectInfo::TDirtyObjectInfo

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2110 · function

```
Chaos::FRewindData::TDirtyObjectInfo::TDirtyObjectInfo(FDirtyPropertiesPool & InPropertiesPool,TObj & InObj,const int32 CurFrame,const int32 NumFrames,const bool bCacheOnePhase)
```

AST · строки 2110–2116

```
2111 Инициализирует — : History(NumFrames, bCacheOnePhase) , ObjPtr(&InObj) , PropertiesPool(&InPropertiesPool) , LastDirtyFrame(CurFrame)
2115 Пустое тело функции.
```

<a id="sym-1417175"></a>

## Chaos::FRewindData::TDirtyObjectInfo::TDirtyObjectInfo

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2118 · function

```
Chaos::FRewindData::TDirtyObjectInfo::TDirtyObjectInfo(TDirtyObjectInfo && Other)
```

AST · строки 2118–2128

```
2119 Инициализирует — : History(MoveTemp(Other.History)) , ObjPtr(Other.ObjPtr) , PropertiesPool(Other.PropertiesPool) , LastDirtyFrame(Other.LastDirtyFrame) , InitializedOnStep(Other.InitializedOnStep) , bResimAsFollower(Other.bResimAsFollower) , bNeedsResim(Other.bNeedsResim)
2127 Записывает в Other.PropertiesPool значение nullptr
```

<a id="sym-1417176"></a>

## Chaos::FRewindData::TDirtyObjectInfo::~TDirtyObjectInfo

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2130 · function

```
Chaos::FRewindData::TDirtyObjectInfo::~TDirtyObjectInfo()
```

AST · строки 2130–2136

```
2132 Если (PropertiesPool)
2134   Вызывает History.Release(*PropertiesPool)
```

<a id="sym-1417177"></a>

## Chaos::FRewindData::TDirtyObjectInfo::TDirtyObjectInfo

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2138 · prototype

```
Chaos::FRewindData::TDirtyObjectInfo::TDirtyObjectInfo(const TDirtyObjectInfo & Other)
```

Явное объявление · строки 2138–2138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417178"></a>

## Chaos::FRewindData::TDirtyObjectInfo::GetObjectPtr

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2140 · function

```
TObj * Chaos::FRewindData::TDirtyObjectInfo::GetObjectPtr() const
```

AST · строки 2140–2140

```
2140 Возвращает ObjPtr
```

<a id="sym-1417179"></a>

## Chaos::FRewindData::TDirtyObjectInfo::AddFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2143 · function

```
THistoryType & Chaos::FRewindData::TDirtyObjectInfo::AddFrame(const int32 Frame)
```

Границы Ctags · строки 2143–2147

```
2145 Записывает в LastDirtyFrame значение Frame
2146 Возвращает History
```

<a id="sym-1417180"></a>

## Chaos::FRewindData::TDirtyObjectInfo::ClearPhaseAndFuture

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2149 · function

```
void Chaos::FRewindData::TDirtyObjectInfo::ClearPhaseAndFuture(const FFrameAndPhase FrameAndPhase)
```

Передаёт управление History.ClearEntryAndFuture с аргументами FrameAndPhase. Сам вызов записан как отдельная инструкция.

AST · строки 2149–2152

```
2151 Вызывает History.ClearEntryAndFuture(FrameAndPhase)
```

<a id="sym-1417181"></a>

## Chaos::FRewindData::TDirtyObjectInfo::GetHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2154 · function

```
const THistoryType & Chaos::FRewindData::TDirtyObjectInfo::GetHistory() const
```

Границы Ctags · строки 2154–2157

```
2156 Возвращает History
```

<a id="sym-1417182"></a>

## Chaos::FRewindData::TDirtyObjectInfo::GetHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2159 · function

```
THistoryType & Chaos::FRewindData::TDirtyObjectInfo::GetHistory()
```

Границы Ctags · строки 2159–2162

```
2161 Возвращает History
```

<a id="sym-1417183"></a>

## Chaos::FRewindData::TDirtyObjectInfo::MarkDirty

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2164 · function

```
void Chaos::FRewindData::TDirtyObjectInfo::MarkDirty(const int32 Frame)
```

Выполняет присваивание LastDirtyFrame из Frame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2164–2167

```
2166 Записывает в LastDirtyFrame значение Frame
```

<a id="sym-1417184"></a>

## Chaos::FRewindData::FDirtyParticleErrorInfo::FDirtyParticleErrorInfo

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2181 · function

```
Chaos::FRewindData::FDirtyParticleErrorInfo::FDirtyParticleErrorInfo(FGeometryParticleHandle & InHandle)
```

AST · строки 2181–2182

```
2181 Инициализирует — : HandlePtr(&InHandle)
2182 Пустое тело функции.
```

<a id="sym-1417185"></a>

## Chaos::FRewindData::FDirtyParticleErrorInfo::AccumulateError

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2184 · function

```
void Chaos::FRewindData::FDirtyParticleErrorInfo::AccumulateError(FVec3 NewErrorX,FQuat NewErrorR)
```

AST · строки 2184–2188

```
2186 Обновляет ErrorX операцией += с NewErrorX
2187 Обновляет ErrorR операцией *= с NewErrorR
```

<a id="sym-1417186"></a>

## Chaos::FRewindData::FDirtyParticleErrorInfo::GetObjectPtr

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2190 · function

```
FGeometryParticleHandle * Chaos::FRewindData::FDirtyParticleErrorInfo::GetObjectPtr() const
```

AST · строки 2190–2190

```
2190 Возвращает HandlePtr
```

<a id="sym-1417187"></a>

## Chaos::FRewindData::FDirtyParticleErrorInfo::GetErrorX

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2191 · function

```
FVec3 Chaos::FRewindData::FDirtyParticleErrorInfo::GetErrorX() const
```

AST · строки 2191–2191

```
2191 Возвращает ErrorX
```

<a id="sym-1417188"></a>

## Chaos::FRewindData::FDirtyParticleErrorInfo::GetErrorR

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2192 · function

```
FQuat Chaos::FRewindData::FDirtyParticleErrorInfo::GetErrorR() const
```

AST · строки 2192–2192

```
2192 Возвращает ErrorR
```

<a id="sym-1417189"></a>

## Chaos::FRewindData::FindDirtyObjImp

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2196 · function

```
auto * Chaos::FRewindData::FindDirtyObjImp(TDirtyObjs & DirtyObjs,TObj & Handle)
```

Возвращает результат DirtyObjs.Find с аргументами &Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2196–2199

```
2198 Возвращает DirtyObjs.Find(&Handle)
```

<a id="sym-1417190"></a>

## Chaos::FRewindData::FindDirtyObjImp

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2202 · function

```
const auto * Chaos::FRewindData::FindDirtyObjImp(const TDirtyObjs & DirtyObjs,TObj & Handle) const
```

Возвращает результат DirtyObjs.Find с аргументами &Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2202–2205

```
2204 Возвращает DirtyObjs.Find(&Handle)
```

<a id="sym-1417191"></a>

## Chaos::FRewindData::FindDirtyObj

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2207 · function

```
FDirtyParticleInfo * Chaos::FRewindData::FindDirtyObj(const FGeometryParticleHandle & Handle)
```

Возвращает результат FindDirtyObjImp с аргументами DirtyParticles, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2207–2210

```
2209 Возвращает FindDirtyObjImp(DirtyParticles, Handle)
```

<a id="sym-1417192"></a>

## Chaos::FRewindData::FindDirtyObj

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2212 · function

```
FDirtyJointInfo * Chaos::FRewindData::FindDirtyObj(const FPBDJointConstraintHandle & Handle)
```

Возвращает результат FindDirtyObjImp с аргументами DirtyJoints, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2212–2215

```
2214 Возвращает FindDirtyObjImp(DirtyJoints, Handle)
```

<a id="sym-1417193"></a>

## Chaos::FRewindData::FindDirtyObj

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2217 · function

```
const FDirtyParticleInfo * Chaos::FRewindData::FindDirtyObj(const FGeometryParticleHandle & Handle) const
```

Возвращает результат FindDirtyObjImp с аргументами DirtyParticles, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2217–2220

```
2219 Возвращает FindDirtyObjImp(DirtyParticles, Handle)
```

<a id="sym-1417194"></a>

## Chaos::FRewindData::FindDirtyObj

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2222 · function

```
const FDirtyJointInfo * Chaos::FRewindData::FindDirtyObj(const FPBDJointConstraintHandle & Handle) const
```

Возвращает результат FindDirtyObjImp с аргументами DirtyJoints, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2222–2225

```
2224 Возвращает FindDirtyObjImp(DirtyJoints, Handle)
```

<a id="sym-1417195"></a>

## Chaos::FRewindData::FindOrAddDirtyObjImp

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2228 · function

```
auto & Chaos::FRewindData::FindOrAddDirtyObjImp(TDirtyObjs & DirtyObjs,TObj & Handle,const int32 InitializedOnFrame=INDEX_NONE)
```

Границы Ctags · строки 2228–2239

```
2230 Если (auto Info = DirtyObjs.Find(&Handle))
2232   Возвращает *Info
2235 Операция — using TDirtyObj = decltype(NoRefHelper(DirtyObjs.GetDenseAt(0)));
2236 Объявляет — TDirtyObj& Info = DirtyObjs.Add(&Handle, TDirtyObj(PropertiesPool, Handle, CurFrame, Managers.Capacity(), bRewindDataOptimization));
2237 Записывает в Info.InitializedOnStep значение InitializedOnFrame
2238 Возвращает Info
```

<a id="sym-1417196"></a>

## Chaos::FRewindData::FindOrAddDirtyObj

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2241 · function

```
FDirtyParticleInfo & Chaos::FRewindData::FindOrAddDirtyObj(FGeometryParticleHandle & Handle,const int32 InitializedOnFrame=INDEX_NONE)
```

Возвращает результат FindOrAddDirtyObjImp с аргументами DirtyParticles, Handle, InitializedOnFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2241–2244

```
2243 Возвращает FindOrAddDirtyObjImp(DirtyParticles, Handle, InitializedOnFrame)
```

<a id="sym-1417197"></a>

## Chaos::FRewindData::FindOrAddDirtyObj

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2246 · function

```
FDirtyJointInfo & Chaos::FRewindData::FindOrAddDirtyObj(FPBDJointConstraintHandle & Handle,const int32 InitializedOnFrame=INDEX_NONE)
```

Возвращает результат FindOrAddDirtyObjImp с аргументами DirtyJoints, Handle, InitializedOnFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2246–2249

```
2248 Возвращает FindOrAddDirtyObjImp(DirtyJoints, Handle, InitializedOnFrame)
```

<a id="sym-1417198"></a>

## Chaos::FRewindData::GetPastStateAtFrameImp

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2252 · function

```
auto Chaos::FRewindData::GetPastStateAtFrameImp(const TDirtyObjs & DirtyObjs,const TObj & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase) const
```

AST · строки 2252–2260

```
2254 Вызывает ensure(!IsResim())
2255 Вызывает ensure(Frame >= LatestFrame - FramesSaved)
2257 Объявляет — const auto* Info = DirtyObjs.Find(&Handle);
2258 Объявляет — const auto* State = Info ? &Info->GetHistory() : nullptr;
2259 Возвращает TObjState(State, Handle, PropertiesPool, { Frame, Phase })
```

<a id="sym-1417199"></a>

## Chaos::FRewindData::CanRewindToFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2263 · prototype

```
bool Chaos::FRewindData::CanRewindToFrame(int32 RewindFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401126)

Комментарий исходника

```
Returns whether rewinding to RewindFrame is possible (if we have history for the frame etc.)
```

<a id="sym-1417200"></a>

## Chaos::FRewindData::AllowRewindToFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2266 · prototype

```
bool Chaos::FRewindData::AllowRewindToFrame(int32 RewindFrame) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401125)

Комментарий исходника

```
Returns whether rewinding to RewindFrame is allowed (if we are currently under cooldown etc.)
```

<a id="sym-1417201"></a>

## Chaos::FRewindData::RewindToFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2269 · prototype

```
void Chaos::FRewindData::RewindToFrame(int32 RewindFrame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401128)

Комментарий исходника

```
Apply the cached history state for the given frame cached particles and joints
```

<a id="sym-1417202"></a>

## Chaos::FRewindData::ApplyTargets

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2272 · prototype

```
void Chaos::FRewindData::ApplyTargets(const int32 Frame,const bool bResetSimulation)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401107)

Комментарий исходника

```
Apply targets positions and velocities while resimulating
```

<a id="sym-1417203"></a>

## Chaos::FRewindData::StepNonResimParticles

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2275 · prototype

```
void Chaos::FRewindData::StepNonResimParticles(const int32 Frame)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401140)

Комментарий исходника

```
Apply resim data for objects not simulating during resimulation
```

<a id="sym-1417204"></a>

## Chaos::FRewindData::DesyncObject

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2278 · function

```
void Chaos::FRewindData::DesyncObject(TDirtyInfo & Info,const FFrameAndPhase FrameAndPhase)
```

AST · строки 2278–2282

```
2280 Вызывает Info.ClearPhaseAndFuture(FrameAndPhase)
2281 Вызывает Info.GetObjectPtr()->SetSyncState(ESyncState::HardDesync)
```

<a id="sym-1417205"></a>

## Chaos::FRewindData::OverlapsAnyResimBubble

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2346 · prototype

```
bool Chaos::FRewindData::OverlapsAnyResimBubble(const Chaos::FAABB3 & InAABB) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401115)

Комментарий исходника

```
This can be used to determine if an update that affects physics and restricts its effects to within an AABB can be skipped during a resim
```

<a id="sym-1417206"></a>

## Chaos::FRewindData::TraceParticlesModifiedDuringRewind

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2350 · prototype

```
void Chaos::FRewindData::TraceParticlesModifiedDuringRewind()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401138)

Комментарий исходника

```
Traces the particles that were modified during rewind. in the bubble resim case this also traces particles that were frozen.
```

<a id="sym-1417207"></a>

## Chaos::FRewindData::FreezeParticlesOutsideResimBubbles

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2354 · prototype

```
void Chaos::FRewindData::FreezeParticlesOutsideResimBubbles()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401123)

Комментарий исходника

```
Freeze particles outside resim bubbles before rewind/resim
```

<a id="sym-1417208"></a>

## Chaos::FRewindData::UnfreezeParticlesOutsideResimBubbles

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2356 · prototype

```
void Chaos::FRewindData::UnfreezeParticlesOutsideResimBubbles()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401124)

Комментарий исходника

```
Unfreeze particles that were frozen, this happens at the end of a resim (after all the resim frames have occurred)
```

<a id="sym-1417209"></a>

## Chaos::FRewindData::GetParticleSweptAABB

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2358 · prototype

```
FAABB3 Chaos::FRewindData::GetParticleSweptAABB(const FGeometryParticleHandle * ParticleHandle,FDirtyParticleInfo * DirtyParticleInfo,const FFrameAndPhase & AtFrameAndPhase,float HorizonDuration,float ExtraSweptDistance,float ExtraThickness) const
```

Комментарий исходника

```
Util function to get a particle's swept AABB at a given frame and phase of the history
```

<a id="sym-1417210"></a>

## Chaos::FRewindData::FindParticlesOverlappingResimBubbles

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2361 · prototype

```
void Chaos::FRewindData::FindParticlesOverlappingResimBubbles(const FFrameAndPhase & RewindFrameAndPhase,float TotalResimDuration,TSet<FGeometryParticleHandle * > & OutParticlesOverlappingResimBubbles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401121)

Комментарий исходника

```
Adds all particles needing resim and particle likely to interact with them during resim to OutParticlesOverlappingResimBubbles
This is accomplished by creating resim "bubbles" around particles needing resim and growing them as they overlap other particles
```

<a id="sym-1417211"></a>

## Chaos::FRewindData::IsResimAndInSync

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2376 · function

```
bool Chaos::FRewindData::IsResimAndInSync(const TObj & Handle) const
```

AST · строки 2376–2376

```
2376 Возвращает IsResim() && Handle.SyncState() == ESyncState::InSync
```

<a id="sym-1417212"></a>

## Chaos::FRewindData::DesyncIfNecessary

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2379 · prototype

```
void Chaos::FRewindData::DesyncIfNecessary(TDirtyInfo & Info,const FFrameAndPhase FrameAndPhase)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401151)

<a id="sym-1417213"></a>

## Chaos::FRewindData::CachePreResimState

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2381 · prototype

```
void Chaos::FRewindData::CachePreResimState(FGeometryParticleHandle & Handle)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401173)

<a id="sym-1417214"></a>

## Chaos::FRewindData::AccumulateErrorIfNecessary

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2384 · function

```
void Chaos::FRewindData::AccumulateErrorIfNecessary(TObj & Handle,const FFrameAndPhase FrameAndPhase)
```

AST · строки 2384–2384

```
2384 Пустое тело функции.
```

<a id="sym-1417215"></a>

## Chaos::IRewindCallback::~IRewindCallback

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2398 · prototype

```
Chaos::IRewindCallback::~IRewindCallback()
```

Явное объявление · строки 2398–2398

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417216"></a>

## Chaos::IRewindCallback::PreProcessInputs_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2401 · function

```
void Chaos::IRewindCallback::PreProcessInputs_Internal(int32 PhysicsStep)
```

AST · строки 2401–2401

```
2401 Пустое тело функции.
```

<a id="sym-1417217"></a>

## Chaos::IRewindCallback::ProcessInputs_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2406 · function

```
void Chaos::IRewindCallback::ProcessInputs_Internal(int32 PhysicsStep,const TArray<FSimCallbackInputAndObject> & SimCallbackInputs)
```

AST · строки 2406–2406

```
2406 Пустое тело функции.
```

<a id="sym-1417218"></a>

## Chaos::IRewindCallback::PostProcessInputs_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2409 · function

```
void Chaos::IRewindCallback::PostProcessInputs_Internal(int32 PhysicsStep)
```

AST · строки 2409–2409

```
2409 Пустое тело функции.
```

<a id="sym-1417219"></a>

## Chaos::IRewindCallback::ApplyCallbacks_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2412 · function

```
void Chaos::IRewindCallback::ApplyCallbacks_Internal(int32 PhysicsStep,const TArray<ISimCallbackObject * > & SimCallbackObjects)
```

AST · строки 2412–2412

```
2412 Пустое тело функции.
```

<a id="sym-1417220"></a>

## Chaos::IRewindCallback::ProcessInputs_External

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2418 · function

```
void Chaos::IRewindCallback::ProcessInputs_External(int32 PhysicsStep,const TArray<FSimCallbackInputAndObject> & SimCallbackInputs)
```

AST · строки 2418–2418

```
2418 Пустое тело функции.
```

<a id="sym-1417221"></a>

## Chaos::IRewindCallback::InjectInputs_External

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2425 · function

```
void Chaos::IRewindCallback::InjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

AST · строки 2425–2425

```
2425 Пустое тело функции.
```

<a id="sym-1417222"></a>

## Chaos::IRewindCallback::ProduceInputs_External

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2431 · function

```
void Chaos::IRewindCallback::ProduceInputs_External(int32 PhysicsStep)
```

AST · строки 2431–2431

```
2431 Пустое тело функции.
```

<a id="sym-1417223"></a>

## Chaos::IRewindCallback::TriggerRewindIfNeeded_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2437 · function

```
int32 Chaos::IRewindCallback::TriggerRewindIfNeeded_Internal(int32 LatestStepCompleted)
```

AST · строки 2437–2437

```
2437 Возвращает INDEX_NONE
```

<a id="sym-1417224"></a>

## Chaos::IRewindCallback::AddResimulationRequest_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2440 · function

```
void Chaos::IRewindCallback::AddResimulationRequest_Internal(const int32 PhysicsStep,const float DeltaSeconds)
```

AST · строки 2440–2440

```
2440 Пустое тело функции.
```

<a id="sym-1417225"></a>

## Chaos::IRewindCallback::PreResimStep_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2445 · function

```
void Chaos::IRewindCallback::PreResimStep_Internal(int32 PhysicsStep,bool bFirstStep)
```

AST · строки 2445–2445

```
2445 Пустое тело функции.
```

<a id="sym-1417226"></a>

## Chaos::IRewindCallback::PostResimStep_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2450 · function

```
void Chaos::IRewindCallback::PostResimStep_Internal(int32 PhysicsStep)
```

AST · строки 2450–2450

```
2450 Пустое тело функции.
```

<a id="sym-1417227"></a>

## Chaos::IRewindCallback::RegisterRewindableSimCallback_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2453 · function

```
void Chaos::IRewindCallback::RegisterRewindableSimCallback_Internal(ISimCallbackObject * Callback)
```

AST · строки 2453–2453

```
2453 Пустое тело функции.
```

<a id="sym-1417228"></a>

## Chaos::IRewindCallback::UnregisterRewindableSimCallback_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2456 · function

```
void Chaos::IRewindCallback::UnregisterRewindableSimCallback_Internal(ISimCallbackObject * Callback)
```

AST · строки 2456–2456

```
2456 Пустое тело функции.
```

<a id="sym-1417229"></a>

## Chaos::IRewindCallback::SetResimDebugInfo_Internal

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 2459 · function

```
void Chaos::IRewindCallback::SetResimDebugInfo_Internal(const FResimDebugInfo & ResimDebugInfo)
```

AST · строки 2459–2459

```
2459 Пустое тело функции.
```

<a id="sym-1417230"></a>

## FSolverTrailingFilterSettings::FSolverTrailingFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FSolverTrailingFilterSettings::FSolverTrailingFilterSettings()
```

AST · строки 17–22

```
18 Инициализирует — : FilterEnabled(false) , MinMass(0.0f) , MinSpeed(0.f) , MinVolume(0.f)
22 Пустое тело функции.
```

<a id="sym-1417231"></a>

## FSolverCollisionFilterSettings::FSolverCollisionFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 46 · function

```
GENERATED_USTRUCT_BODY () FSolverCollisionFilterSettings::FSolverCollisionFilterSettings()
```

AST · строки 46–51

```
47 Инициализирует — : FilterEnabled(false) , MinMass(0.0f) , MinSpeed(0.0f) , MinImpulse(0.0f)
51 Пустое тело функции.
```

<a id="sym-1417232"></a>

## FSolverBreakingFilterSettings::FSolverBreakingFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 76 · function

```
GENERATED_USTRUCT_BODY () FSolverBreakingFilterSettings::FSolverBreakingFilterSettings()
```

AST · строки 76–81

```
77 Инициализирует — : FilterEnabled(false) , MinMass(0.0f) , MinSpeed(0.0f) , MinVolume(0.0f)
81 Пустое тело функции.
```

<a id="sym-1417233"></a>

## FSolverRemovalFilterSettings::FSolverRemovalFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 105 · function

```
GENERATED_USTRUCT_BODY () FSolverRemovalFilterSettings::FSolverRemovalFilterSettings()
```

AST · строки 105–109

```
106 Инициализирует — : FilterEnabled(false) , MinMass(0.0f) , MinVolume(0.0f)
109 Пустое тело функции.
```

<a id="sym-1417234"></a>

## Chaos::FSolverCollisionEventFilter::FSolverCollisionEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 139 · function

```
Chaos::FSolverCollisionEventFilter::FSolverCollisionEventFilter()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1417235"></a>

## Chaos::FSolverCollisionEventFilter::FSolverCollisionEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 140 · function

```
Chaos::FSolverCollisionEventFilter::FSolverCollisionEventFilter(const FSolverCollisionFilterSettings & InSettings)
```

AST · строки 140–140

```
140 Инициализирует — : Settings(InSettings)
140 Пустое тело функции.
```

<a id="sym-1417236"></a>

## Chaos::FSolverCollisionEventFilter::Pass

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 142 · prototype

```
bool Chaos::FSolverCollisionEventFilter::Pass(const Chaos::FCollidingData & InData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1417237"></a>

## Chaos::FSolverCollisionEventFilter::Enabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 143 · function

```
bool Chaos::FSolverCollisionEventFilter::Enabled() const
```

AST · строки 143–143

```
143 Возвращает Settings.FilterEnabled
```

<a id="sym-1417238"></a>

## Chaos::FSolverCollisionEventFilter::UpdateFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 144 · function

```
void Chaos::FSolverCollisionEventFilter::UpdateFilterSettings(const FSolverCollisionFilterSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в Settings значение InSettings
```

<a id="sym-1417239"></a>

## Chaos::FSolverTrailingEventFilter::FSolverTrailingEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 152 · function

```
Chaos::FSolverTrailingEventFilter::FSolverTrailingEventFilter()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1417240"></a>

## Chaos::FSolverTrailingEventFilter::FSolverTrailingEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 153 · function

```
Chaos::FSolverTrailingEventFilter::FSolverTrailingEventFilter(const FSolverTrailingFilterSettings & InSettings)
```

AST · строки 153–153

```
153 Инициализирует — : Settings(InSettings)
153 Пустое тело функции.
```

<a id="sym-1417241"></a>

## Chaos::FSolverTrailingEventFilter::Pass

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 155 · prototype

```
bool Chaos::FSolverTrailingEventFilter::Pass(const Chaos::FTrailingData & InData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1417242"></a>

## Chaos::FSolverTrailingEventFilter::Enabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 156 · function

```
bool Chaos::FSolverTrailingEventFilter::Enabled() const
```

AST · строки 156–156

```
156 Возвращает Settings.FilterEnabled
```

<a id="sym-1417243"></a>

## Chaos::FSolverTrailingEventFilter::UpdateFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 157 · function

```
void Chaos::FSolverTrailingEventFilter::UpdateFilterSettings(const FSolverTrailingFilterSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в Settings значение InSettings
```

<a id="sym-1417244"></a>

## Chaos::FSolverBreakingEventFilter::FSolverBreakingEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 165 · function

```
Chaos::FSolverBreakingEventFilter::FSolverBreakingEventFilter()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1417245"></a>

## Chaos::FSolverBreakingEventFilter::FSolverBreakingEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 166 · function

```
Chaos::FSolverBreakingEventFilter::FSolverBreakingEventFilter(const FSolverBreakingFilterSettings & InSettings)
```

AST · строки 166–166

```
166 Инициализирует — : Settings(InSettings)
166 Пустое тело функции.
```

<a id="sym-1417246"></a>

## Chaos::FSolverBreakingEventFilter::Pass

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 168 · prototype

```
bool Chaos::FSolverBreakingEventFilter::Pass(const Chaos::FBreakingData & InData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1417247"></a>

## Chaos::FSolverBreakingEventFilter::Enabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 169 · function

```
bool Chaos::FSolverBreakingEventFilter::Enabled() const
```

AST · строки 169–169

```
169 Возвращает Settings.FilterEnabled
```

<a id="sym-1417248"></a>

## Chaos::FSolverBreakingEventFilter::UpdateFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 170 · function

```
void Chaos::FSolverBreakingEventFilter::UpdateFilterSettings(const FSolverBreakingFilterSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в Settings значение InSettings
```

<a id="sym-1417249"></a>

## Chaos::FSolverRemovalEventFilter::FSolverRemovalEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 178 · function

```
Chaos::FSolverRemovalEventFilter::FSolverRemovalEventFilter()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1417250"></a>

## Chaos::FSolverRemovalEventFilter::FSolverRemovalEventFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 179 · function

```
Chaos::FSolverRemovalEventFilter::FSolverRemovalEventFilter(const FSolverRemovalFilterSettings & InSettings)
```

AST · строки 179–179

```
179 Инициализирует — : Settings(InSettings)
179 Пустое тело функции.
```

<a id="sym-1417251"></a>

## Chaos::FSolverRemovalEventFilter::Pass

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 181 · prototype

```
bool Chaos::FSolverRemovalEventFilter::Pass(const Chaos::FRemovalData & InData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1417252"></a>

## Chaos::FSolverRemovalEventFilter::Enabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 182 · function

```
bool Chaos::FSolverRemovalEventFilter::Enabled() const
```

AST · строки 182–182

```
182 Возвращает Settings.FilterEnabled
```

<a id="sym-1417253"></a>

## Chaos::FSolverRemovalEventFilter::UpdateFilterSettings

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 183 · function

```
void Chaos::FSolverRemovalEventFilter::UpdateFilterSettings(const FSolverRemovalFilterSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в Settings значение InSettings
```

<a id="sym-1417254"></a>

## Chaos::FSolverEventFilters::FSolverEventFilters

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 195 · function

```
Chaos::FSolverEventFilters::FSolverEventFilters()
```

AST · строки 195–204

```
196 Инициализирует — : CollisionFilter(new FSolverCollisionEventFilter()) , BreakingFilter(new FSolverBreakingEventFilter()) , TrailingFilter(new FSolverTrailingEventFilter()) , RemovalFilter(new FSolverRemovalEventFilter()) , CollisionEventsEnabled(false) , BreakingEventsEnabled(false) , TrailingEventsEnabled(false) , RemovalEventsEnabled(false)
204 Пустое тело функции.
```

<a id="sym-1417255"></a>

## Chaos::FSolverEventFilters::SetGenerateCollisionEvents

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 206 · function

```
void Chaos::FSolverEventFilters::SetGenerateCollisionEvents(bool bDoGenerate)
```

Выполняет присваивание CollisionEventsEnabled из bDoGenerate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в CollisionEventsEnabled значение bDoGenerate
```

<a id="sym-1417256"></a>

## Chaos::FSolverEventFilters::SetGenerateBreakingEvents

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 207 · function

```
void Chaos::FSolverEventFilters::SetGenerateBreakingEvents(bool bDoGenerate)
```

Выполняет присваивание BreakingEventsEnabled из bDoGenerate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в BreakingEventsEnabled значение bDoGenerate
```

<a id="sym-1417257"></a>

## Chaos::FSolverEventFilters::SetGenerateTrailingEvents

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 208 · function

```
void Chaos::FSolverEventFilters::SetGenerateTrailingEvents(bool bDoGenerate)
```

Выполняет присваивание TrailingEventsEnabled из bDoGenerate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в TrailingEventsEnabled значение bDoGenerate
```

<a id="sym-1417258"></a>

## Chaos::FSolverEventFilters::SetGenerateRemovalEvents

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 209 · function

```
void Chaos::FSolverEventFilters::SetGenerateRemovalEvents(bool bDoGenerate)
```

Выполняет присваивание RemovalEventsEnabled из bDoGenerate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в RemovalEventsEnabled значение bDoGenerate
```

<a id="sym-1417259"></a>

## Chaos::FSolverEventFilters::GetCollisionFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 212 · function

```
FSolverCollisionEventFilter * Chaos::FSolverEventFilters::GetCollisionFilter() const
```

Возвращает результат CollisionFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает CollisionFilter.Get()
```

<a id="sym-1417260"></a>

## Chaos::FSolverEventFilters::GetBreakingFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 213 · function

```
FSolverBreakingEventFilter * Chaos::FSolverEventFilters::GetBreakingFilter() const
```

Возвращает результат BreakingFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает BreakingFilter.Get()
```

<a id="sym-1417261"></a>

## Chaos::FSolverEventFilters::GetTrailingFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 214 · function

```
FSolverTrailingEventFilter * Chaos::FSolverEventFilters::GetTrailingFilter() const
```

Возвращает результат TrailingFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает TrailingFilter.Get()
```

<a id="sym-1417262"></a>

## Chaos::FSolverEventFilters::GetRemovalFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 215 · function

```
FSolverRemovalEventFilter * Chaos::FSolverEventFilters::GetRemovalFilter() const
```

Возвращает результат RemovalFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает RemovalFilter.Get()
```

<a id="sym-1417263"></a>

## Chaos::FSolverEventFilters::GetCollisionFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 218 · function

```
FSolverCollisionEventFilter * Chaos::FSolverEventFilters::GetCollisionFilter()
```

Возвращает результат CollisionFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает CollisionFilter.Get()
```

<a id="sym-1417264"></a>

## Chaos::FSolverEventFilters::GetBreakingFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 219 · function

```
FSolverBreakingEventFilter * Chaos::FSolverEventFilters::GetBreakingFilter()
```

Возвращает результат BreakingFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает BreakingFilter.Get()
```

<a id="sym-1417265"></a>

## Chaos::FSolverEventFilters::GetTrailingFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 220 · function

```
FSolverTrailingEventFilter * Chaos::FSolverEventFilters::GetTrailingFilter()
```

Возвращает результат TrailingFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает TrailingFilter.Get()
```

<a id="sym-1417266"></a>

## Chaos::FSolverEventFilters::GetRemovalFilter

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 221 · function

```
FSolverRemovalEventFilter * Chaos::FSolverEventFilters::GetRemovalFilter()
```

Возвращает результат RemovalFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает RemovalFilter.Get()
```

<a id="sym-1417267"></a>

## Chaos::FSolverEventFilters::IsCollisionEventEnabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 223 · function

```
bool Chaos::FSolverEventFilters::IsCollisionEventEnabled() const
```

AST · строки 223–223

```
223 Возвращает CollisionEventsEnabled
```

<a id="sym-1417268"></a>

## Chaos::FSolverEventFilters::IsBreakingEventEnabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 224 · function

```
bool Chaos::FSolverEventFilters::IsBreakingEventEnabled() const
```

AST · строки 224–224

```
224 Возвращает BreakingEventsEnabled
```

<a id="sym-1417269"></a>

## Chaos::FSolverEventFilters::IsTrailingEventEnabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 225 · function

```
bool Chaos::FSolverEventFilters::IsTrailingEventEnabled() const
```

AST · строки 225–225

```
225 Возвращает TrailingEventsEnabled
```

<a id="sym-1417270"></a>

## Chaos::FSolverEventFilters::IsRemovalEventEnabled

Source/Runtime/Experimental/Chaos/Public/SolverEventFilters.h, строка 226 · function

```
bool Chaos::FSolverEventFilters::IsRemovalEventEnabled() const
```

AST · строки 226–226

```
226 Возвращает RemovalEventsEnabled
```

<a id="sym-1417271"></a>

## Chaos::TAABB::FindClosestPoint

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 39 · function

```
TVector<T,d> Chaos::TAABB::FindClosestPoint(const TVector<T,d> & StartPoint,const T Thickness) const
```

AST · строки 39–86

```
41 Объявляет — TVector<T, d> Result(0);
44 Объявляет — bool bIsExterior = false;
45 Цикл — for (int i = 0; i < 3; i++)
47   Объявляет — T v = StartPoint[i];
48   Если (v < MMin[i])
50     Записывает в v значение MMin[i]
51     Записывает в bIsExterior значение true
53   Если (v > MMax[i])
55     Записывает в v значение MMax[i]
56     Записывает в bIsExterior значение true
58   Записывает в Result[i] значение v
61 Если (!bIsExterior)
63   Объявляет — TArray<Pair<T, TVector<T, d>>> Intersections;
66   Цикл — for (int32 i = 0; i < d; ++i)
68     Объявляет — auto PlaneIntersection = TCorePlane<T, d>(MMin - Thickness, -TVector<T, d>::AxisVector(i)).FindClosestPoint(Result, 0);
69     Вызывает Intersections.Add(MakePair((T)(PlaneIntersection - Result).Size(), -TVector<T, d>::AxisVector(i)))
70     Записывает в PlaneIntersection значение TCorePlane<T, d>(MMax + Thickness, TVector<T, d>::AxisVector(i)).FindClosestPoint(Result, 0)
71     Вызывает Intersections.Add(MakePair((T)(PlaneIntersection - Result).Size(), TVector<T, d>::AxisVector(i)))
73   Вызывает Intersections.Sort([](const Pair<T, TVector<T, d>>& Elem1, const Pair<T, TVector<T, d>>& Elem2) { return Elem1.First < Elem2.First; })
75   Если (!FMath::IsNearlyEqual(Intersections[0].First, (T)0.))
77     Объявляет — T SmallestDistance = Intersections[0].First;
78     Обновляет Result операцией += с Intersections[0].Second * Intersections[0].First
79     Цикл — for (int32 i = 1; i < 3 && FMath::IsNearlyEqual(SmallestDistance, Intersections[i].First); ++i)
81       Обновляет Result операцией += с Intersections[i].Second * Intersections[i].First
85 Возвращает Result
```

<a id="sym-1417272"></a>

## Chaos::TAABB::FindClosestPoint::__anonba5e99590102

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 73 · function

```
Chaos::TAABB::FindClosestPoint::__anonba5e99590102(const Pair<T, TVector<T, d>>& Elem1, const Pair<T, TVector<T, d>>& Elem2)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает Elem1.First < Elem2.First
```

<a id="sym-1417273"></a>

## Chaos::TAABB::FindClosestIntersectionImp

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 89 · function

```
Pair<TVector<FReal,d>,bool> Chaos::TAABB::FindClosestIntersectionImp(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & EndPoint,const FReal Thickness) const
```

AST · строки 89–110

```
91 Объявляет — TArray<Pair<FReal, TVector<FReal, d>>> Intersections;
92 Цикл — for (int32 i = 0; i < d; ++i)
94   Объявляет — auto PlaneIntersection = TCorePlane<FReal, d>(TVector<FReal, d>(MMin) - Thickness, -TVector<FReal, d>::AxisVector(i)).FindClosestIntersection(StartPoint, EndPoint, 0);
95   Если (PlaneIntersection.Second)
96     Вызывает Intersections.Add(MakePair((FReal)(PlaneIntersection.First - StartPoint).Size(), PlaneIntersection.First))
97   Записывает в PlaneIntersection значение TCorePlane<FReal, d>(TVector<FReal, d>(MMax) + Thickness, TVector<FReal, d>::AxisVector(i)).FindClosestIntersection(StartPoint, EndPoint, 0)
98   Если (PlaneIntersection.Second)
99     Вызывает Intersections.Add(MakePair((FReal)(PlaneIntersection.First - StartPoint).Size(), PlaneIntersection.First))
101 Вызывает Intersections.Sort([](const Pair<FReal, TVector<FReal, d>>& Elem1, const Pair<FReal, TVector<FReal, d>>& Elem2) { return Elem1.First < Elem2.First; })
102 Перебор — for (const auto& Elem : Intersections)
104   Если (SignedDistance(Elem.Second) < (Thickness + 1e-4))
106     Возвращает MakePair(Elem.Second, true)
109 Возвращает MakePair(TVector<FReal, d>(0), false)
```

<a id="sym-1417274"></a>

## Chaos::TAABB::FindClosestIntersectionImp::__anonba5e99590202

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 101 · function

```
Chaos::TAABB::FindClosestIntersectionImp::__anonba5e99590202(const Pair<FReal, TVector<FReal, d>>& Elem1, const Pair<FReal, TVector<FReal, d>>& Elem2)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает Elem1.First < Elem2.First
```

<a id="sym-1417275"></a>

## Chaos::TAABB::Raycast

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 114 · function

```
bool Chaos::TAABB::Raycast(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,TVector<FReal,d> & OutPosition,TVector<FReal,d> & OutNormal,int32 & OutFaceIndex) const
```

Возвращает результат Raycasts::RayAabb с аргументами StartPoint, Dir, Length, Thickness, MMin, MMax, OutTime, OutPosition, OutNormal, OutFaceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Raycasts::RayAabb(StartPoint, Dir, Length, Thickness, MMin, MMax, OutTime, OutPosition, OutNormal, OutFaceIndex)
```

<a id="sym-1417276"></a>

## Chaos::TransformedAABBHelper2

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 120 · function

```
TAABB<T,3> Chaos::TransformedAABBHelper2(const TAABB<T,3> & AABB,const TRigidTransform<U,3> & SpaceTransform)
```

AST · строки 120–161

```
123 Если (AABB.IsFull() || AABB.IsEmpty())
125   Возвращает AABB
129 Объявляет — const TVec3<T> Translation = TVec3<T>(SpaceTransform.GetTranslation());
130 Объявляет — const TRotation3<T> Rotation = TRotation3<T>(SpaceTransform.GetRotation());
131 Объявляет — const TVec3<T> Scale = TVec3<T>(SpaceTransform.GetScale3D());
135 Объявляет — const TVec3<T> Extent = T(0.5) * Scale * (AABB.Max() - AABB.Min());
136 Объявляет — const TVec3<T> Vert0 = TVec3<T>(Extent.X, Extent.Y, Extent.Z);
137 Объявляет — const TVec3<T> Vert1 = TVec3<T>(Extent.X, Extent.Y, -Extent.Z);
138 Объявляет — const TVec3<T> Vert2 = TVec3<T>(Extent.X, -Extent.Y, Extent.Z);
139 Объявляет — const TVec3<T> Vert3 = TVec3<T>(Extent.X, -Extent.Y, -Extent.Z);
142 Объявляет — const TVec3<T> RVert0 = Rotation * Vert0;
143 Объявляет — const TVec3<T> RVert1 = Rotation * Vert1;
144 Объявляет — const TVec3<T> RVert2 = Rotation * Vert2;
145 Объявляет — const TVec3<T> RVert3 = Rotation * Vert3;
148 Объявляет — TVec3<T> RExtent = TVec3<T>(0);
149 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert0.GetAbs())
150 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert1.GetAbs())
151 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert2.GetAbs())
152 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert3.GetAbs())
156 Объявляет — const TVec3<T> Center = T(0.5) * (AABB.Min() + AABB.Max());
157 Объявляет — const TVec3<T> TCenter = Translation + Rotation * (Scale * Center);
160 Возвращает TAABB<T, 3>(TCenter - RExtent, TCenter + RExtent)
```

<a id="sym-1417277"></a>

## Chaos::InverseTransformedAABBHelper2

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 164 · function

```
TAABB<T,3> Chaos::InverseTransformedAABBHelper2(const TAABB<T,3> & AABB,const TRigidTransform<U,3> & SpaceTransform)
```

AST · строки 164–205

```
167 Если (AABB.IsFull() || AABB.IsEmpty())
169   Возвращает AABB
173 Объявляет — const TVec3<T> InvTranslation = -TVec3<T>(SpaceTransform.GetTranslation());
174 Объявляет — const TRotation3<T> InvRotation = TRotation3<T>(SpaceTransform.GetRotation()).Inverse();
175 Объявляет — const TVec3<T> InvScale = TVec3<T>(1) / TVec3<T>(SpaceTransform.GetScale3D());
178 Объявляет — const TVec3<T> Extent = T(0.5) * (AABB.Max() - AABB.Min());
179 Объявляет — const TVec3<T> Vert0 = TVec3<T>(Extent.X, Extent.Y, Extent.Z);
180 Объявляет — const TVec3<T> Vert1 = TVec3<T>(Extent.X, Extent.Y, -Extent.Z);
181 Объявляет — const TVec3<T> Vert2 = TVec3<T>(Extent.X, -Extent.Y, Extent.Z);
182 Объявляет — const TVec3<T> Vert3 = TVec3<T>(Extent.X, -Extent.Y, -Extent.Z);
186 Объявляет — const TVec3<T> RVert0 = InvScale * (InvRotation * Vert0);
187 Объявляет — const TVec3<T> RVert1 = InvScale * (InvRotation * Vert1);
188 Объявляет — const TVec3<T> RVert2 = InvScale * (InvRotation * Vert2);
189 Объявляет — const TVec3<T> RVert3 = InvScale * (InvRotation * Vert3);
192 Объявляет — TVec3<T> RExtent = TVec3<T>(0);
193 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert0.GetAbs())
194 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert1.GetAbs())
195 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert2.GetAbs())
196 Записывает в RExtent значение TVec3<T>::Max(RExtent, RVert3.GetAbs())
200 Объявляет — const TVec3<T> Center = T(0.5) * (AABB.Min() + AABB.Max());
201 Объявляет — const TVec3<T> TCenter = InvScale * (InvRotation * (InvTranslation + Center));
204 Возвращает TAABB<T, 3>(TCenter - RExtent, TCenter + RExtent)
```

<a id="sym-1417278"></a>

## Chaos::TransformedAABBHelper

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 208 · function

```
TAABB<T,3> Chaos::TransformedAABBHelper(const TAABB<T,3> & AABB,const FMatrix44 & SpaceTransform)
```

AST · строки 208–242

```
211 Если (AABB.IsFull() || AABB.IsEmpty())
213   Возвращает AABB
217 Объявляет — FVec3 Translation(SpaceTransform.M[3][0], SpaceTransform.M[3][1], SpaceTransform.M[3][2]);
218 Объявляет — FVec3 Min = Translation;
219 Объявляет — FVec3 Max = Translation;
222 Цикл — for (int32 i = 0; i < 3; ++i)
224   Цикл — for (int32 j = 0; j < 3; ++j)
226     Объявляет — FReal A = SpaceTransform.M[j][i] * AABB.Min()[j];
227     Объявляет — FReal B = SpaceTransform.M[j][i] * AABB.Max()[j];
228     Если (A < B)
230       Обновляет Min[i] операцией += с A
231       Обновляет Max[i] операцией += с B
233     Иначе
235       Обновляет Min[i] операцией += с B
236       Обновляет Max[i] операцией += с A
241 Возвращает TAABB<T, 3>(Min, Max)
```

<a id="sym-1417279"></a>

## Chaos::TransformedAABBHelperISPC

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 244 · function

```
TAABB<FReal,3> Chaos::TransformedAABBHelperISPC(const TAABB<FReal,3> & AABB,const FTransform & SpaceTransform)
```

AST с фрагментами · строки 244–266

```
247 Если (AABB.IsFull() || AABB.IsEmpty())
249   Возвращает AABB
252 Вызывает check(bRealTypeCompatibleWithISPC)
253 Ветка препроцессора — #if INTEL_ISPC
254   Объявляет — TVector<Chaos::FReal, 3> NewMin, NewMax;
255   Операция — UE_AUTORTFM_OPEN { ispc::TransformedAABB((const ispc::FTransform&)SpaceTransform, (const ispc::FVector&)AABB.Min(), (const ispc::FVector&)AABB.Max(), (ispc::FVector&)NewMin, (ispc::FVector&)NewMax); }
260   Объявляет — TAABB<FReal, 3> NewAABB(NewMin, NewMax);
261   Возвращает NewAABB
262   Ветка препроцессора — #else
263     Вызывает check(false)
264     Возвращает TAABB<FReal, 3>::EmptyAABB()
```

<a id="sym-1417280"></a>

## Chaos::TransformedAABBHelperISPC

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 268 · function

```
TAABB<Chaos::FRealSingle,3> Chaos::TransformedAABBHelperISPC(const TAABB<Chaos::FRealSingle,3> & AABB,const FTransform & SpaceTransform)
```

AST с фрагментами · строки 268–292

```
271 Если (AABB.IsFull() || AABB.IsEmpty())
273   Возвращает AABB
276 Вызывает check(bRealTypeCompatibleWithISPC)
277 Ветка препроцессора — #if INTEL_ISPC
278   Операция — static_assert(sizeof(ispc::FVector3f) == sizeof(Chaos::TVector<Chaos::FRealSingle, 3>), "sizeof(ispc::FVector3f) != sizeof(Chaos::TVector<Chaos::FRealSingle, 3>)");
280   Объявляет — TVector<Chaos::FRealSingle, 3> NewMin, NewMax;
281   Операция — UE_AUTORTFM_OPEN { ispc::TransformedAABBMixed((const ispc::FTransform&)SpaceTransform, (const ispc::FVector3f&)AABB.Min(), (const ispc::FVector3f&)AABB.Max(), (ispc::FVector3f&)NewMin, (ispc::FVector3f&)NewMax); }
286   Объявляет — TAABB<Chaos::FRealSingle, 3> NewAABB(NewMin, NewMax);
287   Возвращает NewAABB
288   Ветка препроцессора — #else
289     Вызывает check(false)
290     Возвращает TAABB<Chaos::FRealSingle, 3>::EmptyAABB()
```

<a id="sym-1417281"></a>

## Chaos::TransformedAABBHelperISPC2

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 294 · function

```
TAABB<FReal,3> Chaos::TransformedAABBHelperISPC2(const TAABB<FReal,3> & AABB,const FTransform & SpaceTransform)
```

AST с фрагментами · строки 294–316

```
297 Если (AABB.IsFull() || AABB.IsEmpty())
299   Возвращает AABB
302 Вызывает check(bRealTypeCompatibleWithISPC)
303 Ветка препроцессора — #if INTEL_ISPC
304   Объявляет — TVector<Chaos::FReal, 3> NewMin, NewMax;
305   Операция — UE_AUTORTFM_OPEN { ispc::TransformedAABB2((const ispc::FTransform&)SpaceTransform, (const ispc::FVector&)AABB.Min(), (const ispc::FVector&)AABB.Max(), (ispc::FVector&)NewMin, (ispc::FVector&)NewMax); }
310   Объявляет — TAABB<FReal, 3> NewAABB(NewMin, NewMax);
311   Возвращает NewAABB
312   Ветка препроцессора — #else
313     Вызывает check(false)
314     Возвращает TAABB<FReal, 3>::EmptyAABB()
```

<a id="sym-1417282"></a>

## Chaos::TransformedAABBHelperISPC2

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 318 · function

```
TAABB<Chaos::FRealSingle,3> Chaos::TransformedAABBHelperISPC2(const TAABB<Chaos::FRealSingle,3> & AABB,const FTransform & SpaceTransform)
```

AST с фрагментами · строки 318–342

```
321 Если (AABB.IsFull() || AABB.IsEmpty())
323   Возвращает AABB
326 Вызывает check(bRealTypeCompatibleWithISPC)
327 Ветка препроцессора — #if INTEL_ISPC
328   Операция — static_assert(sizeof(ispc::FVector3f) == sizeof(Chaos::TVector<Chaos::FRealSingle, 3>), "sizeof(ispc::FVector3f) != sizeof(Chaos::TVector<Chaos::FRealSingle, 3>)");
330   Объявляет — TVector<Chaos::FRealSingle, 3> NewMin, NewMax;
331   Операция — UE_AUTORTFM_OPEN { ispc::TransformedAABBMixed((const ispc::FTransform&)SpaceTransform, (const ispc::FVector3f&)AABB.Min(), (const ispc::FVector3f&)AABB.Max(), (ispc::FVector3f&)NewMin, (ispc::FVector3f&)NewMax); }
336   Объявляет — TAABB<Chaos::FRealSingle, 3> NewAABB(NewMin, NewMax);
337   Возвращает NewAABB
338   Ветка препроцессора — #else
339     Вызывает check(false)
340     Возвращает TAABB<Chaos::FRealSingle, 3>::EmptyAABB()
```

<a id="sym-1417283"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 345 · function

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const Chaos::TRigidTransform<FReal,3> & SpaceTransform) const
```

AST · строки 345–369

```
347 Если (bRealTypeCompatibleWithISPC && INTEL_ISPC && bChaos_AABBTransform_ISPC_Enabled )
349   Если (bChaos_AABBTransform_Optimized)
351     Возвращает TransformedAABBHelperISPC2(*this, SpaceTransform)
353   Иначе
355     Возвращает TransformedAABBHelperISPC(*this, SpaceTransform)
358 Иначе
360   Если (bChaos_AABBTransform_Optimized)
362     Возвращает TransformedAABBHelper2<T>(*this, SpaceTransform)
364   Иначе
366     Возвращает TransformedAABBHelper<T>(*this, SpaceTransform.ToMatrixWithScale())
```

<a id="sym-1417284"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 372 · function

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const FMatrix & SpaceTransform) const
```

AST · строки 372–375

```
374 Возвращает TransformedAABBHelper<T>(*this, SpaceTransform)
```

<a id="sym-1417285"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 379 · function

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const Chaos::PMatrix<FReal,4,4> & SpaceTransform) const
```

AST · строки 379–382

```
381 Возвращает TransformedAABBHelper<T>(*this, SpaceTransform)
```

<a id="sym-1417286"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 385 · function

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const FTransform & SpaceTransform) const
```

AST · строки 385–409

```
387 Если (bRealTypeCompatibleWithISPC && INTEL_ISPC && bChaos_AABBTransform_ISPC_Enabled)
389   Если (bChaos_AABBTransform_Optimized)
391     Возвращает TransformedAABBHelperISPC2(*this, SpaceTransform)
393   Иначе
395     Возвращает TransformedAABBHelperISPC(*this, SpaceTransform)
398 Иначе
400   Если (bChaos_AABBTransform_Optimized)
402     Возвращает TransformedAABBHelper2<T>(*this, Chaos::TRigidTransform<FReal, 3>(SpaceTransform))
404   Иначе
406     Возвращает TransformedAABBHelper<T>(*this, SpaceTransform.ToMatrixWithScale())
```

<a id="sym-1417287"></a>

## Chaos::TAABB::InverseTransformedAABB

Source/Runtime/Experimental/ChaosCore/Private/Chaos/AABB.cpp, строка 412 · function

```
TAABB<T,d> Chaos::TAABB::InverseTransformedAABB(const FRigidTransform3 & SpaceTransform) const
```

AST · строки 412–440

```
414 Если (bChaos_AABBTransform_Optimized)
416   Возвращает InverseTransformedAABBHelper2<T>(*this, SpaceTransform)
418 Иначе
421   Если (IsFull() || IsEmpty())
423     Возвращает *this
426   Объявляет — TVector<T, d> CurrentExtents = Extents();
427   Объявляет — int32 Idx = 0;
428   Объявляет — const TVector<T, d> MinToNewSpace = SpaceTransform.InverseTransformPosition(FVector(Min()));
429   Объявляет — TAABB<T, d> NewAABB(MinToNewSpace, MinToNewSpace);
430   Вызывает NewAABB.GrowToInclude(SpaceTransform.InverseTransformPosition(FVector(Max())))
432   Цикл — for (int32 j = 0; j < d; ++j)
434     Вызывает NewAABB.GrowToInclude(SpaceTransform.InverseTransformPosition(FVector(Min() + TVector<T, d>::AxisVector(j) * CurrentExtents)))
435     Вызывает NewAABB.GrowToInclude(SpaceTransform.InverseTransformPosition(FVector(Max() - TVector<T, d>::AxisVector(j) * CurrentExtents)))
438   Возвращает NewAABB
```

<a id="sym-1417288"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Private/Chaos/ChaosCoreLogUtil.cpp, строка 7 · function

```
FString Chaos::ToString(const FRotation3 & V)
```

AST · строки 7–10

```
9 Возвращает FString::Format(TEXT("{0}, {1}, {2}, {3}"), { V.X, V.Y, V.Z, V.W })
```

<a id="sym-1417289"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Private/Chaos/ChaosCoreLogUtil.cpp, строка 12 · function

```
FString Chaos::ToString(const FRotation3f & V)
```

AST · строки 12–15

```
14 Возвращает FString::Format(TEXT("{0}, {1}, {2}, {3}"), { V.X, V.Y, V.Z, V.W })
```

<a id="sym-1417290"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Private/Chaos/ChaosCoreLogUtil.cpp, строка 17 · function

```
FString Chaos::ToString(const FVec3 & V)
```

AST · строки 17–20

```
19 Возвращает FString::Format(TEXT("{0}, {1}, {2}"), { V.X, V.Y, V.Z })
```

<a id="sym-1417291"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Private/Chaos/ChaosCoreLogUtil.cpp, строка 22 · function

```
FString Chaos::ToString(const FVec3f & V)
```

AST · строки 22–25

```
24 Возвращает FString::Format(TEXT("{0}, {1}, {2}"), { V.X, V.Y, V.Z })
```

<a id="sym-1417292"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Private/Chaos/ChaosCoreLogUtil.cpp, строка 27 · function

```
FString Chaos::ToString(const TBitArray<> & BitArray)
```

AST · строки 27–38

```
29 Объявляет — FString S;
30 Вызывает S.Reserve(BitArray.Num())
32 Цикл — for (int32 BitIndex = 0; BitIndex < BitArray.Num(); ++BitIndex)
34   Вызывает S.Append(BitArray[BitIndex] ? TEXT("1") : TEXT("0"))
37 Возвращает S
```

<a id="sym-1417293"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 10 · function

```
Chaos::FCoreCapsule::FCoreCapsule(const TSegment<FRealSingle> & InSegment,const FRealSingle InRadius)
```

AST · строки 10–14

```
11 Инициализирует — : MSegment(InSegment) , Radius(InRadius)
13 Пустое тело функции.
```

<a id="sym-1417294"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 16 · function

```
Chaos::FCoreCapsule::FCoreCapsule(const FVec3f & X1,const FVec3f & X2,const FRealSingle InRadius)
```

AST · строки 16–20

```
17 Инициализирует — : MSegment(X1, X2) , Radius(InRadius)
19 Пустое тело функции.
```

<a id="sym-1417295"></a>

## Chaos::FCoreCapsule::GetRadius

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 22 · function

```
FRealSingle Chaos::FCoreCapsule::GetRadius() const
```

AST · строки 22–25

```
24 Возвращает Radius
```

<a id="sym-1417296"></a>

## Chaos::FCoreCapsule::SetRadius

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 27 · function

```
void Chaos::FCoreCapsule::SetRadius(FRealSingle InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в Radius значение InRadius
```

<a id="sym-1417297"></a>

## Chaos::FCoreCapsule::GetX1

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 32 · function

```
const FVec3f Chaos::FCoreCapsule::GetX1() const
```

Возвращает результат MSegment.GetX1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MSegment.GetX1()
```

<a id="sym-1417298"></a>

## Chaos::FCoreCapsule::GetX2

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 37 · function

```
const FVec3f Chaos::FCoreCapsule::GetX2() const
```

Возвращает результат MSegment.GetX2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MSegment.GetX2()
```

<a id="sym-1417299"></a>

## Chaos::FCoreCapsule::GetSegment

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 42 · function

```
const TSegment<FRealSingle> & Chaos::FCoreCapsule::GetSegment() const
```

Границы Ctags · строки 42–45

```
44 Возвращает MSegment
```

<a id="sym-1417300"></a>

## Chaos::FCoreCapsule::GetHeight

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 47 · function

```
FRealSingle Chaos::FCoreCapsule::GetHeight() const
```

Возвращает результат MSegment.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает MSegment.GetLength()
```

<a id="sym-1417301"></a>

## Chaos::FCoreCapsule::GetAxis

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 52 · function

```
const FVec3f Chaos::FCoreCapsule::GetAxis() const
```

Возвращает результат MSegment.GetAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает MSegment.GetAxis()
```

<a id="sym-1417302"></a>

## Chaos::FCoreCapsule::GetCenter

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 57 · function

```
FVec3f Chaos::FCoreCapsule::GetCenter() const
```

Возвращает результат MSegment.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MSegment.GetCenter()
```

<a id="sym-1417303"></a>

## Chaos::FCoreCapsule::BoundingBox

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 62 · function

```
const FAABB3 Chaos::FCoreCapsule::BoundingBox() const
```

AST · строки 62–67

```
64 Объявляет — FAABB3 Box = FAABB3(MSegment.BoundingBox());
65 Вызывает Box.Thicken(GetRadius())
66 Возвращает Box
```

<a id="sym-1417304"></a>

## Chaos::FCoreCapsule::Raycast

Source/Runtime/Experimental/ChaosCore/Private/Chaos/CoreCapsule.cpp, строка 69 · function

```
bool Chaos::FCoreCapsule::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal) const
```

AST · строки 69–72

```
71 Возвращает Raycasts::RayCapsule(StartPoint, Dir, Length, Thickness, GetRadius(), GetHeight(), GetAxis(), GetX1(), GetX2(), OutTime, OutPosition, OutNormal)
```

<a id="sym-1417305"></a>

## Chaos::Raycasts::RayAabb

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Raycasts.cpp, строка 12 · function

```
bool Chaos::Raycasts::RayAabb(const TVector<FReal,d> & RayStart,const TVector<FReal,d> & RayDir,const FReal RayLength,const FReal RayThickness,const TVector<T,d> & AabbMin,const TVector<T,d> & AabbMax,FReal & OutTime,TVector<FReal,d> & OutPosition,TVector<FReal,d> & OutNormal,int32 & OutFaceIndex)
```

AST · строки 12–179

```
14 Вызывает ensure(RayLength > 0)
15 Вызывает ensure(FMath::IsNearlyEqual(RayDir.SizeSquared(), (FReal)1, (FReal)UE_KINDA_SMALL_NUMBER))
17 Записывает в OutFaceIndex значение INDEX_NONE
18 Объявляет — const TVector<FReal, d> MinInflated = TVector<FReal, d>(AabbMin) - RayThickness;
19 Объявляет — const TVector<FReal, d> StartToMin = MinInflated - RayStart;
21 Объявляет — const TVector<FReal, d> MaxInflated = TVector<FReal, d>(AabbMax) + RayThickness;
22 Объявляет — const TVector<FReal, d> StartToMax = MaxInflated - RayStart;
25 Объявляет — FReal LatestStartTime = 0;
26 Объявляет — FReal EarliestEndTime = TNumericLimits<FReal>::Max();
27 Объявляет — TVector<FReal, d> Normal(0);
29 Цикл — for (int Axis = 0; Axis < d; ++Axis)
31   Объявляет — const bool bParallel = FMath::IsNearlyZero(RayDir[Axis]);
32   Объявляет — FReal Time1, Time2;
33   Если (bParallel)
35     Если (StartToMin[Axis] > 0 || StartToMax[Axis] < 0)
37       Возвращает false
39     Иначе
41       Записывает в Time1 значение 0
42       Записывает в Time2 значение FLT_MAX
45   Иначе
47     Объявляет — const FReal InvRayDir = (FReal)1 / RayDir[Axis];
48     Записывает в Time1 значение StartToMin[Axis] * InvRayDir
49     Записывает в Time2 значение StartToMax[Axis] * InvRayDir
52   Объявляет — TVector<FReal, d> CurNormal = TVector<FReal, d>::AxisVector(Axis);
54   Если (Time1 > Time2)
57     Вызывает std::swap(Time1, Time2)
59   Иначе
62     Записывает в CurNormal[Axis] значение -1
65   Если (Time1 > LatestStartTime)
68     Записывает в Normal значение CurNormal
70   Записывает в LatestStartTime значение FMath::Max(LatestStartTime, Time1)
71   Записывает в EarliestEndTime значение FMath::Min(EarliestEndTime, Time2)
73   Если (LatestStartTime > EarliestEndTime)
75     Возвращает false
80 Если (LatestStartTime > RayLength || EarliestEndTime < 0)
83   Возвращает false
86 Объявляет — const TVector<FReal, d> BoxIntersection = RayStart + LatestStartTime * RayDir;
91 Если (RayThickness != (FReal)0)
93   Вызывает check(d == 3)
94   Объявляет — TVector<FReal, d> GeomStart;
95   Объявляет — TVector<FReal, d> GeomEnd;
96   Объявляет — int32 NumAxes = 0;
98   Цикл — for (int Axis = 0; Axis < d; ++Axis)
100     Если (BoxIntersection[Axis] < (FReal)AabbMin[Axis])
102       Записывает в GeomStart[Axis] значение (FReal)AabbMin[Axis]
103       Записывает в GeomEnd[Axis] значение (FReal)AabbMin[Axis]
104       Операция — ++NumAxes
106     Иначе
106       Если (BoxIntersection[Axis] > (FReal)AabbMax[Axis])
108         Записывает в GeomStart[Axis] значение (FReal)AabbMax[Axis]
109         Записывает в GeomEnd[Axis] значение (FReal)AabbMax[Axis]
110         Операция — ++NumAxes
112       Иначе
114         Записывает в GeomStart[Axis] значение (FReal)AabbMin[Axis]
115         Записывает в GeomEnd[Axis] значение (FReal)AabbMax[Axis]
119   Если (NumAxes >= 2)
121     Объявляет — bool bHit = false;
122     Если (NumAxes == 3)
125       Объявляет — FReal CornerTimes[3];
126       Объявляет — TVector<FReal, d> CornerPositions[3];
127       Объявляет — TVector<FReal, d> CornerNormals[3];
128       Объявляет — int32 HitIdx = INDEX_NONE;
129       Объявляет — FReal MinTime = 0;
130       Цикл — for (int CurIdx = 0; CurIdx < 3; ++CurIdx)
132         Объявляет — TVector<FReal, d> End = GeomStart;
133         Записывает в End[CurIdx] значение End[CurIdx] == AabbMin[CurIdx] ? AabbMax[CurIdx] : AabbMin[CurIdx]
134         Объявляет — FCoreCapsule Capsule(GeomStart, End, FRealSingle(RayThickness));
135         Если (Capsule.Raycast(RayStart, RayDir, RayLength, 0, CornerTimes[CurIdx], CornerPositions[CurIdx], CornerNormals[CurIdx]))
137           Если (HitIdx == INDEX_NONE || CornerTimes[CurIdx] < MinTime)
139             Записывает в MinTime значение CornerTimes[CurIdx]
140             Записывает в HitIdx значение CurIdx
142             Если (MinTime == 0)
144               Записывает в OutTime значение 0
145               Возвращает true
151       Если (HitIdx != INDEX_NONE)
153         Записывает в OutPosition значение CornerPositions[HitIdx]
154         Записывает в OutTime значение MinTime
155         Записывает в OutNormal значение CornerNormals[HitIdx]
156         Записывает в bHit значение true
159     Иначе
162       Объявляет — FCoreCapsule CapsuleBorder(GeomStart, GeomEnd, FRealSingle(RayThickness));
163       Записывает в bHit значение CapsuleBorder.Raycast(RayStart, RayDir, RayLength, 0, OutTime, OutPosition, OutNormal)
166     Если (bHit && OutTime > 0)
168       Обновляет OutPosition операцией -= с OutNormal * RayThickness
170     Возвращает bHit
175 Записывает в OutTime значение LatestStartTime
176 Записывает в OutNormal значение Normal
177 Записывает в OutPosition значение BoxIntersection - RayThickness * Normal
178 Возвращает true
```

<a id="sym-1417306"></a>

## Chaos::Raycasts::RayCapsule

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Raycasts.cpp, строка 181 · function

```
bool Chaos::Raycasts::RayCapsule(const FVec3 & RayStart,const FVec3 & RayDir,const FReal RayLength,const FReal RayThickness,FReal CapsuleRadius,FReal CapsuleHeight,const FVec3 & CapsuleAxis,const FVec3 & CapsuleX1,const FVec3 & CapsuleX2,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

AST · строки 181–396

```
183 Вызывает ensure(FMath::IsNearlyEqual(CapsuleAxis.SizeSquared(), (FReal)1, (FReal)UE_KINDA_SMALL_NUMBER))
184 Вызывает ensure(FMath::IsNearlyEqual(RayDir.SizeSquared(), (FReal)1, (FReal)UE_KINDA_SMALL_NUMBER))
185 Вызывает ensure(RayLength >= 0)
187 Объявляет — const FReal R = CapsuleRadius + RayThickness;
188 Объявляет — const FReal R2 = R * R;
191 Объявляет — const FVec3 RayEndPoint = RayStart + RayDir * RayLength;
192 Объявляет — FVec3 OutP1, OutP2;
193 Вызывает FMath::SegmentDistToSegmentSafe(CapsuleX1, CapsuleX2, RayStart, RayEndPoint, OutP1, OutP2)
194 Объявляет — const FReal DistanceSquared = (OutP2 - OutP1).SizeSquared();
195 Если (DistanceSquared > R2 + DBL_EPSILON)
197   Возвращает false
203 Объявляет — FAABB3 CapsuleBounds;
205 Вызывает CapsuleBounds.GrowToInclude(CapsuleX1)
206 Вызывает CapsuleBounds.GrowToInclude(CapsuleX2)
207 Вызывает CapsuleBounds.Thicken(R)
210 Объявляет — FVec3 InvRayDir;
211 Объявляет — bool bParallel[3];
212 Цикл — for (int32 Axis = 0; Axis < 3; ++Axis)
214   Записывает в bParallel[Axis] значение RayDir[Axis] == 0
215   Записывает в InvRayDir[Axis] значение bParallel[Axis] ? 0 : 1 / RayDir[Axis]
218 Объявляет — FVec3 LocalStart = RayStart;
219 Объявляет — FReal LocalLength = RayLength;
220 Объявляет — FReal RemovedLength = 0;
222 Объявляет — FReal OutBoundsTime;
223 Объявляет — bool bStartHit = CapsuleBounds.RaycastFast(RayStart, RayDir, InvRayDir, bParallel, RayLength, OutBoundsTime, OutPosition);
224 Если (bStartHit == false)
226   Возвращает false
229 Записывает в LocalStart значение RayStart + OutBoundsTime * RayDir
230 Записывает в RemovedLength значение OutBoundsTime
231 Записывает в LocalLength значение RayLength - OutBoundsTime
236 Объявляет — const FVec3 X1ToStart = LocalStart - CapsuleX1;
237 Объявляет — const FReal MVectorDotX1ToStart = FVec3::DotProduct(X1ToStart, CapsuleAxis);
238 Если (MVectorDotX1ToStart >= -R && MVectorDotX1ToStart <= CapsuleHeight + R)
241   Объявляет — const FReal ClampedProjection = FMath::Clamp(MVectorDotX1ToStart, (FReal)0, CapsuleHeight);
242   Объявляет — const FVec3 ClampedProjectionPosition = CapsuleAxis * ClampedProjection;
243   Объявляет — const FReal Dist2 = (X1ToStart - ClampedProjectionPosition).SizeSquared();
244   Если (Dist2 <= R2)
248     Записывает в OutTime значение RemovedLength
251     Если (RemovedLength > 0.0f)
254       Записывает в OutNormal значение (X1ToStart - ClampedProjectionPosition) / R
255       Записывает в OutPosition значение LocalStart - OutNormal * RayThickness
257     Иначе
260       Записывает в OutPosition значение LocalStart
261       Записывает в OutNormal значение -RayDir
264     Возвращает true
268 Если (FMath::IsNearlyEqual(LocalLength, 0., UE_KINDA_SMALL_NUMBER))
272   Возвращает false
287 Объявляет — const FReal MVectorDotX1ToStart2 = MVectorDotX1ToStart * MVectorDotX1ToStart;
288 Объявляет — const FReal MVectorDotDir = FVec3::DotProduct(CapsuleAxis, RayDir);
289 Объявляет — const FReal MVectorDotDir2 = MVectorDotDir * MVectorDotDir;
290 Объявляет — const FReal X1ToStartDotDir = FVec3::DotProduct(X1ToStart, RayDir);
291 Объявляет — const FReal X1ToStart2 = X1ToStart.SizeSquared();
292 Объявляет — const FReal A = 1 - MVectorDotDir2;
293 Объявляет — const FReal C = X1ToStart2 - MVectorDotX1ToStart2 - R2;
295 Объявляет — constexpr FReal Epsilon = (FReal)1e-4;
296 Объявляет — bool bCheckCaps = false;
298 Если (C <= 0.f)
302   Записывает в bCheckCaps значение true
304 Иначе
306   Объявляет — const FReal HalfB = (X1ToStartDotDir - MVectorDotX1ToStart * MVectorDotDir);
307   Объявляет — const FReal QuarterUnderRoot = HalfB * HalfB - A * C;
309   Если (QuarterUnderRoot < 0)
311     Записывает в bCheckCaps значение true
313   Иначе
315     Объявляет — FReal Time;
316     Объявляет — const bool bSingleHit = QuarterUnderRoot < Epsilon;
317     Если (bSingleHit)
319       Записывает в Time значение (A == 0) ? 0 : (-HalfB / A)
322     Иначе
324       Записывает в Time значение (A == 0) ? 0 : ((-HalfB - FMath::Sqrt(QuarterUnderRoot)) / A)
325       Если (Time < 0)
327         Возвращает false
331     Объявляет — const FVec3 SpherePosition = LocalStart + Time * RayDir;
332     Объявляет — const FVec3 CylinderToSpherePosition = SpherePosition - CapsuleX1;
333     Объявляет — const FReal PositionLengthOnCoreCylinder = FVec3::DotProduct(CylinderToSpherePosition, CapsuleAxis);
334     Если (PositionLengthOnCoreCylinder >= 0 && PositionLengthOnCoreCylinder < CapsuleHeight)
336       Записывает в OutTime значение Time + RemovedLength
337       Записывает в OutNormal значение (CylinderToSpherePosition - CapsuleAxis * PositionLengthOnCoreCylinder) / R
338       Записывает в OutPosition значение SpherePosition - OutNormal * RayThickness
339       Возвращает true
341     Иначе
345       Записывает в bCheckCaps значение !bSingleHit
350 Если (bCheckCaps)
353   Объявляет — FCoreSphere X1Sphere(CapsuleX1, CapsuleRadius);
354   Объявляет — FCoreSphere X2Sphere(CapsuleX2, CapsuleRadius);
356   Объявляет — FReal Time1, Time2;
357   Объявляет — FVec3 Position1, Position2;
358   Объявляет — FVec3 Normal1, Normal2;
359   Объявляет — bool bHitX1 = X1Sphere.Raycast(LocalStart, RayDir, LocalLength, RayThickness, Time1, Position1, Normal1);
360   Объявляет — bool bHitX2 = X2Sphere.Raycast(LocalStart, RayDir, LocalLength, RayThickness, Time2, Position2, Normal2);
362   Если (bHitX1 && bHitX2)
364     Если (Time1 <= Time2)
366       Записывает в OutTime значение Time1 + RemovedLength
367       Записывает в OutPosition значение Position1
368       Записывает в OutNormal значение Normal1
370     Иначе
372       Записывает в OutTime значение Time2 + RemovedLength
373       Записывает в OutPosition значение Position2
374       Записывает в OutNormal значение Normal2
377     Возвращает true
379   Иначе
379     Если (bHitX1)
381       Записывает в OutTime значение Time1 + RemovedLength
382       Записывает в OutPosition значение Position1
383       Записывает в OutNormal значение Normal1
384       Возвращает true
386     Иначе
386       Если (bHitX2)
388         Записывает в OutTime значение Time2 + RemovedLength
389         Записывает в OutPosition значение Position2
390         Записывает в OutNormal значение Normal2
391         Возвращает true
395 Возвращает false
```

<a id="sym-1417307"></a>

## Chaos::Raycasts::RayAabb

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Raycasts.cpp, строка 400 · prototype

```
bool Chaos::Raycasts::RayAabb(const TVector<FReal,3> &,const TVector<FReal,3> &,const FReal,const FReal,const TVector<FRealSingle,3> &,const TVector<FRealSingle,3> &,FReal &,TVector<FReal,3> &,TVector<FReal,3> &,int32 &)
```

Комментарий исходника

```
These methods are in the cpp because of cycles. Explicitly instantiate the used ones (taken from explicit instantiations of AABB)
```

<a id="sym-1417308"></a>

## Chaos::Raycasts::RayAabb

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Raycasts.cpp, строка 401 · prototype

```
bool Chaos::Raycasts::RayAabb(const TVector<FReal,3> &,const TVector<FReal,3> &,const FReal,const FReal,const TVector<FReal,3> &,const TVector<FReal,3> &,FReal &,TVector<FReal,3> &,TVector<FReal,3> &,int32 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1417309"></a>

## Chaos::Sweeps::SweepSphereVsSphere

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Sweeps.cpp, строка 9 · function

```
bool Chaos::Sweeps::SweepSphereVsSphere(const FVec3 & SweepStart,const FVec3 & SweepDir,const FReal SweepLength,const FReal Sphere0Radius,const FVec3 & Sphere1Center,const FReal Sphere1Radius,const ESweepFlags Flags,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

AST · строки 9–17

```
11 Объявляет — const bool bResult = Raycasts::RaySphere<FReal, 3>(SweepStart, SweepDir, SweepLength, Sphere0Radius, Sphere1Center, FRealSingle(Sphere1Radius), OutTime, OutPosition, OutNormal);
12 Если (bResult && OutTime <= UE_DOUBLE_SMALL_NUMBER && EnumHasAnyFlags(Flags, ESweepFlags::MTD))
14   Вызывает SphereSphereMTD(Sphere1Center, Sphere1Radius, SweepStart, Sphere0Radius, OutTime, OutPosition, OutNormal)
16 Возвращает bResult
```

<a id="sym-1417310"></a>

## Chaos::Sweeps::SweepSphereVsAabb

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Sweeps.cpp, строка 19 · function

```
bool Chaos::Sweeps::SweepSphereVsAabb(const FVec3 & SweepStart,const FVec3 & SweepDir,const FReal SweepLength,const FReal SphereRadius,const FVec3 & AabbMin,const FVec3 & AabbMax,const ESweepFlags Flags,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex)
```

AST · строки 19–28

```
21 Объявляет — const bool bResult = Raycasts::RayAabb<FReal, 3>(SweepStart, SweepDir, SweepLength, SphereRadius, AabbMin, AabbMax, OutTime, OutPosition, OutNormal, OutFaceIndex);
22 Если (bResult && OutTime <= UE_DOUBLE_SMALL_NUMBER && EnumHasAnyFlags(Flags, ESweepFlags::MTD))
24   Вызывает AabbSphereMTD(AabbMin, AabbMax, SweepStart, SphereRadius, OutTime, OutPosition, OutNormal)
27 Возвращает bResult
```

<a id="sym-1417311"></a>

## Chaos::Sweeps::SweepSphereVsCapsule

Source/Runtime/Experimental/ChaosCore/Private/Chaos/Sweeps.cpp, строка 30 · function

```
bool Chaos::Sweeps::SweepSphereVsCapsule(const FVec3 & SweepStart,const FVec3 & SweepDir,const FReal SweepLength,const FReal SphereRadius,const FReal CapsuleRadius,const FReal CapsuleHeight,const FVec3 & CapsuleAxis,const FVec3 & CapsuleX1,const FVec3 & CapsuleX2,const ESweepFlags Flags,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

AST · строки 30–41

```
34 Объявляет — const bool bResult = Raycasts::RayCapsule(SweepStart, SweepDir, SweepLength, SphereRadius, CapsuleRadius, CapsuleHeight, CapsuleAxis, CapsuleX1, CapsuleX2, OutTime, OutPosition, OutNormal);
35 Если (bResult && OutTime <= UE_DOUBLE_SMALL_NUMBER && EnumHasAnyFlags(Flags, ESweepFlags::MTD))
37   Вызывает CapsuleSphereMTD(CapsuleX1, CapsuleX2, CapsuleRadius, SweepStart, SphereRadius, OutTime, OutPosition, OutNormal)
40 Возвращает bResult
```

<a id="sym-1417312"></a>

## Chaos::Sweeps::SphereSphereMTD

Source/Runtime/Experimental/ChaosCore/Private/Chaos/SweepsMTD.cpp, строка 6 · function

```
void Chaos::Sweeps::SphereSphereMTD(const FVec3 & Sphere0Center,const FReal Sphere0Radius,const FVec3 & Sphere1Center,const FReal Sphere1Radius,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

AST · строки 6–21

```
8 Объявляет — const FReal RadiusSum = Sphere0Radius + Sphere1Radius;
9 Объявляет — const FVec3 C01 = Sphere1Center - Sphere0Center;
10 Объявляет — const FReal Dist01 = C01.Size();
11 Если (Dist01 > UE_DOUBLE_SMALL_NUMBER)
13   Записывает в OutNormal значение C01 / Dist01
15 Иначе
17   Записывает в OutNormal значение FVec3(0, 0, 1)
19 Записывает в OutTime значение Dist01 - RadiusSum
20 Записывает в OutPosition значение Sphere0Center + OutNormal * Sphere0Radius
```

<a id="sym-1417313"></a>

## Chaos::Sweeps::AabbSphereMTD

Source/Runtime/Experimental/ChaosCore/Private/Chaos/SweepsMTD.cpp, строка 23 · function

```
void Chaos::Sweeps::AabbSphereMTD(const FVec3 & AabbMin,const FVec3 & AabbMax,const FVec3 & SphereCenter,const FReal SphereRadius,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

AST · строки 23–64

```
25 Объявляет — FVec3 ClampedCenter;
26 Записывает в ClampedCenter.X значение FMath::Clamp(SphereCenter.X, AabbMin.X, AabbMax.X)
27 Записывает в ClampedCenter.Y значение FMath::Clamp(SphereCenter.Y, AabbMin.Y, AabbMax.Y)
28 Записывает в ClampedCenter.Z значение FMath::Clamp(SphereCenter.Z, AabbMin.Z, AabbMax.Z)
30 Объявляет — const FVec3 DistVec = SphereCenter - ClampedCenter;
31 Объявляет — const FReal DistSq = DistVec.SquaredLength();
32 Если (DistSq > UE_DOUBLE_SMALL_NUMBER)
35   Объявляет — const FReal Dist = FMath::Sqrt(DistSq);
36   Записывает в OutPosition значение ClampedCenter
37   Записывает в OutNormal значение DistVec / Dist
38   Записывает в OutTime значение Dist - SphereRadius
40 Иначе
43   Объявляет — const FVec3 AabbCenter = (AabbMax + AabbMin) * 0.5;
44   Объявляет — const FVec3 AabbHalfExtent = (AabbMax - AabbMin) * 0.5;
45   Объявляет — const FVec3 R = SphereCenter - AabbCenter;
46   Объявляет — const FVec3 AbsR = R.GetAbs();
48   Объявляет — int32 LargestAxis = 0;
49   Объявляет — FReal LargestAxisValue = AbsR.X;
50   Цикл — for (int32 I = 1; I < 3; ++I)
52     Если (AbsR[I] > LargestAxisValue)
54       Записывает в LargestAxis значение I
55       Записывает в LargestAxisValue значение AbsR[I]
58   Записывает в OutNormal значение FVec3::Zero()
59   Записывает в OutNormal[LargestAxis] значение 1 * FMath::Sign(R[LargestAxis])
60   Записывает в OutPosition значение AabbCenter + AabbHalfExtent * OutNormal
62   Записывает в OutTime значение -(AabbHalfExtent[LargestAxis] + SphereRadius - AbsR[LargestAxis])
```

<a id="sym-1417314"></a>

## Chaos::Sweeps::CapsuleSphereMTD

Source/Runtime/Experimental/ChaosCore/Private/Chaos/SweepsMTD.cpp, строка 66 · function

```
void Chaos::Sweeps::CapsuleSphereMTD(const FVec3 & CapsuleX1,const FVec3 & CapsuleX2,const FReal CapsuleRadius,const FVec3 & SphereCenter,const FReal SphereRadius,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

AST · строки 66–74

```
68 Объявляет — const FVec3 Axis = CapsuleX2 - CapsuleX1;
69 Объявляет — const FReal AxisLengthSq = Axis.SquaredLength();
70 Объявляет — const FReal T = FVec3::DotProduct(SphereCenter - CapsuleX1, Axis) / AxisLengthSq;
71 Объявляет — const FReal ClampedT = FMath::Clamp(T, 0, 1);
72 Объявляет — const FVec3 ProjectedPoint = CapsuleX1 + Axis * ClampedT;
73 Возвращает SphereSphereMTD(ProjectedPoint, CapsuleRadius, SphereCenter, SphereRadius, OutTime, OutPosition, OutNormal)
```

<a id="sym-1417315"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosCore/Private/ChaosCoreModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FChaosCoreEngineModule,ChaosCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1417316"></a>

## Chaos::TRotation::Conjugate

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 9 · function

```
TRotation<FReal,3> Chaos::TRotation::Conjugate(const::Chaos::TRotation<FReal,3> & InR)
```

AST · строки 9–22

```
11 Ветка препроцессора — #if 0
13   Объявляет — TRotation<FReal, 3> R;
14   Записывает в R.X значение -InR.X
15   Записывает в R.Y значение -InR.Y
16   Записывает в R.Z значение -InR.Z
17   Записывает в R.W значение InR.W
18   Возвращает R
19   Ветка препроцессора — #else
20     Возвращает InR.Inverse()
```

<a id="sym-1417317"></a>

## Chaos::TRotation::Conjugate

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 24 · function

```
TRotation<FRealSingle,3> Chaos::TRotation::Conjugate(const::Chaos::TRotation<FRealSingle,3> & InR)
```

Возвращает результат InR.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает InR.Inverse()
```

<a id="sym-1417318"></a>

## Chaos::TRotation::Negate

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 32 · function

```
TRotation<FReal,3> Chaos::TRotation::Negate(const::Chaos::TRotation<FReal,3> & InR)
```

AST · строки 32–35

```
34 Возвращает -InR
```

<a id="sym-1417319"></a>

## Chaos::TRotation::FromVector

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 40 · function

```
TRotation<FReal,3> Chaos::TRotation::FromVector(const::Chaos::TVector<FReal,3> & V)
```

AST · строки 40–52

```
42 Операция — using FQuatReal = BaseQuat::FReal;
43 Объявляет — TRotation<FReal, 3> Rot;
44 Объявляет — FReal HalfSize = 0.5f * V.Size();
45 Объявляет — FReal sinc = (FMath::Abs(HalfSize) > 1e-8) ? FMath::Sin(HalfSize) / HalfSize : 1;
46 Объявляет — auto RotV = 0.5f * sinc * V;
47 Записывает в Rot.X значение (FQuatReal)RotV.X
48 Записывает в Rot.Y значение (FQuatReal)RotV.Y
49 Записывает в Rot.Z значение (FQuatReal)RotV.Z
50 Записывает в Rot.W значение (FQuatReal)FMath::Cos(HalfSize)
51 Возвращает Rot
```

<a id="sym-1417320"></a>

## Chaos::TRotation::FromRotatedVector

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 57 · function

```
TRotation<FReal,3> Chaos::TRotation::FromRotatedVector(const::Chaos::TVector<FReal,3> & InitialVector,const::Chaos::TVector<FReal,3> & FinalVector)
```

AST · строки 57–79

```
61 Операция — typedef Chaos::TVector<FReal, 3> TV;
62 Вызывает checkSlow(FMath::Abs(InitialVector.Size() - 1.0) < UE_KINDA_SMALL_NUMBER)
63 Вызывает checkSlow(FMath::Abs(FinalVector.Size() - 1.0) < UE_KINDA_SMALL_NUMBER)
65 Объявляет — const double CosTheta = FMath::Clamp<FReal>(TV::DotProduct(InitialVector, FinalVector), -1., 1.);
67 Объявляет — TV V = TV::CrossProduct(InitialVector, FinalVector);
68 Объявляет — const FReal VMagnitude = V.Size();
69 Если (VMagnitude == 0)
71   Возвращает TRotation<FReal, 3>::FromElements(InitialVector, 0.f)
74 Объявляет — const FRealDouble SSquared = .5 * (1.0 + CosTheta);
75 Объявляет — const FRealDouble VMagnitudeDesired = sqrt(1.0 - SSquared);
76 Обновляет V операцией *= с static_cast<FReal>(VMagnitudeDesired / VMagnitude)
78 Возвращает TRotation<FReal, 3>::FromElements(V, static_cast<FReal>(sqrt(SSquared)))
```

<a id="sym-1417321"></a>

## Chaos::TRotation::CalculateAngularVelocity1

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 88 · function

```
TVector<FReal,3> Chaos::TRotation::CalculateAngularVelocity1(const TRotation<FReal,3> & InR0,const TRotation<FReal,3> & InR1,const FReal InDt)
```

AST · строки 88–105

```
90 Если (!ensure(InDt > UE_SMALL_NUMBER))
92   Возвращает TVector<FReal, 3>(0)
95 Объявляет — const TRotation<FReal, 3> R0 = InR0;
96 Объявляет — TRotation<FReal, 3> R1 = InR1;
97 Вызывает R1.EnforceShortestArcWith(R0)
100 Объявляет — const TRotation<FReal, 3> DRDt = (R1 - R0) / InDt;
101 Объявляет — const TRotation<FReal, 3> RInv = Conjugate(R0);
102 Объявляет — const TRotation<FReal, 3> W = (DRDt * RInv) * 2.0f;
104 Возвращает TVector<FReal, 3>(W.X, W.Y, W.Z)
```

<a id="sym-1417322"></a>

## Chaos::TRotation::CalculateAngularVelocity1

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 107 · function

```
TVector<FRealSingle,3> Chaos::TRotation::CalculateAngularVelocity1(const TRotation<FRealSingle,3> & InR0,const TRotation<FRealSingle,3> & InR1,const FRealSingle InDt)
```

AST · строки 107–124

```
109 Если (!ensure(InDt > UE_SMALL_NUMBER))
111   Возвращает TVector<FRealSingle, 3>(0)
114 Объявляет — const TRotation<FRealSingle, 3> R0 = InR0;
115 Объявляет — TRotation<FRealSingle, 3> R1 = InR1;
116 Вызывает R1.EnforceShortestArcWith(R0)
119 Объявляет — const TRotation<FRealSingle, 3> DRDt = (R1 - R0) / InDt;
120 Объявляет — const TRotation<FRealSingle, 3> RInv = Conjugate(R0);
121 Объявляет — const TRotation<FRealSingle, 3> W = (DRDt * RInv) * 2.0f;
123 Возвращает TVector<FRealSingle, 3>(W.X, W.Y, W.Z)
```

<a id="sym-1417323"></a>

## Chaos::TRotation::CalculateAngularVelocity2

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 134 · function

```
TVector<FReal,3> Chaos::TRotation::CalculateAngularVelocity2(const TRotation<FReal,3> & InR0,const TRotation<FReal,3> & InR1,const FReal InDt)
```

AST · строки 134–151

```
138 Если (!ensure(InDt > UE_SMALL_NUMBER))
140   Возвращает TVector<FReal, 3>(0)
143 Объявляет — const TRotation<FReal, 3> R0 = InR0;
144 Объявляет — TRotation<FReal, 3> R1 = InR1;
145 Вызывает R1.EnforceShortestArcWith(R0)
147 Объявляет — const TRotation<FReal, 3> DR = R1 * Conjugate(R0);
148 Объявляет — FReal Angle = DR.GetAngle();
149 Объявляет — TVector<FReal, 3> Axis = DR.GetRotationAxis();
150 Возвращает Axis * (Angle / InDt)
```

<a id="sym-1417324"></a>

## Chaos::TRotation::IntegrateRotationWithAngularVelocity

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 158 · function

```
TRotation<FReal,3> Chaos::TRotation::IntegrateRotationWithAngularVelocity(const TRotation<FReal,3> & InR0,const TVector<FReal,3> & InW,const FReal InDt)
```

AST с фрагментами · строки 158–162

```
160 Объявляет — TRotation<FReal, 3> R1 = InR0 + (TRotation<FReal, 3>::FromElements(InW.X, InW.Y, InW.Z, 0.f) * InR0) * decltype(InR0.X)(InDt * 0.5f);
161 Возвращает R1.GetNormalized()
```

<a id="sym-1417325"></a>

## Chaos::TRotation::IntegrateRotationWithAngularVelocity

Source/Runtime/Experimental/ChaosCore/Private/Rotation.cpp, строка 164 · function

```
TRotation<FRealSingle,3> Chaos::TRotation::IntegrateRotationWithAngularVelocity(const TRotation<FRealSingle,3> & InR0,const TVector<FRealSingle,3> & InW,const FRealSingle InDt)
```

AST с фрагментами · строки 164–168

```
166 Объявляет — TRotation<FRealSingle, 3> R1 = InR0 + (TRotation<FRealSingle, 3>::FromElements(InW.X, InW.Y, InW.Z, 0.f) * InR0) * decltype(InR0.X)(InDt * 0.5f);
167 Возвращает R1.GetNormalized()
```

<a id="sym-1417326"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Private/Transform.cpp, строка 9 · function

```
PMatrix<FRealSingle,4,4> Chaos::TRigidTransform::operator *(const PMatrix<FRealSingle,4,4> & Matrix) const
```

AST · строки 9–13

```
12 Возвращает ToMatrixNoScale() * static_cast<const UE::Math::TMatrix<FRealSingle>&>(Matrix)
```

<a id="sym-1417327"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Private/Transform.cpp, строка 15 · function

```
PMatrix<FRealDouble,4,4> Chaos::TRigidTransform::operator *(const PMatrix<FRealDouble,4,4> & Matrix) const
```

AST · строки 15–19

```
18 Возвращает ToMatrixNoScale() * static_cast<const UE::Math::TMatrix<FRealDouble>&>(Matrix)
```

<a id="sym-1417328"></a>

## Chaos::TAABBSpecializeSamplingHelper::ComputeLocalSamplePoints

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 16 · function

```
TArray<TVector<T,d>> Chaos::TAABBSpecializeSamplingHelper::ComputeLocalSamplePoints(const class TAABB<T,d> & AABB)
```

AST · строки 16–20

```
18 Вызывает check(false)
19 Возвращает TArray<TVector<T, d>>()
```

<a id="sym-1417329"></a>

## Chaos::TAABB::TAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 42 · function

```
Chaos::TAABB::TAABB()
```

Границы Ctags · строки 42–46

```
45 Пустое тело функции.
```

<a id="sym-1417330"></a>

## Chaos::TAABB::TAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 48 · function

```
Chaos::TAABB::TAABB(const TVector<T,d> & Min,const TVector<T,d> & Max)
```

Границы Ctags · строки 48–52

```
51 Пустое тело функции.
```

<a id="sym-1417331"></a>

## Chaos::TAABB::TAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 54 · function

```
Chaos::TAABB::TAABB(const TAABB<T,d> & Other)
```

Границы Ctags · строки 54–58

```
57 Пустое тело функции.
```

<a id="sym-1417332"></a>

## Chaos::TAABB::TAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 61 · function

```
Chaos::TAABB::TAABB(const TAABB<OtherType,d> & Other)
```

AST · строки 61–65

```
62 Инициализирует — : MMin(TVector<T, d>(Other.Min())) , MMax(TVector<T, d>(Other.Max()))
64 Пустое тело функции.
```

<a id="sym-1417333"></a>

## Chaos::TAABB::TAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 67 · function

```
Chaos::TAABB::TAABB(TAABB<T,d> && Other)
```

Границы Ctags · строки 67–71

```
70 Пустое тело функции.
```

<a id="sym-1417334"></a>

## Chaos::TAABB::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 73 · function

```
TAABB<T,d> & Chaos::TAABB::operator =(const TAABB<T,d> & Other)
```

Границы Ctags · строки 73–78

```
75 Записывает в MMin значение Other.MMin
76 Записывает в MMax значение Other.MMax
77 Возвращает *this
```

<a id="sym-1417335"></a>

## Chaos::TAABB::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 80 · function

```
TAABB<T,d> & Chaos::TAABB::operator =(TAABB<T,d> && Other)
```

Границы Ctags · строки 80–85

```
82 Записывает в MMin значение MoveTemp(Other.MMin)
83 Записывает в MMax значение MoveTemp(Other.MMax)
84 Возвращает *this
```

<a id="sym-1417336"></a>

## Chaos::TAABB::ComputeLocalSamplePoints

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 90 · function

```
TArray<TVector<T,d>> Chaos::TAABB::ComputeLocalSamplePoints() const
```

AST · строки 90–94

```
92 Объявляет — const TVector<T, d> Mid = Center();
93 Возвращает TAABBSpecializeSamplingHelper<T, d>::ComputeSamplePoints(TAABB<T, d>(Min() - Mid, Max() - Mid))
```

<a id="sym-1417337"></a>

## Chaos::TAABB::ComputeSamplePoints

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 99 · function

```
TArray<TVector<T,d>> Chaos::TAABB::ComputeSamplePoints() const
```

AST · строки 99–102

```
101 Возвращает TAABBSpecializeSamplingHelper<T, d>::ComputeSamplePoints(*this)
```

<a id="sym-1417338"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 104 · prototype

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const FTransform &) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417286)

<a id="sym-1417339"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 105 · prototype

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const Chaos::TRigidTransform<FReal,3> &) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417283)

<a id="sym-1417340"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 106 · prototype

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const FMatrix &) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417284)

<a id="sym-1417341"></a>

## Chaos::TAABB::TransformedAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 107 · prototype

```
TAABB<T,d> Chaos::TAABB::TransformedAABB(const Chaos::PMatrix<FReal,4,4> &) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417285)

<a id="sym-1417342"></a>

## Chaos::TAABB::InverseTransformedAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 109 · prototype

```
TAABB<T,d> Chaos::TAABB::InverseTransformedAABB(const Chaos::FRigidTransform3 &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1417343"></a>

## Chaos::TAABB::Intersects

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 112 · function

```
bool Chaos::TAABB::Intersects(const TAABB<TReal,d> & Other) const
```

AST · строки 112–120

```
114 Цикл — for (int32 i = 0; i < d; ++i)
116   Если (Other.Max()[i] < MMin[i] || Other.Min()[i] > MMax[i])
117     Возвращает false
119 Возвращает true
```

<a id="sym-1417344"></a>

## Chaos::TAABB::GetIntersection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 122 · function

```
TAABB<T,d> Chaos::TAABB::GetIntersection(const TAABB<T,d> & Other) const
```

AST · строки 122–125

```
124 Возвращает TAABB<T, d>(MMin.ComponentwiseMax(Other.MMin), MMax.ComponentwiseMin(Other.MMax))
```

<a id="sym-1417345"></a>

## Chaos::TAABB::Contains

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 127 · function

```
bool Chaos::TAABB::Contains(const TVector<T,d> & Point) const
```

AST · строки 127–137

```
129 Цикл — for (int i = 0; i < d; i++)
131   Если (Point[i] < MMin[i] || Point[i] > MMax[i])
133     Возвращает false
136 Возвращает true
```

<a id="sym-1417346"></a>

## Chaos::TAABB::Contains

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 139 · function

```
bool Chaos::TAABB::Contains(const TVector<T,d> & Point,const T Tolerance) const
```

AST · строки 139–149

```
141 Цикл — for (int i = 0; i < d; i++)
143   Если (Point[i] < MMin[i] - Tolerance || Point[i] > MMax[i] + Tolerance)
145     Возвращает false
148 Возвращает true
```

<a id="sym-1417347"></a>

## Chaos::TAABB::Contains

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 151 · function

```
bool Chaos::TAABB::Contains(const TAABB<T,d> & Other) const
```

AST · строки 151–154

```
153 Возвращает Contains(Other.Min()) && Contains(Other.Max())
```

<a id="sym-1417348"></a>

## Chaos::TAABB::BoundingBox

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 156 · function

```
const TAABB<T,d> & Chaos::TAABB::BoundingBox() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 156–156

```
156 Возвращает *this
```

<a id="sym-1417349"></a>

## Chaos::TAABB::GetMaterialIndex

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 158 · function

```
uint16 Chaos::TAABB::GetMaterialIndex(uint32 HintIndex) const
```

AST · строки 158–158

```
158 Возвращает 0
```

<a id="sym-1417350"></a>

## Chaos::TAABB::SignedDistance

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 160 · function

```
FReal Chaos::TAABB::SignedDistance(const TVector<FReal,d> & x) const
```

AST · строки 160–164

```
162 Объявляет — TVector<FReal, d> Normal;
163 Возвращает PhiWithNormal(x, Normal)
```

<a id="sym-1417351"></a>

## Chaos::TAABB::PhiWithNormal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 166 · function

```
FReal Chaos::TAABB::PhiWithNormal(const TVector<FReal,d> & X,TVector<FReal,d> & Normal) const
```

AST · строки 166–213

```
168 Объявляет — const TVector<FReal, d> MaxDists = X - MMax;
169 Объявляет — const TVector<FReal, d> MinDists = MMin - X;
170 Объявляет — const TVector<FReal, d> MinAsTVecReal(MMin);
171 Объявляет — const TVector<FReal, d> MaxAsTVecReal(MMax);
172 Если (X <= MaxAsTVecReal && X >= MinAsTVecReal)
174   Объявляет — const Pair<FReal, int32> MaxAndAxis = TVector<FReal, d>::MaxAndAxis(MinDists, MaxDists);
175   Записывает в Normal значение MaxDists[MaxAndAxis.Second] > MinDists[MaxAndAxis.Second] ? TVector<FReal, d>::AxisVector(MaxAndAxis.Second) : -TVector<FReal, d>::AxisVector(MaxAndAxis.Second)
176   Возвращает MaxAndAxis.First
178 Иначе
180   Цикл — for (int i = 0; i < d; ++i)
182     Если (MaxDists[i] > 0)
184       Записывает в Normal[i] значение MaxDists[i]
186     Иначе
186       Если (MinDists[i] > 0)
188         Записывает в Normal[i] значение -MinDists[i]
190       Иначе
192         Записывает в Normal[i] значение 0
195   Объявляет — FReal Phi = Normal.SafeNormalize();
196   Если (Phi < UE_KINDA_SMALL_NUMBER)
198     Цикл — for (int i = 0; i < d; ++i)
200       Если (Normal[i] > 0)
202         Записывает в Normal[i] значение 1
204       Иначе
204         Если (Normal[i] < 0)
206           Записывает в Normal[i] значение -1
209     Вызывает Normal.Normalize()
211   Возвращает Phi
```

<a id="sym-1417352"></a>

## Chaos::TAABB::Raycast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 215 · prototype

```
bool Chaos::TAABB::Raycast(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,TVector<FReal,d> & OutPosition,TVector<FReal,d> & OutNormal,int32 & OutFaceIndex) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417275)

<a id="sym-1417353"></a>

## Chaos::TAABB::RaycastFast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 217 · function

```
bool Chaos::TAABB::RaycastFast(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & Dir,const TVector<FReal,d> & InvDir,const bool * bParallel,const FReal Length,FReal & OutEntryTime,FReal & OutExitTime) const
```

Возвращает результат Raycasts::RayAabb с аргументами StartPoint, Dir, InvDir, bParallel, Length, MMin, MMax, OutEntryTime, OutExitTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает Raycasts::RayAabb(StartPoint, Dir, InvDir, bParallel, Length, MMin, MMax, OutEntryTime, OutExitTime)
```

<a id="sym-1417354"></a>

## Chaos::TAABB::RaycastFast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 222 · function

```
bool Chaos::TAABB::RaycastFast(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & Dir,const TVector<FReal,d> & InvDir,const bool * bParallel,const FReal Length,const FReal InvLength,FReal & OutEntryTime,FReal & OutExitTime) const
```

Возвращает результат RaycastFast с аргументами StartPoint, Dir, InvDir, bParallel, Length, OutEntryTime, OutExitTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает RaycastFast(StartPoint, Dir, InvDir, bParallel, Length, OutEntryTime, OutExitTime)
```

<a id="sym-1417355"></a>

## Chaos::TAABB::RaycastFast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 227 · function

```
bool Chaos::TAABB::RaycastFast(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & Dir,const TVector<FReal,d> & InvDir,const bool * bParallel,const FReal Length,FReal & OutTime,TVector<FReal,d> & OutPosition) const
```

AST · строки 227–238

```
229 Объявляет — FReal RayEntryTime;
230 Объявляет — FReal RayExitTime;
231 Если (RaycastFast(StartPoint, Dir, InvDir, bParallel, Length, RayEntryTime, RayExitTime))
233   Записывает в OutTime значение RayEntryTime
234   Записывает в OutPosition значение StartPoint + RayEntryTime * Dir
235   Возвращает true
237 Возвращает false
```

<a id="sym-1417356"></a>

## Chaos::TAABB::RaycastFast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 240 · function

```
bool Chaos::TAABB::RaycastFast(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & Dir,const TVector<FReal,d> & InvDir,const bool * bParallel,const FReal Length,const FReal InvLength,FReal & OutTime,TVector<FReal,d> & OutPosition) const
```

Возвращает результат RaycastFast с аргументами StartPoint, Dir, InvDir, bParallel, Length, OutTime, OutPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает RaycastFast(StartPoint, Dir, InvDir, bParallel, Length, OutTime, OutPosition)
```

<a id="sym-1417357"></a>

## Chaos::TAABB::FindClosestPoint

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 245 · prototype

```
TVector<T,d> Chaos::TAABB::FindClosestPoint(const TVector<T,d> & StartPoint,const T Thickness=(T)0) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417271)

<a id="sym-1417358"></a>

## Chaos::TAABB::FindClosestIntersectionImp

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 247 · prototype

```
Pair<TVector<FReal,d>,bool> Chaos::TAABB::FindClosestIntersectionImp(const TVector<FReal,d> & StartPoint,const TVector<FReal,d> & EndPoint,const FReal Thickness) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417273)

<a id="sym-1417359"></a>

## Chaos::TAABB::FindGeometryOpposingNormal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 249 · function

```
TVector<T,d> Chaos::TAABB::FindGeometryOpposingNormal(const TVector<T,d> & DenormDir,int32 FaceIndex,const TVector<T,d> & OriginalNormal) const
```

AST · строки 249–281

```
252 Объявляет — TVector<T, d> BestNormal(OriginalNormal);
253 Объявляет — T BestOpposingDot = TNumericLimits<T>::Max();
255 Цикл — for (int32 Axis = 0; Axis < d; Axis++)
258   Если (OriginalNormal[Axis] > UE_KINDA_SMALL_NUMBER)
260     Объявляет — const T TraceDotFaceNormal = DenormDir[Axis];
261     Если (TraceDotFaceNormal < BestOpposingDot)
263       Записывает в BestOpposingDot значение TraceDotFaceNormal
264       Записывает в BestNormal значение TVector<T, d>(0)
265       Записывает в BestNormal[Axis] значение 1
268   Иначе
268     Если (OriginalNormal[Axis] < -UE_KINDA_SMALL_NUMBER)
270       Объявляет — const T TraceDotFaceNormal = -DenormDir[Axis];
271       Если (TraceDotFaceNormal < BestOpposingDot)
273         Записывает в BestOpposingDot значение TraceDotFaceNormal
274         Записывает в BestNormal значение FVector(0.f)
275         Записывает в BestNormal[Axis] значение -1.f
280 Возвращает BestNormal
```

<a id="sym-1417360"></a>

## Chaos::TAABB::Support

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 283 · function

```
TVector<T,d> Chaos::TAABB::Support(const TVector<T,d> & Direction,const T Thickness,int32 & OutVertexIndex) const
```

AST · строки 283–319

```
285 Объявляет — TVector<T, d> ChosenPt;
286 Объявляет — FIntVector ChosenAxis;
287 Цикл — for (int Axis = 0; Axis < d; ++Axis)
289   Если (Direction[Axis] < 0)
291     Записывает в ChosenPt[Axis] значение MMin[Axis]
292     Записывает в ChosenAxis[Axis] значение 0
294   Иначе
296     Записывает в ChosenPt[Axis] значение MMax[Axis]
297     Записывает в ChosenAxis[Axis] значение 1
301 Записывает в OutVertexIndex значение GetIndex(ChosenAxis)
303 Если (Thickness != (T)0)
307   Объявляет — T SizeSqr = Direction.SizeSquared();
308   Если (SizeSqr <= TNumericLimits<T>::Min())
310     Возвращает ChosenPt
312   Объявляет — const TVector<T, d> Normalized = Direction / FMath::Sqrt(SizeSqr);
314   Объявляет — const TVector<T, d> InflatedPt = ChosenPt + Normalized.GetSafeNormal() * Thickness;
315   Возвращает InflatedPt
318 Возвращает ChosenPt
```

<a id="sym-1417361"></a>

## Chaos::TAABB::SupportCore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 322 · function

```
FVec3 Chaos::TAABB::SupportCore(const FVec3 & Direction,const FReal InMargin,FReal * OutSupportDelta,int32 & OutVertexIndex) const
```

AST · строки 322–350

```
324 Объявляет — FVec3 ChosenPt;
325 Объявляет — FIntVector ChosenAxis;
326 Цикл — for (int Axis = 0; Axis < d; ++Axis)
328   Если (Direction[Axis] < 0)
330     Записывает в ChosenPt[Axis] значение MMin[Axis] + InMargin
331     Записывает в ChosenAxis[Axis] значение 0
333   Иначе
335     Записывает в ChosenPt[Axis] значение MMax[Axis] - InMargin
336     Записывает в ChosenAxis[Axis] значение 1
340 Записывает в OutVertexIndex значение GetIndex(ChosenAxis)
343 Объявляет — constexpr FReal RootThreeMinusOne = FReal(1.7320508075688772935274463415059 - 1.0);
344 Если (OutSupportDelta != nullptr)
346   Записывает в *OutSupportDelta значение RootThreeMinusOne * InMargin
349 Возвращает ChosenPt
```

<a id="sym-1417362"></a>

## Chaos::TAABB::SupportCoreSimd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 352 · function

```
VectorRegister4Float Chaos::TAABB::SupportCoreSimd(const VectorRegister4Float & Direction,const FReal InMargin) const
```

AST · строки 352–359

```
354 Объявляет — FVec3 DirectionVec3;
355 Вызывает VectorStoreFloat3(Direction, &DirectionVec3)
356 Объявляет — int32 VertexIndex = INDEX_NONE;
357 Объявляет — FVec3 SupportVert = SupportCore(DirectionVec3, InMargin, nullptr, VertexIndex);
358 Возвращает MakeVectorRegisterFloatFromDouble(MakeVectorRegister(SupportVert.X, SupportVert.Y, SupportVert.Z, 0.0))
```

<a id="sym-1417363"></a>

## Chaos::TAABB::SupportCoreScaled

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 361 · function

```
TVector<T,d> Chaos::TAABB::SupportCoreScaled(const TVector<T,d> & Direction,const T InMargin,const TVector<T,d> & Scale,T * OutSupportDelta,int32 & OutVertexIndex) const
```

AST · строки 361–390

```
363 Объявляет — const TVector<T, d> ScaledDirection = Direction * Scale;
365 Объявляет — TVector<T, d> ChosenPt;
366 Объявляет — FIntVector ChosenAxis;
367 Цикл — for (int Axis = 0; Axis < d; ++Axis)
369   Если (ScaledDirection[Axis] < 0)
371     Записывает в ChosenPt[Axis] значение Scale[Axis] * MMin[Axis] + InMargin
372     Записывает в ChosenAxis[Axis] значение 0
374   Иначе
376     Записывает в ChosenPt[Axis] значение Scale[Axis] * MMax[Axis] - InMargin
377     Записывает в ChosenAxis[Axis] значение 1
381 Записывает в OutVertexIndex значение GetIndex(ChosenAxis)
383 Объявляет — constexpr T RootThreeMinusOne = T(1.7320508075688772935274463415059 - 1.0);
384 Если (OutSupportDelta != nullptr)
386   Записывает в *OutSupportDelta значение RootThreeMinusOne * InMargin
389 Возвращает ChosenPt
```

<a id="sym-1417364"></a>

## Chaos::TAABB::GrowToInclude

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 393 · function

```
void Chaos::TAABB::GrowToInclude(const TVector<T,d> & V)
```

AST · строки 393–397

```
395 Записывает в MMin значение TVector<T, d>(FGenericPlatformMath::Min(MMin[0], V[0]), FGenericPlatformMath::Min(MMin[1], V[1]), FGenericPlatformMath::Min(MMin[2], V[2]))
396 Записывает в MMax значение TVector<T, d>(FGenericPlatformMath::Max(MMax[0], V[0]), FGenericPlatformMath::Max(MMax[1], V[1]), FGenericPlatformMath::Max(MMax[2], V[2]))
```

<a id="sym-1417365"></a>

## Chaos::TAABB::GrowToInclude

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 399 · function

```
void Chaos::TAABB::GrowToInclude(const TAABB<T,d> & Other)
```

AST · строки 399–403

```
401 Записывает в MMin значение TVector<T, d>(FGenericPlatformMath::Min(MMin[0], Other.MMin[0]), FGenericPlatformMath::Min(MMin[1], Other.MMin[1]), FGenericPlatformMath::Min(MMin[2], Other.MMin[2]))
402 Записывает в MMax значение TVector<T, d>(FGenericPlatformMath::Max(MMax[0], Other.MMax[0]), FGenericPlatformMath::Max(MMax[1], Other.MMax[1]), FGenericPlatformMath::Max(MMax[2], Other.MMax[2]))
```

<a id="sym-1417366"></a>

## Chaos::TAABB::ShrinkToInclude

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 405 · function

```
void Chaos::TAABB::ShrinkToInclude(const TAABB<T,d> & Other)
```

AST · строки 405–409

```
407 Записывает в MMin значение TVector<T, d>(FGenericPlatformMath::Max(MMin[0], Other.MMin[0]), FGenericPlatformMath::Max(MMin[1], Other.MMin[1]), FGenericPlatformMath::Max(MMin[2], Other.MMin[2]))
408 Записывает в MMax значение TVector<T, d>(FGenericPlatformMath::Min(MMax[0], Other.MMax[0]), FGenericPlatformMath::Min(MMax[1], Other.MMax[1]), FGenericPlatformMath::Min(MMax[2], Other.MMax[2]))
```

<a id="sym-1417367"></a>

## Chaos::TAABB::Thicken

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 411 · function

```
TAABB<T,d> & Chaos::TAABB::Thicken(const T Thickness)
```

Границы Ctags · строки 411–416

```
413 Обновляет MMin операцией -= с TVector<T, d>(Thickness)
414 Обновляет MMax операцией += с TVector<T, d>(Thickness)
415 Возвращает *this
```

<a id="sym-1417368"></a>

## Chaos::TAABB::ThickenSymmetrically

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 419 · function

```
TAABB<T,d> & Chaos::TAABB::ThickenSymmetrically(const TVector<T,d> & Thickness)
```

Границы Ctags · строки 419–425

```
421 Объявляет — const TVector<T, d> AbsThickness = TVector<T, d>(FGenericPlatformMath::Abs(Thickness.X), FGenericPlatformMath::Abs(Thickness.Y), FGenericPlatformMath::Abs(Thickness.Z));
422 Обновляет MMin операцией -= с AbsThickness
423 Обновляет MMax операцией += с AbsThickness
424 Возвращает *this
```

<a id="sym-1417369"></a>

## Chaos::TAABB::ShrinkSymmetrically

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 427 · function

```
TAABB<T,d> & Chaos::TAABB::ShrinkSymmetrically(const TVector<T,d> & Thickness)
```

Границы Ctags · строки 427–433

```
429 Объявляет — const TVector<T, d> AbsThickness = TVector<T, d>(FGenericPlatformMath::Abs(Thickness.X), FGenericPlatformMath::Abs(Thickness.Y), FGenericPlatformMath::Abs(Thickness.Z));
430 Обновляет MMin операцией += с AbsThickness
431 Обновляет MMax операцией -= с AbsThickness
432 Возвращает *this
```

<a id="sym-1417370"></a>

## Chaos::TAABB::GrowByVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 436 · function

```
TAABB<T,d> & Chaos::TAABB::GrowByVector(const TVector<T,d> & V)
```

Границы Ctags · строки 436–441

```
438 Обновляет MMin операцией += с V.ComponentwiseMin(TVector<T, d>(0))
439 Обновляет MMax операцией += с V.ComponentwiseMax(TVector<T, d>(0))
440 Возвращает *this
```

<a id="sym-1417371"></a>

## Chaos::TAABB::MoveByVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 444 · function

```
void Chaos::TAABB::MoveByVector(TVector<T,d> InVector)
```

AST · строки 444–448

```
446 Обновляет MMin операцией += с InVector
447 Обновляет MMax операцией += с InVector
```

<a id="sym-1417372"></a>

## Chaos::TAABB::Center

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 450 · function

```
TVector<T,d> Chaos::TAABB::Center() const
```

AST · строки 450–450

```
450 Возвращает (MMax - MMin) * T(0.5) + MMin
```

<a id="sym-1417373"></a>

## Chaos::TAABB::GetCenter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 451 · function

```
TVector<T,d> Chaos::TAABB::GetCenter() const
```

Возвращает результат Center без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает Center()
```

<a id="sym-1417374"></a>

## Chaos::TAABB::GetCenterOfMass

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 452 · function

```
TVector<T,d> Chaos::TAABB::GetCenterOfMass() const
```

Возвращает результат GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–452

```
452 Возвращает GetCenter()
```

<a id="sym-1417375"></a>

## Chaos::TAABB::Extents

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 453 · function

```
TVector<T,d> Chaos::TAABB::Extents() const
```

AST · строки 453–453

```
453 Возвращает MMax - MMin
```

<a id="sym-1417376"></a>

## Chaos::TAABB::GetVertex

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 475 · function

```
TVector<T,d> Chaos::TAABB::GetVertex(const int32 Index) const
```

AST · строки 475–484

```
477 Вызывает check(0 <= Index && Index < 8)
480 Возвращает TVector<T, d>( (Index & (1 << 0)) == 0 ? MMin.X : MMax.X, (Index & (1 << 1)) == 0 ? MMin.Y : MMax.Y, (Index & (1 << 2)) == 0 ? MMin.Z : MMax.Z)
```

<a id="sym-1417377"></a>

## Chaos::TAABB::GetIndex

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 492 · function

```
int32 Chaos::TAABB::GetIndex(const FIntVector & AxisSelector) const
```

AST · строки 492–496

```
495 Возвращает AxisSelector[0] + AxisSelector[1] * 2 + AxisSelector[2] * 4
```

<a id="sym-1417378"></a>

## Chaos::TAABB::GetEdge

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 518 · function

```
FAABBEdge Chaos::TAABB::GetEdge(const int32 Index) const
```

AST · строки 518–530

```
521 Вызывает check(0 <= Index && Index < 12)
522 Объявляет — static constexpr FAABBEdge Edges[] { { 0, 1 }, { 0, 2 }, { 0, 4 }, { 1, 3 }, { 1, 5 }, { 2, 3 }, { 2, 6 }, { 3, 7 }, { 4, 5 }, { 4, 6 }, { 5, 7 }, { 6, 7 } };
529 Возвращает Edges[Index]
```

<a id="sym-1417379"></a>

## Chaos::TAABB::GetFace

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 532 · function

```
FAABBFace Chaos::TAABB::GetFace(const int32 Index) const
```

AST · строки 532–546

```
535 Вызывает check(0 <= Index && Index < 6)
536 Объявляет — static constexpr FAABBFace Faces[] { {{ 0, 1, 5, 4 }, {0, 4, 8, 2}}, {{ 1, 3, 7, 5 }, {3, 7, 10, 4}}, {{ 4, 5, 7, 6 }, {8, 10, 11, 9}}, {{ 0, 2, 3, 1 }, {1, 5, 3, 0}}, {{ 0, 4, 6, 2 }, {2, 9, 6, 1}}, {{ 2, 6, 7, 3 }, {6, 11, 7, 5}} };
545 Возвращает Faces[Index]
```

<a id="sym-1417380"></a>

## Chaos::TAABB::LargestAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 548 · function

```
int Chaos::TAABB::LargestAxis() const
```

AST · строки 548–563

```
550 Объявляет — const auto Extents = this->Extents();
551 Если (Extents[0] > Extents[1] && Extents[0] > Extents[2])
553   Возвращает 0
555 Иначе
555   Если (Extents[1] > Extents[2])
557     Возвращает 1
559   Иначе
561     Возвращает 2
```

<a id="sym-1417381"></a>

## Chaos::TAABB::ScaleWithNegative

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 565 · function

```
TAABB<T,d> & Chaos::TAABB::ScaleWithNegative(const TVector<T,d> & InScale)
```

Границы Ctags · строки 565–569

```
567 Записывает в *this значение FromPoints(MMin * InScale, MMax * InScale)
568 Возвращает *this
```

<a id="sym-1417382"></a>

## Chaos::TAABB::Scale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 575 · function

```
TAABB<T,d> & Chaos::TAABB::Scale(const TVector<T,d> & InScale)
```

Границы Ctags · строки 575–580

```
577 Обновляет MMin операцией *= с InScale
578 Обновляет MMax операцией *= с InScale
579 Возвращает *this
```

<a id="sym-1417383"></a>

## Chaos::TAABB::LocalScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 586 · function

```
TAABB<T,d> & Chaos::TAABB::LocalScale(const TVector<T,d> & InScale)
```

Границы Ctags · строки 586–593

```
588 Объявляет — const TVector<T, d> BoxCenter = Center();
589 Объявляет — const TVector<T, d> ScaledHalfExtents = Extents() * InScale * FReal(0.5);
590 Записывает в MMin значение BoxCenter - ScaledHalfExtents
591 Записывает в MMax значение BoxCenter + ScaledHalfExtents
592 Возвращает *this
```

<a id="sym-1417384"></a>

## Chaos::TAABB::Min

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 595 · function

```
const TVector<T,d> & Chaos::TAABB::Min() const
```

Границы Ctags · строки 595–595

```
595 Возвращает MMin
```

<a id="sym-1417385"></a>

## Chaos::TAABB::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 596 · function

```
const TVector<T,d> & Chaos::TAABB::Max() const
```

Границы Ctags · строки 596–596

```
596 Возвращает MMax
```

<a id="sym-1417386"></a>

## Chaos::TAABB::OriginRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 599 · function

```
T Chaos::TAABB::OriginRadius() const
```

AST · строки 599–603

```
601 Объявляет — const TVector<T, d> MaxAbs = TVector<T, d>::Max(MMin.GetAbs(), MMax.GetAbs());
602 Возвращает MaxAbs.Size()
```

<a id="sym-1417387"></a>

## Chaos::TAABB::CenterRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 605 · function

```
T Chaos::TAABB::CenterRadius() const
```

AST · строки 605–608

```
607 Возвращает (T(0.5) * Extents()).Size()
```

<a id="sym-1417388"></a>

## Chaos::TAABB::GetArea

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 610 · function

```
T Chaos::TAABB::GetArea() const
```

AST · строки 610–610

```
610 Возвращает GetArea(Extents())
```

<a id="sym-1417389"></a>

## Chaos::TAABB::GetArea

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 611 · function

```
T Chaos::TAABB::GetArea(const TVector<T,d> & Dim)
```

AST · строки 611–611

```
611 Возвращает d == 2 ? Dim.Product() : (T)2. * (Dim[0] * Dim[1] + Dim[0] * Dim[2] + Dim[1] * Dim[2])
```

<a id="sym-1417390"></a>

## Chaos::TAABB::GetVolume

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 613 · function

```
T Chaos::TAABB::GetVolume() const
```

AST · строки 613–613

```
613 Возвращает GetVolume(Extents())
```

<a id="sym-1417391"></a>

## Chaos::TAABB::GetVolume

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 614 · function

```
T Chaos::TAABB::GetVolume(const TVector<T,3> & Dim)
```

Возвращает результат Dim.Product без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–614

```
614 Возвращает Dim.Product()
```

<a id="sym-1417392"></a>

## Chaos::TAABB::GetMargin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 616 · function

```
T Chaos::TAABB::GetMargin() const
```

AST · строки 616–616

```
616 Возвращает 0
```

<a id="sym-1417393"></a>

## Chaos::TAABB::GetRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 617 · function

```
T Chaos::TAABB::GetRadius() const
```

AST · строки 617–617

```
617 Возвращает 0
```

<a id="sym-1417394"></a>

## Chaos::TAABB::GetMarginf

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 618 · function

```
FRealSingle Chaos::TAABB::GetMarginf() const
```

AST · строки 618–618

```
618 Возвращает 0.0f
```

<a id="sym-1417395"></a>

## Chaos::TAABB::GetRadiusf

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 619 · function

```
FRealSingle Chaos::TAABB::GetRadiusf() const
```

AST · строки 619–619

```
619 Возвращает 0.0f
```

<a id="sym-1417396"></a>

## Chaos::TAABB::EmptyAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 623 · function

```
TAABB<T,d> Chaos::TAABB::EmptyAABB()
```

AST · строки 623–623

```
623 Возвращает TAABB<T, d>(TVector<T, d>(TNumericLimits<T>::Max()), TVector<T, d>(-TNumericLimits<T>::Max()))
```

<a id="sym-1417397"></a>

## Chaos::TAABB::FullAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 627 · function

```
TAABB<T,d> Chaos::TAABB::FullAABB()
```

AST · строки 627–627

```
627 Возвращает TAABB<T, d>(TVector<T, d>(-TNumericLimits<T>::Max()), TVector<T, d>(TNumericLimits<T>::Max()))
```

<a id="sym-1417398"></a>

## Chaos::TAABB::ZeroAABB

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 630 · function

```
TAABB<T,d> Chaos::TAABB::ZeroAABB()
```

AST · строки 630–630

```
630 Возвращает TAABB<T, d>(TVector<T, d>((T)0), TVector<T, d>((T)0))
```

<a id="sym-1417399"></a>

## Chaos::TAABB::IsFull

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 636 · function

```
bool Chaos::TAABB::IsFull() const
```

AST · строки 636–639

```
638 Возвращает (MMax.X == TNumericLimits<T>::Max())
```

<a id="sym-1417400"></a>

## Chaos::TAABB::IsEmpty

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 644 · function

```
bool Chaos::TAABB::IsEmpty() const
```

AST · строки 644–647

```
646 Возвращает (MMin.X == TNumericLimits<T>::Max())
```

<a id="sym-1417401"></a>

## Chaos::TAABB::IsValid

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 650 · function

```
bool Chaos::TAABB::IsValid() const
```

AST · строки 650–653

```
652 Возвращает MMin <= MMax && !MMin.ContainsNaN() && !MMax.ContainsNaN()
```

<a id="sym-1417402"></a>

## Chaos::TAABB::Clear

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 656 · function

```
void Chaos::TAABB::Clear()
```

AST · строки 656–664

```
658 Записывает в MMin.X значение TNumericLimits<T>::Max()
659 Записывает в MMin.Y значение TNumericLimits<T>::Max()
660 Записывает в MMin.Z значение TNumericLimits<T>::Max()
661 Записывает в MMax.X значение -TNumericLimits<T>::Max()
662 Записывает в MMax.Y значение -TNumericLimits<T>::Max()
663 Записывает в MMax.Z значение -TNumericLimits<T>::Max()
```

<a id="sym-1417403"></a>

## Chaos::TAABB::Serialize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 666 · function

```
void Chaos::TAABB::Serialize(FArchive & Ar)
```

AST · строки 666–669

```
668 Операция — Ar << MMin << MMax
```

<a id="sym-1417404"></a>

## Chaos::TAABB::GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 671 · function

```
uint32 Chaos::TAABB::GetTypeHash() const
```

AST · строки 671–674

```
673 Возвращает HashCombine(UE::Math::GetTypeHash(MMin), UE::Math::GetTypeHash(MMax))
```

<a id="sym-1417405"></a>

## Chaos::TAABB::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 676 · function

```
FString Chaos::TAABB::ToString() const
```

AST · строки 676–679

```
678 Возвращает FString::Printf(TEXT("AABB: Min: [%s], Max: [%s]"), *MMin.ToString(), *MMax.ToString())
```

<a id="sym-1417406"></a>

## Chaos::TAABB::GetInertiaTensor

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 681 · function

```
PMatrix<FReal,d,d> Chaos::TAABB::GetInertiaTensor(const FReal Mass) const
```

AST · строки 681–681

```
681 Возвращает GetInertiaTensor(Mass, Extents())
```

<a id="sym-1417407"></a>

## Chaos::TAABB::GetInertiaTensor

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 682 · function

```
PMatrix<FReal,3,3> Chaos::TAABB::GetInertiaTensor(const FReal Mass,const TVector<FReal,3> & Dim)
```

AST · строки 682–690

```
685 Объявляет — const FReal M = Mass / 12;
686 Объявляет — const FReal WW = Dim[0] * Dim[0];
687 Объявляет — const FReal HH = Dim[1] * Dim[1];
688 Объявляет — const FReal DD = Dim[2] * Dim[2];
689 Возвращает PMatrix<FReal, 3, 3>(M * (HH + DD), M * (WW + DD), M * (WW + HH))
```

<a id="sym-1417408"></a>

## Chaos::TAABB::GetRotationOfMass

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 692 · function

```
TRotation<FReal,d> Chaos::TAABB::GetRotationOfMass()
```

AST · строки 692–695

```
694 Возвращает TRotation<FReal, d>::FromIdentity()
```

<a id="sym-1417409"></a>

## Chaos::TAABB::IsConvex

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 697 · function

```
bool Chaos::TAABB::IsConvex() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 697–697

```
697 Возвращает true
```

<a id="sym-1417410"></a>

## Chaos::TAABB::FromPoints

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 705 · function

```
TAABB<T,d> Chaos::TAABB::FromPoints(const TVector<T,d> & P0,const Points &...InPoints)
```

AST · строки 705–713

```
707 Операция — static_assert(sizeof...(InPoints) > 0);
708 Операция — static_assert(std::is_same_v<std::common_type_t<Points...>, TVector<T, d>>);
710 Объявляет — TAABB<T, d> Result(P0, P0);
711 Операция — (Result.GrowToInclude(InPoints), ...)
712 Возвращает Result
```

<a id="sym-1417411"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 720 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TAABB<T,d> & AABB)
```

Границы Ctags · строки 720–724

```
722 Вызывает AABB.Serialize(Ar)
723 Возвращает Ar
```

<a id="sym-1417412"></a>

## Chaos::TAABBSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 729 · function

```
TArray<TVector<T,2>> Chaos::TAABBSpecializeSamplingHelper::ComputeSamplePoints(const TAABB<T,2> & AABB)
```

AST · строки 729–752

```
731 Объявляет — const TVector<T, 2>& Min = AABB.Min();
732 Объявляет — const TVector<T, 2>& Max = AABB.Max();
733 Объявляет — const TVector<T, 2> Mid = AABB.Center();
735 Объявляет — TArray<TVector<T, 2>> SamplePoints;
736 Вызывает SamplePoints.SetNum(8)
738 Записывает в SamplePoints[0] значение TVector<T, 2>{Min.X, Min.Y}
739 Записывает в SamplePoints[1] значение TVector<T, 2>{Mid.X, Min.Y}
740 Записывает в SamplePoints[2] значение TVector<T, 2>{Max.X, Min.Y}
743 Записывает в SamplePoints[3] значение TVector<T, 2>{Min.X, Mid.Y}
744 Записывает в SamplePoints[4] значение TVector<T, 2>{Max.X, Mid.Y}
747 Записывает в SamplePoints[5] значение TVector<T, 2>{Min.X, Max.Y}
748 Записывает в SamplePoints[6] значение TVector<T, 2>{Mid.X, Max.Y}
749 Записывает в SamplePoints[7] значение TVector<T, 2>{Max.X, Max.Y}
751 Возвращает SamplePoints
```

<a id="sym-1417413"></a>

## Chaos::TAABBSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/ChaosCore/Public/Chaos/AABB.h, строка 758 · function

```
TArray<TVector<T,3>> Chaos::TAABBSpecializeSamplingHelper::ComputeSamplePoints(const TAABB<T,3> & AABB)
```

AST · строки 758–812

```
760 Объявляет — const TVector<T, 3>& Min = AABB.Min();
761 Объявляет — const TVector<T, 3>& Max = AABB.Max();
762 Объявляет — const TVector<T, 3> Mid = AABB.Center();
765 Объявляет — TArray<TVector<T, 3>> SamplePoints;
766 Вызывает SamplePoints.SetNum(26)
769 Записывает в SamplePoints[0] значение TVector<T, 3>{Min.X, Min.Y, Min.Z}
770 Записывает в SamplePoints[1] значение TVector<T, 3>{Mid.X, Min.Y, Min.Z}
771 Записывает в SamplePoints[2] значение TVector<T, 3>{Max.X, Min.Y, Min.Z}
773 Записывает в SamplePoints[3] значение TVector<T, 3>{Min.X, Mid.Y, Min.Z}
774 Записывает в SamplePoints[4] значение TVector<T, 3>{Mid.X, Mid.Y, Min.Z}
775 Записывает в SamplePoints[5] значение TVector<T, 3>{Max.X, Mid.Y, Min.Z}
777 Записывает в SamplePoints[6] значение TVector<T, 3>{Min.X, Max.Y, Min.Z}
778 Записывает в SamplePoints[7] значение TVector<T, 3>{Mid.X, Max.Y, Min.Z}
779 Записывает в SamplePoints[8] значение TVector<T, 3>{Max.X, Max.Y, Min.Z}
784 Записывает в SamplePoints[9] значение TVector<T, 3>{Min.X, Min.Y, Mid.Z}
785 Записывает в SamplePoints[10] значение TVector<T, 3>{Mid.X, Min.Y, Mid.Z}
786 Записывает в SamplePoints[11] значение TVector<T, 3>{Max.X, Min.Y, Mid.Z}
788 Записывает в SamplePoints[12] значение TVector<T, 3>{Min.X, Mid.Y, Mid.Z}
789 Записывает в SamplePoints[13] значение TVector<T, 3>{Max.X, Mid.Y, Mid.Z}
791 Записывает в SamplePoints[14] значение TVector<T, 3>{Min.X, Max.Y, Mid.Z}
792 Записывает в SamplePoints[15] значение TVector<T, 3>{Mid.X, Max.Y, Mid.Z}
793 Записывает в SamplePoints[16] значение TVector<T, 3>{Max.X, Max.Y, Mid.Z}
798 Записывает в SamplePoints[17] значение TVector<T, 3>{Min.X, Min.Y, Max.Z}
799 Записывает в SamplePoints[18] значение TVector<T, 3>{Mid.X, Min.Y, Max.Z}
800 Записывает в SamplePoints[19] значение TVector<T, 3>{Max.X, Min.Y, Max.Z}
802 Записывает в SamplePoints[20] значение TVector<T, 3>{Min.X, Mid.Y, Max.Z}
803 Записывает в SamplePoints[21] значение TVector<T, 3>{Mid.X, Mid.Y, Max.Z}
804 Записывает в SamplePoints[22] значение TVector<T, 3>{Max.X, Mid.Y, Max.Z}
806 Записывает в SamplePoints[23] значение TVector<T, 3>{Min.X, Max.Y, Max.Z}
807 Записывает в SamplePoints[24] значение TVector<T, 3>{Mid.X, Max.Y, Max.Z}
808 Записывает в SamplePoints[25] значение TVector<T, 3>{Max.X, Max.Y, Max.Z}
811 Возвращает SamplePoints
```

<a id="sym-1417414"></a>

## TArray::TArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 15 · function

```
TArray::TArray()
```

AST · строки 15–16

```
16 Инициализирует — : std::vector<T>()
16 Пустое тело функции.
```

<a id="sym-1417415"></a>

## TArray::TArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 17 · function

```
TArray::TArray(TArray<T> && Other)
```

AST · строки 17–18

```
18 Инициализирует — : std::vector<T>(std::move(Other))
18 Пустое тело функции.
```

<a id="sym-1417416"></a>

## TArray::TArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 19 · function

```
TArray::TArray(const TArray<T> & Other)
```

AST · строки 19–20

```
20 Инициализирует — : std::vector<T>(Other)
20 Пустое тело функции.
```

<a id="sym-1417417"></a>

## TArray::TArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 21 · function

```
TArray::TArray(std::initializer_list<T> l)
```

AST · строки 21–22

```
22 Инициализирует — : std::vector<T>(l)
22 Пустое тело функции.
```

<a id="sym-1417418"></a>

## TArray::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 23 · function

```
void TArray::operator =(TArray<T> && Other)
```

AST · строки 23–26

```
25 Вызывает std::vector<T>::operator=(std::move(Other))
```

<a id="sym-1417419"></a>

## TArray::SetNum

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 27 · function

```
void TArray::SetNum(const int32 Size)
```

AST · строки 27–30

```
29 Вызывает std::vector<T>::resize(Size)
```

<a id="sym-1417420"></a>

## TArray::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 31 · function

```
int32 TArray::Num() const
```

AST · строки 31–34

```
33 Возвращает static_cast<int32>(std::vector<T>::size())
```

<a id="sym-1417421"></a>

## TArray::Add

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 35 · function

```
void TArray::Add(const T & Elem)
```

AST · строки 35–38

```
37 Вызывает std::vector<T>::push_back(Elem)
```

<a id="sym-1417422"></a>

## TArray::Sort

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 39 · function

```
void TArray::Sort()
```

AST · строки 39–42

```
41 Вызывает std::sort(begin(), end())
```

<a id="sym-1417423"></a>

## GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 44 · function

```
uint32 GetTypeHash(const TArray<int32> & Array)
```

AST · строки 44–50

```
46 Объявляет — uint32 Seed = 0;
47 Перебор — for (const auto& Elem : Array)
48   Обновляет Seed операцией ^= с GetTypeHash(Elem) + 0x9e3779b9 + (Seed << 6) + (Seed >> 2)
49 Возвращает Seed
```

<a id="sym-1417424"></a>

## std::hash::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Array.h, строка 58 · function

```
std::size_t std::hash::operator ()(const TArray<int32> & Array) const
```

AST · строки 58–64

```
60 Объявляет — size_t Seed = 0;
61 Перебор — for (const auto& Elem : Array)
62   Обновляет Seed операцией ^= с std::hash<int>()(Elem) + 0x9e3779b9 + (Seed << 6) + (Seed >> 2)
63 Возвращает Seed
```

<a id="sym-1417425"></a>

## Chaos::TArrayCollection::TArrayCollection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 13 · function

```
Chaos::TArrayCollection::TArrayCollection()
```

AST · строки 13–14

```
14 Инициализирует — : MSize(0)
14 Пустое тело функции.
```

<a id="sym-1417426"></a>

## Chaos::TArrayCollection::TArrayCollection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 15 · prototype

```
Chaos::TArrayCollection::TArrayCollection(const TArrayCollection & Other)
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417427"></a>

## Chaos::TArrayCollection::TArrayCollection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 16 · prototype

```
Chaos::TArrayCollection::TArrayCollection(TArrayCollection && Other)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417428"></a>

## Chaos::TArrayCollection::~TArrayCollection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 17 · function

```
Chaos::TArrayCollection::~TArrayCollection()
```

AST · строки 17–24

```
20 Цикл — for (int32 Index = 0; Index < MArrays.Num(); Index++)
22   Записывает в MArrays[Index] значение nullptr
```

<a id="sym-1417429"></a>

## Chaos::TArrayCollection::ShrinkArrays

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 26 · function

```
void Chaos::TArrayCollection::ShrinkArrays(const float MaxSlackFraction,const int32 MinSlack)
```

AST · строки 26–35

```
28 Цикл — for (int32 Index = 0; Index < MArrays.Num(); Index++)
30   Если (MArrays[Index] != nullptr)
32     Вызывает MArrays[Index]->ApplyShrinkPolicy(MaxSlackFraction, MinSlack)
```

<a id="sym-1417430"></a>

## Chaos::TArrayCollection::AddArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 37 · function

```
int32 Chaos::TArrayCollection::AddArray(TArrayCollectionArrayBase * Array)
```

AST · строки 37–51

```
39 Объявляет — int32 Index = MArrays.Find(nullptr);
40 Если (Index == INDEX_NONE)
42   Записывает в Index значение MArrays.Num()
43   Вызывает MArrays.Add(Array)
45 Иначе
47   Записывает в MArrays[Index] значение Array
49 Вызывает MArrays[Index]->Resize(MSize)
50 Возвращает Index
```

<a id="sym-1417431"></a>

## Chaos::TArrayCollection::RemoveArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 53 · function

```
void Chaos::TArrayCollection::RemoveArray(TArrayCollectionArrayBase * Array)
```

AST · строки 53–60

```
55 Объявляет — const int32 Idx = MArrays.Find(Array);
56 Если (Idx != INDEX_NONE)
58   Записывает в MArrays[Idx] значение nullptr
```

<a id="sym-1417432"></a>

## Chaos::TArrayCollection::RemoveAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 62 · function

```
void Chaos::TArrayCollection::RemoveAt(int32 Index,int32 Count)
```

Передаёт управление RemoveAtHelper с аргументами Index, Count. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает RemoveAtHelper(Index, Count)
```

<a id="sym-1417433"></a>

## Chaos::TArrayCollection::Size

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 67 · function

```
uint32 Chaos::TArrayCollection::Size() const
```

AST · строки 67–68

```
68 Возвращает MSize
```

<a id="sym-1417434"></a>

## Chaos::TArrayCollection::ComputeColumnSize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 70 · function

```
uint64 Chaos::TArrayCollection::ComputeColumnSize() const
```

AST · строки 70–82

```
72 Объявляет — uint64 Size = 0;
73 Перебор — for (TArrayCollectionArrayBase* Array : MArrays)
75   Если (Array)
77     Обновляет Size операцией += с Array->SizeOfElem()
81 Возвращает Size
```

<a id="sym-1417435"></a>

## Chaos::TArrayCollection::AddElementsHelper

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 85 · function

```
void Chaos::TArrayCollection::AddElementsHelper(const int32 Num)
```

AST · строки 85–92

```
87 Если (Num == 0)
89   Завершает вызов без значения
91 Вызывает ResizeHelper(MSize + Num)
```

<a id="sym-1417436"></a>

## Chaos::TArrayCollection::ResizeHelper

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 94 · function

```
void Chaos::TArrayCollection::ResizeHelper(const int32 Num)
```

AST · строки 94–105

```
96 Вызывает check(Num >= 0)
97 Записывает в MSize значение Num
98 Перебор — for (TArrayCollectionArrayBase* Array : MArrays)
100   Если (Array)
102     Вызывает Array->Resize(Num)
```

<a id="sym-1417437"></a>

## Chaos::TArrayCollection::RemoveAtHelper

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 107 · function

```
void Chaos::TArrayCollection::RemoveAtHelper(const int32 Index,const int32 Count)
```

AST · строки 107–118

```
109 Перебор — for (TArrayCollectionArrayBase* Array : MArrays)
111   Если (Array)
113     Вызывает Array->RemoveAt(Index, Count)
116 Объявляет — const int32 AvailableToRemove = MSize - Index;
117 Обновляет MSize операцией -= с FMath::Min(AvailableToRemove, Count)
```

<a id="sym-1417438"></a>

## Chaos::TArrayCollection::RemoveAtSwapHelper

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 120 · function

```
void Chaos::TArrayCollection::RemoveAtSwapHelper(const int32 Index)
```

AST · строки 120–131

```
122 Вызывает check(static_cast<uint32>(Index) < MSize)
123 Перебор — for (TArrayCollectionArrayBase* Array : MArrays)
125   Если (Array)
127     Вызывает Array->RemoveAtSwap(Index)
130 Операция — MSize--
```

<a id="sym-1417439"></a>

## Chaos::TArrayCollection::MoveToOtherArrayCollection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 133 · function

```
void Chaos::TArrayCollection::MoveToOtherArrayCollection(const int32 Index,TArrayCollection & Other)
```

AST · строки 133–147

```
135 Вызывает check(MArrays.Num() == Other.MArrays.Num())
136 Вызывает check(static_cast<uint32>(Index) < MSize)
138 Цикл — for (int32 ArrayIdx = 0; ArrayIdx < MArrays.Num(); ++ArrayIdx)
140   Если (TArrayCollectionArrayBase* Array = MArrays[ArrayIdx])
142     Вызывает Array->MoveToOtherArray(Index, *Other.MArrays[ArrayIdx])
145 Операция — ++Other.MSize
146 Операция — --MSize
```

<a id="sym-1417440"></a>

## Chaos::TArrayCollection::MoveToOtherArrayCollection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 149 · function

```
void Chaos::TArrayCollection::MoveToOtherArrayCollection(const TArrayView<int32> & Indices,TArrayCollection & Other)
```

AST · строки 149–213

```
151 Если (Indices.Num() <= static_cast<int32>(MSize))
153   Перебор — for(int32 Index : Indices)
155     Если (static_cast<uint32>(Index) >= MSize)
157       Завершает вызов без значения
160   Если (MArrays.Num() == Other.MArrays.Num())
162     Объявляет — bool bCanAddIndices = false;
165     Цикл — for (int32 ArrayIdx = 0; ArrayIdx < MArrays.Num(); ++ArrayIdx)
167       Если (MArrays[ArrayIdx] && Other.MArrays[ArrayIdx])
169         Вызывает MArrays[ArrayIdx]->MoveToOtherArray(Indices, *Other.MArrays[ArrayIdx], false)
170         Записывает в bCanAddIndices значение true
174     Если (bCanAddIndices)
176       Обновляет Other.MSize операцией += с Indices.Num()
181   Вызывает RemoveAtSwapLambda(static_cast<uint32>(MSize), Indices, [this](const int32 RemovedIndex) { // Lambda function to remove at swap the data for a given index for (int32 ArrayIdx = 0; ArrayIdx < MArrays.Num(); ++ArrayIdx) { if(MArrays[ArrayIdx]) { // The remove at swap from the TArrayCollectionArray is not shrinking the array which is // necessary for the algorithm to work. Array could potentially be shrinked just after. MArrays[ArrayIdx]->RemoveAtSwap(RemovedIndex); } } })
196   Объявляет — bool bCanRemoveIndices = false;
199   Цикл — for (int32 ArrayIdx = 0; ArrayIdx < MArrays.Num(); ++ArrayIdx)
201     Если (MArrays[ArrayIdx])
203       Вызывает MArrays[ArrayIdx]->Shrink()
204       Записывает в bCanRemoveIndices значение true
208   Если (bCanRemoveIndices)
210     Обновляет MSize операцией -= с Indices.Num()
```

<a id="sym-1417441"></a>

## Chaos::TArrayCollection::MoveToOtherArrayCollection::__anonf1b11fe70102

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollection.h, строка 182 · function

```
Chaos::TArrayCollection::MoveToOtherArrayCollection::__anonf1b11fe70102(const int32 RemovedIndex)
```

Лямбда AST · строки 182–194

```
181 Захват лямбды — [this]
184 Цикл — for (int32 ArrayIdx = 0; ArrayIdx < MArrays.Num(); ++ArrayIdx)
186   Если (MArrays[ArrayIdx])
190     Вызывает MArrays[ArrayIdx]->RemoveAtSwap(RemovedIndex)
```

<a id="sym-1417442"></a>

## Chaos::RemoveAtSwapLambda

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 19 · function

```
void Chaos::RemoveAtSwapLambda(const int32 ArraySize,const TArrayView<int32> & Indices,const RemoveIndexFunc & RemoveFunc)
```

AST · строки 19–74

```
21 Если (Indices.IsEmpty() || (Indices.Num() > ArraySize))
23   Завершает вызов без значения
25 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
26   Объявляет — TBitArray<> ValidIndices;
27   Вызывает ValidIndices.Init(false,ArraySize)
28   Перебор — for (int32 RemovedIndex : Indices)
30     Если ((RemovedIndex < ArraySize) && (RemovedIndex >= 0))
33       Вызывает check(!ValidIndices[RemovedIndex])
34       Записывает в ValidIndices[RemovedIndex] значение true
40 Объявляет — TArray<int32> IndexMapping;
41 Вызывает IndexMapping.Init(INDEX_NONE, 2 * Indices.Num())
44 Объявляет — const int32 ForwardOffset = ArraySize - Indices.Num();
45 Объявляет — const int32 ReverseOffset = ForwardOffset - Indices.Num();
49 Объявляет — int32 EndIndex = ArraySize - 1;
50 Перебор — for (int32 RemovedIndex : Indices)
52   Если ((RemovedIndex < ArraySize) && (RemovedIndex >= 0) && IndexMapping.IsValidIndex(EndIndex - ReverseOffset))
54     Объявляет — const int32 ForwardMapping = (RemovedIndex < ForwardOffset) ? RemovedIndex : IndexMapping[RemovedIndex - ForwardOffset];
55     Объявляет — const int32 ReverseMapping = IndexMapping[EndIndex - ReverseOffset];
57     Объявляет — const int32 ForwardIndex = (ForwardMapping != INDEX_NONE) ? ForwardMapping : RemovedIndex;
58     Объявляет — const int32 ReverseIndex = (ReverseMapping != INDEX_NONE) ? ReverseMapping : EndIndex;
60     Если (ReverseIndex >= ForwardOffset)
62       Записывает в IndexMapping[ReverseIndex - ForwardOffset] значение ForwardIndex
66     Если (ForwardIndex >= ForwardOffset)
68       Записывает в IndexMapping[ForwardIndex - ReverseOffset] значение ReverseIndex
70     Вызывает RemoveFunc(ForwardIndex)
71     Операция — --EndIndex
```

<a id="sym-1417443"></a>

## Chaos::TArrayCollectionArray::TArrayCollectionArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 91 · function

```
Chaos::TArrayCollectionArray::TArrayCollectionArray()
```

AST · строки 91–92

```
92 Инициализирует — : TArray<T>()
92 Пустое тело функции.
```

<a id="sym-1417444"></a>

## Chaos::TArrayCollectionArray::TArrayCollectionArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 93 · prototype

```
Chaos::TArrayCollectionArray::TArrayCollectionArray(const TArrayCollectionArray<T> & Other)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417445"></a>

## Chaos::TArrayCollectionArray::TArrayCollectionArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 94 · function

```
Chaos::TArrayCollectionArray::TArrayCollectionArray(TArrayCollectionArray<T> && Other)
```

AST · строки 94–95

```
95 Инициализирует — : TArray<T>(MoveTemp(Other))
95 Пустое тело функции.
```

<a id="sym-1417446"></a>

## Chaos::TArrayCollectionArray::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 96 · function

```
TArrayCollectionArray & Chaos::TArrayCollectionArray::operator =(TArrayCollectionArray<T> && Other)
```

Границы Ctags · строки 96–100

```
98 Вызывает TArray<T>::operator=(MoveTemp(Other))
99 Возвращает *this
```

<a id="sym-1417447"></a>

## Chaos::TArrayCollectionArray::TArrayCollectionArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 102 · function

```
Chaos::TArrayCollectionArray::TArrayCollectionArray(TArray<T> && Other)
```

AST · строки 102–105

```
103 Инициализирует — : TArray<T>(MoveTemp(Other))
104 Пустое тело функции.
```

<a id="sym-1417448"></a>

## Chaos::TArrayCollectionArray::~TArrayCollectionArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 107 · prototype

```
Chaos::TArrayCollectionArray::~TArrayCollectionArray()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417449"></a>

## Chaos::TArrayCollectionArray::Fill

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 109 · function

```
void Chaos::TArrayCollectionArray::Fill(const T & Value)
```

AST · строки 109–115

```
111 Цикл — for (int32 Idx = 0; Idx < TArray<T>::Num(); ++Idx)
113   Записывает в TArray<T>::operator[](Idx) значение Value
```

<a id="sym-1417450"></a>

## Chaos::TArrayCollectionArray::Clone

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 117 · function

```
TArrayCollectionArray<T> Chaos::TArrayCollectionArray::Clone()
```

AST · строки 117–122

```
119 Объявляет — TArrayCollectionArray<T> NewArray;
120 Записывает в static_cast<TArray<T>>(NewArray) значение static_cast<TArray<T>>(*this)
121 Возвращает NewArray
```

<a id="sym-1417451"></a>

## Chaos::TArrayCollectionArray::ApplyShrinkPolicy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 125 · function

```
void Chaos::TArrayCollectionArray::ApplyShrinkPolicy(const float MaxSlackFraction,const int32 MinSlack)
```

AST · строки 125–140

```
128 Объявляет — const int32 Slack = Max() - Num();
129 Если (Slack <= MinSlack)
131   Завершает вызов без значения
135 Объявляет — const int32 MaxSlack = FMath::Max(MinSlack, FMath::FloorToInt(MaxSlackFraction * float(Num())));
136 Если (Slack > MaxSlack)
138   Вызывает Shrink()
```

<a id="sym-1417452"></a>

## Chaos::TArrayCollectionArray::Resize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 142 · function

```
void Chaos::TArrayCollectionArray::Resize(const int Num)
```

Передаёт управление SetNum с аргументами Num, AllowShrinkOnRemove. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает SetNum(Num, AllowShrinkOnRemove)
```

<a id="sym-1417453"></a>

## Chaos::TArrayCollectionArray::RemoveAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 147 · function

```
void Chaos::TArrayCollectionArray::RemoveAt(const int Idx,const int Count)
```

AST · строки 147–150

```
149 Вызывает TArray<T>::RemoveAt(Idx, Count, AllowShrinkOnRemove)
```

<a id="sym-1417454"></a>

## Chaos::TArrayCollectionArray::RemoveAtSwap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 152 · function

```
void Chaos::TArrayCollectionArray::RemoveAtSwap(const int Idx)
```

AST · строки 152–155

```
154 Вызывает TArray<T>::RemoveAtSwap(Idx, 1, AllowShrinkOnRemove)
```

<a id="sym-1417455"></a>

## Chaos::TArrayCollectionArray::RemoveAtSwap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 158 · function

```
void Chaos::TArrayCollectionArray::RemoveAtSwap(const TArrayView<int32> & Indices)
```

AST · строки 158–169

```
160 Вызывает RemoveAtSwapLambda(Num(), Indices, [this](const int32 RemovedIndex) { TArray<T>::RemoveAtSwap(RemovedIndex, 1, EAllowShrinking::No); })
165 Если (AllowShrinkOnRemove == EAllowShrinking::Yes)
167   Вызывает TArray<T>::Shrink()
```

<a id="sym-1417456"></a>

## Chaos::TArrayCollectionArray::RemoveAtSwap::__anone94064260102

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 161 · function

```
Chaos::TArrayCollectionArray::RemoveAtSwap::__anone94064260102(const int32 RemovedIndex)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Вызывает TArray<T>::RemoveAtSwap(RemovedIndex, 1, EAllowShrinking::No)
```

<a id="sym-1417457"></a>

## Chaos::TArrayCollectionArray::Shrink

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 172 · function

```
void Chaos::TArrayCollectionArray::Shrink()
```

AST · строки 172–175

```
174 Вызывает TArray<T>::Shrink()
```

<a id="sym-1417458"></a>

## Chaos::TArrayCollectionArray::MoveToOtherArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 178 · function

```
void Chaos::TArrayCollectionArray::MoveToOtherArray(const int Idx,TArrayCollectionArrayBase & Other)
```

AST · строки 178–184

```
181 Объявляет — auto& OtherTArray = static_cast<TArrayCollectionArray<T>&>(Other);
182 Вызывает OtherTArray.Emplace(MoveTemp(TArray<T>::operator [](Idx)))
183 Вызывает TArray<T>::RemoveAtSwap(Idx, 1, AllowShrinkOnRemove)
```

<a id="sym-1417459"></a>

## Chaos::TArrayCollectionArray::MoveToOtherArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 187 · function

```
void Chaos::TArrayCollectionArray::MoveToOtherArray(const TArrayView<int32> & Indices,TArrayCollectionArrayBase & Other,const bool bRemoveElements)
```

AST · строки 187–206

```
189 Объявляет — TArrayCollectionArray<T>& OtherTArray = static_cast<TArrayCollectionArray<T>&>(Other);
190 Вызывает OtherTArray.Reserve(OtherTArray.Num() + Indices.Num())
193 Перебор — for(int32 Idx : Indices)
195   Если (TArray<T>::IsValidIndex(Idx))
197     Вызывает OtherTArray.Emplace(MoveTemp(TArray<T>::operator [](Idx)))
202 Если (bRemoveElements)
204   Вызывает RemoveAtSwap(Indices)
```

<a id="sym-1417460"></a>

## Chaos::TArrayCollectionArray::SizeOfElem

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArray.h, строка 208 · function

```
uint64 Chaos::TArrayCollectionArray::SizeOfElem() const
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает sizeof(T)
```

<a id="sym-1417461"></a>

## Chaos::TArrayCollectionArrayBase::ApplyShrinkPolicy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 12 · prototype

```
void Chaos::TArrayCollectionArrayBase::ApplyShrinkPolicy(const float MaxSlackFraction,const int32 MinSlack)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417462"></a>

## Chaos::TArrayCollectionArrayBase::Resize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 13 · prototype

```
void Chaos::TArrayCollectionArrayBase::Resize(const int Num)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417463"></a>

## Chaos::TArrayCollectionArrayBase::RemoveAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 14 · prototype

```
void Chaos::TArrayCollectionArrayBase::RemoveAt(const int Idx,const int Count)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417464"></a>

## Chaos::TArrayCollectionArrayBase::RemoveAtSwap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 15 · prototype

```
void Chaos::TArrayCollectionArrayBase::RemoveAtSwap(const int Idx)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417465"></a>

## Chaos::TArrayCollectionArrayBase::RemoveAtSwap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 16 · prototype

```
void Chaos::TArrayCollectionArrayBase::RemoveAtSwap(const TArrayView<int32> & Indices)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417466"></a>

## Chaos::TArrayCollectionArrayBase::SizeOfElem

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 17 · prototype

```
uint64 Chaos::TArrayCollectionArrayBase::SizeOfElem() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417467"></a>

## Chaos::TArrayCollectionArrayBase::MoveToOtherArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 18 · prototype

```
void Chaos::TArrayCollectionArrayBase::MoveToOtherArray(const int Idx,TArrayCollectionArrayBase & Other)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417468"></a>

## Chaos::TArrayCollectionArrayBase::MoveToOtherArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 19 · prototype

```
void Chaos::TArrayCollectionArrayBase::MoveToOtherArray(const TArrayView<int32> & Indices,TArrayCollectionArrayBase & Other,const bool bRemoveElements)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417469"></a>

## Chaos::TArrayCollectionArrayBase::Shrink

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayCollectionArrayBase.h, строка 20 · prototype

```
void Chaos::TArrayCollectionArrayBase::Shrink()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1417470"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 15 · function

```
Chaos::TArrayFaceND::TArrayFaceND(const TUniformGrid<FReal,d> & Grid)
```

AST · строки 15–23

```
17 Вызывает MArray.SetNum(d)
18 Объявляет — const auto& Counts = Grid.Counts();
19 Цикл — for (int32 i = 0; i < d; ++i)
21   Записывает в MArray[i] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(i))
```

<a id="sym-1417471"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 24 · function

```
Chaos::TArrayFaceND::TArrayFaceND(const TVec3<int32> & Counts)
```

AST · строки 24–31

```
26 Вызывает MArray.SetNum(d)
27 Цикл — for (int32 i = 0; i < d; ++i)
29   Записывает в MArray[i] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(i))
```

<a id="sym-1417472"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 32 · prototype

```
Chaos::TArrayFaceND::TArrayFaceND(const TArrayFaceND<T,d> & Other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417473"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 33 · function

```
Chaos::TArrayFaceND::TArrayFaceND(TArrayFaceND<T,d> && Other)
```

AST · строки 33–34

```
34 Инициализирует — : MArray(MoveTemp(Other.MArray))
34 Пустое тело функции.
```

<a id="sym-1417474"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 44 · function

```
Chaos::TArrayFaceND::TArrayFaceND(const TUniformGrid<FReal,3> & Grid)
```

AST · строки 44–51

```
46 Вызывает MArray.SetNum(3)
47 Объявляет — const auto& Counts = Grid.Counts();
48 Записывает в MArray[0] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(0))
49 Записывает в MArray[1] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(1))
50 Записывает в MArray[2] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(2))
```

<a id="sym-1417475"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 52 · function

```
Chaos::TArrayFaceND::TArrayFaceND(const TVec3<int32> & Counts)
```

AST · строки 52–58

```
54 Вызывает MArray.SetNum(3)
55 Записывает в MArray[0] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(0))
56 Записывает в MArray[1] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(1))
57 Записывает в MArray[2] значение TArrayND<T, 3>(Counts + TVec3<int32>::AxisVector(2))
```

<a id="sym-1417476"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 59 · prototype

```
Chaos::TArrayFaceND::TArrayFaceND(const TArrayFaceND<T,3> & Other)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417477"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 60 · function

```
Chaos::TArrayFaceND::TArrayFaceND(TArrayFaceND<T,3> && Other)
```

AST · строки 60–61

```
61 Инициализирует — : MArray(MoveTemp(Other.MArray))
61 Пустое тело функции.
```

<a id="sym-1417478"></a>

## Chaos::TArrayFaceND::Copy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 62 · function

```
TArrayFaceND<T,3> Chaos::TArrayFaceND::Copy()
```

Возвращает результат TArrayFaceND с аргументами MArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TArrayFaceND(MArray)
```

<a id="sym-1417479"></a>

## Chaos::TArrayFaceND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 66 · function

```
T & Chaos::TArrayFaceND::operator ()(const Pair<int32,TVec3<int32>> & Index)
```

Границы Ctags · строки 66–66

```
66 Возвращает MArray[Index.First](Index.Second[0], Index.Second[1], Index.Second[2])
```

<a id="sym-1417480"></a>

## Chaos::TArrayFaceND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 67 · function

```
const T & Chaos::TArrayFaceND::operator ()(const Pair<int32,TVec3<int32>> & Index) const
```

Границы Ctags · строки 67–67

```
67 Возвращает MArray[Index.First](Index.Second[0], Index.Second[1], Index.Second[2])
```

<a id="sym-1417481"></a>

## Chaos::TArrayFaceND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 68 · function

```
T & Chaos::TArrayFaceND::operator ()(const int32 Axis,const int32 & x,const int32 & y,const int32 & z)
```

Границы Ctags · строки 68–68

```
68 Возвращает MArray[Axis](x, y, z)
```

<a id="sym-1417482"></a>

## Chaos::TArrayFaceND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 69 · function

```
const T & Chaos::TArrayFaceND::operator ()(const int32 Axis,const int32 & x,const int32 & y,const int32 & z) const
```

Границы Ctags · строки 69–69

```
69 Возвращает MArray[Axis](x, y, z)
```

<a id="sym-1417483"></a>

## Chaos::TArrayFaceND::Fill

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 70 · function

```
void Chaos::TArrayFaceND::Fill(const T & Scalar)
```

AST · строки 70–75

```
72 Вызывает MArray[0].Fill(Scalar)
73 Вызывает MArray[1].Fill(Scalar)
74 Вызывает MArray[2].Fill(Scalar)
```

<a id="sym-1417484"></a>

## Chaos::TArrayFaceND::GetComponent

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 76 · function

```
const TArrayND<T,3> & Chaos::TArrayFaceND::GetComponent(const int32 Axis) const
```

Возвращает результат индексирования MArray значением Axis. Проверка допустимости индекса внутри оператора [] зависит от типа MArray.

Границы Ctags · строки 76–76

```
76 Возвращает MArray[Axis]
```

<a id="sym-1417485"></a>

## Chaos::TArrayFaceND::GetComponent

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 77 · function

```
TArrayND<T,3> & Chaos::TArrayFaceND::GetComponent(const int32 Axis)
```

Возвращает результат индексирования MArray значением Axis. Проверка допустимости индекса внутри оператора [] зависит от типа MArray.

Границы Ctags · строки 77–77

```
77 Возвращает MArray[Axis]
```

<a id="sym-1417486"></a>

## Chaos::TArrayFaceND::TArrayFaceND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayFaceND.h, строка 80 · function

```
Chaos::TArrayFaceND::TArrayFaceND(const TArray<TArrayND<T,3>,TFixedAllocator<3>> & Array)
```

AST · строки 80–86

```
82 Вызывает MArray.SetNum(3)
83 Записывает в MArray[0] значение Array[0].Copy()
84 Записывает в MArray[1] значение Array[1].Copy()
85 Записывает в MArray[2] значение Array[2].Copy()
```

<a id="sym-1417487"></a>

## Chaos::TryBulkSerializeArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 17 · function

```
void Chaos::TryBulkSerializeArrayNDBase(FArchive & Ar,TArray<T> & Array)
```

AST · строки 17–20

```
19 Операция — Ar << Array
```

<a id="sym-1417488"></a>

## Chaos::TryBulkSerializeArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 22 · function

```
void Chaos::TryBulkSerializeArrayNDBase(FArchive & Ar,TArray<float> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1417489"></a>

## Chaos::TryBulkSerializeArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 27 · function

```
void Chaos::TryBulkSerializeArrayNDBase(FArchive & Ar,TArray<TVec3<FRealSingle>> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1417490"></a>

## Chaos::ConvertDoubleToFloat

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 32 · function

```
float Chaos::ConvertDoubleToFloat(double DoubleValue)
```

AST · строки 32–35

```
34 Возвращает (float)DoubleValue
```

<a id="sym-1417491"></a>

## Chaos::ConvertDoubleToFloat

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 37 · function

```
TVec3<float> Chaos::ConvertDoubleToFloat(TVec3<double> DoubleValue)
```

AST · строки 37–40

```
39 Возвращает TVec3<float>((float)DoubleValue.X, (float)DoubleValue.Y, (float)DoubleValue.Z)
```

<a id="sym-1417492"></a>

## Chaos::ConvertFloatToDouble

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 42 · function

```
double Chaos::ConvertFloatToDouble(float FloatValue)
```

AST · строки 42–45

```
44 Возвращает (double)FloatValue
```

<a id="sym-1417493"></a>

## Chaos::ConvertFloatToDouble

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 47 · function

```
TVec3<double> Chaos::ConvertFloatToDouble(TVec3<float> FloatValue)
```

AST · строки 47–50

```
49 Возвращает TVec3<double>((double)FloatValue.X, (double)FloatValue.Y, (double)FloatValue.Z)
```

<a id="sym-1417494"></a>

## Chaos::TryBulkSerializeArrayNDBaseForDoubles

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 54 · function

```
void Chaos::TryBulkSerializeArrayNDBaseForDoubles(FArchive & Ar,TArray<DOUBLE_T> & DoubleTypedArray)
```

AST · строки 54–76

```
56 Объявляет — TArray<FLOAT_T> FloatTypedArray;
57 Если (Ar.IsSaving())
59   Вызывает FloatTypedArray.SetNumUninitialized(DoubleTypedArray.Num())
60   Цикл — for (int i = 0; i < DoubleTypedArray.Num(); ++i)
62     Записывает в FloatTypedArray[i] значение ConvertDoubleToFloat(DoubleTypedArray[i])
66 Вызывает TryBulkSerializeArrayNDBase(Ar, FloatTypedArray)
68 Если (Ar.IsLoading())
70   Вызывает DoubleTypedArray.SetNumUninitialized(FloatTypedArray.Num())
71   Цикл — for (int i = 0; i < FloatTypedArray.Num(); ++i)
73     Записывает в DoubleTypedArray[i] значение ConvertFloatToDouble(FloatTypedArray[i])
```

<a id="sym-1417495"></a>

## Chaos::TryBulkSerializeArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 79 · function

```
void Chaos::TryBulkSerializeArrayNDBase(FArchive & Ar,TArray<double> & Array)
```

AST · строки 79–82

```
81 Вызывает TryBulkSerializeArrayNDBaseForDoubles<double, float>(Ar, Array)
```

<a id="sym-1417496"></a>

## Chaos::TryBulkSerializeArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 85 · function

```
void Chaos::TryBulkSerializeArrayNDBase(FArchive & Ar,TArray<TVec3<FRealDouble>> & Array)
```

AST · строки 85–88

```
87 Вызывает TryBulkSerializeArrayNDBaseForDoubles<TVec3<FRealDouble>, TVec3<FRealSingle>>(Ar, Array)
```

<a id="sym-1417497"></a>

## Chaos::TArrayNDBase::TArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 95 · function

```
Chaos::TArrayNDBase::TArrayNDBase()
```

AST · строки 95–95

```
95 Записывает в MCounts значение TVec3<int32>(0)
```

<a id="sym-1417498"></a>

## Chaos::TArrayNDBase::TArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 97 · function

```
Chaos::TArrayNDBase::TArrayNDBase(const TVector<int32,d> & Counts,const TArray<T> & Array)
```

Границы Ctags · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1417499"></a>

## Chaos::TArrayNDBase::TArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 99 · prototype

```
Chaos::TArrayNDBase::TArrayNDBase(const TArrayNDBase<T_DERIVED,T,d> & Other)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417500"></a>

## Chaos::TArrayNDBase::TArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 100 · function

```
Chaos::TArrayNDBase::TArrayNDBase(TArrayNDBase<T_DERIVED,T,d> && Other)
```

Границы Ctags · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-1417501"></a>

## Chaos::TArrayNDBase::TArrayNDBase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 103 · function

```
Chaos::TArrayNDBase::TArrayNDBase(std::istream & Stream)
```

Границы Ctags · строки 103–108

```
106 Вызывает MArray.SetNum(MCounts[0] * MCounts[1] * MCounts[2])
107 Вызывает Stream.read(reinterpret_cast<char*>(MArray.GetData()), sizeof(T) * MArray.Num())
```

<a id="sym-1417502"></a>

## Chaos::TArrayNDBase::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 109 · function

```
void Chaos::TArrayNDBase::Write(std::ostream & Stream) const
```

AST · строки 109–113

```
111 Вызывает MCounts.Write(Stream)
112 Вызывает Stream.write(reinterpret_cast<const char*>(MArray.GetData()), sizeof(T) * MArray.Num())
```

<a id="sym-1417503"></a>

## Chaos::TArrayNDBase::Serialize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 115 · function

```
void Chaos::TArrayNDBase::Serialize(FArchive & Ar)
```

AST · строки 115–128

```
117 Вызывает Ar.UsingCustomVersion(FDestructionObjectVersion::GUID)
118 Операция — Ar << MCounts
120 Если (Ar.CustomVer(FDestructionObjectVersion::GUID) < FDestructionObjectVersion::BulkSerializeArrays)
122   Операция — Ar << MArray
124 Иначе
126   Вызывает TryBulkSerializeArrayNDBase(Ar, MArray)
```

<a id="sym-1417504"></a>

## Chaos::TArrayNDBase::Serialize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 130 · function

```
void Chaos::TArrayNDBase::Serialize(FChaosArchive & Ar)
```

AST · строки 130–134

```
132 Операция — Ar << MCounts
133 Операция — Ar << MArray
```

<a id="sym-1417505"></a>

## Chaos::TArrayNDBase::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 136 · function

```
TArrayNDBase<T_DERIVED,T,d> & Chaos::TArrayNDBase::operator =(const TArrayNDBase<T_DERIVED,T,d> & Other)
```

Границы Ctags · строки 136–141

```
138 Записывает в MCounts значение Other.MCounts
139 Записывает в MArray значение Other.MArray
140 Возвращает *this
```

<a id="sym-1417506"></a>

## Chaos::TArrayNDBase::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 143 · function

```
TArrayNDBase<T_DERIVED,T,d> & Chaos::TArrayNDBase::operator =(TArrayNDBase<T_DERIVED,T,d> && Other)
```

Границы Ctags · строки 143–148

```
145 Записывает в MCounts значение Other.MCounts
146 Записывает в MArray значение MoveTemp(Other.MArray)
147 Возвращает *this
```

<a id="sym-1417507"></a>

## Chaos::TArrayNDBase::Copy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 149 · function

```
T_DERIVED Chaos::TArrayNDBase::Copy() const
```

Возвращает результат T_DERIVED с аргументами MCounts, MArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает T_DERIVED(MCounts, MArray)
```

<a id="sym-1417508"></a>

## Chaos::TArrayNDBase::Copy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 150 · function

```
void Chaos::TArrayNDBase::Copy(const TArrayNDBase<T_DERIVED,T,d> & Source)
```

AST · строки 150–150

```
150 Записывает в MCounts значение Source.MCounts
150 Записывает в MArray значение Source.MArray
```

<a id="sym-1417509"></a>

## Chaos::TArrayNDBase::Fill

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 151 · function

```
void Chaos::TArrayNDBase::Fill(const T & Value)
```

AST · строки 151–157

```
153 Перебор — for (auto& Elem : MArray)
155   Записывает в Elem значение Value
```

<a id="sym-1417510"></a>

## Chaos::TArrayNDBase::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 158 · function

```
const T & Chaos::TArrayNDBase::operator [](const int32 i) const
```

Возвращает результат индексирования MArray значением i. Проверка допустимости индекса внутри оператора [] зависит от типа MArray.

Границы Ctags · строки 158–158

```
158 Возвращает MArray[i]
```

<a id="sym-1417511"></a>

## Chaos::TArrayNDBase::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 159 · function

```
T & Chaos::TArrayNDBase::operator [](const int32 i)
```

Возвращает результат индексирования MArray значением i. Проверка допустимости индекса внутри оператора [] зависит от типа MArray.

Границы Ctags · строки 159–159

```
159 Возвращает MArray[i]
```

<a id="sym-1417512"></a>

## Chaos::TArrayNDBase::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 161 · function

```
int32 Chaos::TArrayNDBase::Num() const
```

Возвращает результат MArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает MArray.Num()
```

<a id="sym-1417513"></a>

## Chaos::TArrayNDBase::Counts

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 162 · function

```
TVector<int32,d> Chaos::TArrayNDBase::Counts() const
```

AST · строки 162–162

```
162 Возвращает MCounts
```

<a id="sym-1417514"></a>

## Chaos::TArrayNDBase::Reset

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 164 · function

```
void Chaos::TArrayNDBase::Reset()
```

AST · строки 164–168

```
166 Записывает в MCounts значение TVector<int32, d>(0)
167 Вызывает MArray.Reset()
```

<a id="sym-1417515"></a>

## Chaos::TArrayNDBase::GetData

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 170 · function

```
T * Chaos::TArrayNDBase::GetData()
```

Возвращает результат MArray.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает MArray.GetData()
```

<a id="sym-1417516"></a>

## Chaos::TArrayNDBase::GetData

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 171 · function

```
const T * Chaos::TArrayNDBase::GetData() const
```

Возвращает результат MArray.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает MArray.GetData()
```

<a id="sym-1417517"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 179 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TArrayNDBase<Derived,T,d> & ValueIn)
```

Границы Ctags · строки 179–183

```
181 Вызывает ValueIn.Serialize(Ar)
182 Возвращает Ar
```

<a id="sym-1417518"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 186 · function

```
FArchive & Chaos::operator <<(FChaosArchive & Ar,TArrayNDBase<Derived,T,d> & ValueIn)
```

Границы Ctags · строки 186–190

```
188 Вызывает ValueIn.Serialize(Ar)
189 Возвращает Ar
```

<a id="sym-1417519"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 200 · function

```
Chaos::TArrayND::TArrayND(const TVector<int32,d> & Counts)
```

AST · строки 200–200

```
200 Вызывает MArray.SetNum(Counts.Product())
```

<a id="sym-1417520"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 201 · function

```
Chaos::TArrayND::TArrayND(const TVector<int32,d> & Counts,const TArray<T> & Array)
```

Границы Ctags · строки 201–202

```
202 Пустое тело функции.
```

<a id="sym-1417521"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 203 · prototype

```
Chaos::TArrayND::TArrayND(const TArrayND<T,d> & Other)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417522"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 204 · function

```
Chaos::TArrayND::TArrayND(TArrayND<T,d> && Other)
```

Границы Ctags · строки 204–205

```
205 Пустое тело функции.
```

<a id="sym-1417523"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 207 · function

```
Chaos::TArrayND::TArrayND(std::istream & Stream)
```

Границы Ctags · строки 207–208

```
208 Пустое тело функции.
```

<a id="sym-1417524"></a>

## Chaos::TArrayND::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 210 · function

```
TArrayND<T,d> & Chaos::TArrayND::operator =(const TArrayND<T,d> & Other)
```

Границы Ctags · строки 210–214

```
212 Вызывает Base::operator=(Other)
213 Возвращает *this
```

<a id="sym-1417525"></a>

## Chaos::TArrayND::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 215 · function

```
TArrayND<T,d> & Chaos::TArrayND::operator =(TArrayND<T,d> && Other)
```

Границы Ctags · строки 215–219

```
217 Вызывает Base::operator=(MoveTemp(Other))
218 Возвращает *this
```

<a id="sym-1417526"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 220 · function

```
T & Chaos::TArrayND::operator ()(const TVector<int32,d> & Index)
```

Границы Ctags · строки 220–230

```
222 Объявляет — int32 SingleIndex = 0;
223 Объявляет — int32 count = 1;
224 Цикл — for (int32 i = d - 1; i >= 0; ++i)
226   Обновляет SingleIndex операцией += с count * Index[i]
227   Обновляет count операцией *= с MCounts[i]
229 Возвращает MArray[SingleIndex]
```

<a id="sym-1417527"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 242 · function

```
Chaos::TArrayND::TArrayND()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-1417528"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 247 · function

```
Chaos::TArrayND::TArrayND(const TUniformGrid<U,3> & Grid,bool NodeValues=false)
```

Передаёт управление SetCounts с аргументами Grid, NodeValues. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает SetCounts(Grid, NodeValues)
```

<a id="sym-1417529"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 251 · function

```
Chaos::TArrayND::TArrayND(const TVec3<int32> & Counts)
```

Передаёт управление SetCounts с аргументами Counts. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает SetCounts(Counts)
```

<a id="sym-1417530"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 255 · function

```
Chaos::TArrayND::TArrayND(const TVec3<int32> & Counts,const TArray<T> & Array)
```

Границы Ctags · строки 255–256

```
256 Вызывает check(Counts.Product() == Array.Num())
```

<a id="sym-1417531"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 257 · prototype

```
Chaos::TArrayND::TArrayND(const TArrayND<T,3> & Other)
```

Явное объявление · строки 257–257

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417532"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 258 · function

```
Chaos::TArrayND::TArrayND(TArrayND<T,3> && Other)
```

Границы Ctags · строки 258–259

```
259 Пустое тело функции.
```

<a id="sym-1417533"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 261 · function

```
Chaos::TArrayND::TArrayND(std::istream & Stream)
```

Границы Ctags · строки 261–262

```
262 Пустое тело функции.
```

<a id="sym-1417534"></a>

## Chaos::TArrayND::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 264 · function

```
TArrayND<T,3> & Chaos::TArrayND::operator =(const TArrayND<T,3> & Other)
```

Границы Ctags · строки 264–268

```
266 Вызывает Base::operator=(Other)
267 Возвращает *this
```

<a id="sym-1417535"></a>

## Chaos::TArrayND::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 269 · function

```
TArrayND<T,3> & Chaos::TArrayND::operator =(TArrayND<T,3> && Other)
```

Границы Ctags · строки 269–273

```
271 Вызывает Base::operator=(MoveTemp(Other))
272 Возвращает *this
```

<a id="sym-1417536"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 274 · function

```
T & Chaos::TArrayND::operator ()(const TVec3<int32> & Index)
```

Границы Ctags · строки 274–274

```
274 Возвращает (*this)(Index[0], Index[1], Index[2])
```

<a id="sym-1417537"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 275 · function

```
const T & Chaos::TArrayND::operator ()(const TVec3<int32> & Index) const
```

Границы Ctags · строки 275–275

```
275 Возвращает (*this)(Index[0], Index[1], Index[2])
```

<a id="sym-1417538"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 276 · function

```
T & Chaos::TArrayND::operator ()(const int32 & x,const int32 & y,const int32 & z)
```

Границы Ctags · строки 276–279

```
278 Возвращает MArray[(x * MCounts[1] + y) * MCounts[2] + z]
```

<a id="sym-1417539"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 280 · function

```
const T & Chaos::TArrayND::operator ()(const int32 & x,const int32 & y,const int32 & z) const
```

Границы Ctags · строки 280–283

```
282 Возвращает MArray[(x * MCounts[1] + y) * MCounts[2] + z]
```

<a id="sym-1417540"></a>

## Chaos::TArrayND::SetCounts

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 285 · function

```
void Chaos::TArrayND::SetCounts(const TVector<int32,3> & Counts)
```

AST · строки 285–289

```
287 Записывает в MCounts значение Counts
288 Вызывает MArray.SetNum(MCounts[0] * MCounts[1] * MCounts[2])
```

<a id="sym-1417541"></a>

## Chaos::TArrayND::SetCounts

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 292 · function

```
void Chaos::TArrayND::SetCounts(const TUniformGrid<U,3> & Grid,bool NodeValues=false)
```

AST · строки 292–296

```
294 Записывает в MCounts значение NodeValues ? Grid.NodeCounts() : Grid.Counts()
295 Вызывает MArray.SetNum(MCounts[0] * MCounts[1] * MCounts[2])
```

<a id="sym-1417542"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 310 · function

```
Chaos::TArrayND::TArrayND()
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1417543"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 311 · function

```
Chaos::TArrayND::TArrayND(const TUniformGrid<float,3> & grid)
```

AST · строки 311–315

```
313 Записывает в MCounts значение grid.Counts()
314 Вызывает MArray.SetNum(MCounts[0] * MCounts[1] * MCounts[2])
```

<a id="sym-1417544"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 316 · function

```
Chaos::TArrayND::TArrayND(const Vector<int32,3> & Counts)
```

AST · строки 316–320

```
318 Записывает в MCounts значение Counts
319 Вызывает MArray.SetNum(MCounts[0] * MCounts[1] * MCounts[2])
```

<a id="sym-1417545"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 321 · function

```
Chaos::TArrayND::TArrayND(const Vector<int32,3> & Counts,const TArray<char> & Array)
```

Границы Ctags · строки 321–322

```
322 Пустое тело функции.
```

<a id="sym-1417546"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 323 · prototype

```
Chaos::TArrayND::TArrayND(const TArrayND<T,3> & Other)
```

Явное объявление · строки 323–323

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417547"></a>

## Chaos::TArrayND::TArrayND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 324 · function

```
Chaos::TArrayND::TArrayND(TArrayND<T,3> && Other)
```

Границы Ctags · строки 324–325

```
325 Пустое тело функции.
```

<a id="sym-1417548"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 326 · function

```
char & Chaos::TArrayND::operator ()(const Vector<int32,3> & Index)
```

Границы Ctags · строки 326–326

```
326 Возвращает (*this)(Index[0], Index[1], Index[2])
```

<a id="sym-1417549"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 327 · function

```
const T & Chaos::TArrayND::operator ()(const Vector<int32,3> & Index) const
```

Границы Ctags · строки 327–327

```
327 Возвращает (*this)(Index[0], Index[1], Index[2])
```

<a id="sym-1417550"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 328 · function

```
char & Chaos::TArrayND::operator ()(const int32 & x,const int32 & y,const int32 & z)
```

Границы Ctags · строки 328–331

```
330 Возвращает MArray[(x * MCounts[1] + y) * MCounts[2] + z]
```

<a id="sym-1417551"></a>

## Chaos::TArrayND::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ArrayND.h, строка 332 · function

```
const T & Chaos::TArrayND::operator ()(const int32 & x,const int32 & y,const int32 & z) const
```

Границы Ctags · строки 332–335

```
334 Возвращает MArray[(x * MCounts[1] + y) * MCounts[2] + z]
```

<a id="sym-1417552"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ChaosCoreLogUtil.h, строка 11 · prototype

```
FString Chaos::ToString(const FRotation3 & V)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417288)

<a id="sym-1417553"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ChaosCoreLogUtil.h, строка 12 · prototype

```
FString Chaos::ToString(const FRotation3f & V)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417289)

<a id="sym-1417554"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ChaosCoreLogUtil.h, строка 13 · prototype

```
FString Chaos::ToString(const FVec3 & V)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417290)

<a id="sym-1417555"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ChaosCoreLogUtil.h, строка 14 · prototype

```
FString Chaos::ToString(const FVec3f & V)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417291)

<a id="sym-1417556"></a>

## Chaos::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ChaosCoreLogUtil.h, строка 15 · prototype

```
FString Chaos::ToString(const TBitArray<> & BitArray)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417292)

<a id="sym-1417557"></a>

## Chaos::GetChaosVersionStringInner

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Core.h, строка 57 · function

```
FString Chaos::GetChaosVersionStringInner()
```

Возвращает результат FString с аргументами ChaosVersionGUID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FString(ChaosVersionGUID)
```

<a id="sym-1417558"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 16 · prototype

```
Chaos::FCoreCapsule::FCoreCapsule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417559"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 17 · prototype

```
Chaos::FCoreCapsule::FCoreCapsule(const FCoreCapsule &)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417560"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 18 · prototype

```
Chaos::FCoreCapsule::FCoreCapsule(FCoreCapsule &&)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417561"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 19 · prototype

```
Chaos::FCoreCapsule::FCoreCapsule(const TSegment<FRealSingle> & InSegment,const FRealSingle InRadius)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417293)

<a id="sym-1417562"></a>

## Chaos::FCoreCapsule::FCoreCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 20 · prototype

```
Chaos::FCoreCapsule::FCoreCapsule(const FVec3f & X1,const FVec3f & X2,const FRealSingle InRadius)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417294)

<a id="sym-1417563"></a>

## Chaos::FCoreCapsule::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 22 · prototype

```
FCoreCapsule & Chaos::FCoreCapsule::operator =(const FCoreCapsule &)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1417564"></a>

## Chaos::FCoreCapsule::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 23 · prototype

```
FCoreCapsule & Chaos::FCoreCapsule::operator =(FCoreCapsule &&)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1417565"></a>

## Chaos::FCoreCapsule::GetRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 25 · prototype

```
FRealSingle Chaos::FCoreCapsule::GetRadius() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417295)

<a id="sym-1417566"></a>

## Chaos::FCoreCapsule::SetRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 26 · prototype

```
void Chaos::FCoreCapsule::SetRadius(FRealSingle InRadius)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417296)

<a id="sym-1417567"></a>

## Chaos::FCoreCapsule::GetX1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 28 · prototype

```
const FVec3f Chaos::FCoreCapsule::GetX1() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417297)

<a id="sym-1417568"></a>

## Chaos::FCoreCapsule::GetX2

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 29 · prototype

```
const FVec3f Chaos::FCoreCapsule::GetX2() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417298)

<a id="sym-1417569"></a>

## Chaos::FCoreCapsule::GetSegment

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 30 · prototype

```
const TSegment<FRealSingle> & Chaos::FCoreCapsule::GetSegment() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417299)

<a id="sym-1417570"></a>

## Chaos::FCoreCapsule::GetHeight

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 32 · prototype

```
FRealSingle Chaos::FCoreCapsule::GetHeight() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417300)

<a id="sym-1417571"></a>

## Chaos::FCoreCapsule::GetAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 33 · prototype

```
const FVec3f Chaos::FCoreCapsule::GetAxis() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417301)

<a id="sym-1417572"></a>

## Chaos::FCoreCapsule::GetCenter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 34 · prototype

```
FVec3f Chaos::FCoreCapsule::GetCenter() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417302)

<a id="sym-1417573"></a>

## Chaos::FCoreCapsule::BoundingBox

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 36 · prototype

```
const FAABB3 Chaos::FCoreCapsule::BoundingBox() const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417303)

<a id="sym-1417574"></a>

## Chaos::FCoreCapsule::Raycast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreCapsule.h, строка 38 · prototype

```
bool Chaos::FCoreCapsule::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417304)

<a id="sym-1417575"></a>

## Chaos::TCorePlane::MakeScaledSafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 16 · function

```
TCorePlane<T> Chaos::TCorePlane::MakeScaledSafe(const TCorePlane<T> & Plane,const TVec3<T> & Scale)
```

AST · строки 16–68

```
18 Объявляет — const TVec3<T> ScaledX = Plane.MX * Scale;
24 Объявляет — const int32 ZeroX = FMath::IsNearlyZero(Scale.X) ? 1 : 0;
25 Объявляет — const int32 ZeroY = FMath::IsNearlyZero(Scale.Y) ? 1 : 0;
26 Объявляет — const int32 ZeroZ = FMath::IsNearlyZero(Scale.Z) ? 1 : 0;
27 Объявляет — const int32 NumZeros = ZeroX + ZeroY + ZeroZ;
28 Объявляет — TVec3<T> ScaledN;
29 Если (NumZeros == 0)
32   Записывает в ScaledN значение TVec3<T>(Plane.MNormal.X / Scale.X, Plane.MNormal.Y / Scale.Y, Plane.MNormal.Z / Scale.Z)
34 Иначе
34   Если (NumZeros == 1)
37     Записывает в ScaledN значение TVec3<T>( (ZeroX) ? 1.0f : 0.0f, (ZeroY) ? 1.0f : 0.0f, (ZeroZ) ? 1.0f : 0.0f)
42   Иначе
42     Если (NumZeros == 2)
45       Записывает в ScaledN значение TVec3<T>( (ZeroX) ? Plane.MNormal.X : 0.0f, (ZeroY) ? Plane.MNormal.Y : 0.0f, (ZeroZ) ? Plane.MNormal.Z : 0.0f)
50     Иначе
53       Записывает в ScaledN значение Plane.MNormal
57 Объявляет — const T ScaleN2 = ScaledN.SizeSquared();
58 Если (ScaleN2 > UE_SMALL_NUMBER)
60   Записывает в ScaledN значение ScaledN * FMath::InvSqrt(ScaleN2)
62 Иначе
64   Записывает в ScaledN значение Plane.MNormal
67 Возвращает TCorePlane<T>(ScaledX, ScaledN)
```

<a id="sym-1417576"></a>

## Chaos::TCorePlane::MakeScaledUnsafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 72 · function

```
TCorePlane<T> Chaos::TCorePlane::MakeScaledUnsafe(const TCorePlane<U> & Plane,const TVec3<T> & Scale,const TVec3<T> & InvScale)
```

AST · строки 72–89

```
74 Объявляет — const TVec3<T> ScaledX = TVec3<T>(Plane.X()) * Scale;
75 Объявляет — TVec3<T> ScaledN = TVec3<T>(Plane.Normal()) * InvScale;
78 Объявляет — const T ScaleN2 = ScaledN.SizeSquared();
79 Если (ScaleN2 > UE_SMALL_NUMBER)
81   Записывает в ScaledN значение ScaledN * FMath::InvSqrt(ScaleN2)
83 Иначе
85   Записывает в ScaledN значение TVec3<T>(Plane.Normal())
88 Возвращает TCorePlane<T>(ScaledX, ScaledN)
```

<a id="sym-1417577"></a>

## Chaos::TCorePlane::MakeScaledUnsafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 92 · function

```
void Chaos::TCorePlane::MakeScaledUnsafe(const TVec3<U> & PlaneN,const TVec3<U> & PlaneX,const TVec3<T> & Scale,const TVec3<T> & InvScale,TVec3<T> & OutN,TVec3<T> & OutX)
```

AST · строки 92–110

```
94 Объявляет — const TVec3<T> ScaledX = TVec3<T>(PlaneX * Scale);
95 Объявляет — TVec3<T> ScaledN = TVec3<T>(PlaneN * InvScale);
98 Объявляет — const T ScaleN2 = ScaledN.SizeSquared();
99 Если (ScaleN2 > UE_SMALL_NUMBER)
101   Записывает в ScaledN значение ScaledN * FMath::InvSqrt(ScaleN2)
103 Иначе
105   Записывает в ScaledN значение TVec3<T>(PlaneN)
108 Записывает в OutN значение ScaledN
109 Записывает в OutX значение ScaledX
```

<a id="sym-1417578"></a>

## Chaos::TCorePlane::MakeFrom

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 114 · function

```
TCorePlane<T> Chaos::TCorePlane::MakeFrom(const TCorePlane<U> & Plane)
```

AST · строки 114–117

```
116 Возвращает TCorePlane<T>(TVec3<T>(Plane.X()), TVec3<T>(Plane.Normal()))
```

<a id="sym-1417579"></a>

## Chaos::TCorePlane::TCorePlane

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 120 · prototype

```
Chaos::TCorePlane::TCorePlane()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417580"></a>

## Chaos::TCorePlane::TCorePlane

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 121 · function

```
Chaos::TCorePlane::TCorePlane(const TVec3<T> & InX,const TVec3<T> & InNormal)
```

AST · строки 121–126

```
122 Инициализирует — : MX(InX) , MNormal(InNormal)
125 Операция — static_assert(d == 3, "Only dimension 3 is supported");
```

<a id="sym-1417581"></a>

## Chaos::TCorePlane::SignedDistance

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 132 · function

```
U Chaos::TCorePlane::SignedDistance(const TVec3<U> & x) const
```

AST · строки 132–135

```
134 Возвращает TVec3<U>::DotProduct(x - TVec3<U>(MX), TVec3<U>(MNormal))
```

<a id="sym-1417582"></a>

## Chaos::TCorePlane::PhiWithNormal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 140 · function

```
FReal Chaos::TCorePlane::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 140–144

```
142 Записывает в Normal значение MNormal
143 Возвращает FVec3::DotProduct(x - (FVec3)MX, (FVec3)MNormal)
```

<a id="sym-1417583"></a>

## Chaos::TCorePlane::FindClosestPoint

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 146 · function

```
FVec3 Chaos::TCorePlane::FindClosestPoint(const FVec3 & x,const FReal Thickness=(FReal)0) const
```

AST · строки 146–150

```
148 Объявляет — auto Dist = FVec3::DotProduct(x - (FVec3)MX, (FVec3)MNormal) - Thickness;
149 Возвращает x - FVec3(Dist * MNormal)
```

<a id="sym-1417584"></a>

## Chaos::TCorePlane::Raycast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 152 · function

```
bool Chaos::TCorePlane::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

AST · строки 152–197

```
154 Вызывает ensure(FMath::IsNearlyEqual(Dir.SizeSquared(), (FReal)1, (FReal)UE_KINDA_SMALL_NUMBER))
155 Вызывает CHAOS_ENSURE(Length > 0)
156 Записывает в OutFaceIndex значение INDEX_NONE
157 Записывает в OutTime значение 0
160 Записывает в OutPosition значение FVec3(0)
161 Записывает в OutNormal значение FVec3(0)
163 Объявляет — const FReal SignedDist = FVec3::DotProduct(StartPoint - (FVec3)MX, (FVec3)MNormal);
164 Если (FMath::Abs(SignedDist) < Thickness)
171   Возвращает true
174 Объявляет — const FVec3 DirTowardsPlane = SignedDist < 0 ? MNormal : -MNormal;
175 Объявляет — const FReal RayProjectedTowardsPlane = FVec3::DotProduct(Dir, DirTowardsPlane);
176 Объявляет — const FReal Epsilon = 1e-7f;
177 Если (RayProjectedTowardsPlane < Epsilon)
179   Возвращает false
183 Объявляет — const FVec3 TranslatedPlaneX = (FVec3)MX - Thickness * DirTowardsPlane;
184 Объявляет — const FVec3 StartToTranslatedPlaneX = TranslatedPlaneX - StartPoint;
185 Объявляет — const FReal LengthTowardsPlane = FVec3::DotProduct(StartToTranslatedPlaneX, DirTowardsPlane);
186 Объявляет — const FReal LengthAlongRay = LengthTowardsPlane / RayProjectedTowardsPlane;
188 Если (LengthAlongRay > Length)
190   Возвращает false
193 Записывает в OutTime значение LengthAlongRay
194 Записывает в OutPosition значение StartPoint + (LengthAlongRay + Thickness) * Dir
195 Записывает в OutNormal значение -DirTowardsPlane
196 Возвращает true
```

<a id="sym-1417585"></a>

## Chaos::TCorePlane::FindClosestIntersection

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 199 · function

```
Pair<FVec3,bool> Chaos::TCorePlane::FindClosestIntersection(const FVec3 & StartPoint,const FVec3 & EndPoint,const FReal Thickness) const
```

AST · строки 199–223

```
201 Объявляет — FVec3 Direction = EndPoint - StartPoint;
202 Объявляет — FReal Length = Direction.Size();
203 Записывает в Direction значение Direction.GetSafeNormal()
204 Объявляет — FVec3 XPos = (FVec3)MX + (FVec3)MNormal * Thickness;
205 Объявляет — FVec3 XNeg = (FVec3)MX - (FVec3)MNormal * Thickness;
206 Объявляет — FVec3 EffectiveX = ((XNeg - StartPoint).Size() < (XPos - StartPoint).Size()) ? XNeg : XPos;
207 Объявляет — FVec3 PlaneToStart = EffectiveX - StartPoint;
208 Объявляет — FReal Denominator = FVec3::DotProduct(Direction, MNormal);
209 Если (Denominator == 0)
211   Если (FVec3::DotProduct(PlaneToStart, MNormal) == 0)
213     Возвращает MakePair(EndPoint, true)
215   Возвращает MakePair(FVec3(0), false)
217 Объявляет — FReal Root = FVec3::DotProduct(PlaneToStart, MNormal) / Denominator;
218 Если (Root < 0 || Root > Length)
220   Возвращает MakePair(FVec3(0), false)
222 Возвращает MakePair(FVec3(Root * Direction + StartPoint), true)
```

<a id="sym-1417586"></a>

## Chaos::TCorePlane::X

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 225 · function

```
const TVec3<T> & Chaos::TCorePlane::X() const
```

Границы Ctags · строки 225–225

```
225 Возвращает MX
```

<a id="sym-1417587"></a>

## Chaos::TCorePlane::Normal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 226 · function

```
const TVec3<T> & Chaos::TCorePlane::Normal() const
```

Границы Ctags · строки 226–226

```
226 Возвращает MNormal
```

<a id="sym-1417588"></a>

## Chaos::TCorePlane::Normal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 227 · function

```
const TVec3<T> & Chaos::TCorePlane::Normal(const TVec3<T> &) const
```

Границы Ctags · строки 227–227

```
227 Возвращает MNormal
```

<a id="sym-1417589"></a>

## Chaos::TCorePlane::Serialize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 229 · function

```
void Chaos::TCorePlane::Serialize(FArchive & Ar)
```

AST · строки 229–232

```
231 Операция — Ar << MX << MNormal
```

<a id="sym-1417590"></a>

## Chaos::TCorePlane::GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 234 · function

```
uint32 Chaos::TCorePlane::GetTypeHash() const
```

AST · строки 234–237

```
236 Возвращает HashCombine(UE::Math::GetTypeHash(MX), UE::Math::GetTypeHash(MNormal))
```

<a id="sym-1417591"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CorePlane.h, строка 246 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TCorePlane<T> & PlaneConcrete)
```

Границы Ctags · строки 246–250

```
248 Вызывает PlaneConcrete.Serialize(Ar)
249 Возвращает Ar
```

<a id="sym-1417592"></a>

## Chaos::TCoreSegment::TCoreSegment

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 12 · function

```
Chaos::TCoreSegment::TCoreSegment()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1417593"></a>

## Chaos::TCoreSegment::TCoreSegment

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 13 · function

```
Chaos::TCoreSegment::TCoreSegment(const TVec3<T> & X1,const TVec3<T> & X2)
```

AST · строки 13–17

```
14 Инициализирует — : MPoint(X1) , MAxis(X2 - X1) , MLength(MAxis.SafeNormalize())
17 Пустое тело функции.
```

<a id="sym-1417594"></a>

## Chaos::TCoreSegment::TCoreSegment

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 18 · function

```
Chaos::TCoreSegment::TCoreSegment(const TVec3<T> & X1,const TVec3<T> & Axis,const T Length)
```

AST · строки 18–22

```
19 Инициализирует — : MPoint(X1) , MAxis(Axis) , MLength(Length)
22 Пустое тело функции.
```

<a id="sym-1417595"></a>

## Chaos::TCoreSegment::IsConvex

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 24 · function

```
bool Chaos::TCoreSegment::IsConvex() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1417596"></a>

## Chaos::TCoreSegment::GetCenter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 26 · function

```
const TVec3<T> Chaos::TCoreSegment::GetCenter() const
```

AST · строки 26–26

```
26 Возвращает MPoint + (.5f * MLength * MAxis)
```

<a id="sym-1417597"></a>

## Chaos::TCoreSegment::GetX1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 28 · function

```
const TVec3<T> & Chaos::TCoreSegment::GetX1() const
```

Границы Ctags · строки 28–28

```
28 Возвращает MPoint
```

<a id="sym-1417598"></a>

## Chaos::TCoreSegment::GetX2

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 30 · function

```
TVec3<T> Chaos::TCoreSegment::GetX2() const
```

AST · строки 30–30

```
30 Возвращает MPoint + MAxis * MLength
```

<a id="sym-1417599"></a>

## Chaos::TCoreSegment::GetAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 32 · function

```
const TVec3<T> & Chaos::TCoreSegment::GetAxis() const
```

Границы Ctags · строки 32–32

```
32 Возвращает MAxis
```

<a id="sym-1417600"></a>

## Chaos::TCoreSegment::GetLength

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 34 · function

```
T Chaos::TCoreSegment::GetLength() const
```

AST · строки 34–34

```
34 Возвращает MLength
```

<a id="sym-1417601"></a>

## Chaos::TCoreSegment::Support

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 36 · function

```
TVec3<T> Chaos::TCoreSegment::Support(const TVec3<T> & Direction,const T Thickness,int32 & VertexIndex) const
```

AST · строки 36–51

```
38 Объявляет — const T Dot = TVec3<T>::DotProduct(Direction, MAxis);
39 Объявляет — const bool bIsSecond = Dot >= 0;
40 Объявляет — const TVec3<T> FarthestCap = bIsSecond? GetX2() : GetX1();
41 Записывает в VertexIndex значение bIsSecond ? 1 : 0
44 Объявляет — T SizeSqr = Direction.SizeSquared();
45 Если (SizeSqr <= TNumericLimits<T>::Min())
47   Возвращает FarthestCap
49 Объявляет — const TVec3<T> NormalizedDirection = Direction / FMath::Sqrt(SizeSqr);
50 Возвращает FarthestCap + (NormalizedDirection * Thickness)
```

<a id="sym-1417602"></a>

## Chaos::TCoreSegment::SupportCore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 53 · function

```
TVec3<T> Chaos::TCoreSegment::SupportCore(const TVec3<T> & Direction,int32 & VertexIndex) const
```

AST · строки 53–60

```
55 Объявляет — const T Dot = TVec3<T>::DotProduct(Direction, MAxis);
56 Объявляет — const bool bIsSecond = Dot >= 0;
57 Объявляет — const TVec3<T> FarthestCap = bIsSecond ? GetX2() : GetX1();
58 Записывает в VertexIndex значение bIsSecond ? 1 : 0
59 Возвращает FarthestCap
```

<a id="sym-1417603"></a>

## Chaos::TCoreSegment::Serialize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 62 · function

```
void Chaos::TCoreSegment::Serialize(FArchive & Ar)
```

AST · строки 62–69

```
64 Операция — Ar << MPoint << MAxis
66 Объявляет — FRealSingle LengthFloat = (FRealSingle)MLength;
67 Операция — Ar << LengthFloat
68 Записывает в MLength значение (T)LengthFloat
```

<a id="sym-1417604"></a>

## Chaos::TCoreSegment::ToString

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 71 · function

```
FString Chaos::TCoreSegment::ToString() const
```

AST · строки 71–74

```
73 Возвращает FString::Printf(TEXT("Segment: Point: [%f, %f, %f], Axis: [%f, %f, %f], Length: %f"), MPoint.X, MPoint.Y, MPoint.Z, MAxis.X, MAxis.Y, MAxis.Z, MLength)
```

<a id="sym-1417605"></a>

## Chaos::TCoreSegment::BoundingBox

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSegment.h, строка 76 · function

```
TAABB<T,3> Chaos::TCoreSegment::BoundingBox() const
```

AST · строки 76–81

```
78 Объявляет — TAABB<T,3> Box(MPoint,MPoint);
79 Вызывает Box.GrowToInclude(GetX2())
80 Возвращает Box
```

<a id="sym-1417606"></a>

## Chaos::TCoreSphere::TCoreSphere

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 13 · prototype

```
Chaos::TCoreSphere::TCoreSphere()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417607"></a>

## Chaos::TCoreSphere::TCoreSphere

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 14 · prototype

```
Chaos::TCoreSphere::TCoreSphere(const TCoreSphere &)
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417608"></a>

## Chaos::TCoreSphere::TCoreSphere

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 15 · prototype

```
Chaos::TCoreSphere::TCoreSphere(TCoreSphere &&)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417609"></a>

## Chaos::TCoreSphere::TCoreSphere

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 16 · function

```
Chaos::TCoreSphere::TCoreSphere(const TVector<T,d> & InCenter,const T InRadius)
```

AST · строки 16–20

```
17 Инициализирует — : Center(InCenter) , Radius(FRealSingle(InRadius))
19 Пустое тело функции.
```

<a id="sym-1417610"></a>

## Chaos::TCoreSphere::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 22 · prototype

```
TCoreSphere & Chaos::TCoreSphere::operator =(const TCoreSphere &)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1417611"></a>

## Chaos::TCoreSphere::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 23 · prototype

```
TCoreSphere & Chaos::TCoreSphere::operator =(TCoreSphere &&)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1417612"></a>

## Chaos::TCoreSphere::GetRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 25 · function

```
FRealSingle Chaos::TCoreSphere::GetRadius() const
```

AST · строки 25–28

```
27 Возвращает Radius
```

<a id="sym-1417613"></a>

## Chaos::TCoreSphere::SetRadius

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 30 · function

```
void Chaos::TCoreSphere::SetRadius(const FRealSingle InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Radius значение InRadius
```

<a id="sym-1417614"></a>

## Chaos::TCoreSphere::GetCenter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 35 · function

```
const FVec3f & Chaos::TCoreSphere::GetCenter() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Center
```

<a id="sym-1417615"></a>

## Chaos::TCoreSphere::SetCenter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 40 · function

```
void Chaos::TCoreSphere::SetCenter(const FVec3f & InCenter)
```

Выполняет присваивание Center из InCenter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Center значение InCenter
```

<a id="sym-1417616"></a>

## Chaos::TCoreSphere::Raycast

Source/Runtime/Experimental/ChaosCore/Public/Chaos/CoreSphere.h, строка 45 · function

```
bool Chaos::TCoreSphere::Raycast(const TVector<T,d> & StartPoint,const TVector<T,d> & Dir,const T Length,const T Thickness,T & OutTime,TVector<T,d> & OutPosition,TVector<T,d> & OutNormal) const
```

AST · строки 45–48

```
47 Возвращает Raycasts::RaySphere(StartPoint, Dir, Length, Thickness, Center, GetRadius(), OutTime, OutPosition, OutNormal)
```

<a id="sym-1417617"></a>

## Chaos::THandleData::THandleData

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 27 · function

```
Chaos::THandleData::THandleData()
```

AST · строки 27–32

```
28 Инициализирует — : Index(0) , Generation(0)
30 Пустое тело функции.
```

<a id="sym-1417618"></a>

## Chaos::THandleData::THandleData

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 34 · function

```
Chaos::THandleData::THandleData(uint32 InIndex,uint32 InGeneration)
```

AST · строки 34–39

```
35 Инициализирует — : Index(InIndex) , Generation(InGeneration)
37 Пустое тело функции.
```

<a id="sym-1417619"></a>

## Chaos::THandleData::THandleData

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 42 · function

```
Chaos::THandleData::THandleData(uint32 FullHandle)
```

AST · строки 42–47

```
43 Инициализирует — : Index(FullHandle >> GenerationWidth) , Generation(FullHandle)
45 Пустое тело функции.
```

<a id="sym-1417620"></a>

## Chaos::THandleData::IsValid

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 49 · function

```
bool Chaos::THandleData::IsValid() const
```

Результат определяет оператор != для левого операнда Generation и правого операнда 0.

AST · строки 49–53

```
52 Возвращает Generation != 0
```

<a id="sym-1417621"></a>

## Chaos::THandleData::AsUint

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 55 · function

```
uint32 Chaos::THandleData::AsUint() const
```

AST · строки 55–59

```
58 Возвращает Index << GenerationWidth | Generation
```

<a id="sym-1417622"></a>

## Chaos::THandleData::GetIndex

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 61 · function

```
uint32 Chaos::THandleData::GetIndex() const
```

AST · строки 61–64

```
63 Возвращает Index
```

<a id="sym-1417623"></a>

## Chaos::THandleData::FromUint

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 66 · function

```
void Chaos::THandleData::FromUint(uint32 InUint)
```

AST · строки 66–71

```
68 Записывает в Index значение InUint >> GenerationWidth
69 Объявляет — constexpr uint32 GenerationMask = (1 << GenerationWidth) - 1;
70 Записывает в Generation значение InUint & GenerationMask
```

<a id="sym-1417624"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 73 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,THandleData<IndexWidth,GenerationWidth> & InHandle)
```

Границы Ctags · строки 73–83

```
75 Объявляет — uint32 Packed = InHandle.AsUint();
76 Операция — Ar << Packed
77 Если (Ar.IsLoading())
79   Вызывает InHandle.FromUint(Packed)
82 Возвращает Ar
```

<a id="sym-1417625"></a>

## Chaos::THandle::THandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 98 · prototype

```
Chaos::THandle::THandle()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417626"></a>

## Chaos::THandle::THandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 99 · function

```
Chaos::THandle::THandle(uint32 InIndex,uint32 InGeneration)
```

AST · строки 99–103

```
100 Инициализирует — : THandleData<IndexWidth, GenerationWidth>(InIndex, InGeneration)
101 Пустое тело функции.
```

<a id="sym-1417627"></a>

## Chaos::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 105 · function

```
bool Chaos::operator ==(const THandle<ElementType,IndexWidth,GenerationWidth> & A,const THandle<ElementType,IndexWidth,GenerationWidth> & B)
```

AST · строки 105–108

```
107 Возвращает A.AsUint() == B.AsUint()
```

<a id="sym-1417628"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 110 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,THandle<ElementType,IndexWidth,GenerationWidth> & InHandle)
```

Границы Ctags · строки 110–114

```
112 Операция — Ar << *((THandleData<IndexWidth, GenerationWidth>*)&InHandle)
113 Возвращает Ar
```

<a id="sym-1417629"></a>

## Chaos::TConstHandle::TConstHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 124 · prototype

```
Chaos::TConstHandle::TConstHandle()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417630"></a>

## Chaos::TConstHandle::TConstHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 125 · function

```
Chaos::TConstHandle::TConstHandle(uint32 InIndex,uint32 InGeneration)
```

AST · строки 125–129

```
126 Инициализирует — : THandleData<IndexWidth, GenerationWidth>(InIndex, InGeneration)
127 Пустое тело функции.
```

<a id="sym-1417631"></a>

## Chaos::TConstHandle::TConstHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 131 · function

```
Chaos::TConstHandle::TConstHandle(const THandle<ElementType,IndexWidth,GenerationWidth> & InNonConstHandle)
```

AST · строки 131–135

```
132 Инициализирует — : THandleData<IndexWidth, GenerationWidth>(InNonConstHandle.Index, InNonConstHandle.Generation)
133 Пустое тело функции.
```

<a id="sym-1417632"></a>

## Chaos::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 137 · function

```
bool Chaos::operator ==(const TConstHandle<ElementType,IndexWidth,GenerationWidth> & A,const TConstHandle<ElementType,IndexWidth,GenerationWidth> & B)
```

AST · строки 137–140

```
139 Возвращает A.AsUint() == B.AsUint()
```

<a id="sym-1417633"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 142 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TConstHandle<ElementType,IndexWidth,GenerationWidth> & InHandle)
```

Границы Ctags · строки 142–146

```
144 Операция — Ar << *((THandleData<IndexWidth, GenerationWidth>*)&InHandle)
145 Возвращает Ar
```

<a id="sym-1417634"></a>

## Chaos::THandleArray::THandleArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 163 · function

```
Chaos::THandleArray::THandleArray(const THandleArray<ElementType,IndexWidth,GenerationWidth> & Other)
```

AST · строки 163–167

```
164 Инициализирует — : THandleArray(0)
166 Вызывает CopyFrom(Other)
```

<a id="sym-1417635"></a>

## Chaos::THandleArray::THandleArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 169 · function

```
Chaos::THandleArray::THandleArray(THandleArray<ElementType,IndexWidth,GenerationWidth> && Other)
```

AST · строки 169–173

```
170 Инициализирует — : THandleArray(0)
172 Вызывает MoveFrom(Other)
```

<a id="sym-1417636"></a>

## Chaos::THandleArray::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 175 · function

```
THandleArray & Chaos::THandleArray::operator =(const THandleArray<ElementType,IndexWidth,GenerationWidth> & Other)
```

Границы Ctags · строки 175–179

```
177 Вызывает CopyFrom(Other)
178 Возвращает *this
```

<a id="sym-1417637"></a>

## Chaos::THandleArray::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 181 · function

```
THandleArray & Chaos::THandleArray::operator =(THandleArray<ElementType,IndexWidth,GenerationWidth> && Other)
```

Границы Ctags · строки 181–185

```
183 Вызывает MoveFrom(Other)
184 Возвращает *this
```

<a id="sym-1417638"></a>

## Chaos::THandleArray::THandleArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 187 · function

```
Chaos::THandleArray::THandleArray()
```

AST · строки 187–189

```
188 Инициализирует — : THandleArray(0)
189 Пустое тело функции.
```

<a id="sym-1417639"></a>

## Chaos::THandleArray::THandleArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 191 · function

```
Chaos::THandleArray::THandleArray(int32 InitialNum)
```

AST · строки 191–213

```
192 Инициализирует — : FreeList(InvalidFreeIndex) , Data(nullptr) , NumData(0) , Capacity(0) , NumActive(0)
198 Если (InitialNum > 0)
200   Записывает в Data значение (ElementType*)FMemory::Malloc(InitialNum * ElementSize, ElementAlign)
201   Записывает в NumData значение Capacity = InitialNum
204   Вызывает HandleEntries.AddDefaulted(NumData)
205   Цикл — for(int32 Index = 1; Index < NumData; ++Index)
207     Записывает в HandleEntries[Index - 1].NextFree значение Index
209   Записывает в FreeList значение 0
211   Вызывает Validity.Add(false, NumData)
```

<a id="sym-1417640"></a>

## Chaos::THandleArray::~THandleArray

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 215 · function

```
Chaos::THandleArray::~THandleArray()
```

Передаёт управление DestroyItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает DestroyItems()
```

<a id="sym-1417641"></a>

## Chaos::THandleArray::Get

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 220 · function

```
ElementType * Chaos::THandleArray::Get(FHandle InHandle) const
```

AST · строки 220–238

```
222 Если (InHandle.IsValid())
224   Если (Validity.IsValidIndex(InHandle.Index))
226     Если (Validity[InHandle.Index])
228       Объявляет — const FHandleEntry& Entry = HandleEntries[InHandle.Index];
229       Возвращает Entry.Generation == InHandle.Generation ? &(Data[InHandle.Index]) : nullptr
232   Иначе
234     Вызывает CHAOS_ENSURE_MSG(false, TEXT("Failed to access handle (%u, %u). NumEntries = %d, NumFlags = %d"), InHandle.Index, InHandle.Generation, HandleEntries.Num(), Validity.Num())
237 Возвращает nullptr
```

<a id="sym-1417642"></a>

## Chaos::THandleArray::Get

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 240 · function

```
const ElementType * Chaos::THandleArray::Get(FConstHandle InHandle) const
```

AST · строки 240–258

```
242 Если (InHandle.IsValid())
244   Если (Validity.IsValidIndex(InHandle.Index))
246     Если (Validity[InHandle.Index])
248       Объявляет — const FHandleEntry& Entry = HandleEntries[InHandle.Index];
249       Возвращает Entry.Generation == InHandle.Generation ? &(Data[InHandle.Index]) : nullptr
252   Иначе
254     Вызывает ensureMsgf(false, TEXT("Failed to access handle (%u, %u). NumEntries = %d, NumFlags = %d"), InHandle.Index, InHandle.Generation, HandleEntries.Num(), Validity.Num())
257 Возвращает nullptr
```

<a id="sym-1417643"></a>

## Chaos::THandleArray::GetHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 260 · function

```
FHandle Chaos::THandleArray::GetHandle(uint32 InIndex) const
```

AST · строки 260–269

```
263 Если (HandleEntries.IsValidIndex(InIndex) && HandleEntries[InIndex].Generation != 0)
265   Возвращает FHandle(InIndex, HandleEntries[InIndex].Generation)
268 Возвращает FHandle()
```

<a id="sym-1417644"></a>

## Chaos::THandleArray::GetConstHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 271 · function

```
FConstHandle Chaos::THandleArray::GetConstHandle(uint32 InIndex) const
```

AST · строки 271–274

```
273 Возвращает FConstHandle(GetHandle(InIndex))
```

<a id="sym-1417645"></a>

## Chaos::THandleArray::Create

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 277 · function

```
FHandle Chaos::THandleArray::Create(ConstructionArgs &&...InConstructionArgs)
```

AST · строки 277–309

```
280 Объявляет — int32 NewIndex = INDEX_NONE;
281 Если (FreeList != InvalidFreeIndex)
283   Записывает в NewIndex значение FreeList
284   Объявляет — FHandleEntry& ReusedEntry = HandleEntries[FreeList];
285   Записывает в Validity[FreeList] значение true
286   Записывает в FreeList значение ReusedEntry.NextFree
287   Записывает в ReusedEntry.NextFree значение InvalidFreeIndex
289 Иначе
292   Если (NumData == Capacity)
295     Записывает в Data значение (ElementType*)FMemory::Realloc(Data, ElementSize * (Capacity + ElementGrowth), ElementAlign)
296     Обновляет Capacity операцией += с ElementGrowth
299   Записывает в NewIndex значение NumData
300   Вызывает HandleEntries.AddDefaulted()
301   Вызывает Validity.Add(true)
302   Операция — ++NumData
305 Операция — new (Data + NewIndex) ElementType(Forward<ConstructionArgs>(InConstructionArgs)...)
307 Операция — NumActive++
308 Возвращает GetHandle(NewIndex)
```

<a id="sym-1417646"></a>

## Chaos::THandleArray::Destroy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 311 · function

```
void Chaos::THandleArray::Destroy(FHandle InHandle)
```

AST · строки 311–351

```
313 Если (InHandle.IsValid())
316   Объявляет — FHandleEntry& Entry = HandleEntries[InHandle.Index];
318   Если (Entry.Generation != InHandle.Generation)
321     Вызывает ensureMsgf(false, TEXT("Attempting to destroy with an invalid handle."))
322     Завершает вызов без значения
326   Операция — Entry.Generation++
329   Вызывает DestructItem(Data + InHandle.Index)
330   Записывает в Validity[InHandle.Index] значение false
331   Операция — NumActive--
333   Если (Entry.Generation == 0)
337     Завершает вызов без значения
341   Если (FreeList != InvalidFreeIndex)
343     Записывает в HandleEntries[InHandle.Index].NextFree значение FreeList
344     Записывает в FreeList значение InHandle.Index
346   Иначе
348     Записывает в FreeList значение InHandle.Index
```

<a id="sym-1417647"></a>

## Chaos::THandleArray::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 353 · function

```
uint32 Chaos::THandleArray::Num() const
```

AST · строки 353–356

```
355 Возвращает NumData
```

<a id="sym-1417648"></a>

## Chaos::THandleArray::GetCapacity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 358 · function

```
uint32 Chaos::THandleArray::GetCapacity() const
```

AST · строки 358–361

```
360 Возвращает Capacity
```

<a id="sym-1417649"></a>

## Chaos::THandleArray::GetNumActive

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 363 · function

```
uint32 Chaos::THandleArray::GetNumActive() const
```

AST · строки 363–366

```
365 Возвращает NumActive
```

<a id="sym-1417650"></a>

## Chaos::THandleArray::GetNumFree

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 368 · function

```
uint32 Chaos::THandleArray::GetNumFree() const
```

AST · строки 368–371

```
370 Возвращает Num() - NumActive
```

<a id="sym-1417651"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 373 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,THandleArray & Array)
```

Границы Ctags · строки 373–396

```
375 Операция — Ar << Array.FreeList << Array.HandleEntries << Array.Validity << Array.NumData << Array.Capacity << Array.NumActive
378 Если (Ar.IsLoading())
380   Записывает в Array.Data значение (ElementType*)FMemory::Realloc(Array.Data, Array.Capacity * ElementSize, ElementAlign)
381   Цикл — for(int32 Index = 0; Index < Array.NumData; ++Index)
383     Записывает в Array.Data[Index] значение ElementType()
384     Операция — Ar << Array.Data[Index]
387 Иначе
389   Цикл — for(int32 Index = 0; Index < Array.NumData; ++Index)
391     Операция — Ar << Array.Data[Index]
395 Возвращает Ar
```

<a id="sym-1417652"></a>

## Chaos::THandleArray::TIterator::TIterator

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 404 · function

```
Chaos::THandleArray::TIterator::TIterator(ArrayType & InArray,int32 InIndex)
```

AST · строки 404–408

```
405 Инициализирует — : Array(InArray) , It(InArray.Validity, InIndex)
407 Пустое тело функции.
```

<a id="sym-1417653"></a>

## Chaos::THandleArray::TIterator::operator ++

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 410 · function

```
TIterator & Chaos::THandleArray::TIterator::operator ++()
```

Границы Ctags · строки 410–415

```
413 Операция — ++It
414 Возвращает *this
```

<a id="sym-1417654"></a>

## Chaos::THandleArray::TIterator::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 417 · function

```
bool Chaos::THandleArray::TIterator::operator ==(const TIterator & Rhs) const
```

AST · строки 417–420

```
419 Возвращает It == Rhs.It && &Array == &Rhs.Array
```

<a id="sym-1417655"></a>

## Chaos::THandleArray::TIterator::operator !=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 422 · function

```
bool Chaos::THandleArray::TIterator::operator !=(const TIterator & Rhs) const
```

AST · строки 422–425

```
424 Возвращает It != Rhs.It || &Array != &Rhs.Array
```

<a id="sym-1417656"></a>

## Chaos::THandleArray::TIterator::GetConstHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 427 · function

```
FConstHandle Chaos::THandleArray::TIterator::GetConstHandle() const
```

AST · строки 427–431

```
429 Объявляет — const int32 Index = It.GetIndex();
430 Возвращает Array.GetConstHandle(Index)
```

<a id="sym-1417657"></a>

## Chaos::THandleArray::TIterator::GetHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 433 · function

```
FHandle Chaos::THandleArray::TIterator::GetHandle() const
```

AST · строки 433–437

```
435 Объявляет — const int32 Index = It.GetIndex();
436 Возвращает Array.GetHandle(Index)
```

<a id="sym-1417658"></a>

## Chaos::THandleArray::TIterator::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 439 · function

```
ItElementType & Chaos::THandleArray::TIterator::operator *() const
```

Границы Ctags · строки 439–444

```
441 Объявляет — const FHandle Handle = GetHandle();
442 Объявляет — ItElementType* Element = Array.Get(Handle);
443 Возвращает *Element
```

<a id="sym-1417659"></a>

## Chaos::THandleArray::TIterator::operator ->

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 446 · function

```
ItElementType * Chaos::THandleArray::TIterator::operator ->() const
```

AST · строки 446–450

```
448 Объявляет — const FHandle Handle = GetHandle();
449 Возвращает Array.Get(Handle)
```

<a id="sym-1417660"></a>

## Chaos::THandleArray::begin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 459 · function

```
TRangedForIterator Chaos::THandleArray::begin()
```

Возвращает результат TRangedForIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает TRangedForIterator(*this, 0)
```

<a id="sym-1417661"></a>

## Chaos::THandleArray::begin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 464 · function

```
TRangedForConstIterator Chaos::THandleArray::begin() const
```

Возвращает результат TRangedForConstIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает TRangedForConstIterator(*this, 0)
```

<a id="sym-1417662"></a>

## Chaos::THandleArray::end

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 469 · function

```
TRangedForIterator Chaos::THandleArray::end()
```

AST · строки 469–472

```
471 Возвращает TRangedForIterator(*this, (int32)Num())
```

<a id="sym-1417663"></a>

## Chaos::THandleArray::end

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 474 · function

```
TRangedForConstIterator Chaos::THandleArray::end() const
```

AST · строки 474–477

```
476 Возвращает TRangedForConstIterator(*this, (int32)Num())
```

<a id="sym-1417664"></a>

## Chaos::THandleArray::DestroyItems

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 481 · function

```
void Chaos::THandleArray::DestroyItems()
```

AST · строки 481–503

```
483 Если (Data)
485   Цикл — for(int32 Index = 0; Index < NumData; ++Index)
487     Если (Validity[Index])
489       Вызывает DestructItem(Data + Index)
493   Вызывает FMemory::Free(Data)
496 Записывает в FreeList значение InvalidFreeIndex
497 Записывает в Capacity значение 0
498 Записывает в NumData значение 0
499 Записывает в NumActive значение 0
500 Записывает в Data значение nullptr
501 Вызывает Validity.Reset()
502 Вызывает HandleEntries.Reset()
```

<a id="sym-1417665"></a>

## Chaos::THandleArray::CopyFrom

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 505 · function

```
void Chaos::THandleArray::CopyFrom(const THandleArray & Other)
```

AST · строки 505–529

```
507 Вызывает DestroyItems()
509 Записывает в Capacity значение Other.Capacity
510 Записывает в HandleEntries значение Other.HandleEntries
511 Записывает в Validity значение Other.Validity
512 Записывает в FreeList значение Other.FreeList
514 Если (Capacity > 0)
516   Записывает в Data значение (ElementType*)FMemory::Malloc(Capacity * ElementSize, ElementAlign)
518   Записывает в NumData значение Other.NumData
519   Записывает в NumActive значение Other.NumActive
521   Цикл — for(int32 Index = 0; Index < NumData; ++Index)
523     Если (Validity[Index])
525       Вызывает ConstructItems<ElementType>(Data + Index, Other.Data + Index, 1)
```

<a id="sym-1417666"></a>

## Chaos::THandleArray::MoveFrom

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 531 · function

```
void Chaos::THandleArray::MoveFrom(THandleArray & Other)
```

AST · строки 531–556

```
533 Вызывает DestroyItems()
535 Записывает в Capacity значение Other.Capacity
537 Если (Capacity > 0)
539   Записывает в Data значение MoveTemp(Other.Data)
541   Записывает в NumData значение Other.NumData
542   Записывает в NumActive значение Other.NumActive
545 Записывает в HandleEntries значение MoveTemp(Other.HandleEntries)
546 Записывает в Validity значение MoveTemp(Other.Validity)
548 Записывает в FreeList значение Other.FreeList
551 Записывает в Other.FreeList значение InvalidFreeIndex
552 Записывает в Other.Capacity значение 0
553 Записывает в Other.NumData значение 0
554 Записывает в Other.NumActive значение 0
555 Записывает в Other.Data значение nullptr
```

<a id="sym-1417667"></a>

## Chaos::THandleArray::FHandleEntry::FHandleEntry

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 562 · function

```
Chaos::THandleArray::FHandleEntry::FHandleEntry()
```

AST · строки 562–567

```
563 Инициализирует — : NextFree(InvalidFreeIndex) , Generation(1)
565 Пустое тело функции.
```

<a id="sym-1417668"></a>

## Chaos::THandleArray::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 572 · function

```
FArchive & Chaos::THandleArray::operator <<(FArchive & Ar,FHandleEntry & InHandleEntry)
```

Границы Ctags · строки 572–584

```
574 Объявляет — uint32 Packed = InHandleEntry.NextFree << GenerationWidth | InHandleEntry.Generation;
575 Операция — Ar << Packed
577 Если (Ar.IsLoading())
579   Записывает в InHandleEntry.NextFree значение Packed >> GenerationWidth
580   Записывает в InHandleEntry.Generation значение Packed & ((1 << IndexWidth) - 1)
583 Возвращает Ar
```

<a id="sym-1417669"></a>

## Chaos::THandleHeap::THandleHeap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 608 · function

```
Chaos::THandleHeap::THandleHeap(int32 ReserveNum)
```

AST · строки 608–613

```
609 Инициализирует — : FreeList(InvalidFreeIndex) , NumActive(0)
612 Вызывает HandleEntries.Reserve(ReserveNum)
```

<a id="sym-1417670"></a>

## Chaos::THandleHeap::THandleHeap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 615 · function

```
Chaos::THandleHeap::THandleHeap(const THandleHeap<ElementType,IndexWidth,GenerationWidth> & Other)
```

AST · строки 615–619

```
616 Инициализирует — : THandleHeap(0)
618 Вызывает CopyFrom(Other)
```

<a id="sym-1417671"></a>

## Chaos::THandleHeap::THandleHeap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 621 · function

```
Chaos::THandleHeap::THandleHeap(THandleHeap<ElementType,IndexWidth,GenerationWidth> && Other)
```

Передаёт управление MoveFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает MoveFrom(Other)
```

<a id="sym-1417672"></a>

## Chaos::THandleHeap::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 626 · function

```
THandleHeap & Chaos::THandleHeap::operator =(const THandleHeap<ElementType,IndexWidth,GenerationWidth> & Other)
```

Границы Ctags · строки 626–630

```
628 Вызывает CopyFrom(Other)
629 Возвращает *this
```

<a id="sym-1417673"></a>

## Chaos::THandleHeap::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 632 · function

```
THandleHeap & Chaos::THandleHeap::operator =(THandleHeap<ElementType,IndexWidth,GenerationWidth> && Other)
```

Границы Ctags · строки 632–636

```
634 Вызывает MoveFrom(Other)
635 Возвращает *this
```

<a id="sym-1417674"></a>

## Chaos::THandleHeap::THandleHeap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 638 · function

```
Chaos::THandleHeap::THandleHeap()
```

AST · строки 638–640

```
639 Инициализирует — : THandleHeap(0)
640 Пустое тело функции.
```

<a id="sym-1417675"></a>

## Chaos::THandleHeap::~THandleHeap

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 642 · function

```
Chaos::THandleHeap::~THandleHeap()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает Empty()
```

<a id="sym-1417676"></a>

## Chaos::THandleHeap::Get

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 647 · function

```
ElementType * Chaos::THandleHeap::Get(FHandle InHandle)
```

AST · строки 647–651

```
649 Объявляет — FHandleEntry& Entry = HandleEntries[InHandle.Index];
650 Возвращает (Entry.Generation == InHandle.Generation && Validity[InHandle.Index]) ? Entry.Ptr : nullptr
```

<a id="sym-1417677"></a>

## Chaos::THandleHeap::Get

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 653 · function

```
const ElementType * Chaos::THandleHeap::Get(FConstHandle InHandle) const
```

AST · строки 653–657

```
655 Объявляет — const FHandleEntry& Entry = HandleEntries[InHandle.Index];
656 Возвращает (Entry.Generation == InHandle.Generation && Validity[InHandle.Index]) ? Entry.Ptr : nullptr
```

<a id="sym-1417678"></a>

## Chaos::THandleHeap::GetHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 659 · function

```
FHandle Chaos::THandleHeap::GetHandle(uint32 InIndex)
```

AST · строки 659–668

```
662 Если (HandleEntries.IsValidIndex(InIndex) && HandleEntries[InIndex].Generation != 0)
664   Возвращает FHandle(InIndex, HandleEntries[InIndex].Generation)
667 Возвращает FHandle()
```

<a id="sym-1417679"></a>

## Chaos::THandleHeap::GetConstHandle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 670 · function

```
FConstHandle Chaos::THandleHeap::GetConstHandle(uint32 InIndex)
```

AST · строки 670–673

```
672 Возвращает FConstHandle(GetHandle(InIndex))
```

<a id="sym-1417680"></a>

## Chaos::THandleHeap::Create

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 676 · function

```
FHandle Chaos::THandleHeap::Create(ConstructionArgs...Args)
```

AST · строки 676–700

```
678 Объявляет — int32 NewIndex = INDEX_NONE;
679 Если (FreeList != InvalidFreeIndex)
681   Записывает в NewIndex значение FreeList
682   Объявляет — FHandleEntry& ReusedEntry = HandleEntries[FreeList];
683   Записывает в ReusedEntry.Ptr значение new ElementType(Forward<ConstructionArgs>(Args)...)
684   Записывает в Validity[FreeList] значение true
685   Записывает в FreeList значение ReusedEntry.NextFree
686   Записывает в ReusedEntry.NextFree значение InvalidFreeIndex
688 Иначе
690   Вызывает HandleEntries.AddDefaulted()
691   Вызывает Validity.Add(true)
693   Объявляет — FHandleEntry& NewEntry = HandleEntries.Last();
694   Записывает в NewEntry.Ptr значение new ElementType(Forward<ConstructionArgs>(Args)...)
695   Записывает в NewIndex значение HandleEntries.Num() - 1
698 Операция — NumActive++
699 Возвращает GetHandle(NewIndex)
```

<a id="sym-1417681"></a>

## Chaos::THandleHeap::Destroy

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 702 · function

```
void Chaos::THandleHeap::Destroy(FHandle InHandle)
```

AST · строки 702–746

```
704 Если (InHandle.IsValid())
706   Объявляет — FHandleEntry& Entry = HandleEntries[InHandle.Index];
708   Если (Entry.Generation != InHandle.Generation)
711     Вызывает ensureMsgf(false, TEXT("Attempting to destroy with an invalid handle."))
712     Завершает вызов без значения
716   Операция — Entry.Generation++
717   Записывает в Validity[InHandle.Index] значение false
719   Если (Entry.Ptr)
723     Операция — delete Entry.Ptr
724     Записывает в Entry.Ptr значение nullptr
725     Операция — NumActive--
728   Если (Entry.Generation == 0)
732     Завершает вызов без значения
736   Если (FreeList != InvalidFreeIndex)
738     Записывает в HandleEntries[InHandle.Index].NextFree значение FreeList
739     Записывает в FreeList значение InHandle.Index
741   Иначе
743     Записывает в FreeList значение InHandle.Index
```

<a id="sym-1417682"></a>

## Chaos::THandleHeap::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 748 · function

```
int32 Chaos::THandleHeap::Num() const
```

Возвращает результат HandleEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает HandleEntries.Num()
```

<a id="sym-1417683"></a>

## Chaos::THandleHeap::GetNumActive

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 753 · function

```
int32 Chaos::THandleHeap::GetNumActive() const
```

AST · строки 753–756

```
755 Возвращает NumActive
```

<a id="sym-1417684"></a>

## Chaos::THandleHeap::Empty

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 758 · function

```
void Chaos::THandleHeap::Empty(bool bShrink=true)
```

AST · строки 758–770

```
761 Объявляет — const int32 NumToRemove = Num();
762 Цикл — for(int32 Index = 0; Index < NumToRemove; ++Index)
764   Вызывает Destroy(GetHandle(Index))
767 Вызывает HandleEntries.Empty(bShrink ? 0 : HandleEntries.GetAllocatedSize())
768 Вызывает Validity.Empty()
769 Записывает в FreeList значение InvalidFreeIndex
```

<a id="sym-1417685"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 772 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,THandleHeap & Array)
```

Границы Ctags · строки 772–807

```
774 Операция — Ar << Array.FreeList << Array.HandleEntries << Array.Validity << Array.NumActive
777 Объявляет — const int32 NumEntries = Array.HandleEntries.Num();
778 Если (Ar.IsLoading())
780   Цикл — for(int32 Index = 0; Index < NumEntries; ++Index)
782     Если (!Array.Validity[Index])
784       Переходит к следующей итерации — continue;
787     Объявляет — FHandleEntry& Entry = Array.HandleEntries[Index];
788     Записывает в Entry.Ptr значение new ElementType()
789     Операция — Ar << *Entry.Ptr
792 Иначе
794   Цикл — for(int32 Index = 0; Index < NumEntries; ++Index)
796     Если (!Array.Validity[Index])
798       Переходит к следующей итерации — continue;
801     Объявляет — FHandleEntry& Entry = Array.HandleEntries[Index];
802     Операция — Ar << *Entry.Ptr
806 Возвращает Ar
```

<a id="sym-1417686"></a>

## Chaos::THandleHeap::CopyFrom

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 811 · function

```
void Chaos::THandleHeap::CopyFrom(const THandleHeap<ElementType,IndexWidth,GenerationWidth> & Other)
```

AST · строки 811–828

```
813 Вызывает Empty()
815 Записывает в FreeList значение Other.FreeList
816 Записывает в NumActive значение Other.NumActive
817 Записывает в Validity значение Other.Validity
819 Вызывает HandleEntries.Reserve(Other.Num())
820 Перебор — for(const FHandleEntry& Entry : Other.HandleEntries)
822   Вызывает HandleEntries.AddDefaulted()
823   Объявляет — FHandleEntry& NewEntry = HandleEntries.Last();
824   Записывает в NewEntry.NextFree значение Entry.NextFree
825   Записывает в NewEntry.Generation значение Entry.Generation
826   Записывает в NewEntry.Ptr значение Entry.Ptr ? new ElementType(*Entry.Ptr) : nullptr
```

<a id="sym-1417687"></a>

## Chaos::THandleHeap::MoveFrom

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 830 · function

```
void Chaos::THandleHeap::MoveFrom(THandleHeap<ElementType,IndexWidth,GenerationWidth> & Other)
```

AST · строки 830–843

```
832 Вызывает Empty()
834 Записывает в FreeList значение Other.FreeList
835 Записывает в NumActive значение Other.NumActive
837 Записывает в Validity значение MoveTemp(Other.Validity)
838 Записывает в HandleEntries значение MoveTemp(Other.HandleEntries)
841 Вызывает Other.Empty()
842 Записывает в Other.NumActive значение 0
```

<a id="sym-1417688"></a>

## Chaos::THandleHeap::FHandleEntry::FHandleEntry

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 849 · function

```
Chaos::THandleHeap::FHandleEntry::FHandleEntry()
```

AST · строки 849–855

```
850 Инициализирует — : NextFree(InvalidFreeIndex) , Generation(1) , Ptr(nullptr)
853 Пустое тело функции.
```

<a id="sym-1417689"></a>

## Chaos::THandleHeap::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/HandleArray.h, строка 861 · function

```
FArchive & Chaos::THandleHeap::operator <<(FArchive & Ar,FHandleEntry & InHandleEntry)
```

Границы Ctags · строки 861–873

```
863 Объявляет — uint32 Packed = InHandleEntry.NextFree << GenerationWidth | InHandleEntry.Generation;
864 Операция — Ar << Packed
866 Если (Ar.IsLoading())
868   Записывает в InHandleEntry.NextFree значение Packed >> GenerationWidth
869   Записывает в InHandleEntry.Generation значение Packed & ((1 << IndexWidth) - 1)
872 Возвращает Ar
```

<a id="sym-1417690"></a>

## Chaos::GivensRotation::GivensRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 39 · function

```
Chaos::GivensRotation::GivensRotation()
```

AST · строки 39–39

```
39 Инициализирует — : rowi(0), rowk(0), c((T)0.), s((T)0.)
39 Пустое тело функции.
```

<a id="sym-1417691"></a>

## Chaos::GivensRotation::GivensRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 41 · function

```
Chaos::GivensRotation::GivensRotation(int rowi_in,int rowk_in)
```

AST · строки 41–41

```
41 Инициализирует — : rowi(rowi_in), rowk(rowk_in), c(1), s(0)
41 Пустое тело функции.
```

<a id="sym-1417692"></a>

## Chaos::GivensRotation::GivensRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 43 · function

```
Chaos::GivensRotation::GivensRotation(T a,T b,int rowi_in,int rowk_in)
```

AST · строки 43–45

```
43 Инициализирует — : rowi(rowi_in), rowk(rowk_in)
44 Вызывает Compute(a, b)
```

<a id="sym-1417693"></a>

## Chaos::GivensRotation::~GivensRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 47 · prototype

```
Chaos::GivensRotation::~GivensRotation()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417694"></a>

## Chaos::GivensRotation::TransposeInPlace

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 49 · function

```
void Chaos::GivensRotation::TransposeInPlace()
```

AST · строки 49–51

```
50 Записывает в s значение -s
```

<a id="sym-1417695"></a>

## Chaos::GivensRotation::Compute

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 58 · function

```
void Chaos::GivensRotation::Compute(const T a,const T b)
```

AST · строки 58–68

```
60 Объявляет — T d = a * a + b * b;
61 Записывает в c значение 1
62 Записывает в s значение 0
63 Если (d != 0)
64   Объявляет — T t = T(1)/FMath::Sqrt(d);
65   Записывает в c значение a * t
66   Записывает в s значение -b * t
```

<a id="sym-1417696"></a>

## Chaos::GivensRotation::ComputeUnconventional

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 75 · function

```
void Chaos::GivensRotation::ComputeUnconventional(const T a,const T b)
```

AST · строки 75–84

```
76 Объявляет — T d = a * a + b * b;
77 Записывает в c значение 0
78 Записывает в s значение 1
79 Если (d != 0)
80   Объявляет — T t = T(1)/FMath::Sqrt(d);
81   Записывает в s значение a * t
82   Записывает в c значение b * t
```

<a id="sym-1417697"></a>

## Chaos::GivensRotation::Fill

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 89 · function

```
void Chaos::GivensRotation::Fill(const PMatrix<T,2,2> & R) const
```

AST · строки 89–96

```
90 Объявляет — PMatrix<T, 2, 2>& A = const_cast<PMatrix<T, 2, 2>&>(R);
91 Записывает в A значение PMatrix<T, 2, 2>((FReal)1., (FReal)0., (FReal)0., (FReal)1.)
92 Записывает в A.M[rowi*2+rowi] значение c
93 Записывает в A.M[rowi * 2 + rowk] значение -s
94 Записывает в A.M[rowk * 2 + rowi] значение s
95 Записывает в A.M[rowk * 2 + rowk] значение c
```

<a id="sym-1417698"></a>

## Chaos::GivensRotation::RowRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 106 · function

```
void Chaos::GivensRotation::RowRotation(PMatrix<T,2,2> & A) const
```

AST · строки 106–113

```
107 Цикл — for (int j = 0; j < 2; j++)
108   Объявляет — T tau1 = A.M[j*2+rowi];
109   Объявляет — T tau2 = A.M[j*2+rowk];
110   Записывает в A.M[j*2+rowi] значение c * tau1 - s * tau2
111   Записывает в A.M[j*2+rowk] значение s * tau1 + c * tau2
```

<a id="sym-1417699"></a>

## Chaos::GivensRotation::RowRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 116 · function

```
void Chaos::GivensRotation::RowRotation(PMatrix<T,3,3> & A) const
```

AST · строки 116–123

```
117 Цикл — for (int j = 0; j < 3; j++)
118   Объявляет — T tau1 = A.M[j][rowi];
119   Объявляет — T tau2 = A.M[j][rowk];
120   Записывает в A.M[j][rowi] значение c * tau1 - s * tau2
121   Записывает в A.M[j][rowk] значение s * tau1 + c * tau2
```

<a id="sym-1417700"></a>

## Chaos::GivensRotation::ColumnRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 133 · function

```
void Chaos::GivensRotation::ColumnRotation(PMatrix<T,2,2> & A) const
```

AST · строки 133–140

```
134 Цикл — for (int j = 0; j < 2; j++)
135   Объявляет — T tau1 = A.M[rowi*2+j];
136   Объявляет — T tau2 = A.M[rowk*2+j];
137   Записывает в A.M[rowi*2+j] значение c * tau1 - s * tau2
138   Записывает в A.M[rowk*2+j] значение s * tau1 + c * tau2
```

<a id="sym-1417701"></a>

## Chaos::GivensRotation::ColumnRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 143 · function

```
void Chaos::GivensRotation::ColumnRotation(PMatrix<T,3,3> & A) const
```

AST · строки 143–150

```
144 Цикл — for (int j = 0; j < 3; j++)
145   Объявляет — T tau1 = A.M[rowi][j];
146   Объявляет — T tau2 = A.M[rowk][j];
147   Записывает в A.M[rowi][j] значение c * tau1 - s * tau2
148   Записывает в A.M[rowk][j] значение s * tau1 + c * tau2
```

<a id="sym-1417702"></a>

## Chaos::GivensRotation::operator *=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 155 · function

```
void Chaos::GivensRotation::operator *=(const GivensRotation<T> & A)
```

AST · строки 155–160

```
156 Объявляет — T new_c = c * A.c - s * A.s;
157 Объявляет — T new_s = s * A.c + c * A.s;
158 Записывает в c значение new_c
159 Записывает в s значение new_s
```

<a id="sym-1417703"></a>

## Chaos::GivensRotation::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 165 · function

```
GivensRotation<T> Chaos::GivensRotation::operator *(const GivensRotation<T> & A) const
```

AST · строки 165–169

```
166 Объявляет — GivensRotation<T> r(*this);
167 Обновляет r операцией *= с A
168 Возвращает r
```

<a id="sym-1417704"></a>

## Chaos::ZeroChase

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 183 · function

```
void Chaos::ZeroChase(PMatrix<T,3,3> & H,PMatrix<T,3,3> & U,PMatrix<T,3,3> & V)
```

AST · строки 183–222

```
190 Объявляет — GivensRotation<T> r1(H.M[0][0], H.M[0][1], 0, 1);
199 Объявляет — GivensRotation<T> r2(1, 2);
200 Если (H.M[0][1] != (T)0.)
201   Вызывает r2.Compute(H.M[0][0] * H.M[1][0] + H.M[0][1] * H.M[1][1], H.M[0][0] * H.M[2][0] + H.M[0][1] * H.M[2][1])
202 Иначе
203   Вызывает r2.Compute(H.M[1][0], H.M[2][0])
205 Вызывает r1.RowRotation(H)
207 Вызывает r2.ColumnRotation(H)
208 Вызывает r2.ColumnRotation(V)
216 Объявляет — GivensRotation<T> r3(H.M[1][1], H.M[1][2], 1, 2);
217 Вызывает r3.RowRotation(H)
220 Вызывает r1.ColumnRotation(U)
221 Вызывает r3.ColumnRotation(U)
```

<a id="sym-1417705"></a>

## Chaos::MakeUpperBidiag

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 235 · function

```
void Chaos::MakeUpperBidiag(PMatrix<T,3,3> & H,PMatrix<T,3,3> & U,PMatrix<T,3,3> & V)
```

AST · строки 235–250

```
236 Записывает в U значение PMatrix<T, 3, 3>(1, 1, 1)
237 Записывает в V значение PMatrix<T, 3, 3>(1, 1, 1)
246 Объявляет — GivensRotation<T> r(H.M[0][1], H.M[0][2], 1, 2);
247 Вызывает r.RowRotation(H)
248 Вызывает r.ColumnRotation(U)
249 Вызывает ZeroChase(H, U, V)
```

<a id="sym-1417706"></a>

## Chaos::MakeLambdaShape

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 263 · function

```
void Chaos::MakeLambdaShape(PMatrix<T,3,3> & H,PMatrix<T,3,3> & U,PMatrix<T,3,3> & V)
```

AST · строки 263–309

```
264 Записывает в U значение PMatrix<T, 3, 3>(1, 1, 1)
265 Записывает в V значение PMatrix<T, 3, 3>(1, 1, 1)
274 Объявляет — GivensRotation<T> r1(H.M[1][0], H.M[2][0], 1, 2);
275 Вызывает r1.ColumnRotation(H)
276 Вызывает r1.ColumnRotation(V)
285 Вызывает r1.ComputeUnconventional(H.M[2][1], H.M[2][2])
286 Вызывает r1.RowRotation(H)
287 Вызывает r1.ColumnRotation(U)
296 Объявляет — GivensRotation<T> r2(H.M[0][2], H.M[1][2], 0, 1);
297 Вызывает r2.ColumnRotation(H)
298 Вызывает r2.ColumnRotation(V)
306 Вызывает r2.ComputeUnconventional(H.M[1][0], H.M[1][1])
307 Вызывает r2.RowRotation(H)
308 Вызывает r2.ColumnRotation(U)
```

<a id="sym-1417707"></a>

## Chaos::PolarDecomposition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 323 · function

```
void Chaos::PolarDecomposition(const PMatrix<T,2,2> & A,GivensRotation<T> & R,PMatrix<T,2,2> & S_Sym)
```

AST · строки 323–339

```
324 Объявляет — PMatrix<T, 2, 2>& A_copy = const_cast<PMatrix<T, 2, 2>&>(A);
325 Объявляет — TVector<T, 2> x(A_copy.M[0*2+0] + A_copy.M[1*2+1], A_copy.M[0*2+1] - A_copy.M[1*2+0]);
326 Объявляет — T denominator = x.Size();
327 Записывает в R.c значение (T)1.
328 Записывает в R.s значение (T)0.
329 Если (denominator != 0)
334   Записывает в R.c значение x[0] / denominator
335   Записывает в R.s значение -x[1] / denominator
337 Записывает в S_Sym значение A
338 Вызывает R.RowRotation(S_Sym)
```

<a id="sym-1417708"></a>

## Chaos::PolarDecomposition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 353 · function

```
void Chaos::PolarDecomposition(const PMatrix<T,2,2> & A,PMatrix<T,2,2> & R,PMatrix<T,2,2> & S_Sym)
```

AST · строки 353–357

```
354 Объявляет — GivensRotation<T> r(0, 1);
355 Вызывает PolarDecomposition(A, r, S_Sym)
356 Вызывает r.Fill(R)
```

<a id="sym-1417709"></a>

## Chaos::SingularValueDecomposition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 367 · function

```
void Chaos::SingularValueDecomposition(const PMatrix<T,2,2> & A,GivensRotation<T> & U,const TVector<T,2> & Sigma,GivensRotation<T> & V,const T tol=std::numeric_limits<T>::epsilon ())
```

AST · строки 367–424

```
370 Объявляет — TVector<T, 2>& sigma = const_cast<TVector<T, 2>&>(Sigma);
372 Объявляет — PMatrix<T, 2, 2> S_Sym((T)0., (T)0., (T)0.);
373 Вызывает PolarDecomposition(A, U, S_Sym)
374 Объявляет — T cosine, sine;
375 Объявляет — T x = S_Sym.M[0*2+0];
376 Объявляет — T y = S_Sym.M[1*2+0];
377 Объявляет — T z = S_Sym.M[3];
378 Если (FGenericPlatformMath::Abs(y) < tol)
380   Записывает в cosine значение (T)1.
381   Записывает в sine значение (T)0.
382   Записывает в sigma[0] значение x
383   Записывает в sigma[1] значение z
385 Иначе
386   Объявляет — T tau = (T)0.5 * (x - z);
387   Объявляет — T w = FMath::Sqrt(tau * tau + y * y);
389   Объявляет — T t;
390   Если (tau > 0)
392     Записывает в t значение y / (tau + w)
394   Иначе
396     Записывает в t значение y / (tau - w)
398   Записывает в cosine значение (T)1. / FMath::Sqrt(t * t + (T)1.)
399   Записывает в sine значение -t * cosine
405   Объявляет — T c2 = cosine * cosine;
406   Объявляет — T csy = 2 * cosine * sine * y;
407   Объявляет — T s2 = sine * sine;
408   Записывает в sigma[0] значение c2 * x - csy + s2 * z
409   Записывает в sigma[1] значение s2 * x + csy + c2 * z
414 Если (sigma[0] < sigma[1])
415   Вызывает Swap(sigma[0], sigma[1])
416   Записывает в V.c значение -sine
417   Записывает в V.s значение cosine
419 Иначе
420   Записывает в V.c значение cosine
421   Записывает в V.s значение sine
423 Обновляет U операцией *= с V
```

<a id="sym-1417710"></a>

## Chaos::SingularValueDecomposition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 433 · function

```
void Chaos::SingularValueDecomposition(const PMatrix<T,2,2> & A,const PMatrix<T,2,2> & U,const TVector<T,2> & Sigma,const PMatrix<T,2,2> & V,const T tol=std::numeric_limits<T>::epsilon ())
```

AST · строки 433–443

```
437 Объявляет — GivensRotation<T> gv(0, 1);
438 Объявляет — GivensRotation<T> gu(0, 1);
439 Вызывает SingularValueDecomposition(A, gu, Sigma, gv)
441 Вызывает gu.Fill(U)
442 Вызывает gv.Fill(V)
```

<a id="sym-1417711"></a>

## Chaos::WilkinsonShift

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 454 · function

```
T Chaos::WilkinsonShift(const T a1,const T b1,const T a2)
```

AST · строки 454–462

```
456 Объявляет — T d = (T)0.5 * (a1 - a2);
457 Объявляет — T bs = b1 * b1;
460 Объявляет — T mu = a2 - (T)FMath::Sign(d) * bs / ((FGenericPlatformMath::Abs(d) + FMath::Sqrt(d * d + bs)));
461 Возвращает mu
```

<a id="sym-1417712"></a>

## Chaos::Process

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 468 · function

```
void Chaos::Process(PMatrix<T,3,3> & B,PMatrix<T,3,3> & U,TVector<T,3> & sigma,PMatrix<T,3,3> & V)
```

AST · строки 468–488

```
469 Объявляет — int other = (t == 1) ? 0 : 2;
470 Объявляет — GivensRotation<T> u(0, 1);
471 Объявляет — GivensRotation<T> v(0, 1);
472 Записывает в sigma[other] значение B.M[other][other]
473 Объявляет — const PMatrix<T, 2, 2> B_sub(B.M[t][t], B.M[t][t+1], B.M[t+1][t], B.M[t+1][t+1]);
474 Объявляет — const TVector<T, 2> sigma_sub(sigma[t], sigma[t + 1]);
475 Вызывает SingularValueDecomposition(B_sub, u, sigma_sub, v)
476 Записывает в sigma[t] значение sigma_sub[0]
477 Записывает в sigma[t + 1] значение sigma_sub[1]
478 Записывает в B.M[t][t] значение B_sub.M[0]
479 Записывает в B.M[t][t + 1] значение B_sub.M[1]
480 Записывает в B.M[t + 1][t] значение B_sub.M[2]
481 Записывает в B.M[t + 1][t + 1] значение B_sub.M[3]
482 Обновляет u.rowi операцией += с t
483 Обновляет u.rowk операцией += с t
484 Обновляет v.rowi операцией += с t
485 Обновляет v.rowk операцией += с t
486 Вызывает u.ColumnRotation(U)
487 Вызывает v.ColumnRotation(V)
```

<a id="sym-1417713"></a>

## Chaos::FlipSign

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 494 · function

```
void Chaos::FlipSign(int i,PMatrix<T,3,3> & U,TVector<T,3> & sigma)
```

AST · строки 494–497

```
495 Записывает в sigma[i] значение -sigma[i]
496 Вызывает U.SetColumn(i, -U.GetColumn(i))
```

<a id="sym-1417714"></a>

## Chaos::SwapCols

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 501 · function

```
void Chaos::SwapCols(PMatrix<T,3,3> & A,const int i1,const int i2)
```

AST · строки 501–505

```
502 Объявляет — auto OtherCol = A.GetColumn(i1);
503 Вызывает A.SetColumn(i1, A.GetColumn(i2))
504 Вызывает A.SetColumn(i2, OtherCol)
```

<a id="sym-1417715"></a>

## Chaos::Sort0

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 512 · function

```
void Chaos::Sort0(PMatrix<T,3,3> & U,TVector<T,3> & sigma,PMatrix<T,3,3> & V)
```

AST · строки 512–547

```
515 Если (FGenericPlatformMath::Abs(sigma[1]) >= FGenericPlatformMath::Abs(sigma[2]))
516   Если (sigma[1] < (T)0.)
517     Вызывает FlipSign(1, U, sigma)
518     Вызывает FlipSign(2, U, sigma)
520   Завершает вызов без значения
524 Если (sigma[2] < (T)0.)
525   Вызывает FlipSign(1, U, sigma)
526   Вызывает FlipSign(2, U, sigma)
530 Вызывает Swap(sigma[1], sigma[2])
531 Вызывает SwapCols(U, 1, 2)
532 Вызывает SwapCols(V, 1, 2)
535 Если (sigma[1] > sigma[0])
536   Вызывает Swap(sigma[0], sigma[1])
537   Вызывает SwapCols(U, 0, 1)
538   Вызывает SwapCols(V, 0, 1)
542 Иначе
543   Вызывает U.SetColumn(2, -U.GetColumn(2))
544   Вызывает V.SetColumn(2, -V.GetColumn(2))
```

<a id="sym-1417716"></a>

## Chaos::Sort1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 553 · function

```
void Chaos::Sort1(PMatrix<T,3,3> & U,TVector<T,3> & sigma,PMatrix<T,3,3> & V)
```

AST · строки 553–587

```
556 Если (FGenericPlatformMath::Abs(sigma[0]) >= sigma[1])
557   Если (sigma[0] < (T)0.)
558     Вызывает FlipSign(0, U, sigma)
559     Вызывает FlipSign(2, U, sigma)
561   Завершает вызов без значения
565 Вызывает Swap(sigma[0], sigma[1])
566 Вызывает SwapCols(U, 0, 1)
567 Вызывает SwapCols(V, 0, 1)
570 Если (FGenericPlatformMath::Abs(sigma[1]) < FGenericPlatformMath::Abs(sigma[2]))
571   Вызывает Swap(sigma[1], sigma[2])
572   Вызывает SwapCols(U, 1, 2)
573   Вызывает SwapCols(V, 1, 2)
577 Иначе
578   Вызывает U.SetColumn(1, -U.GetColumn(1))
579   Вызывает V.SetColumn(1, -V.GetColumn(1))
583 Если (sigma[1] < (T)0.)
584   Вызывает FlipSign(1, U, sigma)
585   Вызывает FlipSign(2, U, sigma)
```

<a id="sym-1417717"></a>

## Chaos::SingularValueDecomposition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 597 · function

```
int Chaos::SingularValueDecomposition(const PMatrix<T,3,3> & A,PMatrix<T,3,3> & U,TVector<T,3> & sigma,PMatrix<T,3,3> & V,T tol=std::numeric_limits<T>::epsilon ())
```

AST · строки 597–755

```
600 Записывает в sigma[0] значение T(0.)
601 Записывает в sigma[1] значение T(0.)
602 Записывает в sigma[2] значение T(0.)
604 Объявляет — PMatrix<T, 3, 3> B = A;
605 Записывает в U значение PMatrix<T, 3, 3>(1, 1, 1)
606 Записывает в V значение PMatrix<T, 3, 3>(1, 1, 1)
608 Вызывает MakeUpperBidiag(B, U, V)
610 Объявляет — int count = 0;
611 Объявляет — T mu = (T)0;
612 Объявляет — GivensRotation<T> r(0, 1);
614 Объявляет — T alpha_1 = B.M[0][0];
615 Объявляет — T beta_1 = B.M[1][0];
616 Объявляет — T alpha_2 = B.M[1][1];
617 Объявляет — T alpha_3 = B.M[2][2];
618 Объявляет — T beta_2 = B.M[2][1];
619 Объявляет — T gamma_1 = alpha_1 * beta_1;
620 Объявляет — T gamma_2 = alpha_2 * beta_2;
621 Обновляет tol операцией *= с FMath::Max((T)0.5 * FMath::Sqrt(alpha_1 * alpha_1 + alpha_2 * alpha_2 + alpha_3 * alpha_3 + beta_1 * beta_1 + beta_2 * beta_2), (T)1)
627 Цикл с условием — while (FGenericPlatformMath::Abs(beta_2) > tol && FGenericPlatformMath::Abs(beta_1) > tol && FGenericPlatformMath::Abs(alpha_1) > tol && FGenericPlatformMath::Abs(alpha_2) > tol && FGenericPlatformMath::Abs(alpha_3) > tol)
628   Записывает в mu значение WilkinsonShift(alpha_2 * alpha_2 + beta_1 * beta_1, gamma_2, alpha_3 * alpha_3 + beta_2 * beta_2)
630   Вызывает r.Compute(alpha_1 * alpha_1 - mu, gamma_1)
631   Вызывает r.ColumnRotation(B)
633   Вызывает r.ColumnRotation(V)
634   Вызывает ZeroChase(B, U, V)
636   Записывает в alpha_1 значение B.M[0][0]
637   Записывает в beta_1 значение B.M[1][0]
638   Записывает в alpha_2 значение B.M[1][1]
639   Записывает в alpha_3 значение B.M[2][2]
640   Записывает в beta_2 значение B.M[2][1]
641   Записывает в gamma_1 значение alpha_1 * beta_1
642   Записывает в gamma_2 значение alpha_2 * beta_2
643   Операция — count++
655 Если (FGenericPlatformMath::Abs(beta_2) <= tol)
656   Вызывает Process<0>(B, U, sigma, V)
657   Вызывает Sort0(U, sigma, V)
665 Иначе
665   Если (FGenericPlatformMath::Abs(beta_1) <= tol)
666     Вызывает Process<1>(B, U, sigma, V)
667     Вызывает Sort1(U, sigma, V)
675   Иначе
675     Если (FGenericPlatformMath::Abs(alpha_2) <= tol)
682       Объявляет — GivensRotation<T> r1(1, 2);
683       Вызывает r1.ComputeUnconventional(B.M[2][1], B.M[2][2])
684       Вызывает r1.RowRotation(B)
685       Вызывает r1.ColumnRotation(U)
687       Вызывает Process<0>(B, U, sigma, V)
688       Вызывает Sort0(U, sigma, V)
696     Иначе
696       Если (FGenericPlatformMath::Abs(alpha_3) <= tol)
703         Объявляет — GivensRotation<T> r1(1, 2);
704         Вызывает r1.Compute(B.M[1][1], B.M[2][1])
705         Вызывает r1.ColumnRotation(B)
706         Вызывает r1.ColumnRotation(V)
713         Объявляет — GivensRotation<T> r2(0, 2);
714         Вызывает r2.Compute(B.M[0][0], B.M[2][0])
715         Вызывает r2.ColumnRotation(B)
716         Вызывает r2.ColumnRotation(V)
718         Вызывает Process<0>(B, U, sigma, V)
719         Вызывает Sort0(U, sigma, V)
727       Иначе
727         Если (FGenericPlatformMath::Abs(alpha_1) <= tol)
734           Объявляет — GivensRotation<T> r1(0, 1);
735           Вызывает r1.ComputeUnconventional(B.M[1][0], B.M[1][1])
736           Вызывает r1.RowRotation(B)
737           Вызывает r1.ColumnRotation(U)
745           Объявляет — GivensRotation<T> r2(0, 2);
746           Вызывает r2.ComputeUnconventional(B.M[2][0], B.M[2][2])
747           Вызывает r2.RowRotation(B)
748           Вызывает r2.ColumnRotation(U)
750           Вызывает Process<1>(B, U, sigma, V)
751           Вызывает Sort1(U, sigma, V)
754 Возвращает count
```

<a id="sym-1417718"></a>

## Chaos::PolarDecomposition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 769 · function

```
void Chaos::PolarDecomposition(const PMatrix<T,3,3> & A,PMatrix<T,3,3> & R,PMatrix<T,3,3> & S_Sym)
```

AST · строки 769–777

```
770 Объявляет — PMatrix<T, 3, 3> U;
771 Объявляет — TVector<T, 3> sigma;
772 Объявляет — PMatrix<T, 3, 3> V;
774 Вызывает SingularValueDecomposition(A, U, sigma, V)
775 Записывает в R значение V.GetTransposed() * U
776 Записывает в S_Sym значение V.GetTransposed() * PMatrix<T, 3, 3>(sigma) * V
```

<a id="sym-1417719"></a>

## Chaos::dRdFCorotated

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ImplicitQRSVD.h, строка 782 · function

```
void Chaos::dRdFCorotated(const PMatrix<T,3,3> & F,TVector<T,81> & dRdF)
```

AST · строки 782–869

```
783 Объявляет — PMatrix<T, 3, 3> R, S, Dinv;
784 Вызывает PolarDecomposition(F, R, S)
785 Объявляет — PMatrix<T, 3, 3> D = (S.M[0][0] + S.M[1][1] + S.M[2][2]) * PMatrix<T, 3, 3>(1, 1, 1) - S;
786 Записывает в Dinv значение D.Inverse()
788 Записывает в dRdF[0 * 9 + 0] значение (-R.GetAt(0, 1) * Dinv.GetAt(2, 1) * R.GetAt(0, 2) + R.GetAt(0, 1) * Dinv.GetAt(2, 2) * R.GetAt(0, 1) + R.GetAt(0, 2) * Dinv.GetAt(1, 1) * R.GetAt(0, 2) - R.GetAt(0, 2) * Dinv.GetAt(1, 2) * R.GetAt(0, 1))
789 Записывает в dRdF[1 * 9 + 0] значение (R.GetAt(0, 1) * Dinv.GetAt(2, 0) * R.GetAt(0, 2) - R.GetAt(0, 1) * Dinv.GetAt(2, 2) * R.GetAt(0, 0) - R.GetAt(0, 2) * Dinv.GetAt(1, 0) * R.GetAt(0, 2) + R.GetAt(0, 2) * Dinv.GetAt(1, 2) * R.GetAt(0, 0))
790 Записывает в dRdF[2 * 9 + 0] значение (-R.GetAt(0, 1) * Dinv.GetAt(2, 0) * R.GetAt(0, 1) + R.GetAt(0, 1) * Dinv.GetAt(2, 1) * R.GetAt(0, 0) + R.GetAt(0, 2) * Dinv.GetAt(1, 0) * R.GetAt(0, 1) - R.GetAt(0, 2) * Dinv.GetAt(1, 1) * R.GetAt(0, 0))
791 Записывает в dRdF[3 * 9 + 0] значение (-R.GetAt(0, 1) * Dinv.GetAt(2, 1) * R.GetAt(1, 2) + R.GetAt(0, 1) * Dinv.GetAt(2, 2) * R.GetAt(1, 1) + R.GetAt(0, 2) * Dinv.GetAt(1, 1) * R.GetAt(1, 2) - R.GetAt(0, 2) * Dinv.GetAt(1, 2) * R.GetAt(1, 1))
792 Записывает в dRdF[4 * 9 + 0] значение (R.GetAt(0, 1) * Dinv.GetAt(2, 0) * R.GetAt(1, 2) - R.GetAt(0, 1) * Dinv.GetAt(2, 2) * R.GetAt(1, 0) - R.GetAt(0, 2) * Dinv.GetAt(1, 0) * R.GetAt(1, 2) + R.GetAt(0, 2) * Dinv.GetAt(1, 2) * R.GetAt(1, 0))
793 Записывает в dRdF[5 * 9 + 0] значение (-R.GetAt(0, 1) * Dinv.GetAt(2, 0) * R.GetAt(1, 1) + R.GetAt(0, 1) *Dinv.GetAt(2, 1) * R.GetAt(1, 0) + R.GetAt(0, 2) * Dinv.GetAt(1, 0) * R.GetAt(1, 1) - R.GetAt(0, 2) * Dinv.GetAt(1, 1) * R.GetAt(1, 0))
794 Записывает в dRdF[6 * 9 + 0] значение (-R.GetAt(0, 1) * Dinv.GetAt(2, 1) * R.GetAt(2, 2) + R.GetAt(0, 1) * Dinv.GetAt(2, 2) * R.GetAt(2, 1) + R.GetAt(0, 2) * Dinv.GetAt(1, 1) * R.GetAt(2, 2) - R.GetAt(0, 2) * Dinv.GetAt(1, 2) * R.GetAt(2, 1))
795 Записывает в dRdF[7 * 9 + 0] значение (R.GetAt(0, 1) * Dinv.GetAt(2, 0) * R.GetAt(2, 2) - R.GetAt(0, 1) * Dinv.GetAt(2, 2) * R.GetAt(2, 0) - R.GetAt(0, 2) * Dinv.GetAt(1, 0) * R.GetAt(2, 2) + R.GetAt(0, 2) * Dinv.GetAt(1, 2) * R.GetAt(2, 0))
796 Записывает в dRdF[8 * 9 + 0] значение (-R.GetAt(0, 1) * Dinv.GetAt(2, 0) * R.GetAt(2, 1) + R.GetAt(0, 1) * Dinv.GetAt(2, 1) * R.GetAt(2, 0) + R.GetAt(0, 2) * Dinv.GetAt(1, 0) * R.GetAt(2, 1) - R.GetAt(0, 2) * Dinv.GetAt(1, 1) * R.GetAt(2, 0))
797 Записывает в dRdF[0 * 9 + 1] значение (R.GetAt(0, 0) * Dinv.GetAt(2, 1) * R.GetAt(0, 2) - R.GetAt(0, 0) * Dinv.GetAt(2, 2) * R.GetAt(0, 1) - R.GetAt(0, 2) * Dinv.GetAt(0, 1) * R.GetAt(0, 2) + R.GetAt(0, 2) * Dinv.GetAt(0, 2) * R.GetAt(0, 1))
798 Записывает в dRdF[1 * 9 + 1] значение (-R.GetAt(0, 0) * Dinv.GetAt(2, 0) * R.GetAt(0, 2) + R.GetAt(0, 0) * Dinv.GetAt(2, 2) * R.GetAt(0, 0) + R.GetAt(0, 2) * Dinv.GetAt(0, 0) * R.GetAt(0, 2) - R.GetAt(0, 2) * Dinv.GetAt(0, 2) * R.GetAt(0, 0))
799 Записывает в dRdF[2 * 9 + 1] значение (R.GetAt(0, 0) * Dinv.GetAt(2, 0) * R.GetAt(0, 1) - R.GetAt(0, 0) * Dinv.GetAt(2, 1) * R.GetAt(0, 0) - R.GetAt(0, 2) * Dinv.GetAt(0, 0) * R.GetAt(0, 1) + R.GetAt(0, 2) * Dinv.GetAt(0, 1) * R.GetAt(0, 0))
800 Записывает в dRdF[3 * 9 + 1] значение (R.GetAt(0, 0) * Dinv.GetAt(2, 1) * R.GetAt(1, 2) - R.GetAt(0, 0) * Dinv.GetAt(2, 2) * R.GetAt(1, 1) - R.GetAt(0, 2) * Dinv.GetAt(0, 1) * R.GetAt(1, 2) + R.GetAt(0, 2) * Dinv.GetAt(0, 2) * R.GetAt(1, 1))
801 Записывает в dRdF[4 * 9 + 1] значение (-R.GetAt(0, 0) * Dinv.GetAt(2, 0) * R.GetAt(1, 2) + R.GetAt(0, 0) * Dinv.GetAt(2, 2) * R.GetAt(1, 0) + R.GetAt(0, 2) * Dinv.GetAt(0, 0) * R.GetAt(1, 2) - R.GetAt(0, 2) * Dinv.GetAt(0, 2) * R.GetAt(1, 0))
802 Записывает в dRdF[5 * 9 + 1] значение (R.GetAt(0, 0) * Dinv.GetAt(2, 0) * R.GetAt(1, 1) - R.GetAt(0, 0) * Dinv.GetAt(2, 1) * R.GetAt(1, 0) - R.GetAt(0, 2) * Dinv.GetAt(0, 0) * R.GetAt(1, 1) + R.GetAt(0, 2) * Dinv.GetAt(0, 1) * R.GetAt(1, 0))
803 Записывает в dRdF[6 * 9 + 1] значение (R.GetAt(0, 0) * Dinv.GetAt(2, 1) * R.GetAt(2, 2) - R.GetAt(0, 0) * Dinv.GetAt(2, 2) * R.GetAt(2, 1) - R.GetAt(0, 2) * Dinv.GetAt(0, 1) * R.GetAt(2, 2) + R.GetAt(0, 2) * Dinv.GetAt(0, 2) * R.GetAt(2, 1))
804 Записывает в dRdF[7 * 9 + 1] значение (-R.GetAt(0, 0) * Dinv.GetAt(2, 0) * R.GetAt(2, 2) + R.GetAt(0, 0) * Dinv.GetAt(2, 2) * R.GetAt(2, 0) + R.GetAt(0, 2) * Dinv.GetAt(0, 0) * R.GetAt(2, 2) - R.GetAt(0, 2) * Dinv.GetAt(0, 2) * R.GetAt(2, 0))
805 Записывает в dRdF[8 * 9 + 1] значение (R.GetAt(0, 0) * Dinv.GetAt(2, 0) * R.GetAt(2, 1) - R.GetAt(0, 0) * Dinv.GetAt(2, 1) * R.GetAt(2, 0) - R.GetAt(0, 2) * Dinv.GetAt(0, 0) * R.GetAt(2, 1) + R.GetAt(0, 2) * Dinv.GetAt(0, 1) * R.GetAt(2, 0))
806 Записывает в dRdF[0 * 9 + 2] значение (-R.GetAt(0, 0) * Dinv.GetAt(1, 1) * R.GetAt(0, 2) + R.GetAt(0, 0) * Dinv.GetAt(1, 2) * R.GetAt(0, 1) + R.GetAt(0, 1) * Dinv.GetAt(0, 1) * R.GetAt(0, 2) - R.GetAt(0, 1) * Dinv.GetAt(0, 2) * R.GetAt(0, 1))
807 Записывает в dRdF[1 * 9 + 2] значение (R.GetAt(0, 0) * Dinv.GetAt(1, 0) * R.GetAt(0, 2) - R.GetAt(0, 0) * Dinv.GetAt(1, 2) * R.GetAt(0, 0) - R.GetAt(0, 1) * Dinv.GetAt(0, 0) * R.GetAt(0, 2) + R.GetAt(0, 1) * Dinv.GetAt(0, 2) * R.GetAt(0, 0))
808 Записывает в dRdF[2 * 9 + 2] значение (-R.GetAt(0, 0) * Dinv.GetAt(1, 0) * R.GetAt(0, 1) + R.GetAt(0, 0) * Dinv.GetAt(1, 1) * R.GetAt(0, 0) + R.GetAt(0, 1) * Dinv.GetAt(0, 0) * R.GetAt(0, 1) - R.GetAt(0, 1) * Dinv.GetAt(0, 1) * R.GetAt(0, 0))
809 Записывает в dRdF[3 * 9 + 2] значение (-R.GetAt(0, 0) * Dinv.GetAt(1, 1) * R.GetAt(1, 2) + R.GetAt(0, 0) * Dinv.GetAt(1, 2) * R.GetAt(1, 1) + R.GetAt(0, 1) * Dinv.GetAt(0, 1) * R.GetAt(1, 2) - R.GetAt(0, 1) * Dinv.GetAt(0, 2) * R.GetAt(1, 1))
810 Записывает в dRdF[4 * 9 + 2] значение (R.GetAt(0, 0) * Dinv.GetAt(1, 0) * R.GetAt(1, 2) - R.GetAt(0, 0) * Dinv.GetAt(1, 2) * R.GetAt(1, 0) - R.GetAt(0, 1) * Dinv.GetAt(0, 0) * R.GetAt(1, 2) + R.GetAt(0, 1) * Dinv.GetAt(0, 2) * R.GetAt(1, 0))
811 Записывает в dRdF[5 * 9 + 2] значение (-R.GetAt(0, 0) * Dinv.GetAt(1, 0) * R.GetAt(1, 1) + R.GetAt(0, 0) * Dinv.GetAt(1, 1) * R.GetAt(1, 0) + R.GetAt(0, 1) * Dinv.GetAt(0, 0) * R.GetAt(1, 1) - R.GetAt(0, 1) * Dinv.GetAt(0, 1) * R.GetAt(1, 0))
812 Записывает в dRdF[6 * 9 + 2] значение (-R.GetAt(0, 0) * Dinv.GetAt(1, 1) * R.GetAt(2, 2) + R.GetAt(0, 0) * Dinv.GetAt(1, 2) * R.GetAt(2, 1) + R.GetAt(0, 1) * Dinv.GetAt(0, 1) * R.GetAt(2, 2) - R.GetAt(0, 1) * Dinv.GetAt(0, 2) * R.GetAt(2, 1))
813 Записывает в dRdF[7 * 9 + 2] значение (R.GetAt(0, 0) * Dinv.GetAt(1, 0) * R.GetAt(2, 2) - R.GetAt(0, 0) * Dinv.GetAt(1, 2) * R.GetAt(2, 0) - R.GetAt(0, 1) * Dinv.GetAt(0, 0) * R.GetAt(2, 2) + R.GetAt(0, 1) * Dinv.GetAt(0, 2) * R.GetAt(2, 0))
814 Записывает в dRdF[8 * 9 + 2] значение (-R.GetAt(0, 0) * Dinv.GetAt(1, 0) * R.GetAt(2, 1) + R.GetAt(0, 0) * Dinv.GetAt(1, 1) * R.GetAt(2, 0) + R.GetAt(0, 1) * Dinv.GetAt(0, 0) * R.GetAt(2, 1) - R.GetAt(0, 1) * Dinv.GetAt(0, 1) * R.GetAt(2, 0))
815 Записывает в dRdF[0 * 9 + 3] значение (-R.GetAt(1, 1) * Dinv.GetAt(2, 1) * R.GetAt(0, 2) + R.GetAt(1, 1) * Dinv.GetAt(2, 2) * R.GetAt(0, 1) + R.GetAt(1, 2) * Dinv.GetAt(1, 1) * R.GetAt(0, 2) - R.GetAt(1, 2) * Dinv.GetAt(1, 2) * R.GetAt(0, 1))
816 Записывает в dRdF[1 * 9 + 3] значение (R.GetAt(1, 1) * Dinv.GetAt(2, 0) * R.GetAt(0, 2) - R.GetAt(1, 1) * Dinv.GetAt(2, 2) * R.GetAt(0, 0) - R.GetAt(1, 2) * Dinv.GetAt(1, 0) * R.GetAt(0, 2) + R.GetAt(1, 2) * Dinv.GetAt(1, 2) * R.GetAt(0, 0))
817 Записывает в dRdF[2 * 9 + 3] значение (-R.GetAt(1, 1) * Dinv.GetAt(2, 0) * R.GetAt(0, 1) + R.GetAt(1, 1) * Dinv.GetAt(2, 1) * R.GetAt(0, 0) + R.GetAt(1, 2) * Dinv.GetAt(1, 0) * R.GetAt(0, 1) - R.GetAt(1, 2) * Dinv.GetAt(1, 1) * R.GetAt(0, 0))
818 Записывает в dRdF[3 * 9 + 3] значение (-R.GetAt(1, 1) * Dinv.GetAt(2, 1) * R.GetAt(1, 2) + R.GetAt(1, 1) * Dinv.GetAt(2, 2) * R.GetAt(1, 1) + R.GetAt(1, 2) * Dinv.GetAt(1, 1) * R.GetAt(1, 2) - R.GetAt(1, 2) * Dinv.GetAt(1, 2) * R.GetAt(1, 1))
819 Записывает в dRdF[4 * 9 + 3] значение (R.GetAt(1, 1) * Dinv.GetAt(2, 0) * R.GetAt(1, 2) - R.GetAt(1, 1) * Dinv.GetAt(2, 2) * R.GetAt(1, 0) - R.GetAt(1, 2) * Dinv.GetAt(1, 0) * R.GetAt(1, 2) + R.GetAt(1, 2) * Dinv.GetAt(1, 2) * R.GetAt(1, 0))
820 Записывает в dRdF[5 * 9 + 3] значение (-R.GetAt(1, 1) * Dinv.GetAt(2, 0) * R.GetAt(1, 1) + R.GetAt(1, 1) * Dinv.GetAt(2, 1) * R.GetAt(1, 0) + R.GetAt(1, 2) * Dinv.GetAt(1, 0) * R.GetAt(1, 1) - R.GetAt(1, 2) * Dinv.GetAt(1, 1) * R.GetAt(1, 0))
821 Записывает в dRdF[6 * 9 + 3] значение (-R.GetAt(1, 1) * Dinv.GetAt(2, 1) * R.GetAt(2, 2) + R.GetAt(1, 1) * Dinv.GetAt(2, 2) * R.GetAt(2, 1) + R.GetAt(1, 2) * Dinv.GetAt(1, 1) * R.GetAt(2, 2) - R.GetAt(1, 2) * Dinv.GetAt(1, 2) * R.GetAt(2, 1))
822 Записывает в dRdF[7 * 9 + 3] значение (R.GetAt(1, 1) * Dinv.GetAt(2, 0) * R.GetAt(2, 2) - R.GetAt(1, 1) * Dinv.GetAt(2, 2) * R.GetAt(2, 0) - R.GetAt(1, 2) * Dinv.GetAt(1, 0) * R.GetAt(2, 2) + R.GetAt(1, 2) * Dinv.GetAt(1, 2) * R.GetAt(2, 0))
823 Записывает в dRdF[8 * 9 + 3] значение (-R.GetAt(1, 1) * Dinv.GetAt(2, 0) * R.GetAt(2, 1) + R.GetAt(1, 1) * Dinv.GetAt(2, 1) * R.GetAt(2, 0) + R.GetAt(1, 2) * Dinv.GetAt(1, 0) * R.GetAt(2, 1) - R.GetAt(1, 2) * Dinv.GetAt(1, 1) * R.GetAt(2, 0))
824 Записывает в dRdF[0 * 9 + 4] значение (R.GetAt(1, 0) * Dinv.GetAt(2, 1) * R.GetAt(0, 2) - R.GetAt(1, 0) * Dinv.GetAt(2, 2) * R.GetAt(0, 1) - R.GetAt(1, 2) * Dinv.GetAt(0, 1) * R.GetAt(0, 2) + R.GetAt(1, 2) * Dinv.GetAt(0, 2) * R.GetAt(0, 1))
825 Записывает в dRdF[1 * 9 + 4] значение (-R.GetAt(1, 0) * Dinv.GetAt(2, 0) * R.GetAt(0, 2) + R.GetAt(1, 0) * Dinv.GetAt(2, 2) * R.GetAt(0, 0) + R.GetAt(1, 2) * Dinv.GetAt(0, 0) * R.GetAt(0, 2) - R.GetAt(1, 2) * Dinv.GetAt(0, 2) * R.GetAt(0, 0))
826 Записывает в dRdF[2 * 9 + 4] значение (R.GetAt(1, 0) * Dinv.GetAt(2, 0) * R.GetAt(0, 1) - R.GetAt(1, 0) * Dinv.GetAt(2, 1) * R.GetAt(0, 0) - R.GetAt(1, 2) * Dinv.GetAt(0, 0) * R.GetAt(0, 1) + R.GetAt(1, 2) * Dinv.GetAt(0, 1) * R.GetAt(0, 0))
827 Записывает в dRdF[3 * 9 + 4] значение (R.GetAt(1, 0) * Dinv.GetAt(2, 1) * R.GetAt(1, 2) - R.GetAt(1, 0) * Dinv.GetAt(2, 2) * R.GetAt(1, 1) - R.GetAt(1, 2) * Dinv.GetAt(0, 1) * R.GetAt(1, 2) + R.GetAt(1, 2) * Dinv.GetAt(0, 2) * R.GetAt(1, 1))
828 Записывает в dRdF[4 * 9 + 4] значение (-R.GetAt(1, 0) * Dinv.GetAt(2, 0) * R.GetAt(1, 2) + R.GetAt(1, 0) * Dinv.GetAt(2, 2) * R.GetAt(1, 0) + R.GetAt(1, 2) * Dinv.GetAt(0, 0) * R.GetAt(1, 2) - R.GetAt(1, 2) * Dinv.GetAt(0, 2) * R.GetAt(1, 0))
829 Записывает в dRdF[5 * 9 + 4] значение (R.GetAt(1, 0) * Dinv.GetAt(2, 0) * R.GetAt(1, 1) - R.GetAt(1, 0) * Dinv.GetAt(2, 1) * R.GetAt(1, 0) - R.GetAt(1, 2) * Dinv.GetAt(0, 0) * R.GetAt(1, 1) + R.GetAt(1, 2) * Dinv.GetAt(0, 1) * R.GetAt(1, 0))
830 Записывает в dRdF[6 * 9 + 4] значение (R.GetAt(1, 0) * Dinv.GetAt(2, 1) * R.GetAt(2, 2) - R.GetAt(1, 0) * Dinv.GetAt(2, 2) * R.GetAt(2, 1) - R.GetAt(1, 2) * Dinv.GetAt(0, 1) * R.GetAt(2, 2) + R.GetAt(1, 2) * Dinv.GetAt(0, 2) * R.GetAt(2, 1))
831 Записывает в dRdF[7 * 9 + 4] значение (-R.GetAt(1, 0) * Dinv.GetAt(2, 0) * R.GetAt(2, 2) + R.GetAt(1, 0) * Dinv.GetAt(2, 2) * R.GetAt(2, 0) + R.GetAt(1, 2) * Dinv.GetAt(0, 0) * R.GetAt(2, 2) - R.GetAt(1, 2) * Dinv.GetAt(0, 2) * R.GetAt(2, 0))
832 Записывает в dRdF[8 * 9 + 4] значение (R.GetAt(1, 0) * Dinv.GetAt(2, 0) * R.GetAt(2, 1) - R.GetAt(1, 0) * Dinv.GetAt(2, 1) * R.GetAt(2, 0) - R.GetAt(1, 2) * Dinv.GetAt(0, 0) * R.GetAt(2, 1) + R.GetAt(1, 2) * Dinv.GetAt(0, 1) * R.GetAt(2, 0))
833 Записывает в dRdF[0 * 9 + 5] значение (-R.GetAt(1, 0) * Dinv.GetAt(1, 1) * R.GetAt(0, 2) + R.GetAt(1, 0) * Dinv.GetAt(1, 2) * R.GetAt(0, 1) + R.GetAt(1, 1) * Dinv.GetAt(0, 1) * R.GetAt(0, 2) - R.GetAt(1, 1) * Dinv.GetAt(0, 2) * R.GetAt(0, 1))
834 Записывает в dRdF[1 * 9 + 5] значение (R.GetAt(1, 0) * Dinv.GetAt(1, 0) * R.GetAt(0, 2) - R.GetAt(1, 0) * Dinv.GetAt(1, 2) * R.GetAt(0, 0) - R.GetAt(1, 1) * Dinv.GetAt(0, 0) * R.GetAt(0, 2) + R.GetAt(1, 1) * Dinv.GetAt(0, 2) * R.GetAt(0, 0))
835 Записывает в dRdF[2 * 9 + 5] значение (-R.GetAt(1, 0) * Dinv.GetAt(1, 0) * R.GetAt(0, 1) + R.GetAt(1, 0) * Dinv.GetAt(1, 1) * R.GetAt(0, 0) + R.GetAt(1, 1) * Dinv.GetAt(0, 0) * R.GetAt(0, 1) - R.GetAt(1, 1) * Dinv.GetAt(0, 1) * R.GetAt(0, 0))
836 Записывает в dRdF[3 * 9 + 5] значение (-R.GetAt(1, 0) * Dinv.GetAt(1, 1) * R.GetAt(1, 2) + R.GetAt(1, 0) * Dinv.GetAt(1, 2) * R.GetAt(1, 1) + R.GetAt(1, 1) * Dinv.GetAt(0, 1) * R.GetAt(1, 2) - R.GetAt(1, 1) * Dinv.GetAt(0, 2) * R.GetAt(1, 1))
837 Записывает в dRdF[4 * 9 + 5] значение (R.GetAt(1, 0) * Dinv.GetAt(1, 0) * R.GetAt(1, 2) - R.GetAt(1, 0) * Dinv.GetAt(1, 2) * R.GetAt(1, 0) - R.GetAt(1, 1) * Dinv.GetAt(0, 0) * R.GetAt(1, 2) + R.GetAt(1, 1) * Dinv.GetAt(0, 2) * R.GetAt(1, 0))
838 Записывает в dRdF[5 * 9 + 5] значение (-R.GetAt(1, 0) * Dinv.GetAt(1, 0) * R.GetAt(1, 1) + R.GetAt(1, 0) * Dinv.GetAt(1, 1) * R.GetAt(1, 0) + R.GetAt(1, 1) * Dinv.GetAt(0, 0) * R.GetAt(1, 1) - R.GetAt(1, 1) * Dinv.GetAt(0, 1) * R.GetAt(1, 0))
839 Записывает в dRdF[6 * 9 + 5] значение (-R.GetAt(1, 0) * Dinv.GetAt(1, 1) * R.GetAt(2, 2) + R.GetAt(1, 0) * Dinv.GetAt(1, 2) * R.GetAt(2, 1) + R.GetAt(1, 1) * Dinv.GetAt(0, 1) * R.GetAt(2, 2) - R.GetAt(1, 1) * Dinv.GetAt(0, 2) * R.GetAt(2, 1))
840 Записывает в dRdF[7 * 9 + 5] значение (R.GetAt(1, 0) * Dinv.GetAt(1, 0) * R.GetAt(2, 2) - R.GetAt(1, 0) * Dinv.GetAt(1, 2) * R.GetAt(2, 0) - R.GetAt(1, 1) * Dinv.GetAt(0, 0) * R.GetAt(2, 2) + R.GetAt(1, 1) * Dinv.GetAt(0, 2) * R.GetAt(2, 0))
841 Записывает в dRdF[8 * 9 + 5] значение (-R.GetAt(1, 0) * Dinv.GetAt(1, 0) * R.GetAt(2, 1) + R.GetAt(1, 0) * Dinv.GetAt(1, 1) * R.GetAt(2, 0) + R.GetAt(1, 1) * Dinv.GetAt(0, 0) * R.GetAt(2, 1) - R.GetAt(1, 1) * Dinv.GetAt(0, 1) * R.GetAt(2, 0))
842 Записывает в dRdF[0 * 9 + 6] значение (-R.GetAt(2, 1) * Dinv.GetAt(2, 1) * R.GetAt(0, 2) + R.GetAt(2, 1) * Dinv.GetAt(2, 2) * R.GetAt(0, 1) + R.GetAt(2, 2) * Dinv.GetAt(1, 1) * R.GetAt(0, 2) - R.GetAt(2, 2) * Dinv.GetAt(1, 2) * R.GetAt(0, 1))
843 Записывает в dRdF[1 * 9 + 6] значение (R.GetAt(2, 1) * Dinv.GetAt(2, 0) * R.GetAt(0, 2) - R.GetAt(2, 1) * Dinv.GetAt(2, 2) * R.GetAt(0, 0) - R.GetAt(2, 2) * Dinv.GetAt(1, 0) * R.GetAt(0, 2) + R.GetAt(2, 2) * Dinv.GetAt(1, 2) * R.GetAt(0, 0))
844 Записывает в dRdF[2 * 9 + 6] значение (-R.GetAt(2, 1) * Dinv.GetAt(2, 0) * R.GetAt(0, 1) + R.GetAt(2, 1) * Dinv.GetAt(2, 1) * R.GetAt(0, 0) + R.GetAt(2, 2) * Dinv.GetAt(1, 0) * R.GetAt(0, 1) - R.GetAt(2, 2) * Dinv.GetAt(1, 1) * R.GetAt(0, 0))
845 Записывает в dRdF[3 * 9 + 6] значение (-R.GetAt(2, 1) * Dinv.GetAt(2, 1) * R.GetAt(1, 2) + R.GetAt(2, 1) * Dinv.GetAt(2, 2) * R.GetAt(1, 1) + R.GetAt(2, 2) * Dinv.GetAt(1, 1) * R.GetAt(1, 2) - R.GetAt(2, 2) * Dinv.GetAt(1, 2) * R.GetAt(1, 1))
846 Записывает в dRdF[4 * 9 + 6] значение (R.GetAt(2, 1) * Dinv.GetAt(2, 0) * R.GetAt(1, 2) - R.GetAt(2, 1) * Dinv.GetAt(2, 2) * R.GetAt(1, 0) - R.GetAt(2, 2) * Dinv.GetAt(1, 0) * R.GetAt(1, 2) + R.GetAt(2, 2) * Dinv.GetAt(1, 2) * R.GetAt(1, 0))
847 Записывает в dRdF[5 * 9 + 6] значение (-R.GetAt(2, 1) * Dinv.GetAt(2, 0) * R.GetAt(1, 1) + R.GetAt(2, 1) * Dinv.GetAt(2, 1) * R.GetAt(1, 0) + R.GetAt(2, 2) * Dinv.GetAt(1, 0) * R.GetAt(1, 1) - R.GetAt(2, 2) * Dinv.GetAt(1, 1) * R.GetAt(1, 0))
848 Записывает в dRdF[6 * 9 + 6] значение (-R.GetAt(2, 1) * Dinv.GetAt(2, 1) * R.GetAt(2, 2) + R.GetAt(2, 1) * Dinv.GetAt(2, 2) * R.GetAt(2, 1) + R.GetAt(2, 2) * Dinv.GetAt(1, 1) * R.GetAt(2, 2) - R.GetAt(2, 2) * Dinv.GetAt(1, 2) * R.GetAt(2, 1))
849 Записывает в dRdF[7 * 9 + 6] значение (R.GetAt(2, 1) * Dinv.GetAt(2, 0) * R.GetAt(2, 2) - R.GetAt(2, 1) * Dinv.GetAt(2, 2) * R.GetAt(2, 0) - R.GetAt(2, 2) * Dinv.GetAt(1, 0) * R.GetAt(2, 2) + R.GetAt(2, 2) * Dinv.GetAt(1, 2) * R.GetAt(2, 0))
850 Записывает в dRdF[8 * 9 + 6] значение (-R.GetAt(2, 1) * Dinv.GetAt(2, 0) * R.GetAt(2, 1) + R.GetAt(2, 1) * Dinv.GetAt(2, 1) * R.GetAt(2, 0) + R.GetAt(2, 2) * Dinv.GetAt(1, 0) * R.GetAt(2, 1) - R.GetAt(2, 2) * Dinv.GetAt(1, 1) * R.GetAt(2, 0))
851 Записывает в dRdF[0 * 9 + 7] значение (R.GetAt(2, 0) * Dinv.GetAt(2, 1) * R.GetAt(0, 2) - R.GetAt(2, 0) * Dinv.GetAt(2, 2) * R.GetAt(0, 1) - R.GetAt(2, 2) * Dinv.GetAt(0, 1) * R.GetAt(0, 2) + R.GetAt(2, 2) * Dinv.GetAt(0, 2) * R.GetAt(0, 1))
852 Записывает в dRdF[1 * 9 + 7] значение (-R.GetAt(2, 0) * Dinv.GetAt(2, 0) * R.GetAt(0, 2) + R.GetAt(2, 0) * Dinv.GetAt(2, 2) * R.GetAt(0, 0) + R.GetAt(2, 2) * Dinv.GetAt(0, 0) * R.GetAt(0, 2) - R.GetAt(2, 2) * Dinv.GetAt(0, 2) * R.GetAt(0, 0))
853 Записывает в dRdF[2 * 9 + 7] значение (R.GetAt(2, 0) * Dinv.GetAt(2, 0) * R.GetAt(0, 1) - R.GetAt(2, 0) * Dinv.GetAt(2, 1) * R.GetAt(0, 0) - R.GetAt(2, 2) * Dinv.GetAt(0, 0) * R.GetAt(0, 1) + R.GetAt(2, 2) * Dinv.GetAt(0, 1) * R.GetAt(0, 0))
854 Записывает в dRdF[3 * 9 + 7] значение (R.GetAt(2, 0) * Dinv.GetAt(2, 1) * R.GetAt(1, 2) - R.GetAt(2, 0) * Dinv.GetAt(2, 2) * R.GetAt(1, 1) - R.GetAt(2, 2) * Dinv.GetAt(0, 1) * R.GetAt(1, 2) + R.GetAt(2, 2) * Dinv.GetAt(0, 2) * R.GetAt(1, 1))
855 Записывает в dRdF[4 * 9 + 7] значение (-R.GetAt(2, 0) * Dinv.GetAt(2, 0) * R.GetAt(1, 2) + R.GetAt(2, 0) * Dinv.GetAt(2, 2) * R.GetAt(1, 0) + R.GetAt(2, 2) * Dinv.GetAt(0, 0) * R.GetAt(1, 2) - R.GetAt(2, 2) * Dinv.GetAt(0, 2) * R.GetAt(1, 0))
856 Записывает в dRdF[5 * 9 + 7] значение (R.GetAt(2, 0) * Dinv.GetAt(2, 0) * R.GetAt(1, 1) - R.GetAt(2, 0) * Dinv.GetAt(2, 1) * R.GetAt(1, 0) - R.GetAt(2, 2) * Dinv.GetAt(0, 0) * R.GetAt(1, 1) + R.GetAt(2, 2) * Dinv.GetAt(0, 1) * R.GetAt(1, 0))
857 Записывает в dRdF[6 * 9 + 7] значение (R.GetAt(2, 0) * Dinv.GetAt(2, 1) * R.GetAt(2, 2) - R.GetAt(2, 0) * Dinv.GetAt(2, 2) * R.GetAt(2, 1) - R.GetAt(2, 2) * Dinv.GetAt(0, 1) * R.GetAt(2, 2) + R.GetAt(2, 2) * Dinv.GetAt(0, 2) * R.GetAt(2, 1))
858 Записывает в dRdF[7 * 9 + 7] значение (-R.GetAt(2, 0) * Dinv.GetAt(2, 0) * R.GetAt(2, 2) + R.GetAt(2, 0) * Dinv.GetAt(2, 2) * R.GetAt(2, 0) + R.GetAt(2, 2) * Dinv.GetAt(0, 0) * R.GetAt(2, 2) - R.GetAt(2, 2) * Dinv.GetAt(0, 2) * R.GetAt(2, 0))
859 Записывает в dRdF[8 * 9 + 7] значение (R.GetAt(2, 0) * Dinv.GetAt(2, 0) * R.GetAt(2, 1) - R.GetAt(2, 0) * Dinv.GetAt(2, 1) * R.GetAt(2, 0) - R.GetAt(2, 2) * Dinv.GetAt(0, 0) * R.GetAt(2, 1) + R.GetAt(2, 2) * Dinv.GetAt(0, 1) * R.GetAt(2, 0))
860 Записывает в dRdF[0 * 9 + 8] значение (-R.GetAt(2, 0) * Dinv.GetAt(1, 1) * R.GetAt(0, 2) + R.GetAt(2, 0) * Dinv.GetAt(1, 2) * R.GetAt(0, 1) + R.GetAt(2, 1) * Dinv.GetAt(0, 1) * R.GetAt(0, 2) - R.GetAt(2, 1) * Dinv.GetAt(0, 2) * R.GetAt(0, 1))
861 Записывает в dRdF[1 * 9 + 8] значение (R.GetAt(2, 0) * Dinv.GetAt(1, 0) * R.GetAt(0, 2) - R.GetAt(2, 0) * Dinv.GetAt(1, 2) * R.GetAt(0, 0) - R.GetAt(2, 1) * Dinv.GetAt(0, 0) * R.GetAt(0, 2) + R.GetAt(2, 1) * Dinv.GetAt(0, 2) * R.GetAt(0, 0))
862 Записывает в dRdF[2 * 9 + 8] значение (-R.GetAt(2, 0) * Dinv.GetAt(1, 0) * R.GetAt(0, 1) + R.GetAt(2, 0) * Dinv.GetAt(1, 1) * R.GetAt(0, 0) + R.GetAt(2, 1) * Dinv.GetAt(0, 0) * R.GetAt(0, 1) - R.GetAt(2, 1) * Dinv.GetAt(0, 1) * R.GetAt(0, 0))
863 Записывает в dRdF[3 * 9 + 8] значение (-R.GetAt(2, 0) * Dinv.GetAt(1, 1) * R.GetAt(1, 2) + R.GetAt(2, 0) * Dinv.GetAt(1, 2) * R.GetAt(1, 1) + R.GetAt(2, 1) * Dinv.GetAt(0, 1) * R.GetAt(1, 2) - R.GetAt(2, 1) * Dinv.GetAt(0, 2) * R.GetAt(1, 1))
864 Записывает в dRdF[4 * 9 + 8] значение (R.GetAt(2, 0) * Dinv.GetAt(1, 0) * R.GetAt(1, 2) - R.GetAt(2, 0) * Dinv.GetAt(1, 2) * R.GetAt(1, 0) - R.GetAt(2, 1) * Dinv.GetAt(0, 0) * R.GetAt(1, 2) + R.GetAt(2, 1) * Dinv.GetAt(0, 2) * R.GetAt(1, 0))
865 Записывает в dRdF[5 * 9 + 8] значение (-R.GetAt(2, 0) * Dinv.GetAt(1, 0) * R.GetAt(1, 1) + R.GetAt(2, 0) * Dinv.GetAt(1, 1) * R.GetAt(1, 0) + R.GetAt(2, 1) * Dinv.GetAt(0, 0) * R.GetAt(1, 1) - R.GetAt(2, 1) * Dinv.GetAt(0, 1) * R.GetAt(1, 0))
866 Записывает в dRdF[6 * 9 + 8] значение (-R.GetAt(2, 0) * Dinv.GetAt(1, 1) * R.GetAt(2, 2) + R.GetAt(2, 0) * Dinv.GetAt(1, 2) * R.GetAt(2, 1) + R.GetAt(2, 1) * Dinv.GetAt(0, 1) * R.GetAt(2, 2) - R.GetAt(2, 1) * Dinv.GetAt(0, 2) * R.GetAt(2, 1))
867 Записывает в dRdF[7 * 9 + 8] значение (R.GetAt(2, 0) * Dinv.GetAt(1, 0) * R.GetAt(2, 2) - R.GetAt(2, 0) * Dinv.GetAt(1, 2) * R.GetAt(2, 0) - R.GetAt(2, 1) * Dinv.GetAt(0, 0) * R.GetAt(2, 2) + R.GetAt(2, 1) * Dinv.GetAt(0, 2) * R.GetAt(2, 0))
868 Записывает в dRdF[8 * 9 + 8] значение (-R.GetAt(2, 0) * Dinv.GetAt(1, 0) * R.GetAt(2, 1) + R.GetAt(2, 0) * Dinv.GetAt(1, 1) * R.GetAt(2, 0) + R.GetAt(2, 1) * Dinv.GetAt(0, 0) * R.GetAt(2, 1) - R.GetAt(2, 1) * Dinv.GetAt(0, 1) * R.GetAt(2, 0))
```

<a id="sym-1417720"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 24 · function

```
Chaos::PMatrix::PMatrix()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1417721"></a>

## Chaos::PMatrix::~PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 25 · prototype

```
Chaos::PMatrix::~PMatrix()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417722"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 34 · function

```
Chaos::PMatrix::PMatrix(const TVector<FRealDouble,3> & C1,const TVector<FRealDouble,3> & C2)
```

AST · строки 34–42

```
36 Записывает в M[0] значение C1.X
37 Записывает в M[1] значение C1.Y
38 Записывает в M[2] значение C1.Z
39 Записывает в M[3] значение C2.X
40 Записывает в M[4] значение C2.Y
41 Записывает в M[5] значение C2.Z
```

<a id="sym-1417723"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 44 · function

```
Chaos::PMatrix::PMatrix(const FRealDouble x00,const FRealDouble x10,const FRealDouble x20,const FRealDouble x01,const FRealDouble x11,const FRealDouble x21)
```

AST · строки 44–52

```
46 Записывает в M[0] значение x00
47 Записывает в M[1] значение x10
48 Записывает в M[2] значение x20
49 Записывает в M[3] значение x01
50 Записывает в M[4] значение x11
51 Записывает в M[5] значение x21
```

<a id="sym-1417724"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 54 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::operator *(const TVector<FRealDouble,2> & Other)
```

AST · строки 54–60

```
56 Возвращает TVector<FRealDouble, 3>( M[0] * Other[0] + M[3] * Other[1], M[1] * Other[0] + M[4] * Other[1], M[2] * Other[0] + M[5] * Other[1])
```

<a id="sym-1417725"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 69 · function

```
Chaos::PMatrix::PMatrix(const TVector<FRealSingle,3> & C1,const TVector<FRealSingle,3> & C2)
```

AST · строки 69–77

```
71 Записывает в M[0] значение C1.X
72 Записывает в M[1] значение C1.Y
73 Записывает в M[2] значение C1.Z
74 Записывает в M[3] значение C2.X
75 Записывает в M[4] значение C2.Y
76 Записывает в M[5] значение C2.Z
```

<a id="sym-1417726"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 79 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x10,const FRealSingle x20,const FRealSingle x01,const FRealSingle x11,const FRealSingle x21)
```

AST · строки 79–87

```
81 Записывает в M[0] значение x00
82 Записывает в M[1] значение x10
83 Записывает в M[2] значение x20
84 Записывает в M[3] значение x01
85 Записывает в M[4] значение x11
86 Записывает в M[5] значение x21
```

<a id="sym-1417727"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 89 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00)
```

AST · строки 89–97

```
91 Записывает в M[0] значение x00
92 Записывает в M[1] значение x00
93 Записывает в M[2] значение x00
94 Записывает в M[3] значение x00
95 Записывает в M[4] значение x00
96 Записывает в M[5] значение x00
```

<a id="sym-1417728"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 99 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::operator *(const TVector<FRealSingle,2> & Other)
```

AST · строки 99–105

```
101 Возвращает TVector<FRealSingle, 3>( M[0] * Other[0] + M[3] * Other[1], M[1] * Other[0] + M[4] * Other[1], M[2] * Other[0] + M[5] * Other[1])
```

<a id="sym-1417729"></a>

## Chaos::PMatrix::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 107 · function

```
PMatrix<FRealSingle,3,2> Chaos::PMatrix::operator -(const PMatrix<FRealSingle,3,2> & Other) const
```

AST · строки 107–116

```
109 Возвращает PMatrix<FRealSingle, 3, 2>( M[0] - Other.M[0], M[1] - Other.M[1], M[2] - Other.M[2], M[3] - Other.M[3], M[4] - Other.M[4], M[5] - Other.M[5])
```

<a id="sym-1417730"></a>

## Chaos::PMatrix::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 118 · function

```
PMatrix<FRealSingle,3,2> Chaos::PMatrix::operator +(const PMatrix<FRealSingle,3,2> & Other) const
```

AST · строки 118–127

```
120 Возвращает PMatrix<FRealSingle, 3, 2>( M[0] + Other.M[0], M[1] + Other.M[1], M[2] + Other.M[2], M[3] + Other.M[3], M[4] + Other.M[4], M[5] + Other.M[5])
```

<a id="sym-1417731"></a>

## Chaos::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 129 · function

```
PMatrix<FRealSingle,3,2> Chaos::operator *(const FRealSingle OtherF,const PMatrix<FRealSingle,3,2> & OtherM)
```

AST · строки 129–138

```
131 Возвращает PMatrix<FRealSingle, 3, 2>( OtherF * OtherM.M[0], OtherF * OtherM.M[1], OtherF * OtherM.M[2], OtherF * OtherM.M[3], OtherF * OtherM.M[4], OtherF * OtherM.M[5])
```

<a id="sym-1417732"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 149 · function

```
Chaos::PMatrix::PMatrix(const FReal x00,const FReal x10,const FReal x01,const FReal x11)
```

AST · строки 149–155

```
151 Записывает в M[0] значение x00
152 Записывает в M[1] значение x10
153 Записывает в M[2] значение x01
154 Записывает в M[3] значение x11
```

<a id="sym-1417733"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 157 · function

```
Chaos::PMatrix::PMatrix(const FReal x00,const FReal x10,const FReal x11)
```

AST · строки 157–163

```
159 Записывает в M[0] значение x00
160 Записывает в M[1] значение x10
161 Записывает в M[2] значение x10
162 Записывает в M[3] значение x11
```

<a id="sym-1417734"></a>

## Chaos::PMatrix::SubtractDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 165 · function

```
PMatrix<FReal,2,2> Chaos::PMatrix::SubtractDiagonal(const FReal Scalar) const
```

AST · строки 165–172

```
167 Возвращает PMatrix<FReal, 2, 2>( M[0] - Scalar, M[1], M[2], M[3] - Scalar)
```

<a id="sym-1417735"></a>

## Chaos::PMatrix::TransformPosition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 174 · function

```
TVector<FReal,2> Chaos::PMatrix::TransformPosition(const TVector<FReal,2> & Other) const
```

AST · строки 174–179

```
176 Возвращает TVector<FReal, 2>( M[0] * Other.X + M[2] * Other.Y, M[1] * Other.X + M[3] * Other.Y)
```

<a id="sym-1417736"></a>

## Chaos::PMatrix::Inverse

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 181 · function

```
PMatrix<FReal,2,2> Chaos::PMatrix::Inverse() const
```

AST · строки 181–189

```
183 Объявляет — const FReal OneOverDeterminant = static_cast<FReal>(1.0) / (M[0] * M[3] - M[1] * M[2]);
184 Возвращает PMatrix<FReal, 2, 2>( OneOverDeterminant * M[3], -OneOverDeterminant * M[1], -OneOverDeterminant * M[2], OneOverDeterminant * M[0])
```

<a id="sym-1417737"></a>

## Chaos::PMatrix::GetTransposed

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 191 · function

```
PMatrix<FReal,2,2> Chaos::PMatrix::GetTransposed() const
```

AST · строки 191–194

```
193 Возвращает PMatrix<FReal, 2, 2>(M[0], M[2], M[1], M[3])
```

<a id="sym-1417738"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 203 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x10,const FRealSingle x01,const FRealSingle x11)
```

AST · строки 203–209

```
205 Записывает в M[0] значение x00
206 Записывает в M[1] значение x10
207 Записывает в M[2] значение x01
208 Записывает в M[3] значение x11
```

<a id="sym-1417739"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 211 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x10,const FRealSingle x11)
```

AST · строки 211–217

```
213 Записывает в M[0] значение x00
214 Записывает в M[1] значение x10
215 Записывает в M[2] значение x10
216 Записывает в M[3] значение x11
```

<a id="sym-1417740"></a>

## Chaos::PMatrix::SubtractDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 219 · function

```
PMatrix<FRealSingle,2,2> Chaos::PMatrix::SubtractDiagonal(const FRealSingle Scalar) const
```

AST · строки 219–226

```
221 Возвращает PMatrix<FRealSingle, 2, 2>( M[0] - Scalar, M[1], M[2], M[3] - Scalar)
```

<a id="sym-1417741"></a>

## Chaos::PMatrix::TransformPosition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 228 · function

```
TVector<FRealSingle,2> Chaos::PMatrix::TransformPosition(const TVector<FRealSingle,2> & Other) const
```

AST · строки 228–233

```
230 Возвращает TVector<FRealSingle, 2>( M[0] * Other.X + M[2] * Other.Y, M[1] * Other.X + M[3] * Other.Y)
```

<a id="sym-1417742"></a>

## Chaos::PMatrix::Inverse

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 235 · function

```
PMatrix<FRealSingle,2,2> Chaos::PMatrix::Inverse() const
```

AST · строки 235–243

```
237 Объявляет — const FRealSingle OneOverDeterminant = static_cast<FRealSingle>(1.0) / (M[0] * M[3] - M[1] * M[2]);
238 Возвращает PMatrix<FRealSingle, 2, 2>( OneOverDeterminant * M[3], -OneOverDeterminant * M[1], -OneOverDeterminant * M[2], OneOverDeterminant * M[0])
```

<a id="sym-1417743"></a>

## Chaos::PMatrix::GetTransposed

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 245 · function

```
PMatrix<FRealSingle,2,2> Chaos::PMatrix::GetTransposed() const
```

AST · строки 245–248

```
247 Возвращает PMatrix<FRealSingle, 2, 2>(M[0], M[2], M[1], M[3])
```

<a id="sym-1417744"></a>

## Chaos::PMatrix::Determinant

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 250 · function

```
FRealSingle Chaos::PMatrix::Determinant() const
```

AST · строки 250–253

```
252 Возвращает M[0] * M[3] - M[1] * M[2]
```

<a id="sym-1417745"></a>

## Chaos::PMatrix::GetAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 255 · function

```
FRealSingle Chaos::PMatrix::GetAt(int32 RowIndex,int32 ColIndex) const
```

AST · строки 255–258

```
257 Возвращает M[ColIndex * 2 + RowIndex]
```

<a id="sym-1417746"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 261 · function

```
PMatrix<FRealSingle,2,2> Chaos::PMatrix::operator *(const PMatrix<FRealSingle,2,2> & Other) const
```

AST · строки 261–268

```
263 Возвращает PMatrix<FRealSingle, 2, 2>( Other.M[0] * M[0] + Other.M[1] * M[2], M[1] * Other.M[0] + M[3] * Other.M[1], M[0] * Other.M[2] + M[2] * Other.M[3], M[1] * Other.M[2] + M[3] * Other.M[3])
```

<a id="sym-1417747"></a>

## Chaos::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 270 · function

```
PMatrix<FRealSingle,3,2> Chaos::operator *(const PMatrix<FRealSingle,3,2> & First,const PMatrix<FRealSingle,2,2> & Other)
```

AST · строки 270–279

```
272 Возвращает PMatrix<FRealSingle, 3, 2>( First.M[0] * Other.M[0] + First.M[3] * Other.M[1], First.M[1] * Other.M[0] + First.M[4] * Other.M[1], First.M[2] * Other.M[0] + First.M[5] * Other.M[1], First.M[0] * Other.M[2] + First.M[3] * Other.M[3], First.M[1] * Other.M[2] + First.M[4] * Other.M[3], First.M[2] * Other.M[2] + First.M[5] * Other.M[3])
```

<a id="sym-1417748"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 286 · function

```
Chaos::PMatrix::PMatrix()
```

AST · строки 286–287

```
287 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
287 Пустое тело функции.
```

<a id="sym-1417749"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 288 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x10,const FRealSingle x20,const FRealSingle x30,const FRealSingle x01,const FRealSingle x11,const FRealSingle x21,const FRealSingle x31,const FRealSingle x02,const FRealSingle x12,const FRealSingle x22,const FRealSingle x32,const FRealSingle x03,const FRealSingle x13,const FRealSingle x23,const FRealSingle x33)
```

AST · строки 288–307

```
289 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
291 Записывает в M[0][0] значение x00
292 Записывает в M[1][0] значение x10
293 Записывает в M[2][0] значение x20
294 Записывает в M[3][0] значение x30
295 Записывает в M[0][1] значение x01
296 Записывает в M[1][1] значение x11
297 Записывает в M[2][1] значение x21
298 Записывает в M[3][1] значение x31
299 Записывает в M[0][2] значение x02
300 Записывает в M[1][2] значение x12
301 Записывает в M[2][2] значение x22
302 Записывает в M[3][2] значение x32
303 Записывает в M[0][3] значение x03
304 Записывает в M[1][3] значение x13
305 Записывает в M[2][3] значение x23
306 Записывает в M[3][3] значение x33
```

<a id="sym-1417750"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 308 · function

```
Chaos::PMatrix::PMatrix(const UE::Math::TMatrix<FRealSingle> & Matrix)
```

AST · строки 308–311

```
309 Инициализирует — : UE::Math::TMatrix<FRealSingle>(Matrix)
310 Пустое тело функции.
```

<a id="sym-1417751"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 313 · function

```
Vector<FRealSingle,4> Chaos::PMatrix::operator *(const Vector<Chaos::FRealSingle,4> & Other)
```

AST · строки 313–320

```
315 Возвращает Vector<Chaos::FRealSingle, 4>( M[0][0] * Other[0] + M[0][1] * Other[1] + M[0][2] * Other[2] + M[0][3] * Other[3], M[1][0] * Other[0] + M[1][1] * Other[1] + M[1][2] * Other[2] + M[1][3] * Other[3], M[2][0] * Other[0] + M[2][1] * Other[1] + M[2][2] * Other[2] + M[2][3] * Other[3], M[3][0] * Other[0] + M[3][1] * Other[1] + M[3][2] * Other[2] + M[3][3] * Other[3])
```

<a id="sym-1417752"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 323 · function

```
PMatrix<FRealSingle,4,4> Chaos::PMatrix::operator *(const PMatrix<FRealSingle,4,4> & Other) const
```

AST с фрагментами · строки 323–326

```
325 Возвращает static_cast<const UE::Math::TMatrix<FRealSingle>*>(this)->operator*(static_cast<const UE::Math::TMatrix<FRealSingle>&>(Other))
```

<a id="sym-1417753"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 333 · function

```
Chaos::PMatrix::PMatrix()
```

AST · строки 333–334

```
334 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
334 Пустое тело функции.
```

<a id="sym-1417754"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 335 · function

```
Chaos::PMatrix::PMatrix(const FRealDouble x00,const FRealDouble x10,const FRealDouble x20,const FRealDouble x30,const FRealDouble x01,const FRealDouble x11,const FRealDouble x21,const FRealDouble x31,const FRealDouble x02,const FRealDouble x12,const FRealDouble x22,const FRealDouble x32,const FRealDouble x03,const FRealDouble x13,const FRealDouble x23,const FRealDouble x33)
```

AST · строки 335–354

```
336 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
338 Записывает в M[0][0] значение x00
339 Записывает в M[1][0] значение x10
340 Записывает в M[2][0] значение x20
341 Записывает в M[3][0] значение x30
342 Записывает в M[0][1] значение x01
343 Записывает в M[1][1] значение x11
344 Записывает в M[2][1] значение x21
345 Записывает в M[3][1] значение x31
346 Записывает в M[0][2] значение x02
347 Записывает в M[1][2] значение x12
348 Записывает в M[2][2] значение x22
349 Записывает в M[3][2] значение x32
350 Записывает в M[0][3] значение x03
351 Записывает в M[1][3] значение x13
352 Записывает в M[2][3] значение x23
353 Записывает в M[3][3] значение x33
```

<a id="sym-1417755"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 355 · function

```
Chaos::PMatrix::PMatrix(const UE::Math::TMatrix<FRealDouble> & Matrix)
```

AST · строки 355–358

```
356 Инициализирует — : UE::Math::TMatrix<FRealDouble>(Matrix)
357 Пустое тело функции.
```

<a id="sym-1417756"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 360 · function

```
Vector<FRealDouble,4> Chaos::PMatrix::operator *(const Vector<Chaos::FRealDouble,4> & Other)
```

AST · строки 360–367

```
362 Возвращает Vector<Chaos::FRealDouble, 4>( M[0][0] * Other[0] + M[0][1] * Other[1] + M[0][2] * Other[2] + M[0][3] * Other[3], M[1][0] * Other[0] + M[1][1] * Other[1] + M[1][2] * Other[2] + M[1][3] * Other[3], M[2][0] * Other[0] + M[2][1] * Other[1] + M[2][2] * Other[2] + M[2][3] * Other[3], M[3][0] * Other[0] + M[3][1] * Other[1] + M[3][2] * Other[2] + M[3][3] * Other[3])
```

<a id="sym-1417757"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 370 · function

```
PMatrix<FRealDouble,4,4> Chaos::PMatrix::operator *(const PMatrix<FRealDouble,4,4> & Other) const
```

AST с фрагментами · строки 370–373

```
372 Возвращает static_cast<const UE::Math::TMatrix<FRealDouble>*>(this)->operator*(static_cast<const UE::Math::TMatrix<FRealDouble>&>(Other))
```

<a id="sym-1417758"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 381 · function

```
Chaos::PMatrix::PMatrix()
```

AST · строки 381–382

```
382 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
382 Пустое тело функции.
```

<a id="sym-1417759"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 383 · function

```
Chaos::PMatrix::PMatrix(UE::Math::TMatrix<FRealDouble> && Other)
```

AST · строки 383–384

```
384 Инициализирует — : UE::Math::TMatrix<FRealDouble>(MoveTemp(Other))
384 Пустое тело функции.
```

<a id="sym-1417760"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 385 · function

```
Chaos::PMatrix::PMatrix(const UE::Math::TMatrix<FRealSingle> & Other)
```

AST · строки 385–386

```
386 Инициализирует — : UE::Math::TMatrix<FRealDouble>((UE::Math::TMatrix<FRealDouble>)Other)
386 Пустое тело функции.
```

<a id="sym-1417761"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 387 · function

```
Chaos::PMatrix::PMatrix(const UE::Math::TMatrix<FRealDouble> & Other)
```

AST · строки 387–388

```
388 Инициализирует — : UE::Math::TMatrix<FRealDouble>((UE::Math::TMatrix<FRealDouble>)Other)
388 Пустое тело функции.
```

<a id="sym-1417762"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 389 · function

```
Chaos::PMatrix::PMatrix(const FRealDouble x00,const FRealDouble x11,const FRealDouble x22)
```

AST · строки 389–409

```
390 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
392 Записывает в M[0][0] значение x00
393 Записывает в M[1][0] значение 0
394 Записывает в M[2][0] значение 0
395 Записывает в M[0][1] значение 0
396 Записывает в M[1][1] значение x11
397 Записывает в M[2][1] значение 0
398 Записывает в M[0][2] значение 0
399 Записывает в M[1][2] значение 0
400 Записывает в M[2][2] значение x22
402 Записывает в M[3][0] значение 0
403 Записывает в M[3][1] значение 0
404 Записывает в M[3][2] значение 0
405 Записывает в M[3][3] значение 1
406 Записывает в M[0][3] значение 0
407 Записывает в M[1][3] значение 0
408 Записывает в M[2][3] значение 0
```

<a id="sym-1417763"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 410 · function

```
Chaos::PMatrix::PMatrix(const TVector<FRealDouble,3> & Vector)
```

AST · строки 410–429

```
411 Инициализирует — : UE::Math::TMatrix<FReal>()
413 Записывает в M[0][0] значение Vector[0]
414 Записывает в M[1][0] значение 0
415 Записывает в M[2][0] значение 0
416 Записывает в M[0][1] значение 0
417 Записывает в M[1][1] значение Vector[1]
418 Записывает в M[2][1] значение 0
419 Записывает в M[0][2] значение 0
420 Записывает в M[1][2] значение 0
421 Записывает в M[2][2] значение Vector[2]
422 Записывает в M[3][0] значение 0
423 Записывает в M[3][1] значение 0
424 Записывает в M[3][2] значение 0
425 Записывает в M[3][3] значение 1
426 Записывает в M[0][3] значение 0
427 Записывает в M[1][3] значение 0
428 Записывает в M[2][3] значение 0
```

<a id="sym-1417764"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 430 · function

```
Chaos::PMatrix::PMatrix(const FRealDouble x00,const FRealDouble x10,const FRealDouble x20,const FRealDouble x11,const FRealDouble x21,const FRealDouble x22)
```

AST · строки 430–450

```
431 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
433 Записывает в M[0][0] значение x00
434 Записывает в M[1][0] значение x10
435 Записывает в M[2][0] значение x20
436 Записывает в M[0][1] значение x10
437 Записывает в M[1][1] значение x11
438 Записывает в M[2][1] значение x21
439 Записывает в M[0][2] значение x20
440 Записывает в M[1][2] значение x21
441 Записывает в M[2][2] значение x22
443 Записывает в M[3][0] значение 0
444 Записывает в M[3][1] значение 0
445 Записывает в M[3][2] значение 0
446 Записывает в M[3][3] значение 1
447 Записывает в M[0][3] значение 0
448 Записывает в M[1][3] значение 0
449 Записывает в M[2][3] значение 0
```

<a id="sym-1417765"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 451 · function

```
Chaos::PMatrix::PMatrix(const FRealDouble x00,const FRealDouble x10,const FRealDouble x20,const FRealDouble x01,const FRealDouble x11,const FRealDouble x21,const FRealDouble x02,const FRealDouble x12,const FRealDouble x22)
```

AST · строки 451–471

```
452 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
454 Записывает в M[0][0] значение x00
455 Записывает в M[1][0] значение x10
456 Записывает в M[2][0] значение x20
457 Записывает в M[0][1] значение x01
458 Записывает в M[1][1] значение x11
459 Записывает в M[2][1] значение x21
460 Записывает в M[0][2] значение x02
461 Записывает в M[1][2] значение x12
462 Записывает в M[2][2] значение x22
464 Записывает в M[3][0] значение 0
465 Записывает в M[3][1] значение 0
466 Записывает в M[3][2] значение 0
467 Записывает в M[3][3] значение 1
468 Записывает в M[0][3] значение 0
469 Записывает в M[1][3] значение 0
470 Записывает в M[2][3] значение 0
```

<a id="sym-1417766"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 472 · function

```
Chaos::PMatrix::PMatrix(const FRealDouble x)
```

AST · строки 472–492

```
473 Инициализирует — : UE::Math::TMatrix<FRealDouble>()
475 Записывает в M[0][0] значение x
476 Записывает в M[1][0] значение x
477 Записывает в M[2][0] значение x
478 Записывает в M[0][1] значение x
479 Записывает в M[1][1] значение x
480 Записывает в M[2][1] значение x
481 Записывает в M[0][2] значение x
482 Записывает в M[1][2] значение x
483 Записывает в M[2][2] значение x
485 Записывает в M[3][0] значение 0
486 Записывает в M[3][1] значение 0
487 Записывает в M[3][2] значение 0
488 Записывает в M[3][3] значение 1
489 Записывает в M[0][3] значение 0
490 Записывает в M[1][3] значение 0
491 Записывает в M[2][3] значение 0
```

<a id="sym-1417767"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 493 · function

```
Chaos::PMatrix::PMatrix(const TVector<FRealDouble,3> & C1,const TVector<FRealDouble,3> & C2,const TVector<FRealDouble,3> & C3)
```

AST · строки 493–512

```
495 Записывает в M[0][0] значение C1.X
496 Записывает в M[1][0] значение C1.Y
497 Записывает в M[2][0] значение C1.Z
498 Записывает в M[0][1] значение C2.X
499 Записывает в M[1][1] значение C2.Y
500 Записывает в M[2][1] значение C2.Z
501 Записывает в M[0][2] значение C3.X
502 Записывает в M[1][2] значение C3.Y
503 Записывает в M[2][2] значение C3.Z
505 Записывает в M[3][0] значение 0
506 Записывает в M[3][1] значение 0
507 Записывает в M[3][2] значение 0
508 Записывает в M[3][3] значение 1
509 Записывает в M[0][3] значение 0
510 Записывает в M[1][3] значение 0
511 Записывает в M[2][3] значение 0
```

<a id="sym-1417768"></a>

## Chaos::PMatrix::GetTransposed

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 514 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::GetTransposed() const
```

AST · строки 514–517

```
516 Возвращает PMatrix<FRealDouble, 3, 3>(M[0][0], M[0][1], M[0][2], M[1][0], M[1][1], M[1][2], M[2][0], M[2][1], M[2][2])
```

<a id="sym-1417769"></a>

## Chaos::PMatrix::Determinant

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 518 · function

```
FRealDouble Chaos::PMatrix::Determinant() const
```

AST · строки 518–521

```
520 Возвращает M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) - M[0][1] * (M[1][0] * M[2][2] - M[1][2] * M[2][0]) + M[0][2] * (M[1][0] * M[2][1] - M[1][1] * M[2][0])
```

<a id="sym-1417770"></a>

## Chaos::PMatrix::operator +=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 522 · function

```
PMatrix<FRealDouble,3,3> & Chaos::PMatrix::operator +=(const PMatrix<FRealDouble,3,3> & Other)
```

Границы Ctags · строки 522–534

```
524 Обновляет M[0][0] операцией += с Other.M[0][0]
525 Обновляет M[0][1] операцией += с Other.M[0][1]
526 Обновляет M[0][2] операцией += с Other.M[0][2]
527 Обновляет M[1][0] операцией += с Other.M[1][0]
528 Обновляет M[1][1] операцией += с Other.M[1][1]
529 Обновляет M[1][2] операцией += с Other.M[1][2]
530 Обновляет M[2][0] операцией += с Other.M[2][0]
531 Обновляет M[2][1] операцией += с Other.M[2][1]
532 Обновляет M[2][2] операцией += с Other.M[2][2]
533 Возвращает *this
```

<a id="sym-1417771"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 537 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::operator *(const TVector<FRealDouble,3> & Other) const
```

AST · строки 537–543

```
539 Возвращает TVector<FRealDouble, 3>( M[0][0] * Other[0] + M[0][1] * Other[1] + M[0][2] * Other[2], M[1][0] * Other[0] + M[1][1] * Other[1] + M[1][2] * Other[2], M[2][0] * Other[0] + M[2][1] * Other[1] + M[2][2] * Other[2])
```

<a id="sym-1417772"></a>

## Chaos::PMatrix::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 544 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::operator +(const PMatrix<FRealDouble,3,3> & Other) const
```

AST · строки 544–556

```
546 Возвращает PMatrix<FRealDouble, 3, 3>( M[0][0] + Other.M[0][0], M[1][0] + Other.M[1][0], M[2][0] + Other.M[2][0], M[0][1] + Other.M[0][1], M[1][1] + Other.M[1][1], M[2][1] + Other.M[2][1], M[0][2] + Other.M[0][2], M[1][2] + Other.M[1][2], M[2][2] + Other.M[2][2])
```

<a id="sym-1417773"></a>

## Chaos::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 557 · function

```
PMatrix<FRealDouble,3,3> Chaos::operator +(const PMatrix<FRealDouble,3,3> & Other)
```

AST · строки 557–560

```
559 Возвращает Other
```

<a id="sym-1417774"></a>

## Chaos::PMatrix::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 561 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::operator -(const PMatrix<FRealDouble,3,3> & Other) const
```

AST · строки 561–573

```
563 Возвращает PMatrix<FRealDouble, 3, 3>( M[0][0] - Other.M[0][0], M[1][0] - Other.M[1][0], M[2][0] - Other.M[2][0], M[0][1] - Other.M[0][1], M[1][1] - Other.M[1][1], M[2][1] - Other.M[2][1], M[0][2] - Other.M[0][2], M[1][2] - Other.M[1][2], M[2][2] - Other.M[2][2])
```

<a id="sym-1417775"></a>

## Chaos::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 574 · function

```
PMatrix<FRealDouble,3,3> Chaos::operator -(const PMatrix<FRealDouble,3,3> & Other)
```

AST · строки 574–586

```
576 Возвращает PMatrix<FRealDouble, 3, 3>( -Other.M[0][0], -Other.M[1][0], -Other.M[2][0], -Other.M[0][1], -Other.M[1][1], -Other.M[2][1], -Other.M[0][2], -Other.M[1][2], -Other.M[2][2])
```

<a id="sym-1417776"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 587 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::operator *(const PMatrix<FRealDouble,3,3> & Other) const
```

AST с фрагментами · строки 587–590

```
589 Возвращает static_cast<const UE::Math::TMatrix<FRealDouble>*>(this)->operator*(static_cast<const UE::Math::TMatrix<FRealDouble>&>(Other))
```

<a id="sym-1417777"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 592 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::operator *(const FRealDouble Other) const
```

AST · строки 592–604

```
594 Возвращает PMatrix<FRealDouble, 3, 3>( M[0][0] * Other, M[1][0] * Other, M[2][0] * Other, M[0][1] * Other, M[1][1] * Other, M[2][1] * Other, M[0][2] * Other, M[1][2] * Other, M[2][2] * Other)
```

<a id="sym-1417778"></a>

## Chaos::PMatrix::operator *=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 606 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::operator *=(const FRealDouble Other)
```

AST · строки 606–618

```
608 Обновляет M[0][0] операцией *= с Other
609 Обновляет M[0][1] операцией *= с Other
610 Обновляет M[0][2] операцией *= с Other
611 Обновляет M[1][0] операцией *= с Other
612 Обновляет M[1][1] операцией *= с Other
613 Обновляет M[1][2] операцией *= с Other
614 Обновляет M[2][0] операцией *= с Other
615 Обновляет M[2][1] операцией *= с Other
616 Обновляет M[2][2] операцией *= с Other
617 Возвращает *this
```

<a id="sym-1417779"></a>

## Chaos::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 619 · function

```
PMatrix<FRealDouble,3,3> Chaos::operator *(const FRealDouble OtherF,const PMatrix<FRealDouble,3,3> & OtherM)
```

AST · строки 619–622

```
621 Возвращает OtherM * OtherF
```

<a id="sym-1417780"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 623 · function

```
PMatrix<FRealDouble,3,2> Chaos::PMatrix::operator *(const PMatrix<FRealDouble,3,2> & Other) const
```

AST · строки 623–632

```
625 Возвращает PMatrix<FRealDouble, 3, 2>( M[0][0] * Other.M[0] + M[0][1] * Other.M[1] + M[0][2] * Other.M[2], M[1][0] * Other.M[0] + M[1][1] * Other.M[1] + M[1][2] * Other.M[2], M[2][0] * Other.M[0] + M[2][1] * Other.M[1] + M[2][2] * Other.M[2], M[0][0] * Other.M[3] + M[0][1] * Other.M[4] + M[0][2] * Other.M[5], M[1][0] * Other.M[3] + M[1][1] * Other.M[4] + M[1][2] * Other.M[5], M[2][0] * Other.M[3] + M[2][1] * Other.M[4] + M[2][2] * Other.M[5])
```

<a id="sym-1417781"></a>

## Chaos::PMatrix::SubtractDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 633 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::SubtractDiagonal(const FRealDouble Scalar) const
```

AST · строки 633–645

```
635 Возвращает PMatrix<FRealDouble, 3, 3>( M[0][0] - Scalar, M[1][0], M[2][0], M[0][1], M[1][1] - Scalar, M[2][1], M[0][2], M[1][2], M[2][2] - Scalar)
```

<a id="sym-1417782"></a>

## Chaos::PMatrix::SymmetricCofactorMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 646 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::SymmetricCofactorMatrix() const
```

AST · строки 646–655

```
648 Возвращает PMatrix<FRealDouble, 3, 3>( M[1][1] * M[2][2] - M[2][1] * M[2][1], M[2][1] * M[2][0] - M[1][0] * M[2][2], M[1][0] * M[2][1] - M[1][1] * M[2][0], M[0][0] * M[2][2] - M[2][0] * M[2][0], M[1][0] * M[2][0] - M[0][0] * M[2][1], M[0][0] * M[1][1] - M[1][0] * M[1][0])
```

<a id="sym-1417783"></a>

## Chaos::PMatrix::LargestColumnNormalized

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 656 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::LargestColumnNormalized() const
```

AST · строки 656–677

```
658 Объявляет — FRealDouble m10 = M[1][0] * M[1][0];
659 Объявляет — FRealDouble m20 = M[2][0] * M[2][0];
660 Объявляет — FRealDouble m21 = M[2][1] * M[2][1];
661 Объявляет — FRealDouble c0 = M[0][0] * M[0][0] + m10 + m20;
662 Объявляет — FRealDouble c1 = m10 + M[1][1] * M[1][1] + m21;
663 Объявляет — FRealDouble c2 = m20 + m21 + M[2][2] * M[2][2];
664 Если (c0 > c1 && c0 > c2)
666   Возвращает TVector<FRealDouble, 3>(M[0][0], M[1][0], M[2][0]) / FMath::Sqrt(c0)
668 Если (c1 > c2)
670   Возвращает TVector<FRealDouble, 3>(M[1][0], M[1][1], M[2][1]) / FMath::Sqrt(c1)
672 Если (c2 > 0)
674   Возвращает TVector<FRealDouble, 3>(M[2][0], M[2][1], M[2][2]) / FMath::Sqrt(c2)
676 Возвращает TVector<FRealDouble, 3>(1, 0, 0)
```

<a id="sym-1417784"></a>

## Chaos::PMatrix::GetAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 683 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::GetAxis(int32 AxisIndex) const
```

AST · строки 683–686

```
685 Возвращает TVector<FRealDouble, 3>(M[AxisIndex][0], M[AxisIndex][1], M[AxisIndex][2])
```

<a id="sym-1417785"></a>

## Chaos::PMatrix::SetAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 692 · function

```
void Chaos::PMatrix::SetAxis(int32 AxisIndex,const TVector<FRealDouble,3> & Axis)
```

AST · строки 692–698

```
694 Записывает в M[AxisIndex][0] значение Axis.X
695 Записывает в M[AxisIndex][1] значение Axis.Y
696 Записывает в M[AxisIndex][2] значение Axis.Z
697 Записывает в M[AxisIndex][3] значение 0
```

<a id="sym-1417786"></a>

## Chaos::PMatrix::GetRow

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 705 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::GetRow(int32 RowIndex) const
```

AST · строки 705–708

```
707 Возвращает TVector<FRealDouble, 3>(M[0][RowIndex], M[1][RowIndex], M[2][RowIndex])
```

<a id="sym-1417787"></a>

## Chaos::PMatrix::SetRow

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 715 · function

```
void Chaos::PMatrix::SetRow(int32 RowIndex,const TVector<FRealDouble,3> & V)
```

AST · строки 715–721

```
717 Записывает в M[0][RowIndex] значение V.X
718 Записывает в M[1][RowIndex] значение V.Y
719 Записывает в M[2][RowIndex] значение V.Z
720 Записывает в M[3][RowIndex] значение 0
```

<a id="sym-1417788"></a>

## Chaos::PMatrix::GetColumn

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 728 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::GetColumn(int32 ColumnIndex) const
```

Возвращает результат GetAxis с аргументами ColumnIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает GetAxis(ColumnIndex)
```

<a id="sym-1417789"></a>

## Chaos::PMatrix::SetColumn

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 738 · function

```
void Chaos::PMatrix::SetColumn(int32 ColumnIndex,const TVector<FRealDouble,3> & V)
```

Передаёт управление SetAxis с аргументами ColumnIndex, V. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает SetAxis(ColumnIndex, V)
```

<a id="sym-1417790"></a>

## Chaos::PMatrix::GetDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 746 · function

```
TVector<FRealDouble,3> Chaos::PMatrix::GetDiagonal() const
```

AST · строки 746–749

```
748 Возвращает TVector<FRealDouble, 3>(M[0][0], M[1][1], M[2][2])
```

<a id="sym-1417791"></a>

## Chaos::PMatrix::GetAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 751 · function

```
FRealDouble Chaos::PMatrix::GetAt(int32 RowIndex,int32 ColIndex) const
```

AST · строки 751–754

```
753 Возвращает M[ColIndex][RowIndex]
```

<a id="sym-1417792"></a>

## Chaos::PMatrix::SetAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 756 · function

```
void Chaos::PMatrix::SetAt(int32 RowIndex,int32 ColIndex,FRealDouble V)
```

AST · строки 756–759

```
758 Записывает в M[ColIndex][RowIndex] значение V
```

<a id="sym-1417793"></a>

## Chaos::PMatrix::FromDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 764 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::FromDiagonal(const TVector<FRealDouble,3> & D)
```

AST · строки 764–767

```
766 Возвращает PMatrix<FRealDouble, 3, 3>(D.X, D.Y, D.Z)
```

<a id="sym-1417794"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 771 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::operator *(const PMatrix<FRealDouble,3,3> & Other)
```

AST · строки 771–783

```
773 Возвращает PMatrix<FRealDouble, 3, 3>( M[0][0] * Other.M[0][0] + M[0][1] * Other.M[1][0] + M[0][2] * Other.M[2][0], M[1][0] * Other.M[0][0] + M[1][1] * Other.M[1][0] + M[1][2] * Other.M[2][0], M[2][0] * Other.M[0][0] + M[2][1] * Other.M[1][0] + M[2][2] * Other.M[2][0], M[0][0] * Other.M[0][1] + M[0][1] * Other.M[1][1] + M[0][2] * Other.M[2][1], M[1][0] * Other.M[0][1] + M[1][1] * Other.M[1][1] + M[1][2] * Other.M[2][1], M[2][0] * Other.M[0][1] + M[2][1] * Other.M[1][1] + M[2][2] * Other.M[2][1], M[0][0] * Other.M[0][2] + M[0][1] * Other.M[1][2] + M[0][2] * Other.M[2][2], M[1][0] * Other.M[0][2] + M[1][1] * Other.M[1][2] + M[1][2] * Other.M[2][2], M[2][0] * Other.M[0][2] + M[2][1] * Other.M[1][2] + M[2][2] * Other.M[2][2])
```

<a id="sym-1417795"></a>

## Chaos::PMatrix::Equals

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 785 · function

```
bool Chaos::PMatrix::Equals(const PMatrix<FRealDouble,3,3> & Other,FRealDouble Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 785–797

```
787 Возвращает true && (FMath::Abs(Other.M[0][0] - M[0][0]) <= Tolerance) && (FMath::Abs(Other.M[0][1] - M[0][1]) <= Tolerance) && (FMath::Abs(Other.M[0][2] - M[0][2]) <= Tolerance) && (FMath::Abs(Other.M[1][0] - M[1][0]) <= Tolerance) && (FMath::Abs(Other.M[1][1] - M[1][1]) <= Tolerance) && (FMath::Abs(Other.M[1][2] - M[1][2]) <= Tolerance) && (FMath::Abs(Other.M[2][0] - M[2][0]) <= Tolerance) && (FMath::Abs(Other.M[2][1] - M[2][1]) <= Tolerance) && (FMath::Abs(Other.M[2][2] - M[2][2]) <= Tolerance)
```

<a id="sym-1417796"></a>

## Chaos::PMatrix::OuterProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 800 · function

```
PMatrix<FRealDouble,3,3> Chaos::PMatrix::OuterProduct(const TVector<FRealDouble,3> & X,const TVector<FRealDouble,3> & Y)
```

AST · строки 800–812

```
802 Возвращает PMatrix<FRealDouble, 3, 3>( X[0] * Y[0], X[1] * Y[0], X[2] * Y[0], X[0] * Y[1], X[1] * Y[1], X[2] * Y[1], X[0] * Y[2], X[1] * Y[2], X[2] * Y[2])
```

<a id="sym-1417797"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 822 · function

```
Chaos::PMatrix::PMatrix()
```

AST · строки 822–823

```
823 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
823 Пустое тело функции.
```

<a id="sym-1417798"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 824 · function

```
Chaos::PMatrix::PMatrix(UE::Math::TMatrix<FRealSingle> && Other)
```

AST · строки 824–825

```
825 Инициализирует — : UE::Math::TMatrix<FRealSingle>(MoveTemp(Other))
825 Пустое тело функции.
```

<a id="sym-1417799"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 826 · function

```
Chaos::PMatrix::PMatrix(const UE::Math::TMatrix<FRealSingle> & Other)
```

AST · строки 826–827

```
827 Инициализирует — : UE::Math::TMatrix<FRealSingle>((UE::Math::TMatrix<FRealSingle>)Other)
827 Пустое тело функции.
```

<a id="sym-1417800"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 828 · function

```
Chaos::PMatrix::PMatrix(const UE::Math::TMatrix<FRealDouble> & Other)
```

AST · строки 828–829

```
829 Инициализирует — : UE::Math::TMatrix<FRealSingle>((UE::Math::TMatrix<FRealSingle>)Other)
829 Пустое тело функции.
```

<a id="sym-1417801"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 830 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x11,const FRealSingle x22)
```

AST · строки 830–850

```
831 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
833 Записывает в M[0][0] значение x00
834 Записывает в M[1][0] значение 0
835 Записывает в M[2][0] значение 0
836 Записывает в M[0][1] значение 0
837 Записывает в M[1][1] значение x11
838 Записывает в M[2][1] значение 0
839 Записывает в M[0][2] значение 0
840 Записывает в M[1][2] значение 0
841 Записывает в M[2][2] значение x22
843 Записывает в M[3][0] значение 0
844 Записывает в M[3][1] значение 0
845 Записывает в M[3][2] значение 0
846 Записывает в M[3][3] значение 1
847 Записывает в M[0][3] значение 0
848 Записывает в M[1][3] значение 0
849 Записывает в M[2][3] значение 0
```

<a id="sym-1417802"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 851 · function

```
Chaos::PMatrix::PMatrix(const TVector<FRealSingle,3> & Vector)
```

AST · строки 851–870

```
852 Инициализирует — : UE::Math::TMatrix<FReal>()
854 Записывает в M[0][0] значение Vector[0]
855 Записывает в M[1][0] значение 0
856 Записывает в M[2][0] значение 0
857 Записывает в M[0][1] значение 0
858 Записывает в M[1][1] значение Vector[1]
859 Записывает в M[2][1] значение 0
860 Записывает в M[0][2] значение 0
861 Записывает в M[1][2] значение 0
862 Записывает в M[2][2] значение Vector[2]
863 Записывает в M[3][0] значение 0
864 Записывает в M[3][1] значение 0
865 Записывает в M[3][2] значение 0
866 Записывает в M[3][3] значение 1
867 Записывает в M[0][3] значение 0
868 Записывает в M[1][3] значение 0
869 Записывает в M[2][3] значение 0
```

<a id="sym-1417803"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 871 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x10,const FRealSingle x20,const FRealSingle x11,const FRealSingle x21,const FRealSingle x22)
```

AST · строки 871–891

```
872 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
874 Записывает в M[0][0] значение x00
875 Записывает в M[1][0] значение x10
876 Записывает в M[2][0] значение x20
877 Записывает в M[0][1] значение x10
878 Записывает в M[1][1] значение x11
879 Записывает в M[2][1] значение x21
880 Записывает в M[0][2] значение x20
881 Записывает в M[1][2] значение x21
882 Записывает в M[2][2] значение x22
884 Записывает в M[3][0] значение 0
885 Записывает в M[3][1] значение 0
886 Записывает в M[3][2] значение 0
887 Записывает в M[3][3] значение 1
888 Записывает в M[0][3] значение 0
889 Записывает в M[1][3] значение 0
890 Записывает в M[2][3] значение 0
```

<a id="sym-1417804"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 892 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x00,const FRealSingle x10,const FRealSingle x20,const FRealSingle x01,const FRealSingle x11,const FRealSingle x21,const FRealSingle x02,const FRealSingle x12,const FRealSingle x22)
```

AST · строки 892–912

```
893 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
895 Записывает в M[0][0] значение x00
896 Записывает в M[1][0] значение x10
897 Записывает в M[2][0] значение x20
898 Записывает в M[0][1] значение x01
899 Записывает в M[1][1] значение x11
900 Записывает в M[2][1] значение x21
901 Записывает в M[0][2] значение x02
902 Записывает в M[1][2] значение x12
903 Записывает в M[2][2] значение x22
905 Записывает в M[3][0] значение 0
906 Записывает в M[3][1] значение 0
907 Записывает в M[3][2] значение 0
908 Записывает в M[3][3] значение 1
909 Записывает в M[0][3] значение 0
910 Записывает в M[1][3] значение 0
911 Записывает в M[2][3] значение 0
```

<a id="sym-1417805"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 913 · function

```
Chaos::PMatrix::PMatrix(const FRealSingle x)
```

AST · строки 913–933

```
914 Инициализирует — : UE::Math::TMatrix<FRealSingle>()
916 Записывает в M[0][0] значение x
917 Записывает в M[1][0] значение x
918 Записывает в M[2][0] значение x
919 Записывает в M[0][1] значение x
920 Записывает в M[1][1] значение x
921 Записывает в M[2][1] значение x
922 Записывает в M[0][2] значение x
923 Записывает в M[1][2] значение x
924 Записывает в M[2][2] значение x
926 Записывает в M[3][0] значение 0
927 Записывает в M[3][1] значение 0
928 Записывает в M[3][2] значение 0
929 Записывает в M[3][3] значение 1
930 Записывает в M[0][3] значение 0
931 Записывает в M[1][3] значение 0
932 Записывает в M[2][3] значение 0
```

<a id="sym-1417806"></a>

## Chaos::PMatrix::PMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 934 · function

```
Chaos::PMatrix::PMatrix(const TVector<FRealSingle,3> & C1,const TVector<FRealSingle,3> & C2,const TVector<FRealSingle,3> & C3)
```

AST · строки 934–953

```
936 Записывает в M[0][0] значение C1.X
937 Записывает в M[1][0] значение C1.Y
938 Записывает в M[2][0] значение C1.Z
939 Записывает в M[0][1] значение C2.X
940 Записывает в M[1][1] значение C2.Y
941 Записывает в M[2][1] значение C2.Z
942 Записывает в M[0][2] значение C3.X
943 Записывает в M[1][2] значение C3.Y
944 Записывает в M[2][2] значение C3.Z
946 Записывает в M[3][0] значение 0
947 Записывает в M[3][1] значение 0
948 Записывает в M[3][2] значение 0
949 Записывает в M[3][3] значение 1
950 Записывает в M[0][3] значение 0
951 Записывает в M[1][3] значение 0
952 Записывает в M[2][3] значение 0
```

<a id="sym-1417807"></a>

## Chaos::PMatrix::GetTransposed

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 955 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::GetTransposed() const
```

AST · строки 955–958

```
957 Возвращает PMatrix<FRealSingle, 3, 3>(M[0][0], M[0][1], M[0][2], M[1][0], M[1][1], M[1][2], M[2][0], M[2][1], M[2][2])
```

<a id="sym-1417808"></a>

## Chaos::PMatrix::Determinant

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 959 · function

```
FRealSingle Chaos::PMatrix::Determinant() const
```

AST · строки 959–962

```
961 Возвращает M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) - M[0][1] * (M[1][0] * M[2][2] - M[1][2] * M[2][0]) + M[0][2] * (M[1][0] * M[2][1] - M[1][1] * M[2][0])
```

<a id="sym-1417809"></a>

## Chaos::PMatrix::operator +=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 963 · function

```
PMatrix<FRealSingle,3,3> & Chaos::PMatrix::operator +=(const PMatrix<FRealSingle,3,3> & Other)
```

Границы Ctags · строки 963–975

```
965 Обновляет M[0][0] операцией += с Other.M[0][0]
966 Обновляет M[0][1] операцией += с Other.M[0][1]
967 Обновляет M[0][2] операцией += с Other.M[0][2]
968 Обновляет M[1][0] операцией += с Other.M[1][0]
969 Обновляет M[1][1] операцией += с Other.M[1][1]
970 Обновляет M[1][2] операцией += с Other.M[1][2]
971 Обновляет M[2][0] операцией += с Other.M[2][0]
972 Обновляет M[2][1] операцией += с Other.M[2][1]
973 Обновляет M[2][2] операцией += с Other.M[2][2]
974 Возвращает *this
```

<a id="sym-1417810"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 978 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::operator *(const TVector<FRealSingle,3> & Other) const
```

AST · строки 978–984

```
980 Возвращает TVector<FRealSingle, 3>( M[0][0] * Other[0] + M[0][1] * Other[1] + M[0][2] * Other[2], M[1][0] * Other[0] + M[1][1] * Other[1] + M[1][2] * Other[2], M[2][0] * Other[0] + M[2][1] * Other[1] + M[2][2] * Other[2])
```

<a id="sym-1417811"></a>

## Chaos::PMatrix::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 985 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::operator +(const PMatrix<FRealSingle,3,3> & Other) const
```

AST · строки 985–997

```
987 Возвращает PMatrix<FRealSingle, 3, 3>( M[0][0] + Other.M[0][0], M[1][0] + Other.M[1][0], M[2][0] + Other.M[2][0], M[0][1] + Other.M[0][1], M[1][1] + Other.M[1][1], M[2][1] + Other.M[2][1], M[0][2] + Other.M[0][2], M[1][2] + Other.M[1][2], M[2][2] + Other.M[2][2])
```

<a id="sym-1417812"></a>

## Chaos::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 998 · function

```
PMatrix<FRealSingle,3,3> Chaos::operator +(const PMatrix<FRealSingle,3,3> & Other)
```

AST · строки 998–1001

```
1000 Возвращает Other
```

<a id="sym-1417813"></a>

## Chaos::PMatrix::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1002 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::operator -(const PMatrix<FRealSingle,3,3> & Other) const
```

AST · строки 1002–1014

```
1004 Возвращает PMatrix<FRealSingle, 3, 3>( M[0][0] - Other.M[0][0], M[1][0] - Other.M[1][0], M[2][0] - Other.M[2][0], M[0][1] - Other.M[0][1], M[1][1] - Other.M[1][1], M[2][1] - Other.M[2][1], M[0][2] - Other.M[0][2], M[1][2] - Other.M[1][2], M[2][2] - Other.M[2][2])
```

<a id="sym-1417814"></a>

## Chaos::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1015 · function

```
PMatrix<FRealSingle,3,3> Chaos::operator -(const PMatrix<FRealSingle,3,3> & Other)
```

AST · строки 1015–1027

```
1017 Возвращает PMatrix<FRealSingle, 3, 3>( -Other.M[0][0], -Other.M[1][0], -Other.M[2][0], -Other.M[0][1], -Other.M[1][1], -Other.M[2][1], -Other.M[0][2], -Other.M[1][2], -Other.M[2][2])
```

<a id="sym-1417815"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1028 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::operator *(const PMatrix<FRealSingle,3,3> & Other) const
```

AST с фрагментами · строки 1028–1031

```
1030 Возвращает static_cast<const UE::Math::TMatrix<FRealSingle>*>(this)->operator*(static_cast<const UE::Math::TMatrix<FRealSingle>&>(Other))
```

<a id="sym-1417816"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1033 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::operator *(const FRealSingle Other) const
```

AST · строки 1033–1045

```
1035 Возвращает PMatrix<FRealSingle, 3, 3>( M[0][0] * Other, M[1][0] * Other, M[2][0] * Other, M[0][1] * Other, M[1][1] * Other, M[2][1] * Other, M[0][2] * Other, M[1][2] * Other, M[2][2] * Other)
```

<a id="sym-1417817"></a>

## Chaos::PMatrix::operator *=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1047 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::operator *=(const FRealSingle Other)
```

AST · строки 1047–1059

```
1049 Обновляет M[0][0] операцией *= с Other
1050 Обновляет M[0][1] операцией *= с Other
1051 Обновляет M[0][2] операцией *= с Other
1052 Обновляет M[1][0] операцией *= с Other
1053 Обновляет M[1][1] операцией *= с Other
1054 Обновляет M[1][2] операцией *= с Other
1055 Обновляет M[2][0] операцией *= с Other
1056 Обновляет M[2][1] операцией *= с Other
1057 Обновляет M[2][2] операцией *= с Other
1058 Возвращает *this
```

<a id="sym-1417818"></a>

## Chaos::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1060 · function

```
PMatrix<FRealSingle,3,3> Chaos::operator *(const FRealSingle OtherF,const PMatrix<FRealSingle,3,3> & OtherM)
```

AST · строки 1060–1063

```
1062 Возвращает OtherM * OtherF
```

<a id="sym-1417819"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1064 · function

```
PMatrix<FRealSingle,3,2> Chaos::PMatrix::operator *(const PMatrix<FRealSingle,3,2> & Other) const
```

AST · строки 1064–1073

```
1066 Возвращает PMatrix<FRealSingle, 3, 2>( M[0][0] * Other.M[0] + M[0][1] * Other.M[1] + M[0][2] * Other.M[2], M[1][0] * Other.M[0] + M[1][1] * Other.M[1] + M[1][2] * Other.M[2], M[2][0] * Other.M[0] + M[2][1] * Other.M[1] + M[2][2] * Other.M[2], M[0][0] * Other.M[3] + M[0][1] * Other.M[4] + M[0][2] * Other.M[5], M[1][0] * Other.M[3] + M[1][1] * Other.M[4] + M[1][2] * Other.M[5], M[2][0] * Other.M[3] + M[2][1] * Other.M[4] + M[2][2] * Other.M[5])
```

<a id="sym-1417820"></a>

## Chaos::PMatrix::SubtractDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1074 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::SubtractDiagonal(const FRealSingle Scalar) const
```

AST · строки 1074–1086

```
1076 Возвращает PMatrix<FRealSingle, 3, 3>( M[0][0] - Scalar, M[1][0], M[2][0], M[0][1], M[1][1] - Scalar, M[2][1], M[0][2], M[1][2], M[2][2] - Scalar)
```

<a id="sym-1417821"></a>

## Chaos::PMatrix::SymmetricCofactorMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1087 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::SymmetricCofactorMatrix() const
```

AST · строки 1087–1096

```
1089 Возвращает PMatrix<FRealSingle, 3, 3>( M[1][1] * M[2][2] - M[2][1] * M[2][1], M[2][1] * M[2][0] - M[1][0] * M[2][2], M[1][0] * M[2][1] - M[1][1] * M[2][0], M[0][0] * M[2][2] - M[2][0] * M[2][0], M[1][0] * M[2][0] - M[0][0] * M[2][1], M[0][0] * M[1][1] - M[1][0] * M[1][0])
```

<a id="sym-1417822"></a>

## Chaos::PMatrix::LargestColumnNormalized

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1097 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::LargestColumnNormalized() const
```

AST · строки 1097–1118

```
1099 Объявляет — FRealSingle m10 = M[1][0] * M[1][0];
1100 Объявляет — FRealSingle m20 = M[2][0] * M[2][0];
1101 Объявляет — FRealSingle m21 = M[2][1] * M[2][1];
1102 Объявляет — FRealSingle c0 = M[0][0] * M[0][0] + m10 + m20;
1103 Объявляет — FRealSingle c1 = m10 + M[1][1] * M[1][1] + m21;
1104 Объявляет — FRealSingle c2 = m20 + m21 + M[2][2] * M[2][2];
1105 Если (c0 > c1 && c0 > c2)
1107   Возвращает TVector<FRealSingle, 3>(M[0][0], M[1][0], M[2][0]) / FMath::Sqrt(c0)
1109 Если (c1 > c2)
1111   Возвращает TVector<FRealSingle, 3>(M[1][0], M[1][1], M[2][1]) / FMath::Sqrt(c1)
1113 Если (c2 > 0)
1115   Возвращает TVector<FRealSingle, 3>(M[2][0], M[2][1], M[2][2]) / FMath::Sqrt(c2)
1117 Возвращает TVector<FRealSingle, 3>(1, 0, 0)
```

<a id="sym-1417823"></a>

## Chaos::PMatrix::GetAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1124 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::GetAxis(int32 AxisIndex) const
```

AST · строки 1124–1127

```
1126 Возвращает TVector<FRealSingle, 3>(M[AxisIndex][0], M[AxisIndex][1], M[AxisIndex][2])
```

<a id="sym-1417824"></a>

## Chaos::PMatrix::SetAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1133 · function

```
void Chaos::PMatrix::SetAxis(int32 AxisIndex,const TVector<FRealSingle,3> & Axis)
```

AST · строки 1133–1139

```
1135 Записывает в M[AxisIndex][0] значение Axis.X
1136 Записывает в M[AxisIndex][1] значение Axis.Y
1137 Записывает в M[AxisIndex][2] значение Axis.Z
1138 Записывает в M[AxisIndex][3] значение 0
```

<a id="sym-1417825"></a>

## Chaos::PMatrix::GetRow

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1146 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::GetRow(int32 RowIndex) const
```

AST · строки 1146–1149

```
1148 Возвращает TVector<FRealSingle, 3>(M[0][RowIndex], M[1][RowIndex], M[2][RowIndex])
```

<a id="sym-1417826"></a>

## Chaos::PMatrix::SetRow

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1156 · function

```
void Chaos::PMatrix::SetRow(int32 RowIndex,const TVector<FRealSingle,3> & V)
```

AST · строки 1156–1162

```
1158 Записывает в M[0][RowIndex] значение V.X
1159 Записывает в M[1][RowIndex] значение V.Y
1160 Записывает в M[2][RowIndex] значение V.Z
1161 Записывает в M[3][RowIndex] значение 0
```

<a id="sym-1417827"></a>

## Chaos::PMatrix::GetColumn

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1169 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::GetColumn(int32 ColumnIndex) const
```

Возвращает результат GetAxis с аргументами ColumnIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает GetAxis(ColumnIndex)
```

<a id="sym-1417828"></a>

## Chaos::PMatrix::SetColumn

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1179 · function

```
void Chaos::PMatrix::SetColumn(int32 ColumnIndex,const TVector<FRealSingle,3> & V)
```

Передаёт управление SetAxis с аргументами ColumnIndex, V. Сам вызов записан как отдельная инструкция.

AST · строки 1179–1182

```
1181 Вызывает SetAxis(ColumnIndex, V)
```

<a id="sym-1417829"></a>

## Chaos::PMatrix::GetDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1187 · function

```
TVector<FRealSingle,3> Chaos::PMatrix::GetDiagonal() const
```

AST · строки 1187–1190

```
1189 Возвращает TVector<FRealSingle, 3>(M[0][0], M[1][1], M[2][2])
```

<a id="sym-1417830"></a>

## Chaos::PMatrix::GetAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1192 · function

```
FRealSingle Chaos::PMatrix::GetAt(int32 RowIndex,int32 ColIndex) const
```

AST · строки 1192–1195

```
1194 Возвращает M[ColIndex][RowIndex]
```

<a id="sym-1417831"></a>

## Chaos::PMatrix::SetAt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1197 · function

```
void Chaos::PMatrix::SetAt(int32 RowIndex,int32 ColIndex,FRealSingle V)
```

AST · строки 1197–1200

```
1199 Записывает в M[ColIndex][RowIndex] значение V
```

<a id="sym-1417832"></a>

## Chaos::PMatrix::FromDiagonal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1205 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::FromDiagonal(const TVector<FRealSingle,3> & D)
```

AST · строки 1205–1208

```
1207 Возвращает PMatrix<FRealSingle, 3, 3>(D.X, D.Y, D.Z)
```

<a id="sym-1417833"></a>

## Chaos::PMatrix::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1212 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::operator *(const PMatrix<FRealSingle,3,3> & Other)
```

AST · строки 1212–1224

```
1214 Возвращает PMatrix<FRealSingle, 3, 3>( M[0][0] * Other.M[0][0] + M[0][1] * Other.M[1][0] + M[0][2] * Other.M[2][0], M[1][0] * Other.M[0][0] + M[1][1] * Other.M[1][0] + M[1][2] * Other.M[2][0], M[2][0] * Other.M[0][0] + M[2][1] * Other.M[1][0] + M[2][2] * Other.M[2][0], M[0][0] * Other.M[0][1] + M[0][1] * Other.M[1][1] + M[0][2] * Other.M[2][1], M[1][0] * Other.M[0][1] + M[1][1] * Other.M[1][1] + M[1][2] * Other.M[2][1], M[2][0] * Other.M[0][1] + M[2][1] * Other.M[1][1] + M[2][2] * Other.M[2][1], M[0][0] * Other.M[0][2] + M[0][1] * Other.M[1][2] + M[0][2] * Other.M[2][2], M[1][0] * Other.M[0][2] + M[1][1] * Other.M[1][2] + M[1][2] * Other.M[2][2], M[2][0] * Other.M[0][2] + M[2][1] * Other.M[1][2] + M[2][2] * Other.M[2][2])
```

<a id="sym-1417834"></a>

## Chaos::PMatrix::Equals

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1226 · function

```
bool Chaos::PMatrix::Equals(const PMatrix<FRealSingle,3,3> & Other,FRealSingle Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 1226–1238

```
1228 Возвращает true && (FMath::Abs(Other.M[0][0] - M[0][0]) <= Tolerance) && (FMath::Abs(Other.M[0][1] - M[0][1]) <= Tolerance) && (FMath::Abs(Other.M[0][2] - M[0][2]) <= Tolerance) && (FMath::Abs(Other.M[1][0] - M[1][0]) <= Tolerance) && (FMath::Abs(Other.M[1][1] - M[1][1]) <= Tolerance) && (FMath::Abs(Other.M[1][2] - M[1][2]) <= Tolerance) && (FMath::Abs(Other.M[2][0] - M[2][0]) <= Tolerance) && (FMath::Abs(Other.M[2][1] - M[2][1]) <= Tolerance) && (FMath::Abs(Other.M[2][2] - M[2][2]) <= Tolerance)
```

<a id="sym-1417835"></a>

## Chaos::PMatrix::OuterProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Matrix.h, строка 1241 · function

```
PMatrix<FRealSingle,3,3> Chaos::PMatrix::OuterProduct(const TVector<FRealSingle,3> & X,const TVector<FRealSingle,3> & Y)
```

AST · строки 1241–1253

```
1243 Возвращает PMatrix<FRealSingle, 3, 3>( X[0] * Y[0], X[1] * Y[0], X[2] * Y[0], X[0] * Y[1], X[1] * Y[1], X[2] * Y[1], X[0] * Y[2], X[1] * Y[2], X[2] * Y[2])
```

<a id="sym-1417836"></a>

## Chaos::TObjectPool::TObjectPool

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 34 · function

```
Chaos::TObjectPool::TObjectPool(int32 InNumPerBlock,int32 InitialBlocks=1)
```

AST · строки 34–38

```
35 Инициализирует — : NumPerBlock(InNumPerBlock)
37 Вызывает ReserveBlocks(InitialBlocks)
```

<a id="sym-1417837"></a>

## Chaos::TObjectPool::~TObjectPool

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 40 · function

```
Chaos::TObjectPool::~TObjectPool()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Reset()
```

<a id="sym-1417838"></a>

## Chaos::TObjectPool::TObjectPool

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 48 · prototype

```
Chaos::TObjectPool::TObjectPool()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417839"></a>

## Chaos::TObjectPool::TObjectPool

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 49 · prototype

```
Chaos::TObjectPool::TObjectPool(const TObjectPool &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417840"></a>

## Chaos::TObjectPool::TObjectPool

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 50 · prototype

```
Chaos::TObjectPool::TObjectPool(TObjectPool &&)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417841"></a>

## Chaos::TObjectPool::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 51 · prototype

```
TObjectPool & Chaos::TObjectPool::operator =(const TObjectPool &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1417842"></a>

## Chaos::TObjectPool::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 52 · prototype

```
TObjectPool & Chaos::TObjectPool::operator =(TObjectPool &&)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1417843"></a>

## Chaos::TObjectPool::Alloc

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 64 · function

```
FPtr Chaos::TObjectPool::Alloc(TArgs &&...Args)
```

AST · строки 64–108

```
67 Если (FreeCount == 0)
70   Объявляет — ObjectType* NewPtr = AddBlock().GetNextFree();
71   Вызывает Construct<ObjectType>(NewPtr, Forward<TArgs>(Args)...)
72   Операция — --FreeCount
73   Возвращает NewPtr
77 Вызывает check(Blocks.Num() > 0)
79 Если (Blocks[0].IsFull())
82   Объявляет — int32 SelectedIndex = INDEX_NONE;
83   Объявляет — int32 SelectedNumFree = TNumericLimits<int32>::Max();
84   Цикл — for (int32 Index = 0; Index < Blocks.Num(); ++Index)
86     Объявляет — const int32 BlockNumFree = Blocks[Index].NumFree;
87     Если ((BlockNumFree > 0) && (BlockNumFree < SelectedNumFree))
89       Записывает в SelectedNumFree значение BlockNumFree
90       Записывает в SelectedIndex значение Index
95   Вызывает checkf(SelectedIndex != INDEX_NONE, TEXT("Could not find an empty block"))
96   Вызывает Swap(Blocks[0], Blocks[SelectedIndex])
101 Вызывает FPlatformMisc::MemoryBarrier()
104 Объявляет — ObjectType* NewPtr = Blocks[0].GetNextFree();
105 Вызывает Construct<ObjectType>(NewPtr, Forward<TArgs>(Args)...)
106 Операция — --FreeCount
107 Возвращает NewPtr
```

<a id="sym-1417844"></a>

## Chaos::TObjectPool::Free

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 119 · function

```
void Chaos::TObjectPool::Free(FPtr Object)
```

AST · строки 119–124

```
121 Объявляет — int32 BlockIndex = FindBlock(Object);
122 Вызывает Blocks[BlockIndex].Free(Object)
123 Операция — ++FreeCount
```

<a id="sym-1417845"></a>

## Chaos::TObjectPool::Reset

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 132 · function

```
void Chaos::TObjectPool::Reset()
```

AST · строки 132–140

```
134 Перебор — for(FBlock& B : Blocks)
136   Вызывает B.Reset()
139 Записывает в FreeCount значение Blocks.Num() * NumPerBlock
```

<a id="sym-1417846"></a>

## Chaos::TObjectPool::GetNumAllocatedBlocks

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 145 · function

```
int32 Chaos::TObjectPool::GetNumAllocatedBlocks() const
```

Возвращает результат Blocks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает Blocks.Num()
```

<a id="sym-1417847"></a>

## Chaos::TObjectPool::GetNumPerBlock

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 153 · function

```
int32 Chaos::TObjectPool::GetNumPerBlock() const
```

AST · строки 153–156

```
155 Возвращает NumPerBlock
```

<a id="sym-1417848"></a>

## Chaos::TObjectPool::GetAllocatedSize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 161 · function

```
int32 Chaos::TObjectPool::GetAllocatedSize() const
```

AST · строки 161–164

```
163 Возвращает (PaddedItemSize * NumPerBlock) * Blocks.Num()
```

<a id="sym-1417849"></a>

## Chaos::TObjectPool::ShrinkTo

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 172 · function

```
void Chaos::TObjectPool::ShrinkTo(int32 NumDesiredEmptyBlocks)
```

AST · строки 172–192

```
174 Объявляет — int32 CurrentNumEmpty = 0;
175 Объявляет — int32 Index = 0;
176 Цикл с условием — while(Index < Blocks.Num())
178   Если (Blocks[Index].IsEmpty())
180     Если (CurrentNumEmpty < NumDesiredEmptyBlocks)
182       Операция — ++CurrentNumEmpty
184     Иначе
186       Вызывает Blocks.RemoveAtSwap(Index)
187       Переходит к следующей итерации — continue;
190   Операция — ++Index
```

<a id="sym-1417850"></a>

## Chaos::TObjectPool::ReserveBlocks

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 200 · function

```
void Chaos::TObjectPool::ReserveBlocks(int32 NumBlocks)
```

AST · строки 200–206

```
202 Цикл с условием — while(NumBlocks > Blocks.Num())
204   Вызывает AddBlock()
```

<a id="sym-1417851"></a>

## Chaos::TObjectPool::ReserveItems

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 217 · function

```
void Chaos::TObjectPool::ReserveItems(int32 NumItems)
```

AST · строки 217–223

```
219 Объявляет — const int32 ItemsSize = NumItems * PaddedItemSize;
220 Объявляет — const int32 BlockSize = NumPerBlock * PaddedItemSize;
221 Объявляет — const int32 NumBlocks = int32(FMath::CeilToInt(static_cast<double>(ItemsSize) / BlockSize));
222 Вызывает ReserveBlocks(NumBlocks)
```

<a id="sym-1417852"></a>

## Chaos::TObjectPool::GetRatio

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 230 · function

```
float Chaos::TObjectPool::GetRatio() const
```

AST · строки 230–233

```
232 Возвращает static_cast<float>(sizeof(ObjectType)) / PaddedItemSize
```

<a id="sym-1417853"></a>

## Chaos::TObjectPool::GetNumAllocated

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 238 · function

```
int32 Chaos::TObjectPool::GetNumAllocated() const
```

AST · строки 238–241

```
240 Возвращает GetCapacity() - GetNumFree()
```

<a id="sym-1417854"></a>

## Chaos::TObjectPool::GetNumFree

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 247 · function

```
int32 Chaos::TObjectPool::GetNumFree() const
```

AST · строки 247–250

```
249 Возвращает FreeCount
```

<a id="sym-1417855"></a>

## Chaos::TObjectPool::GetCapacity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 256 · function

```
int32 Chaos::TObjectPool::GetCapacity() const
```

AST · строки 256–259

```
258 Возвращает Capacity
```

<a id="sym-1417856"></a>

## Chaos::TObjectPool::TItem::TItem

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 267 · function

```
Chaos::TObjectPool::TItem::TItem()
```

AST · строки 267–269

```
268 Инициализирует — : NextFree(INDEX_NONE)
269 Пустое тело функции.
```

<a id="sym-1417857"></a>

## Chaos::TObjectPool::TItem::SetLive

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 278 · function

```
void Chaos::TObjectPool::TItem::SetLive(bool)
```

AST · строки 278–279

```
279 Пустое тело функции.
```

<a id="sym-1417858"></a>

## Chaos::TObjectPool::TItem::TItem

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 289 · function

```
Chaos::TObjectPool::TItem::TItem()
```

AST · строки 289–291

```
290 Инициализирует — : NextFree(INDEX_NONE)
291 Пустое тело функции.
```

<a id="sym-1417859"></a>

## Chaos::TObjectPool::TItem::SetLive

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 304 · function

```
void Chaos::TObjectPool::TItem::SetLive(bool bInLive)
```

Выполняет присваивание bLive из bInLive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 304–307

```
306 Записывает в bLive значение bInLive
```

<a id="sym-1417860"></a>

## Chaos::TObjectPool::FBlock::FBlock

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 321 · prototype

```
Chaos::TObjectPool::FBlock::FBlock()
```

Явное объявление · строки 321–321

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1417861"></a>

## Chaos::TObjectPool::FBlock::FBlock

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 323 · function

```
Chaos::TObjectPool::FBlock::FBlock(int32 InNum)
```

AST · строки 323–329

```
324 Инициализирует — : Begin(static_cast<FItem*>(FMemory::Malloc(PaddedItemSize * InNum, ItemAlign))) , Next(Begin) , NumInBlock(InNum) , NumFree(NumInBlock)
328 Пустое тело функции.
```

<a id="sym-1417862"></a>

## Chaos::TObjectPool::FBlock::~FBlock

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 331 · function

```
Chaos::TObjectPool::FBlock::~FBlock()
```

AST · строки 331–337

```
333 Вызывает check(Begin)
336 Вызывает FMemory::Free(Begin)
```

<a id="sym-1417863"></a>

## Chaos::TObjectPool::FBlock::GetNextFree

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 339 · function

```
FPtr Chaos::TObjectPool::FBlock::GetNextFree()
```

AST · строки 339–367

```
341 Если (FreeList != INDEX_NONE)
344   Объявляет — FItem* NewItem = Begin + FreeList;
345   Записывает в FreeList значение NewItem->NextFree
346   Записывает в NewItem->NextFree значение INDEX_NONE
347   Операция — --NumFree
349   Возвращает &NewItem->Object
352 Если (NumValid < NumInBlock)
354   Объявляет — FItem* NewItem = Next++;
355   Записывает в NewItem->NextFree значение INDEX_NONE
356   Вызывает NewItem->SetLive(false)
358   Операция — --NumFree
359   Операция — ++NumValid
361   Возвращает &NewItem->Object
364 Вызывает checkf(false, TEXT("Attempt to request a free item from a full block (Freelist is empty, NumValid is %d, NumInBlock is %d, NumFree is %d)"), NumValid, NumInBlock, NumFree)
366 Возвращает nullptr
```

<a id="sym-1417864"></a>

## Chaos::TObjectPool::FBlock::Free

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 369 · function

```
void Chaos::TObjectPool::FBlock::Free(ObjectType * Object)
```

AST · строки 369–389

```
371 Вызывает checkf(Owns(Object), TEXT("A pointer was passed to an object pool block that it does not own."))
374 Вызывает ConditionalDestruct<ObjectType>(Object)
377 Объявляет — FItem* const AsItem = reinterpret_cast<FItem*>(Object);
378 Объявляет — const UPTRINT Offset = reinterpret_cast<UPTRINT>(AsItem) - reinterpret_cast<UPTRINT>(Begin);
379 Объявляет — const UPTRINT IndexInBlock = Offset / PaddedItemSize;
382 Если (FreeList != INDEX_NONE)
384   Записывает в AsItem->NextFree значение FreeList
387 Записывает в FreeList значение (int32)IndexInBlock
388 Операция — ++NumFree
```

<a id="sym-1417865"></a>

## Chaos::TObjectPool::FBlock::Reset

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 391 · function

```
void Chaos::TObjectPool::FBlock::Reset()
```

AST · строки 391–399

```
393 Вызывает DestructAll()
395 Записывает в Next значение Begin
396 Записывает в NumFree значение NumInBlock
397 Записывает в FreeList значение INDEX_NONE
398 Записывает в NumValid значение 0
```

<a id="sym-1417866"></a>

## Chaos::TObjectPool::FBlock::DestructAll

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 401 · function

```
void Chaos::TObjectPool::FBlock::DestructAll()
```

AST · строки 401–408

```
403 Цикл — for(int32 i = 0; i < NumValid; ++i)
405   Объявляет — FItem* ToDestroy = Begin + i;
406   Вызывает ConditionalDestruct<ObjectType>(&ToDestroy->Object)
```

<a id="sym-1417867"></a>

## Chaos::TObjectPool::FBlock::Owns

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 410 · function

```
bool Chaos::TObjectPool::FBlock::Owns(ObjectType * InPtr) const
```

AST · строки 410–415

```
412 Объявляет — FItem* AsItem = reinterpret_cast<FItem*>(InPtr);
414 Возвращает AsItem >= Begin && AsItem < Begin + NumInBlock
```

<a id="sym-1417868"></a>

## Chaos::TObjectPool::FBlock::IsEmpty

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 417 · function

```
bool Chaos::TObjectPool::FBlock::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumFree и правого операнда NumInBlock.

AST · строки 417–420

```
419 Возвращает NumFree == NumInBlock
```

<a id="sym-1417869"></a>

## Chaos::TObjectPool::FBlock::IsFull

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 422 · function

```
bool Chaos::TObjectPool::FBlock::IsFull() const
```

Результат определяет оператор == для левого операнда NumFree и правого операнда 0.

AST · строки 422–425

```
424 Возвращает NumFree == 0
```

<a id="sym-1417870"></a>

## Chaos::TObjectPool::AddBlock

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 446 · function

```
FBlock & Chaos::TObjectPool::AddBlock()
```

Границы Ctags · строки 446–455

```
448 Вызывает Blocks.Emplace(NumPerBlock)
451 Обновляет Capacity операцией += с NumPerBlock
452 Обновляет FreeCount операцией += с NumPerBlock
454 Возвращает Blocks.Last()
```

<a id="sym-1417871"></a>

## Chaos::TObjectPool::FindBlock

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 463 · function

```
int32 Chaos::TObjectPool::FindBlock(ObjectType * InPtr)
```

AST · строки 463–475

```
465 Цикл — for(int32 i = 0; i < Blocks.Num(); ++i)
467   Если (Blocks[i].Owns(InPtr))
469     Возвращает i
473 Вызывает checkf(false, TEXT("A pointer was passed to an object pool method that it does not own."))
474 Возвращает INDEX_NONE
```

<a id="sym-1417872"></a>

## Chaos::TObjectPool::Construct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 489 · function

```
ObjectType * Chaos::TObjectPool::Construct(ObjectType * At,TArgs &&...Args)
```

AST · строки 489–494

```
491 Операция — new (At) ObjectType(Forward<TArgs>(Args)...)
493 Возвращает At
```

<a id="sym-1417873"></a>

## Chaos::TObjectPool::Construct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 508 · function

```
ObjectType * Chaos::TObjectPool::Construct(ObjectType * At,TArgs &&...Args)
```

AST · строки 508–516

```
510 Операция — new (At) ObjectType(Forward<TArgs>(Args)...)
512 Объявляет — FItem* AsItem = reinterpret_cast<FItem*>(At);
513 Записывает в AsItem->bLive значение true
515 Возвращает At
```

<a id="sym-1417874"></a>

## Chaos::TObjectPool::ConditionalDestruct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 528 · function

```
void Chaos::TObjectPool::ConditionalDestruct(ObjectType * At)
```

AST · строки 528–540

```
530 Вызывает checkSlow(At)
534 Объявляет — FItem* AsItem = reinterpret_cast<FItem*>(At);
535 Если (AsItem->bLive)
537   Вызывает At->~ObjectType()
538   Записывает в AsItem->bLive значение false
```

<a id="sym-1417875"></a>

## Chaos::TObjectPool::ConditionalDestruct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 550 · function

```
void Chaos::TObjectPool::ConditionalDestruct(ObjectType *)
```

AST · строки 550–551

```
551 Пустое тело функции.
```

<a id="sym-1417876"></a>

## Chaos::TObjectPoolDeleter::TObjectPoolDeleter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 571 · function

```
Chaos::TObjectPoolDeleter::TObjectPoolDeleter()
```

AST · строки 571–574

```
572 Инициализирует — : Pool(nullptr)
573 Пустое тело функции.
```

<a id="sym-1417877"></a>

## Chaos::TObjectPoolDeleter::TObjectPoolDeleter

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 576 · function

```
Chaos::TObjectPoolDeleter::TObjectPoolDeleter(FObjectPool & InPool)
```

AST · строки 576–579

```
577 Инициализирует — : Pool(&InPool)
578 Пустое тело функции.
```

<a id="sym-1417878"></a>

## Chaos::TObjectPoolDeleter::operator ()

Source/Runtime/Experimental/ChaosCore/Public/Chaos/ObjectPool.h, строка 581 · function

```
void Chaos::TObjectPoolDeleter::operator ()(FObject * Object)
```

AST · строки 581–588

```
583 Если (Object != nullptr)
585   Вызывает check(Pool != nullptr)
586   Вызывает Pool->Free(Object)
```

<a id="sym-1417879"></a>

## Chaos::Pair::Pair

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Pair.h, строка 9 · function

```
Chaos::Pair::Pair()
```

AST · строки 9–10

```
10 Пустое тело функции.
```

<a id="sym-1417880"></a>

## Chaos::Pair::Pair

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Pair.h, строка 11 · function

```
Chaos::Pair::Pair(const T1 & First,const T2 & Second)
```

AST · строки 11–13

```
12 Инициализирует — : First(First), Second(Second)
13 Пустое тело функции.
```

<a id="sym-1417881"></a>

## Chaos::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Pair.h, строка 19 · function

```
bool Chaos::operator ==(const Pair<T1,T2> & First,const Pair<T1,T2> & Second)
```

AST · строки 19–22

```
21 Возвращает First.First == Second.First && First.Second == Second.Second
```

<a id="sym-1417882"></a>

## Chaos::operator <

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Pair.h, строка 25 · function

```
bool Chaos::operator <(const Pair<T1,T2> & First,const Pair<T1,T2> & Second)
```

AST · строки 25–32

```
27 Если (First.First != Second.First)
29   Возвращает First.First < Second.First
31 Возвращает First.Second < Second.Second
```

<a id="sym-1417883"></a>

## Chaos::operator >

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Pair.h, строка 35 · function

```
bool Chaos::operator >(const Pair<T1,T2> & First,const Pair<T1,T2> & Second)
```

AST · строки 35–42

```
37 Если (First.First != Second.First)
39   Возвращает First.First > Second.First
41 Возвращает First.Second > Second.Second
```

<a id="sym-1417884"></a>

## Chaos::MakePair

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Pair.h, строка 45 · function

```
Pair<T1,T2> Chaos::MakePair(const T1 & First,const T2 & Second)
```

AST · строки 45–51

```
47 Объявляет — Pair<T1, T2> NewPair;
48 Записывает в NewPair.First значение First
49 Записывает в NewPair.Second значение Second
50 Возвращает NewPair
```

<a id="sym-1417885"></a>

## Chaos::FRange::FRange

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Range.h, строка 10 · function

```
Chaos::FRange::FRange(int32 InStart,int32 InCount)
```

AST · строки 10–10

```
10 Инициализирует — : Start(InStart), Count(InCount)
10 Пустое тело функции.
```

<a id="sym-1417886"></a>

## Chaos::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Range.h, строка 15 · function

```
bool Chaos::operator ==(const FRange & First,const FRange & Second)
```

AST · строки 15–18

```
17 Возвращает First.Start == Second.Start && First.Count == Second.Count
```

<a id="sym-1417887"></a>

## Chaos::Raycasts::RayAabb

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Raycasts.h, строка 9 · prototype

```
bool Chaos::Raycasts::RayAabb(const TVector<FReal,d> & RayStart,const TVector<FReal,d> & RayDir,const FReal RayLength,const FReal RayThickness,const TVector<T,d> & AabbMin,const TVector<T,d> & AabbMax,FReal & OutTime,TVector<FReal,d> & OutPosition,TVector<FReal,d> & OutNormal,int32 & OutFaceIndex)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417305)

<a id="sym-1417888"></a>

## Chaos::Raycasts::RayAabb

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Raycasts.h, строка 12 · function

```
bool Chaos::Raycasts::RayAabb(const TVector<FReal,d> & RayStart,const TVector<FReal,d> & RayDir,const TVector<FReal,d> & InvRayDir,const bool * bRayParallel,const FReal RayLength,const TVector<T,d> & AabbMin,const TVector<T,d> & AabbMax,FReal & OutEntryTime,FReal & OutExitTime)
```

AST · строки 12–67

```
14 Объявляет — const TVector<FReal, d> StartToMin = TVector<FReal, d>(AabbMin) - RayStart;
15 Объявляет — const TVector<FReal, d> StartToMax = TVector<FReal, d>(AabbMax) - RayStart;
18 Объявляет — FReal LatestStartTime = 0;
19 Объявляет — FReal EarliestEndTime = TNumericLimits<FReal>::Max();
21 Цикл — for (int Axis = 0; Axis < d; ++Axis)
23   Объявляет — FReal Time1, Time2;
24   Если (bRayParallel[Axis])
26     Если (StartToMin[Axis] > 0 || StartToMax[Axis] < 0)
28       Возвращает false
30     Иначе
32       Записывает в Time1 значение 0
33       Записывает в Time2 значение TNumericLimits<FReal>::Max()
36   Иначе
38     Записывает в Time1 значение StartToMin[Axis] * InvRayDir[Axis]
39     Записывает в Time2 значение StartToMax[Axis] * InvRayDir[Axis]
42   Если (Time1 > Time2)
45     Вызывает Swap(Time1, Time2)
48   Записывает в LatestStartTime значение FMath::Max(LatestStartTime, Time1)
49   Записывает в EarliestEndTime значение FMath::Min(EarliestEndTime, Time2)
51   Если (LatestStartTime > EarliestEndTime)
53     Возвращает false
58 Если (LatestStartTime > RayLength || EarliestEndTime < 0)
61   Возвращает false
64 Записывает в OutEntryTime значение LatestStartTime
65 Записывает в OutExitTime значение EarliestEndTime
66 Возвращает true
```

<a id="sym-1417889"></a>

## Chaos::Raycasts::RayCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Raycasts.h, строка 69 · prototype

```
bool Chaos::Raycasts::RayCapsule(const FVec3 & RayStart,const FVec3 & RayDir,const FReal RayLength,const FReal RayThickness,FReal CapsuleRadius,FReal CapsuleHeight,const FVec3 & CapsuleAxis,const FVec3 & CapsuleX1,const FVec3 & CapsuleX2,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417306)

<a id="sym-1417890"></a>

## Chaos::Raycasts::RaySphere

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Raycasts.h, строка 72 · function

```
bool Chaos::Raycasts::RaySphere(const TVector<T,d> & RayStart,const TVector<T,d> & RayDir,const T RayLength,const T RayThickness,const FVec3f & SphereCenter,const FRealSingle SphereRadius,T & OutTime,TVector<T,d> & OutPosition,TVector<T,d> & OutNormal)
```

AST · строки 72–118

```
74 Вызывает ensure(FMath::IsNearlyEqual(RayDir.SizeSquared(), (FReal)1, (FReal)UE_KINDA_SMALL_NUMBER))
75 Вызывает ensure(RayLength >= 0)
77 Объявляет — const T EffectiveRadius = RayThickness + SphereRadius;
78 Объявляет — const T EffectiveRadius2 = EffectiveRadius * EffectiveRadius;
79 Объявляет — const TVector<T, d> Offset = SphereCenter - RayStart;
80 Объявляет — const T OffsetSize2 = Offset.SizeSquared();
81 Если (OffsetSize2 < EffectiveRadius2)
84   Записывает в OutTime значение 0
85   Возвращает true
92 Объявляет — const T HalfB = -TVector<T, d>::DotProduct(Offset, RayDir);
93 Объявляет — const T C = OffsetSize2 - EffectiveRadius2;
96 Объявляет — const T QuarterUnderRoot = HalfB * HalfB - C;
97 Если (QuarterUnderRoot < 0)
99   Возвращает false
102 Объявляет — constexpr T Epsilon = 1e-4f;
104 Объявляет — T FirstTime = QuarterUnderRoot < Epsilon ? -HalfB : -HalfB - FMath::Sqrt(QuarterUnderRoot);
105 Если (FirstTime >= 0 && FirstTime <= RayLength)
107   Объявляет — const TVector<T, d> FinalSpherePosition = RayStart + FirstTime * RayDir;
108   Объявляет — const TVector<T, d> FinalNormal = (FinalSpherePosition - SphereCenter) / EffectiveRadius;
109   Объявляет — const TVector<T, d> IntersectionPosition = FinalSpherePosition - FinalNormal * RayThickness;
111   Записывает в OutTime значение FirstTime
112   Записывает в OutPosition значение IntersectionPosition
113   Записывает в OutNormal значение FinalNormal
114   Возвращает true
117 Возвращает false
```

<a id="sym-1417891"></a>

## _FQuat::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 18 · function

```
const Chaos::FReal _FQuat::operator [](const int32 i) const
```

Возвращает результат индексирования angles значением i. Проверка допустимости индекса внутри оператора [] зависит от типа angles.

AST · строки 18–21

```
20 Возвращает angles[i]
```

<a id="sym-1417892"></a>

## _FQuat::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 22 · function

```
Chaos::FReal & _FQuat::operator [](const int32 i)
```

Возвращает результат индексирования angles значением i. Проверка допустимости индекса внутри оператора [] зависит от типа angles.

Границы Ctags · строки 22–25

```
24 Возвращает angles[i]
```

<a id="sym-1417893"></a>

## _FQuat::MakeFromEuler

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 27 · function

```
_FQuat::MakeFromEuler(const Vector<Chaos::FReal,3> & InAngles)
```

AST · строки 27–32

```
29 Объявляет — _FQuat Quat;
30 Записывает в Quat.angles значение InAngles
31 Возвращает Quat
```

<a id="sym-1417894"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 43 · function

```
Chaos::TRotation::TRotation()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1417895"></a>

## Chaos::TRotation::~TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 44 · prototype

```
Chaos::TRotation::~TRotation()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1417896"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 52 · function

```
Chaos::TRotation::TRotation()
```

AST · строки 52–53

```
53 Инициализирует — : BaseQuat()
53 Пустое тело функции.
```

<a id="sym-1417897"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 54 · function

```
Chaos::TRotation::TRotation(const BaseQuat & Quat)
```

AST · строки 54–55

```
55 Инициализирует — : BaseQuat(Quat)
55 Пустое тело функции.
```

<a id="sym-1417898"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 56 · function

```
Chaos::TRotation::TRotation(const FMatrix44f & Matrix)
```

AST · строки 56–57

```
57 Инициализирует — : BaseQuat(Matrix)
57 Пустое тело функции.
```

<a id="sym-1417899"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 58 · function

```
Chaos::TRotation::TRotation(const FMatrix44d & Matrix)
```

AST · строки 58–59

```
59 Инициализирует — : BaseQuat(FMatrix44f(Matrix))
59 Пустое тело функции.
```

<a id="sym-1417900"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 61 · function

```
Chaos::TRotation::TRotation(const UE::Math::TQuat<OtherType> & Other)
```

AST · строки 61–62

```
62 Инициализирует — : BaseQuat((FRealSingle)Other.X, (FRealSingle)Other.Y, (FRealSingle)Other.Z, (FRealSingle)Other.W)
62 Пустое тело функции.
```

<a id="sym-1417901"></a>

## Chaos::TRotation::ToMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 64 · function

```
PMatrix<FRealSingle,3,3> Chaos::TRotation::ToMatrix() const
```

AST · строки 64–69

```
66 Объявляет — PMatrix<FRealSingle, 3, 3> R;
67 Вызывает BaseQuat::ToMatrix(R)
68 Возвращает R
```

<a id="sym-1417902"></a>

## Chaos::TRotation::ToAxisAndAngleSafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 82 · function

```
bool Chaos::TRotation::ToAxisAndAngleSafe(TVector<FRealSingle,3> & OutAxis,FRealSingle & OutAngle,const TVector<FRealSingle,3> & DefaultAxis,FRealSingle EpsilionSq=1e-6f) const
```

AST · строки 82–86

```
84 Записывает в OutAngle значение GetAngle()
85 Возвращает GetRotationAxisSafe(OutAxis, DefaultAxis, EpsilionSq)
```

<a id="sym-1417903"></a>

## Chaos::TRotation::GetRotationAxisSafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 98 · function

```
bool Chaos::TRotation::GetRotationAxisSafe(TVector<FRealSingle,3> & OutAxis,const TVector<FRealSingle,3> & DefaultAxis,FRealSingle EpsilionSq=1e-6f) const
```

AST · строки 98–113

```
103 Объявляет — const FRealSingle LenSq = X * X + Y * Y + Z * Z;
104 Если (LenSq > EpsilionSq)
106   Объявляет — FRealSingle InvLen = FMath::InvSqrt(LenSq);
107   Записывает в OutAxis значение TVector<FRealSingle, 3>(X * InvLen, Y * InvLen, Z * InvLen)
108   Возвращает true
111 Записывает в OutAxis значение DefaultAxis
112 Возвращает false
```

<a id="sym-1417904"></a>

## Chaos::TRotation::ToMatrixAxes

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 118 · function

```
void Chaos::TRotation::ToMatrixAxes(TVector<FRealSingle,3> & OutX,TVector<FRealSingle,3> & OutY,TVector<FRealSingle,3> & OutZ)
```

AST · строки 118–128

```
120 Объявляет — const FRealSingle x2 = X + X;
120 Объявляет — const FRealSingle y2 = Y + Y;
120 Объявляет — const FRealSingle z2 = Z + Z;
121 Объявляет — const FRealSingle xx = X * x2;
121 Объявляет — const FRealSingle xy = X * y2;
121 Объявляет — const FRealSingle xz = X * z2;
122 Объявляет — const FRealSingle yy = Y * y2;
122 Объявляет — const FRealSingle yz = Y * z2;
122 Объявляет — const FRealSingle zz = Z * z2;
123 Объявляет — const FRealSingle wx = W * x2;
123 Объявляет — const FRealSingle wy = W * y2;
123 Объявляет — const FRealSingle wz = W * z2;
125 Записывает в OutX значение TVector<FRealSingle, 3>(1.0f - (yy + zz), xy + wz, xz - wy)
126 Записывает в OutY значение TVector<FRealSingle, 3>(xy - wz, 1.0f - (xx + zz), yz + wx)
127 Записывает в OutZ значение TVector<FRealSingle, 3>(xz + wy, yz - wx, 1.0f - (xx + yy))
```

<a id="sym-1417905"></a>

## Chaos::TRotation::ToSwingTwistX

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 134 · function

```
void Chaos::TRotation::ToSwingTwistX(BaseQuat & OutSwing,BaseQuat & OutTwist) const
```

AST · строки 134–138

```
136 Записывает в OutTwist значение (X != 0.0f)? BaseQuat(X, 0, 0, W).GetNormalized() : BaseQuat::Identity
137 Записывает в OutSwing значение *this * OutTwist.Inverse()
```

<a id="sym-1417906"></a>

## Chaos::TRotation::GetAbsMax

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 143 · function

```
FRealSingle Chaos::TRotation::GetAbsMax() const
```

AST · строки 143–146

```
145 Возвращает FMath::Max(FMath::Max(FMath::Abs(X), FMath::Abs(Y)), FMath::Max(FMath::Abs(Z), FMath::Abs(W)))
```

<a id="sym-1417907"></a>

## Chaos::TRotation::DotProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 151 · function

```
FRealSingle Chaos::TRotation::DotProduct(const TRotation<FRealSingle,3> & L,const TRotation<FRealSingle,3> & R)
```

AST · строки 151–154

```
153 Возвращает (L | R)
```

<a id="sym-1417908"></a>

## Chaos::TRotation::Conjugate

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 159 · prototype

```
TRotation<FRealSingle,3> Chaos::TRotation::Conjugate(const::Chaos::TRotation<FRealSingle,3> & InR)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417317)

Комментарий исходника

```
Return the complex conjugate of the rotation
```

<a id="sym-1417909"></a>

## Chaos::TRotation::Negate

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 164 · prototype

```
TRotation<FRealSingle,3> Chaos::TRotation::Negate(const::Chaos::TRotation<FRealSingle,3> & InR)
```

Комментарий исходника

```
Negate all values of the quaternion (note: not the inverse rotation. See Conjugate)
```

<a id="sym-1417910"></a>

## Chaos::TRotation::FromIdentity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 169 · function

```
TRotation<FRealSingle,3> Chaos::TRotation::FromIdentity()
```

Возвращает результат BaseQuat с аргументами 0, 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает BaseQuat(0, 0, 0, 1)
```

<a id="sym-1417911"></a>

## Chaos::TRotation::FromElements

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 177 · function

```
TRotation<FRealSingle,3> Chaos::TRotation::FromElements(const FRealSingle X,const FRealSingle Y,const FRealSingle Z,const FRealSingle W)
```

AST · строки 177–181

```
179 Операция — using FQuatReal = BaseQuat::FReal;
180 Возвращает BaseQuat((FQuatReal)X, (FQuatReal)Y, (FQuatReal)Z, (FQuatReal)W)
```

<a id="sym-1417912"></a>

## Chaos::TRotation::FromElements

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 186 · function

```
TRotation<FRealSingle,3> Chaos::TRotation::FromElements(const::Chaos::TVector<FRealSingle,3> & V,const FRealSingle W)
```

Возвращает результат FromElements с аргументами V.X, V.Y, V.Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FromElements(V.X, V.Y, V.Z, W)
```

<a id="sym-1417913"></a>

## Chaos::TRotation::FromAxisAngle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 194 · function

```
TRotation<FRealSingle,3> Chaos::TRotation::FromAxisAngle(const::Chaos::TVector<FRealSingle,3> & Axis,const FRealSingle AngleRad)
```

AST · строки 194–197

```
196 Возвращает BaseQuat(UE::Math::TVector<FRealSingle>(Axis.X, Axis.Y, Axis.Z), (BaseQuat::FReal)AngleRad)
```

<a id="sym-1417914"></a>

## Chaos::TRotation::FromVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 202 · prototype

```
TRotation<FRealSingle,3> Chaos::TRotation::FromVector(const::Chaos::TVector<FRealSingle,3> & V)
```

Комментарий исходника

```
Create a rotation about an axis V/|V| by angle |V| in radians
```

<a id="sym-1417915"></a>

## Chaos::TRotation::FromRotatedVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 207 · prototype

```
TRotation<FRealSingle,3> Chaos::TRotation::FromRotatedVector(const::Chaos::TVector<FRealSingle,3> & InitialVector,const::Chaos::TVector<FRealSingle,3> & FinalVector)
```

Комментарий исходника

```
Generate a Rotation that would rotate vector InitialVector to FinalVector
```

<a id="sym-1417916"></a>

## Chaos::TRotation::CalculateAngularVelocity1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 216 · prototype

```
TVector<FRealSingle,3> Chaos::TRotation::CalculateAngularVelocity1(const TRotation<FRealSingle,3> & R0,const TRotation<FRealSingle,3> & InR1,const FRealSingle InDt)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417322)

Комментарий исходника

```
Calculate the angular velocity required to take an object with orientation R0 to orientation R1 in time Dt.

Uses the relation: DQ/DT = (W * Q)/2
```

<a id="sym-1417917"></a>

## Chaos::TRotation::CalculateAngularVelocity2

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 223 · prototype

```
TVector<FRealSingle,3> Chaos::TRotation::CalculateAngularVelocity2(const TRotation<FRealSingle,3> & R0,const TRotation<FRealSingle,3> & InR1,const FRealSingle InDt)
```

Комментарий исходника

```
Calculate the angular velocity required to take an object with orientation R0 to orientation R1 in time Dt.

Uses the Quaternion to Axis/Angle method.
```

<a id="sym-1417918"></a>

## Chaos::TRotation::CalculateAngularVelocity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 230 · function

```
TVector<FRealSingle,3> Chaos::TRotation::CalculateAngularVelocity(const TRotation<FRealSingle,3> & InR0,const TRotation<FRealSingle,3> & InR1,const FRealSingle InDt)
```

Возвращает результат CalculateAngularVelocity1 с аргументами InR0, InR1, InDt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает CalculateAngularVelocity1(InR0, InR1, InDt)
```

<a id="sym-1417919"></a>

## Chaos::TRotation::CalculateAngularDelta

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 240 · function

```
TVector<FRealSingle,3> Chaos::TRotation::CalculateAngularDelta(const TRotation<FRealSingle,3> & InR0,const TRotation<FRealSingle,3> & InR1)
```

Возвращает результат CalculateAngularVelocity с аргументами InR0, InR1, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает CalculateAngularVelocity(InR0, InR1, 1.0f)
```

<a id="sym-1417920"></a>

## Chaos::TRotation::IntegrateRotationWithAngularVelocity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 250 · prototype

```
TRotation<FRealSingle,3> Chaos::TRotation::IntegrateRotationWithAngularVelocity(const TRotation<FRealSingle,3> & InR0,const TVector<FRealSingle,3> & InW,const FRealSingle InDt)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417325)

Комментарий исходника

```
Return a new rotation equal to the input rotation with angular velocity W applied over time Dt.

Uses the relation: DQ/DT = (W * Q)/2
```

<a id="sym-1417921"></a>

## Chaos::TRotation::IsNearlyEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 257 · function

```
bool Chaos::TRotation::IsNearlyEqual(const TRotation<FRealSingle,3> & A,const TRotation<FRealSingle,3> & B,const FRealSingle Epsilon)
```

AST · строки 257–263

```
260 Возвращает FMath::IsNearlyEqual(A.X, B.X, Epsilon) && FMath::IsNearlyEqual(A.Y, B.Y, Epsilon) && FMath::IsNearlyEqual(A.Z, B.Z, Epsilon)
```

<a id="sym-1417922"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 271 · function

```
Chaos::TRotation::TRotation()
```

AST · строки 271–272

```
272 Инициализирует — : BaseQuat()
272 Пустое тело функции.
```

<a id="sym-1417923"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 273 · function

```
Chaos::TRotation::TRotation(const BaseQuat & Quat)
```

AST · строки 273–274

```
274 Инициализирует — : BaseQuat(Quat)
274 Пустое тело функции.
```

<a id="sym-1417924"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 275 · function

```
Chaos::TRotation::TRotation(const FMatrix44d & Matrix)
```

AST · строки 275–276

```
276 Инициализирует — : BaseQuat(Matrix)
276 Пустое тело функции.
```

<a id="sym-1417925"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 277 · function

```
Chaos::TRotation::TRotation(const FMatrix44f & Matrix)
```

AST · строки 277–278

```
278 Инициализирует — : BaseQuat(FMatrix44d(Matrix))
278 Пустое тело функции.
```

<a id="sym-1417926"></a>

## Chaos::TRotation::TRotation

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 280 · function

```
Chaos::TRotation::TRotation(const UE::Math::TQuat<OtherType> & Other)
```

AST · строки 280–281

```
281 Инициализирует — : BaseQuat((FRealDouble)Other.X, (FRealDouble)Other.Y, (FRealDouble)Other.Z, (FRealDouble)Other.W)
281 Пустое тело функции.
```

<a id="sym-1417927"></a>

## Chaos::TRotation::ToMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 283 · function

```
PMatrix<FRealDouble,3,3> Chaos::TRotation::ToMatrix() const
```

AST · строки 283–288

```
285 Объявляет — PMatrix<FRealDouble, 3, 3> R;
286 Вызывает BaseQuat::ToMatrix(R)
287 Возвращает R
```

<a id="sym-1417928"></a>

## Chaos::TRotation::ToAxisAndAngleSafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 301 · function

```
bool Chaos::TRotation::ToAxisAndAngleSafe(TVector<FRealDouble,3> & OutAxis,FRealDouble & OutAngle,const TVector<FRealDouble,3> & DefaultAxis,FRealDouble EpsilionSq=1e-6f) const
```

AST · строки 301–305

```
303 Записывает в OutAngle значение GetAngle()
304 Возвращает GetRotationAxisSafe(OutAxis, DefaultAxis, EpsilionSq)
```

<a id="sym-1417929"></a>

## Chaos::TRotation::GetRotationAxisSafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 317 · function

```
bool Chaos::TRotation::GetRotationAxisSafe(TVector<FRealDouble,3> & OutAxis,const TVector<FRealDouble,3> & DefaultAxis,FRealDouble EpsilionSq=1e-6f) const
```

AST · строки 317–332

```
322 Объявляет — const FRealDouble LenSq = X * X + Y * Y + Z * Z;
323 Если (LenSq > EpsilionSq)
325   Объявляет — FRealDouble InvLen = FMath::InvSqrt(LenSq);
326   Записывает в OutAxis значение TVector<FRealDouble, 3>(X * InvLen, Y * InvLen, Z * InvLen)
327   Возвращает true
330 Записывает в OutAxis значение DefaultAxis
331 Возвращает false
```

<a id="sym-1417930"></a>

## Chaos::TRotation::ToMatrixAxes

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 337 · function

```
void Chaos::TRotation::ToMatrixAxes(TVector<FRealDouble,3> & OutX,TVector<FRealDouble,3> & OutY,TVector<FRealDouble,3> & OutZ)
```

AST · строки 337–347

```
339 Объявляет — const FRealDouble x2 = X + X;
339 Объявляет — const FRealDouble y2 = Y + Y;
339 Объявляет — const FRealDouble z2 = Z + Z;
340 Объявляет — const FRealDouble xx = X * x2;
340 Объявляет — const FRealDouble xy = X * y2;
340 Объявляет — const FRealDouble xz = X * z2;
341 Объявляет — const FRealDouble yy = Y * y2;
341 Объявляет — const FRealDouble yz = Y * z2;
341 Объявляет — const FRealDouble zz = Z * z2;
342 Объявляет — const FRealDouble wx = W * x2;
342 Объявляет — const FRealDouble wy = W * y2;
342 Объявляет — const FRealDouble wz = W * z2;
344 Записывает в OutX значение TVector<FRealDouble, 3>(1.0f - (yy + zz), xy + wz, xz - wy)
345 Записывает в OutY значение TVector<FRealDouble, 3>(xy - wz, 1.0f - (xx + zz), yz + wx)
346 Записывает в OutZ значение TVector<FRealDouble, 3>(xz + wy, yz - wx, 1.0f - (xx + yy))
```

<a id="sym-1417931"></a>

## Chaos::TRotation::ToSwingTwistX

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 353 · function

```
void Chaos::TRotation::ToSwingTwistX(BaseQuat & OutSwing,BaseQuat & OutTwist) const
```

AST · строки 353–357

```
355 Записывает в OutTwist значение (X != 0.0f)? BaseQuat(X, 0, 0, W).GetNormalized() : BaseQuat::Identity
356 Записывает в OutSwing значение *this * OutTwist.Inverse()
```

<a id="sym-1417932"></a>

## Chaos::TRotation::GetAbsMax

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 362 · function

```
FRealDouble Chaos::TRotation::GetAbsMax() const
```

AST · строки 362–365

```
364 Возвращает FMath::Max(FMath::Max(FMath::Abs(X), FMath::Abs(Y)), FMath::Max(FMath::Abs(Z), FMath::Abs(W)))
```

<a id="sym-1417933"></a>

## Chaos::TRotation::DotProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 370 · function

```
FRealDouble Chaos::TRotation::DotProduct(const TRotation<FRealDouble,3> & L,const TRotation<FRealDouble,3> & R)
```

AST · строки 370–373

```
372 Возвращает (L | R)
```

<a id="sym-1417934"></a>

## Chaos::TRotation::Conjugate

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 378 · prototype

```
TRotation<FRealDouble,3> Chaos::TRotation::Conjugate(const::Chaos::TRotation<FRealDouble,3> & InR)
```

Комментарий исходника

```
Return the complex conjugate of the rotation
```

<a id="sym-1417935"></a>

## Chaos::TRotation::Negate

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 383 · prototype

```
TRotation<FRealDouble,3> Chaos::TRotation::Negate(const::Chaos::TRotation<FRealDouble,3> & InR)
```

Комментарий исходника

```
Negate all values of the quaternion (note: not the inverse rotation. See Conjugate)
```

<a id="sym-1417936"></a>

## Chaos::TRotation::FromIdentity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 388 · function

```
TRotation<FRealDouble,3> Chaos::TRotation::FromIdentity()
```

Возвращает результат BaseQuat с аргументами 0, 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает BaseQuat(0, 0, 0, 1)
```

<a id="sym-1417937"></a>

## Chaos::TRotation::FromElements

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 396 · function

```
TRotation<FRealDouble,3> Chaos::TRotation::FromElements(const FRealDouble X,const FRealDouble Y,const FRealDouble Z,const FRealDouble W)
```

AST · строки 396–400

```
398 Операция — using FQuatReal = BaseQuat::FReal;
399 Возвращает BaseQuat((FQuatReal)X, (FQuatReal)Y, (FQuatReal)Z, (FQuatReal)W)
```

<a id="sym-1417938"></a>

## Chaos::TRotation::FromElements

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 405 · function

```
TRotation<FRealDouble,3> Chaos::TRotation::FromElements(const::Chaos::TVector<FRealDouble,3> & V,const FRealDouble W)
```

Возвращает результат FromElements с аргументами V.X, V.Y, V.Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает FromElements(V.X, V.Y, V.Z, W)
```

<a id="sym-1417939"></a>

## Chaos::TRotation::FromAxisAngle

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 413 · function

```
TRotation<FRealDouble,3> Chaos::TRotation::FromAxisAngle(const::Chaos::TVector<FRealDouble,3> & Axis,const FRealDouble AngleRad)
```

AST · строки 413–416

```
415 Возвращает BaseQuat(UE::Math::TVector<FRealDouble>(Axis.X, Axis.Y, Axis.Z), (BaseQuat::FReal)AngleRad)
```

<a id="sym-1417940"></a>

## Chaos::TRotation::FromVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 421 · prototype

```
TRotation<FRealDouble,3> Chaos::TRotation::FromVector(const::Chaos::TVector<FRealDouble,3> & V)
```

Комментарий исходника

```
Create a rotation about an axis V/|V| by angle |V| in radians
```

<a id="sym-1417941"></a>

## Chaos::TRotation::FromRotatedVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 426 · prototype

```
TRotation<FRealDouble,3> Chaos::TRotation::FromRotatedVector(const::Chaos::TVector<FRealDouble,3> & InitialVector,const::Chaos::TVector<FRealDouble,3> & FinalVector)
```

Комментарий исходника

```
Generate a Rotation that would rotate vector InitialVector to FinalVector
```

<a id="sym-1417942"></a>

## Chaos::TRotation::CalculateAngularVelocity1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 435 · prototype

```
TVector<FRealDouble,3> Chaos::TRotation::CalculateAngularVelocity1(const TRotation<FRealDouble,3> & R0,const TRotation<FRealDouble,3> & InR1,const FRealDouble InDt)
```

Комментарий исходника

```
Calculate the angular velocity required to take an object with orientation R0 to orientation R1 in time Dt.

Uses the relation: DQ/DT = (W * Q)/2
```

<a id="sym-1417943"></a>

## Chaos::TRotation::CalculateAngularVelocity2

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 442 · prototype

```
TVector<FRealDouble,3> Chaos::TRotation::CalculateAngularVelocity2(const TRotation<FRealDouble,3> & R0,const TRotation<FRealDouble,3> & InR1,const FRealDouble InDt)
```

Комментарий исходника

```
Calculate the angular velocity required to take an object with orientation R0 to orientation R1 in time Dt.

Uses the Quaternion to Axis/Angle method.
```

<a id="sym-1417944"></a>

## Chaos::TRotation::CalculateAngularVelocity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 449 · function

```
TVector<FRealDouble,3> Chaos::TRotation::CalculateAngularVelocity(const TRotation<FRealDouble,3> & InR0,const TRotation<FRealDouble,3> & InR1,const FRealDouble InDt)
```

Возвращает результат CalculateAngularVelocity1 с аргументами InR0, InR1, InDt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает CalculateAngularVelocity1(InR0, InR1, InDt)
```

<a id="sym-1417945"></a>

## Chaos::TRotation::CalculateAngularDelta

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 459 · function

```
TVector<FRealDouble,3> Chaos::TRotation::CalculateAngularDelta(const TRotation<FRealDouble,3> & InR0,const TRotation<FRealDouble,3> & InR1)
```

Возвращает результат CalculateAngularVelocity с аргументами InR0, InR1, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает CalculateAngularVelocity(InR0, InR1, 1.0f)
```

<a id="sym-1417946"></a>

## Chaos::TRotation::IntegrateRotationWithAngularVelocity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 469 · prototype

```
TRotation<FRealDouble,3> Chaos::TRotation::IntegrateRotationWithAngularVelocity(const TRotation<FRealDouble,3> & InR0,const TVector<FRealDouble,3> & InW,const FRealDouble InDt)
```

Комментарий исходника

```
Return a new rotation equal to the input rotation with angular velocity W applied over time Dt.

Uses the relation: DQ/DT = (W * Q)/2
```

<a id="sym-1417947"></a>

## Chaos::TRotation::IsNearlyEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Rotation.h, строка 476 · function

```
bool Chaos::TRotation::IsNearlyEqual(const TRotation<FRealDouble,3> & A,const TRotation<FRealDouble,3> & B,const FRealDouble Epsilon)
```

AST · строки 476–482

```
479 Возвращает FMath::IsNearlyEqual(A.X, B.X, Epsilon) && FMath::IsNearlyEqual(A.Y, B.Y, Epsilon) && FMath::IsNearlyEqual(A.Z, B.Z, Epsilon)
```

<a id="sym-1417948"></a>

## Chaos::Private::TSimdSelector::True

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 31 · function

```
TSimdSelector<4> Chaos::Private::TSimdSelector::True()
```

Границы Ctags · строки 31–36

```
33 Объявляет — TSimdSelector<4> Selector;
34 Вызывает VectorIntStoreAligned(GlobalVectorConstants::IntAllMask, Selector.V)
35 Возвращает Selector
```

<a id="sym-1417949"></a>

## Chaos::Private::TSimdSelector::False

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 39 · function

```
TSimdSelector<4> Chaos::Private::TSimdSelector::False()
```

Границы Ctags · строки 39–44

```
41 Объявляет — TSimdSelector<4> Selector;
42 Вызывает VectorIntStoreAligned(GlobalVectorConstants::IntZero, Selector.V)
43 Возвращает Selector
```

<a id="sym-1417950"></a>

## Chaos::Private::TSimdInt32::Make

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 47 · function

```
TSimdInt32<4> Chaos::Private::TSimdInt32::Make(const int32 I)
```

Границы Ctags · строки 47–52

```
49 Объявляет — TSimdInt32<4> R;
50 Вызывает VectorIntStoreAligned(MakeVectorRegisterInt(I, I, I, I), R.V)
51 Возвращает R
```

<a id="sym-1417951"></a>

## Chaos::Private::TSimdInt32::Zero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 55 · function

```
TSimdInt32<4> Chaos::Private::TSimdInt32::Zero()
```

Границы Ctags · строки 55–60

```
57 Объявляет — TSimdInt32<4> I;
58 Вызывает VectorIntStoreAligned(GlobalVectorConstants::IntZero, I.V)
59 Возвращает I
```

<a id="sym-1417952"></a>

## Chaos::Private::TSimdRealf::Make

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 63 · function

```
TSimdRealf<4> Chaos::Private::TSimdRealf::Make(const float F)
```

Границы Ctags · строки 63–68

```
65 Объявляет — TSimdRealf<4> Out;
66 Вызывает VectorStoreAligned(VectorSetFloat1(F), Out.V)
67 Возвращает Out
```

<a id="sym-1417953"></a>

## Chaos::Private::TSimdRealf::Zero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 71 · function

```
TSimdRealf<4> Chaos::Private::TSimdRealf::Zero()
```

Границы Ctags · строки 71–76

```
73 Объявляет — TSimdRealf<4> Out;
74 Вызывает VectorStoreAligned(VectorZeroFloat(), Out.V)
75 Возвращает Out
```

<a id="sym-1417954"></a>

## Chaos::Private::TSimdRealf::One

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 79 · function

```
TSimdRealf<4> Chaos::Private::TSimdRealf::One()
```

Границы Ctags · строки 79–84

```
81 Объявляет — TSimdRealf<4> Out;
82 Вызывает VectorStoreAligned(VectorOneFloat(), Out.V)
83 Возвращает Out
```

<a id="sym-1417955"></a>

## Chaos::Private::SimdAnyTrue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 129 · function

```
bool Chaos::Private::SimdAnyTrue(const FSimd4Selector & InL)
```

AST · строки 129–133

```
131 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
132 Возвращает VectorMaskBits(L) != 0
```

<a id="sym-1417956"></a>

## Chaos::Private::SimdAllTrue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 135 · function

```
bool Chaos::Private::SimdAllTrue(const FSimd4Selector & InL)
```

AST · строки 135–139

```
137 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
138 Возвращает ((VectorMaskBits(L) & 0xF) == 0xF)
```

<a id="sym-1417957"></a>

## Chaos::Private::SimdNot

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 141 · function

```
FSimd4Selector Chaos::Private::SimdNot(const FSimd4Selector & InL)
```

AST · строки 141–150

```
143 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
145 Объявляет — VectorRegister4f Mask = VectorBitwiseNotAnd(L, GlobalVectorConstants::AllMask());
147 Объявляет — FSimd4Selector Out;
148 Вызывает VectorStoreAligned(Mask, Out.V)
149 Возвращает Out
```

<a id="sym-1417958"></a>

## Chaos::Private::SimdOr

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 152 · function

```
FSimd4Selector Chaos::Private::SimdOr(const FSimd4Selector & InL,const FSimd4Selector & InR)
```

AST · строки 152–162

```
154 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
155 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
157 Объявляет — VectorRegister4f Mask = VectorBitwiseOr(L, R);
159 Объявляет — FSimd4Selector Out;
160 Вызывает VectorStoreAligned(Mask, Out.V)
161 Возвращает Out
```

<a id="sym-1417959"></a>

## Chaos::Private::SimdAnd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 164 · function

```
FSimd4Selector Chaos::Private::SimdAnd(const FSimd4Selector & InL,const FSimd4Selector & InR)
```

AST · строки 164–174

```
166 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
167 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
169 Объявляет — VectorRegister4f Mask = VectorBitwiseAnd(L, R);
171 Объявляет — FSimd4Selector Out;
172 Вызывает VectorStoreAligned(Mask, Out.V)
173 Возвращает Out
```

<a id="sym-1417960"></a>

## Chaos::Private::SimdEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 176 · function

```
FSimd4Selector Chaos::Private::SimdEqual(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 176–186

```
178 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
179 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
181 Объявляет — VectorRegister4f Mask = VectorCompareEQ(L, R);
183 Объявляет — FSimd4Selector Out;
184 Вызывает VectorStoreAligned(Mask, Out.V)
185 Возвращает Out
```

<a id="sym-1417961"></a>

## Chaos::Private::SimdNotEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 188 · function

```
FSimd4Selector Chaos::Private::SimdNotEqual(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 188–198

```
190 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
191 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
193 Объявляет — VectorRegister4f Mask = VectorCompareNE(L, R);
195 Объявляет — FSimd4Selector Out;
196 Вызывает VectorStoreAligned(Mask, Out.V)
197 Возвращает Out
```

<a id="sym-1417962"></a>

## Chaos::Private::SimdGreaterEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 200 · function

```
FSimd4Selector Chaos::Private::SimdGreaterEqual(const FSimd4Int32 & InL,const FSimd4Int32 & InR)
```

AST · строки 200–211

```
202 Объявляет — VectorRegister4i L = VectorIntLoadAligned(InL.V);
203 Объявляет — VectorRegister4i R = VectorIntLoadAligned(InR.V);
205 Объявляет — union { VectorRegister4Float V; VectorRegister4Int I; } Mask;
206 Записывает в Mask.I значение VectorIntCompareGE(L, R)
208 Объявляет — FSimd4Selector Out;
209 Вызывает VectorStoreAligned(Mask.V, Out.V)
210 Возвращает Out
```

<a id="sym-1417963"></a>

## Chaos::Private::SimdGreaterEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 213 · function

```
FSimd4Selector Chaos::Private::SimdGreaterEqual(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 213–223

```
215 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
216 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
218 Объявляет — VectorRegister4f Mask = VectorCompareGE(L, R);
220 Объявляет — FSimd4Selector Out;
221 Вызывает VectorStoreAligned(Mask, Out.V)
222 Возвращает Out
```

<a id="sym-1417964"></a>

## Chaos::Private::SimdGreater

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 225 · function

```
FSimd4Selector Chaos::Private::SimdGreater(const FSimd4Int32 & InL,const FSimd4Int32 & InR)
```

AST · строки 225–236

```
227 Объявляет — VectorRegister4i L = VectorIntLoadAligned(InL.V);
228 Объявляет — VectorRegister4i R = VectorIntLoadAligned(InR.V);
230 Объявляет — union { VectorRegister4Float V; VectorRegister4Int I; } Mask;
231 Записывает в Mask.I значение VectorIntCompareGT(L, R)
233 Объявляет — FSimd4Selector Out;
234 Вызывает VectorStoreAligned(Mask.V, Out.V)
235 Возвращает Out
```

<a id="sym-1417965"></a>

## Chaos::Private::SimdGreater

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 238 · function

```
FSimd4Selector Chaos::Private::SimdGreater(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 238–248

```
240 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
241 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
243 Объявляет — VectorRegister4f Mask = VectorCompareGT(L, R);
245 Объявляет — FSimd4Selector Out;
246 Вызывает VectorStoreAligned(Mask, Out.V)
247 Возвращает Out
```

<a id="sym-1417966"></a>

## Chaos::Private::SimdLess

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 250 · function

```
FSimd4Selector Chaos::Private::SimdLess(const FSimd4Int32 & InL,const FSimd4Int32 & InR)
```

AST · строки 250–260

```
252 Объявляет — VectorRegister4i L = VectorIntLoadAligned(InL.V);
253 Объявляет — VectorRegister4i R = VectorIntLoadAligned(InR.V);
255 Объявляет — VectorRegister4i Mask = VectorIntCompareLT(L, R);
257 Объявляет — FSimd4Selector Out;
258 Вызывает VectorIntStoreAligned(Mask, Out.V)
259 Возвращает Out
```

<a id="sym-1417967"></a>

## Chaos::Private::SimdLess

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 262 · function

```
FSimd4Selector Chaos::Private::SimdLess(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 262–272

```
264 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
265 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
267 Объявляет — VectorRegister4f Mask = VectorCompareLT(L, R);
269 Объявляет — FSimd4Selector Out;
270 Вызывает VectorStoreAligned(Mask, Out.V)
271 Возвращает Out
```

<a id="sym-1417968"></a>

## Chaos::Private::SimdSelect

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 274 · function

```
FSimd4Realf Chaos::Private::SimdSelect(const FSimd4Selector & InSelector,const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 274–285

```
276 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
277 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
278 Объявляет — VectorRegister4f Mask = VectorLoadAligned(InSelector.V);
280 Объявляет — VectorRegister4f Selected = VectorSelect(Mask, L, R);
282 Объявляет — FSimd4Realf Out;
283 Вызывает VectorStoreAligned(Selected, Out.V)
284 Возвращает Out
```

<a id="sym-1417969"></a>

## Chaos::Private::SimdNegate

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 293 · function

```
FSimd4Realf Chaos::Private::SimdNegate(const FSimd4Realf & InL)
```

AST · строки 293–302

```
295 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
297 Объявляет — VectorRegister4f Neg = VectorNegate(L);
299 Объявляет — FSimd4Realf Out;
300 Вызывает VectorStoreAligned(Neg, Out.V)
301 Возвращает Out
```

<a id="sym-1417970"></a>

## Chaos::Private::SimdAdd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 304 · function

```
FSimd4Realf Chaos::Private::SimdAdd(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 304–314

```
306 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
307 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
309 Объявляет — VectorRegister4f Sum = VectorAdd(L, R);
311 Объявляет — FSimd4Realf Out;
312 Вызывает VectorStoreAligned(Sum, Out.V)
313 Возвращает Out
```

<a id="sym-1417971"></a>

## Chaos::Private::SimdAdd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 316 · function

```
FSimd4Vec3f Chaos::Private::SimdAdd(const FSimd4Vec3f & L,const FSimd4Vec3f & R)
```

AST · строки 316–331

```
318 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
319 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
320 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
322 Объявляет — VectorRegister4f RX = VectorLoadAligned(R.VX);
323 Объявляет — VectorRegister4f RY = VectorLoadAligned(R.VY);
324 Объявляет — VectorRegister4f RZ = VectorLoadAligned(R.VZ);
326 Объявляет — FSimd4Vec3f Out;
327 Вызывает VectorStoreAligned(VectorAdd(LX, RX), Out.VX)
328 Вызывает VectorStoreAligned(VectorAdd(LY, RY), Out.VY)
329 Вызывает VectorStoreAligned(VectorAdd(LZ, RZ), Out.VZ)
330 Возвращает Out
```

<a id="sym-1417972"></a>

## Chaos::Private::SimdSubtract

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 333 · function

```
FSimd4Realf Chaos::Private::SimdSubtract(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 333–343

```
335 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
336 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
338 Объявляет — VectorRegister4f Diff = VectorSubtract(L, R);
340 Объявляет — FSimd4Realf Out;
341 Вызывает VectorStoreAligned(Diff, Out.V)
342 Возвращает Out
```

<a id="sym-1417973"></a>

## Chaos::Private::SimdSubtract

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 345 · function

```
FSimd4Vec3f Chaos::Private::SimdSubtract(const FSimd4Vec3f & L,const FSimd4Vec3f & R)
```

AST · строки 345–360

```
347 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
348 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
349 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
351 Объявляет — VectorRegister4f RX = VectorLoadAligned(R.VX);
352 Объявляет — VectorRegister4f RY = VectorLoadAligned(R.VY);
353 Объявляет — VectorRegister4f RZ = VectorLoadAligned(R.VZ);
355 Объявляет — FSimd4Vec3f Out;
356 Вызывает VectorStoreAligned(VectorSubtract(LX, RX), Out.VX)
357 Вызывает VectorStoreAligned(VectorSubtract(LY, RY), Out.VY)
358 Вызывает VectorStoreAligned(VectorSubtract(LZ, RZ), Out.VZ)
359 Возвращает Out
```

<a id="sym-1417974"></a>

## Chaos::Private::SimdMultiply

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 362 · function

```
FSimd4Realf Chaos::Private::SimdMultiply(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 362–372

```
364 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
365 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
367 Объявляет — VectorRegister4f Product = VectorMultiply(L, R);
369 Объявляет — FSimd4Realf Out;
370 Вызывает VectorStoreAligned(Product, Out.V)
371 Возвращает Out
```

<a id="sym-1417975"></a>

## Chaos::Private::SimdMultiply

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 374 · function

```
FSimd4Vec3f Chaos::Private::SimdMultiply(const FSimd4Vec3f & L,const FSimd4Realf & InR)
```

AST · строки 374–386

```
376 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
377 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
378 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
379 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
381 Объявляет — FSimd4Vec3f Out;
382 Вызывает VectorStoreAligned(VectorMultiply(LX, R), Out.VX)
383 Вызывает VectorStoreAligned(VectorMultiply(LY, R), Out.VY)
384 Вызывает VectorStoreAligned(VectorMultiply(LZ, R), Out.VZ)
385 Возвращает Out
```

<a id="sym-1417976"></a>

## Chaos::Private::SimdMultiply

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 388 · function

```
FSimd4Vec3f Chaos::Private::SimdMultiply(const FSimd4Realf & L,const FSimd4Vec3f & R)
```

Возвращает результат SimdMultiply с аргументами R, L. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает SimdMultiply(R, L)
```

<a id="sym-1417977"></a>

## Chaos::Private::SimdMultiply

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 393 · function

```
FSimd4Vec3f Chaos::Private::SimdMultiply(const FSimd4Vec3f & L,const FSimd4Vec3f & R)
```

AST · строки 393–408

```
395 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
396 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
397 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
399 Объявляет — VectorRegister4f RX = VectorLoadAligned(R.VX);
400 Объявляет — VectorRegister4f RY = VectorLoadAligned(R.VY);
401 Объявляет — VectorRegister4f RZ = VectorLoadAligned(R.VZ);
403 Объявляет — FSimd4Vec3f Out;
404 Вызывает VectorStoreAligned(VectorMultiply(LX, RX), Out.VX)
405 Вызывает VectorStoreAligned(VectorMultiply(LY, RY), Out.VY)
406 Вызывает VectorStoreAligned(VectorMultiply(LZ, RZ), Out.VZ)
407 Возвращает Out
```

<a id="sym-1417978"></a>

## Chaos::Private::SimdMultiplyAdd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 410 · function

```
FSimd4Vec3f Chaos::Private::SimdMultiplyAdd(const FSimd4Vec3f & L,const FSimd4Vec3f & R,const FSimd4Vec3f & Acc)
```

AST · строки 410–429

```
412 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
413 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
414 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
416 Объявляет — VectorRegister4f RX = VectorLoadAligned(R.VX);
417 Объявляет — VectorRegister4f RY = VectorLoadAligned(R.VY);
418 Объявляет — VectorRegister4f RZ = VectorLoadAligned(R.VZ);
420 Объявляет — VectorRegister4f AX = VectorLoadAligned(Acc.VX);
421 Объявляет — VectorRegister4f AY = VectorLoadAligned(Acc.VY);
422 Объявляет — VectorRegister4f AZ = VectorLoadAligned(Acc.VZ);
424 Объявляет — FSimd4Vec3f Out;
425 Вызывает VectorStoreAligned(VectorMultiplyAdd(LX, RX, AX), Out.VX)
426 Вызывает VectorStoreAligned(VectorMultiplyAdd(LY, RY, AY), Out.VY)
427 Вызывает VectorStoreAligned(VectorMultiplyAdd(LZ, RZ, AZ), Out.VZ)
428 Возвращает Out
```

<a id="sym-1417979"></a>

## Chaos::Private::SimdDivide

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 431 · function

```
FSimd4Realf Chaos::Private::SimdDivide(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 431–441

```
433 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
434 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
436 Объявляет — VectorRegister4f Ratio = VectorDivide(L, R);
438 Объявляет — FSimd4Realf Out;
439 Вызывает VectorStoreAligned(Ratio, Out.V)
440 Возвращает Out
```

<a id="sym-1417980"></a>

## Chaos::Private::SimdCrossProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 443 · function

```
FSimd4Vec3f Chaos::Private::SimdCrossProduct(const FSimd4Vec3f & L,const FSimd4Vec3f & R)
```

AST · строки 443–458

```
445 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
446 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
447 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
449 Объявляет — VectorRegister4f RX = VectorLoadAligned(R.VX);
450 Объявляет — VectorRegister4f RY = VectorLoadAligned(R.VY);
451 Объявляет — VectorRegister4f RZ = VectorLoadAligned(R.VZ);
453 Объявляет — FSimd4Vec3f Out;
454 Вызывает VectorStoreAligned(VectorSubtract(VectorMultiply(LY, RZ), VectorMultiply(LZ, RY)), Out.VX)
455 Вызывает VectorStoreAligned(VectorSubtract(VectorMultiply(LZ, RX), VectorMultiply(LX, RZ)), Out.VY)
456 Вызывает VectorStoreAligned(VectorSubtract(VectorMultiply(LX, RY), VectorMultiply(LY, RX)), Out.VZ)
457 Возвращает Out
```

<a id="sym-1417981"></a>

## Chaos::Private::SimdDotProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 460 · function

```
FSimd4Realf Chaos::Private::SimdDotProduct(const FSimd4Vec3f & L,const FSimd4Vec3f & R)
```

AST · строки 460–477

```
462 Объявляет — VectorRegister4f LX = VectorLoadAligned(L.VX);
463 Объявляет — VectorRegister4f LY = VectorLoadAligned(L.VY);
464 Объявляет — VectorRegister4f LZ = VectorLoadAligned(L.VZ);
466 Объявляет — VectorRegister4f RX = VectorLoadAligned(R.VX);
467 Объявляет — VectorRegister4f RY = VectorLoadAligned(R.VY);
468 Объявляет — VectorRegister4f RZ = VectorLoadAligned(R.VZ);
470 Объявляет — VectorRegister4f Dot = VectorMultiply(LX, RX);
471 Записывает в Dot значение VectorMultiplyAdd(LY, RY, Dot)
472 Записывает в Dot значение VectorMultiplyAdd(LZ, RZ, Dot)
474 Объявляет — FSimd4Realf Out;
475 Вызывает VectorStoreAligned(Dot, Out.V)
476 Возвращает Out
```

<a id="sym-1417982"></a>

## Chaos::Private::SimdSquare

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 479 · function

```
FSimd4Realf Chaos::Private::SimdSquare(const FSimd4Realf & InV)
```

AST · строки 479–488

```
481 Объявляет — VectorRegister4f V = VectorLoadAligned(InV.V);
483 Объявляет — VectorRegister4f Product = VectorMultiply(V, V);
485 Объявляет — FSimd4Realf Out;
486 Вызывает VectorStoreAligned(Product, Out.V)
487 Возвращает Out
```

<a id="sym-1417983"></a>

## Chaos::Private::SimdSqrt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 490 · function

```
FSimd4Realf Chaos::Private::SimdSqrt(const FSimd4Realf & InV)
```

AST · строки 490–499

```
492 Объявляет — VectorRegister4f V = VectorLoadAligned(InV.V);
494 Объявляет — VectorRegister4f Sqrt = VectorSqrt(V);
496 Объявляет — FSimd4Realf Out;
497 Вызывает VectorStoreAligned(Sqrt, Out.V)
498 Возвращает Out
```

<a id="sym-1417984"></a>

## Chaos::Private::SimdInvSqrt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 501 · function

```
FSimd4Realf Chaos::Private::SimdInvSqrt(const FSimd4Realf & InV)
```

AST · строки 501–510

```
503 Объявляет — VectorRegister4f V = VectorLoadAligned(InV.V);
505 Объявляет — VectorRegister4f Sqrt = VectorReciprocalSqrt(V);
507 Объявляет — FSimd4Realf Out;
508 Вызывает VectorStoreAligned(Sqrt, Out.V)
509 Возвращает Out
```

<a id="sym-1417985"></a>

## Chaos::Private::SimdMin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 512 · function

```
FSimd4Realf Chaos::Private::SimdMin(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 512–522

```
514 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
515 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
517 Объявляет — VectorRegister4f Min = VectorMin(L, R);
519 Объявляет — FSimd4Realf Out;
520 Вызывает VectorStoreAligned(Min, Out.V)
521 Возвращает Out
```

<a id="sym-1417986"></a>

## Chaos::Private::SimdMax

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 524 · function

```
FSimd4Realf Chaos::Private::SimdMax(const FSimd4Realf & InL,const FSimd4Realf & InR)
```

AST · строки 524–534

```
526 Объявляет — VectorRegister4f L = VectorLoadAligned(InL.V);
527 Объявляет — VectorRegister4f R = VectorLoadAligned(InR.V);
529 Объявляет — VectorRegister4f Max = VectorMax(L, R);
531 Объявляет — FSimd4Realf Out;
532 Вызывает VectorStoreAligned(Max, Out.V)
533 Возвращает Out
```

<a id="sym-1417987"></a>

## Chaos::Private::SimdGatherAligned

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Simd4.h, строка 544 · function

```
FSimd4Vec3f Chaos::Private::SimdGatherAligned(const FVec3f & InA,const FVec3f & InB,const FVec3f & InC,const FVec3f & InD)
```

AST · строки 544–567

```
546 Объявляет — VectorRegister4f A = VectorLoadAligned(&InA.X);
547 Объявляет — VectorRegister4f B = VectorLoadAligned(&InB.X);
548 Объявляет — VectorRegister4f C = VectorLoadAligned(&InC.X);
549 Объявляет — VectorRegister4f D = VectorLoadAligned(&InD.X);
553 Объявляет — VectorRegister4f P = VectorUnpackLo(A, C);
554 Объявляет — VectorRegister4f Q = VectorUnpackLo(B, D);
555 Объявляет — VectorRegister4f R = VectorUnpackHi(A, C);
556 Объявляет — VectorRegister4f S = VectorUnpackHi(B, D);
558 Объявляет — VectorRegister4f X = VectorUnpackLo(P, Q);
559 Объявляет — VectorRegister4f Y = VectorUnpackHi(P, Q);
560 Объявляет — VectorRegister4f Z = VectorUnpackLo(R, S);
562 Объявляет — FSimd4Vec3f Out;
563 Вызывает VectorStoreAligned(X, Out.VX)
564 Вызывает VectorStoreAligned(Y, Out.VY)
565 Вызывает VectorStoreAligned(Z, Out.VZ)
566 Возвращает Out
```

<a id="sym-1417988"></a>

## Chaos::Private::TSimdSelector::SetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 78 · function

```
void Chaos::Private::TSimdSelector::SetValue(const int LaneIndex,bool B)
```

AST · строки 78–81

```
80 Записывает в reinterpret_cast<uint32*>(V)[LaneIndex] значение B ? 0xFFFFFFFF : 0
```

<a id="sym-1417989"></a>

## Chaos::Private::TSimdSelector::GetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 83 · function

```
bool Chaos::Private::TSimdSelector::GetValue(const int LaneIndex) const
```

AST · строки 83–87

```
86 Возвращает (reinterpret_cast<const uint32*>(V)[LaneIndex] != 0)
```

<a id="sym-1417990"></a>

## Chaos::Private::TSimdSelector::True

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 89 · prototype

```
TSimdSelector<TNumLanes> Chaos::Private::TSimdSelector::True()
```

Реализация для этой записи пока не установлена.

<a id="sym-1417991"></a>

## Chaos::Private::TSimdSelector::False

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 90 · prototype

```
TSimdSelector<TNumLanes> Chaos::Private::TSimdSelector::False()
```

Реализация для этой записи пока не установлена.

<a id="sym-1417992"></a>

## Chaos::Private::TSimdValue::SetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 103 · function

```
void Chaos::Private::TSimdValue::SetValue(const int32 LaneIndex,const ValueType F)
```

AST · строки 103–106

```
105 Записывает в V[LaneIndex] значение F
```

<a id="sym-1417993"></a>

## Chaos::Private::TSimdValue::GetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 108 · function

```
ValueType Chaos::Private::TSimdValue::GetValue(const int32 LaneIndex) const
```

Возвращает результат индексирования V значением LaneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 108–111

```
110 Возвращает V[LaneIndex]
```

<a id="sym-1417994"></a>

## Chaos::Private::TSimdValue::SetValues

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 113 · function

```
void Chaos::Private::TSimdValue::SetValues(const ValueType F)
```

AST · строки 113–119

```
115 Цикл — for (int32 LaneIndex = 0; LaneIndex < TNumLanes; ++LaneIndex)
117   Вызывает SetValue(LaneIndex, F)
```

<a id="sym-1417995"></a>

## Chaos::Private::TSimdInt32::TSimdInt32

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 130 · function

```
Chaos::Private::TSimdInt32::TSimdInt32()
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1417996"></a>

## Chaos::Private::TSimdInt32::SetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 134 · function

```
void Chaos::Private::TSimdInt32::SetValue(const int32 LaneIndex,const int32 I)
```

AST · строки 134–137

```
136 Записывает в V[LaneIndex] значение I
```

<a id="sym-1417997"></a>

## Chaos::Private::TSimdInt32::GetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 139 · function

```
int32 Chaos::Private::TSimdInt32::GetValue(const int32 LaneIndex) const
```

Возвращает результат индексирования V значением LaneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 139–142

```
141 Возвращает V[LaneIndex]
```

<a id="sym-1417998"></a>

## Chaos::Private::TSimdInt32::SetValues

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 144 · function

```
void Chaos::Private::TSimdInt32::SetValues(const int32 I)
```

AST · строки 144–147

```
146 Записывает в *this значение Make(I)
```

<a id="sym-1417999"></a>

## Chaos::Private::TSimdInt32::GetMaxValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 149 · function

```
int32 Chaos::Private::TSimdInt32::GetMaxValue() const
```

AST · строки 149–157

```
151 Объявляет — int32 MaxValue = V[0];
152 Цикл — for (int32 LaneIndex = 1; LaneIndex < TNumLanes; ++LaneIndex)
154   Записывает в MaxValue значение FMath::Max(MaxValue, V[LaneIndex])
156 Возвращает MaxValue
```

<a id="sym-1418000"></a>

## Chaos::Private::TSimdInt32::Make

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 159 · prototype

```
TSimdInt32<TNumLanes> Chaos::Private::TSimdInt32::Make(const int32 I)
```

Реализация для этой записи пока не установлена.

