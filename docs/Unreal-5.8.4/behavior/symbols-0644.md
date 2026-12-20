# Записи 643001–644000

[По модулям](README.md) · [Предыдущий том](symbols-0643.md) · [Следующий том](symbols-0645.md)

<a id="sym-643001"></a>

## gte::IntpBSplineUniformShared::ComputePowers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 292 · function

```
void gte::IntpBSplineUniformShared::ComputePowers(int degree,int numControls,Real tmin,Real tmax,std::vector<Real> & powerDSDT)
```

AST · строки 292–303

```
295 Объявляет — Real dsdt = static_cast<Real>(numControls - degree) / (tmax - tmin);
296 Вызывает powerDSDT.resize(degree + 1)
297 Записывает в powerDSDT[0] значение (Real)1
298 Записывает в powerDSDT[1] значение dsdt
299 Цикл — for (int i = 2; i <= degree; ++i)
301   Записывает в powerDSDT[i] значение powerDSDT[i - 1] * dsdt
```

<a id="sym-643002"></a>

## gte::IntpBSplineUniformShared::GetKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 307 · function

```
void gte::IntpBSplineUniformShared::GetKey(Real t,Real tmin,Real tmax,Real dsdt,int numControls,int degree,int & index,Real & u)
```

AST · строки 307–336

```
313 Если (t > tmin)
315   Если (t < tmax)
317     Объявляет — Real smd = dsdt * (t - tmin);
318     Записывает в index значение static_cast<uint32_t>(std::floor(smd))
319     Записывает в u значение smd - static_cast<float>(index)
321   Иначе
327     Записывает в index значение numControls - 1 - degree
328     Записывает в u значение (Real)1
331 Иначе
333   Записывает в index значение 0
334   Записывает в u значение (Real)0
```

<a id="sym-643003"></a>

## gte::IntpBSplineUniformShared::GetRowIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 343 · function

```
int gte::IntpBSplineUniformShared::GetRowIndex(std::vector<int> const & i) const
```

AST · строки 343–353

```
345 Объявляет — int rowIndex = i[mNumDimensions - 1];
346 Объявляет — int j1 = 2 * mNumDimensions - 2;
347 Цикл — for (int j0 = mNumDimensions - 2; j0 >= 0; --j0, --j1)
349   Записывает в rowIndex значение mTBound[j1] * rowIndex + i[j0]
351 Записывает в rowIndex значение mTBound[j1] * rowIndex
352 Возвращает rowIndex
```

<a id="sym-643004"></a>

## gte::IntpBSplineUniformShared::GetIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 358 · function

```
int gte::IntpBSplineUniformShared::GetIndex(int rowIndex,std::vector<int> const & k) const
```

AST · строки 358–366

```
360 Объявляет — int index = rowIndex + k[mNumDimensions - 1];
361 Цикл — for (int j = mNumDimensions - 2; j >= 0; --j)
363   Записывает в index значение mTBound[j] * index + k[j]
365 Возвращает index
```

<a id="sym-643005"></a>

## gte::IntpBSplineUniformShared::ComputeTensor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 370 · function

```
void gte::IntpBSplineUniformShared::ComputeTensor(int const * i,int const * k,int index)
```

AST · строки 370–397

```
372 Объявляет — auto element = mCTZero;
373 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
375   Записывает в mComputeJTuple[dim] значение 0
377 Цикл — for (int iterate = 0; iterate < mNumLocalControls; ++iterate)
379   Объявляет — Real blend(1);
380   Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
382     Обновляет blend операцией *= с mBlender[dim][k[dim] + mDegreeP1[dim] * mComputeJTuple[dim]]
383     Записывает в mComputeSumIJTuple[dim] значение i[dim] + mComputeJTuple[dim]
385   Записывает в element значение element + (*mControls)(mComputeSumIJTuple.data()) * blend
387   Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
389     Если (++mComputeJTuple[dim] < mDegreeP1[dim])
391       Выходит из ближайшего цикла или switch — break;
393     Записывает в mComputeJTuple[dim] значение 0
396 Записывает в mTensor[index] значение element
```

<a id="sym-643006"></a>

## gte::IntpBSplineUniformShared::InitializeTensors

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 401 · function

```
void gte::IntpBSplineUniformShared::InitializeTensors()
```

AST · строки 401–444

```
403 Вызывает mTBound.resize(2 * mNumDimensions)
404 Вызывает mComputeJTuple.resize(mNumDimensions)
405 Вызывает mComputeSumIJTuple.resize(mNumDimensions)
406 Вызывает mDegreeMinusOrder.resize(mNumDimensions)
407 Вызывает mTerm.resize(mNumDimensions)
409 Объявляет — int current = 0;
410 Объявляет — int numCached = 1;
411 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim, ++current)
413   Записывает в mTBound[current] значение mDegreeP1[dim]
414   Обновляет numCached операцией *= с mTBound[current]
416 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim, ++current)
418   Записывает в mTBound[current] значение mNumControls[dim] - mDegree[dim]
419   Обновляет numCached операцией *= с mTBound[current]
421 Вызывает mTensor.resize(numCached)
422 Вызывает mCached.resize(numCached)
423 Если (mCacheMode == PRE_CACHING)
425   Объявляет — std::vector<int> tuple(2 * mNumDimensions, 0);
426   Цикл — for (int index = 0; index < numCached; ++index)
428     Вызывает ComputeTensor(&tuple[mNumDimensions], &tuple[0], index)
429     Цикл — for (int i = 0; i < 2 * mNumDimensions; ++i)
431       Если (++tuple[i] < mTBound[i])
433         Выходит из ближайшего цикла или switch — break;
435       Записывает в tuple[i] значение 0
438   Вызывает std::fill(mCached.begin(), mCached.end(), true)
440 Иначе
442   Вызывает std::fill(mCached.begin(), mCached.end(), false)
```

<a id="sym-643007"></a>

## gte::IntpBSplineUniformShared::EvaluateNoCaching

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 449 · function

```
Controls::Type gte::IntpBSplineUniformShared::EvaluateNoCaching(int const * order,Real const * t)
```

AST · строки 449–525

```
451 Объявляет — auto result = mCTZero;
452 Если (!mValid)
454   Возвращает result
457 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
459   Если (order[dim] < 0 || order[dim] > mDegree[dim])
461     Возвращает result
465 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
467   Вызывает GetKey(t[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim][1], mNumControls[dim], mDegree[dim], mITuple[dim], mUTuple[dim])
471 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
473   Объявляет — int jIndex = 0;
474   Цикл — for (int j = 0; j <= mDegree[dim]; ++j)
476     Объявляет — int kjIndex = mDegree[dim] + jIndex;
477     Объявляет — int ell = mLMax[dim][order[dim]];
478     Записывает в mPhi[dim][j] значение (Real)0
479     Цикл — for (int k = mDegree[dim]; k >= order[dim]; --k)
481       Записывает в mPhi[dim][j] значение mPhi[dim][j] * mUTuple[dim] + mBlender[dim][kjIndex--] * mDCoefficient[dim][ell--]
484     Обновляет jIndex операцией += с mDegreeP1[dim]
488 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
490   Записывает в mJTuple[dim] значение 0
491   Записывает в mSumIJTuple[dim] значение mITuple[dim]
492   Записывает в mPTuple[dim] значение mPhi[dim][0]
494 Цикл — for (int iterate = 0; iterate < mNumLocalControls; ++iterate)
496   Объявляет — Real product(1);
497   Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
499     Обновляет product операцией *= с mPTuple[dim]
502   Записывает в result значение result + (*mControls)(mSumIJTuple.data()) * product
504   Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
506     Если (++mJTuple[dim] <= mDegree[dim])
508       Записывает в mSumIJTuple[dim] значение mITuple[dim] + mJTuple[dim]
509       Записывает в mPTuple[dim] значение mPhi[dim][mJTuple[dim]]
510       Выходит из ближайшего цикла или switch — break;
512     Записывает в mJTuple[dim] значение 0
513     Записывает в mSumIJTuple[dim] значение mITuple[dim]
514     Записывает в mPTuple[dim] значение mPhi[dim][0]
518 Объявляет — Real adjust(1);
519 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
521   Обновляет adjust операцией *= с mPowerDSDT[dim][order[dim]]
523 Записывает в result значение result * adjust
524 Возвращает result
```

<a id="sym-643008"></a>

## gte::IntpBSplineUniformShared::EvaluateCaching

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 527 · function

```
Controls::Type gte::IntpBSplineUniformShared::EvaluateCaching(int const * order,Real const * t)
```

AST · строки 527–596

```
529 Если (!mValid)
531   Возвращает mCTZero
534 Объявляет — int numIterates = 1;
535 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
537   Записывает в mDegreeMinusOrder[dim] значение mDegree[dim] - order[dim]
538   Если (mDegreeMinusOrder[dim] < 0 || mDegreeMinusOrder[dim] > mDegree[dim])
540     Возвращает mCTZero
542   Обновляет numIterates операцией *= с mDegreeMinusOrder[dim] + 1
545 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
547   Вызывает GetKey(t[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim][1], mNumControls[dim], mDegree[dim], mITuple[dim], mUTuple[dim])
551 Объявляет — int rowIndex = GetRowIndex(mITuple);
552 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
554   Записывает в mJTuple[dim] значение 0
555   Записывает в mKTuple[dim] значение mDegree[dim]
556   Записывает в mLTuple[dim] значение mLMax[dim][order[dim]]
557   Записывает в mTerm[dim] значение mCTZero
559 Цикл — for (int iterate = 0; iterate < numIterates; ++iterate)
561   Объявляет — int index = GetIndex(rowIndex, mKTuple);
562   Если (mCacheMode == ON_DEMAND_CACHING && !mCached[index])
564     Вызывает ComputeTensor(mITuple.data(), mKTuple.data(), index)
565     Записывает в mCached[index] значение true
567   Записывает в mTerm[0] значение mTerm[0] * mUTuple[0] + mTensor[index] * mDCoefficient[0][mLTuple[0]]
568   Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
570     Если (++mJTuple[dim] <= mDegreeMinusOrder[dim])
572       Операция — --mKTuple[dim]
573       Операция — --mLTuple[dim]
574       Выходит из ближайшего цикла или switch — break;
576     Объявляет — int dimp1 = dim + 1;
577     Если (dimp1 < mNumDimensions)
579       Записывает в mTerm[dimp1] значение mTerm[dimp1] * mUTuple[dimp1] + mTerm[dim] * mDCoefficient[dimp1][mLTuple[dimp1]]
580       Записывает в mTerm[dim] значение mCTZero
581       Записывает в mJTuple[dim] значение 0
582       Записывает в mKTuple[dim] значение mDegree[dim]
583       Записывает в mLTuple[dim] значение mLMax[dim][order[dim]]
587 Объявляет — auto result = mTerm[mNumDimensions - 1];
589 Объявляет — Real adjust(1);
590 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
592   Обновляет adjust операцией *= с mPowerDSDT[dim][order[dim]]
594 Записывает в result значение result * adjust
595 Возвращает result
```

<a id="sym-643009"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 651 · function

```
gte::IntpBSplineUniform::IntpBSplineUniform(std::array<int,N> const & degrees,Controls const & controls,typename Controls::Type ctZero,int cacheMode)
```

AST · строки 651–661

```
653 Инициализирует — : IntpBSplineUniformShared<Real, Controls>(N, degrees.data(), controls, ctZero, cacheMode)
657 Если (!this->mValid)
659   Завершает вызов без значения
```

<a id="sym-643010"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 664 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform const &)
```

Явное объявление · строки 664–664

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643011"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 665 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform const &)
```

Явное объявление · строки 665–665

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643012"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 666 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform &&)
```

Явное объявление · строки 666–666

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643013"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 667 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform &&)
```

Явное объявление · строки 667–667

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643014"></a>

## gte::IntpBSplineUniform::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 672 · function

```
Controls::Type gte::IntpBSplineUniform::Evaluate(std::array<int,N> const & order,std::array<Real,N> const & t)
```

AST · строки 672–690

```
675 Если (this->mValid)
677   Если (this->mCacheMode == this->NO_CACHING)
679     Возвращает this->EvaluateNoCaching(order.data(), t.data())
681   Иначе
683     Возвращает this->EvaluateCaching(order.data(), t.data())
686 Иначе
688   Возвращает this->mCTZero
```

<a id="sym-643015"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 704 · function

```
gte::IntpBSplineUniform::IntpBSplineUniform(std::vector<int> const & degrees,Controls const & controls,typename Controls::Type ctZero,int cacheMode)
```

AST · строки 704–714

```
706 Инициализирует — : IntpBSplineUniformShared<Real, Controls>(static_cast<int>(degrees.size()), degrees.data(), controls, ctZero, cacheMode)
710 Если (!this->mValid)
712   Завершает вызов без значения
```

<a id="sym-643016"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 717 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform const &)
```

Явное объявление · строки 717–717

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643017"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 718 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform const &)
```

Явное объявление · строки 718–718

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643018"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 719 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform &&)
```

Явное объявление · строки 719–719

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643019"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 720 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform &&)
```

Явное объявление · строки 720–720

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643020"></a>

## gte::IntpBSplineUniform::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 725 · function

```
Controls::Type gte::IntpBSplineUniform::Evaluate(std::vector<int> const & order,std::vector<Real> const & t)
```

AST · строки 725–745

```
728 Если (this->mValid && static_cast<int>(order.size()) >= this->mNumDimensions && static_cast<int>(t.size()) >= this->mNumDimensions)
732   Если (this->mCacheMode == this->NO_CACHING)
734     Возвращает this->EvaluateNoCaching(order.data(), t.data())
736   Иначе
738     Возвращает this->EvaluateCaching(order.data(), t.data())
741 Иначе
743   Возвращает this->mCTZero
```

<a id="sym-643021"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 764 · function

```
gte::IntpBSplineUniform::IntpBSplineUniform(int degree,Controls const & controls,typename Controls::Type ctZero,int cacheMode)
```

AST · строки 764–796

```
766 Инициализирует — : IntpBSplineUniformShared<Real, Controls>(), mDegree(degree), mControls(&controls), mCTZero(ctZero), mCacheMode(cacheMode), mValid(IsValid())
774 Если (!mValid)
776   Завершает вызов без значения
779 Записывает в mDegreeP1 значение mDegree + 1
780 Записывает в mNumControls значение mControls->GetSize(0)
781 Записывает в mTMin значение (Real)-0.5
782 Записывает в mTMax значение static_cast<Real>(mNumControls) - (Real)0.5
783 Записывает в mNumTRows значение 0
784 Записывает в mNumTCols значение 0
785 Вызывает this->ComputeBlendingMatrix(mDegree, mBlender)
786 Вызывает this->ComputeDCoefficients(mDegree, mDCoefficient, mLMax)
787 Вызывает this->ComputePowers(mDegree, mNumControls, mTMin, mTMax, mPowerDSDT)
788 Если (mCacheMode == this->NO_CACHING)
790   Вызывает mPhi.resize(mDegreeP1)
792 Иначе
794   Вызывает InitializeTensors()
```

<a id="sym-643022"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 799 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform const &)
```

Явное объявление · строки 799–799

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643023"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 800 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform const &)
```

Явное объявление · строки 800–800

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643024"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 801 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform &&)
```

Явное объявление · строки 801–801

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643025"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 802 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform &&)
```

Явное объявление · строки 802–802

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643026"></a>

## gte::IntpBSplineUniform::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 805 · function

```
int gte::IntpBSplineUniform::GetDegree(int) const
```

AST · строки 805–805

```
805 Возвращает mDegree
```

<a id="sym-643027"></a>

## gte::IntpBSplineUniform::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 806 · function

```
int gte::IntpBSplineUniform::GetNumControls(int) const
```

AST · строки 806–806

```
806 Возвращает mNumControls
```

<a id="sym-643028"></a>

## gte::IntpBSplineUniform::GetTMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 807 · function

```
Real gte::IntpBSplineUniform::GetTMin(int) const
```

AST · строки 807–807

```
807 Возвращает mTMin
```

<a id="sym-643029"></a>

## gte::IntpBSplineUniform::GetTMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 808 · function

```
Real gte::IntpBSplineUniform::GetTMax(int) const
```

AST · строки 808–808

```
808 Возвращает mTMax
```

<a id="sym-643030"></a>

## gte::IntpBSplineUniform::GetCacheMode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 809 · function

```
int gte::IntpBSplineUniform::GetCacheMode() const
```

AST · строки 809–809

```
809 Возвращает mCacheMode
```

<a id="sym-643031"></a>

## gte::IntpBSplineUniform::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 814 · function

```
Controls::Type gte::IntpBSplineUniform::Evaluate(std::array<int,1> const & order,std::array<Real,1> const & t)
```

AST · строки 814–865

```
817 Объявляет — auto result = mCTZero;
818 Если (mValid && 0 <= order[0] && order[0] <= mDegree)
821   Объявляет — int i;
822   Объявляет — Real u;
823   Вызывает this->GetKey(t[0], mTMin, mTMax, mPowerDSDT[1], mNumControls, mDegree, i, u)
825   Если (mCacheMode == this->NO_CACHING)
827     Объявляет — int jIndex = 0;
828     Цикл — for (int j = 0; j <= mDegree; ++j)
830       Объявляет — int kjIndex = mDegree + jIndex;
831       Объявляет — int ell = mLMax[order[0]];
832       Записывает в mPhi[j] значение (Real)0
833       Цикл — for (int k = mDegree; k >= order[0]; --k)
835         Записывает в mPhi[j] значение mPhi[j] * u + mBlender[kjIndex--] * mDCoefficient[ell--]
837       Обновляет jIndex операцией += с mDegreeP1
840     Цикл — for (int j = 0; j <= mDegree; ++j)
842       Записывает в result значение result + (*mControls)(i + j) * mPhi[j]
845   Иначе
847     Объявляет — int iIndex = mNumTCols * i;
848     Объявляет — int kiIndex = mDegree + iIndex;
849     Объявляет — int ell = mLMax[order[0]];
850     Цикл — for (int k = mDegree; k >= order[0]; --k)
852       Если (mCacheMode == this->ON_DEMAND_CACHING && !mCached[kiIndex])
854         Вызывает ComputeTensor(i, k, kiIndex)
855         Записывает в mCached[kiIndex] значение true
858       Записывает в result значение result * u + mTensor[kiIndex--] * mDCoefficient[ell--]
862   Записывает в result значение result * mPowerDSDT[order[0]]
864 Возвращает result
```

<a id="sym-643032"></a>

## gte::IntpBSplineUniform::IsValid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 870 · function

```
bool gte::IntpBSplineUniform::IsValid()
```

AST · строки 870–880

```
874 Если (mControls->GetSize(0) <= mDegree + 1)
876   Вызывает LogError("Incompatible degree and number of controls.")
877   Возвращает false
879 Возвращает true
```

<a id="sym-643033"></a>

## gte::IntpBSplineUniform::ComputeTensor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 882 · function

```
void gte::IntpBSplineUniform::ComputeTensor(int r,int c,int index)
```

AST · строки 882–890

```
884 Объявляет — auto element = mCTZero;
885 Цикл — for (int j = 0; j <= mDegree; ++j)
887   Записывает в element значение element + (*mControls)(r + j) * mBlender[c + mDegreeP1 * j]
889 Записывает в mTensor[index] значение element
```

<a id="sym-643034"></a>

## gte::IntpBSplineUniform::InitializeTensors

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 892 · function

```
void gte::IntpBSplineUniform::InitializeTensors()
```

AST · строки 892–914

```
894 Записывает в mNumTRows значение mNumControls - mDegree
895 Записывает в mNumTCols значение mDegreeP1
896 Объявляет — int numCached = mNumTRows * mNumTCols;
897 Вызывает mTensor.resize(numCached)
898 Вызывает mCached.resize(numCached)
899 Если (mCacheMode == this->PRE_CACHING)
901   Цикл — for (int r = 0, index = 0; r < mNumTRows; ++r)
903     Цикл — for (int c = 0; c < mNumTCols; ++c, ++index)
905       Вызывает ComputeTensor(r, c, index)
908   Вызывает std::fill(mCached.begin(), mCached.end(), true)
910 Иначе
912   Вызывает std::fill(mCached.begin(), mCached.end(), false)
```

<a id="sym-643035"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 952 · function

```
gte::IntpBSplineUniform::IntpBSplineUniform(std::array<int,2> const & degrees,Controls const & controls,typename Controls::Type ctZero,int cacheMode)
```

AST · строки 952–991

```
954 Инициализирует — : IntpBSplineUniformShared<Real, Controls>(), mDegree(degrees), mControls(&controls), mCTZero(ctZero), mCacheMode(cacheMode), mValid(IsValid())
962 Если (!mValid)
964   Завершает вызов без значения
967 Цикл — for (int dim = 0; dim < 2; ++dim)
969   Записывает в mDegreeP1[dim] значение mDegree[dim] + 1
970   Записывает в mNumControls[dim] значение mControls->GetSize(dim)
971   Записывает в mTMin[dim] значение (Real)-0.5
972   Записывает в mTMax[dim] значение static_cast<Real>(mNumControls[dim]) - (Real)0.5
973   Записывает в mNumTRows[dim] значение 0
974   Записывает в mNumTCols[dim] значение 0
975   Вызывает this->ComputeBlendingMatrix(mDegree[dim], mBlender[dim])
976   Вызывает this->ComputeDCoefficients(mDegree[dim], mDCoefficient[dim], mLMax[dim])
977   Вызывает this->ComputePowers(mDegree[dim], mNumControls[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim])
980 Если (mCacheMode == this->NO_CACHING)
982   Цикл — for (int dim = 0; dim < 2; ++dim)
984     Вызывает mPhi[dim].resize(mDegreeP1[dim])
987 Иначе
989   Вызывает InitializeTensors()
```

<a id="sym-643036"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 994 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform const &)
```

Явное объявление · строки 994–994

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643037"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 995 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform const &)
```

Явное объявление · строки 995–995

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643038"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 996 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform &&)
```

Явное объявление · строки 996–996

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643039"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 997 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform &&)
```

Явное объявление · строки 997–997

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643040"></a>

## gte::IntpBSplineUniform::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1000 · function

```
int gte::IntpBSplineUniform::GetDegree(int dim) const
```

Возвращает результат индексирования mDegree значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mDegree.

AST · строки 1000–1000

```
1000 Возвращает mDegree[dim]
```

<a id="sym-643041"></a>

## gte::IntpBSplineUniform::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1001 · function

```
int gte::IntpBSplineUniform::GetNumControls(int dim) const
```

Возвращает результат индексирования mNumControls значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mNumControls.

AST · строки 1001–1001

```
1001 Возвращает mNumControls[dim]
```

<a id="sym-643042"></a>

## gte::IntpBSplineUniform::GetTMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1002 · function

```
Real gte::IntpBSplineUniform::GetTMin(int dim) const
```

Возвращает результат индексирования mTMin значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mTMin.

AST · строки 1002–1002

```
1002 Возвращает mTMin[dim]
```

<a id="sym-643043"></a>

## gte::IntpBSplineUniform::GetTMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1003 · function

```
Real gte::IntpBSplineUniform::GetTMax(int dim) const
```

Возвращает результат индексирования mTMax значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mTMax.

AST · строки 1003–1003

```
1003 Возвращает mTMax[dim]
```

<a id="sym-643044"></a>

## gte::IntpBSplineUniform::GetCacheMode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1004 · function

```
int gte::IntpBSplineUniform::GetCacheMode() const
```

AST · строки 1004–1004

```
1004 Возвращает mCacheMode
```

<a id="sym-643045"></a>

## gte::IntpBSplineUniform::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1011 · function

```
Controls::Type gte::IntpBSplineUniform::Evaluate(std::array<int,2> const & order,std::array<Real,2> const & t)
```

AST · строки 1011–1089

```
1014 Объявляет — auto result = mCTZero;
1015 Если (mValid && 0 <= order[0] && order[0] <= mDegree[0] && 0 <= order[1] && order[1] <= mDegree[1])
1019   Объявляет — std::array<int, 2> i;
1020   Объявляет — std::array<Real, 2> u;
1021   Цикл — for (int dim = 0; dim < 2; ++dim)
1023     Вызывает this->GetKey(t[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim][1], mNumControls[dim], mDegree[dim], i[dim], u[dim])
1027   Если (mCacheMode == this->NO_CACHING)
1029     Цикл — for (int dim = 0; dim < 2; ++dim)
1031       Объявляет — int jIndex = 0;
1032       Цикл — for (int j = 0; j <= mDegree[dim]; ++j)
1034         Объявляет — int kjIndex = mDegree[dim] + jIndex;
1035         Объявляет — int ell = mLMax[dim][order[dim]];
1036         Записывает в mPhi[dim][j] значение (Real)0
1037         Цикл — for (int k = mDegree[dim]; k >= order[dim]; --k)
1039           Записывает в mPhi[dim][j] значение mPhi[dim][j] * u[dim] + mBlender[dim][kjIndex--] * mDCoefficient[dim][ell--]
1042         Обновляет jIndex операцией += с mDegreeP1[dim]
1046     Цикл — for (int j1 = 0; j1 <= mDegree[1]; ++j1)
1048       Объявляет — Real phi1 = mPhi[1][j1];
1049       Цикл — for (int j0 = 0; j0 <= mDegree[0]; ++j0)
1051         Объявляет — Real phi0 = mPhi[0][j0];
1052         Объявляет — Real phi01 = phi0 * phi1;
1053         Записывает в result значение result + (*mControls)(i[0] + j0, i[1] + j1) * phi01
1057   Иначе
1059     Объявляет — int i0i1Index = mNumTCols[1] * (i[0] + mNumTRows[0] * i[1]);
1060     Объявляет — int k1i0i1Index = mDegree[1] + i0i1Index;
1061     Объявляет — int ell1 = mLMax[1][order[1]];
1062     Цикл — for (int k1 = mDegree[1]; k1 >= order[1]; --k1)
1064       Объявляет — int k0k1i0i1Index = mDegree[0] + mNumTCols[0] * k1i0i1Index;
1065       Объявляет — int ell0 = mLMax[0][order[0]];
1066       Объявляет — auto term = mCTZero;
1067       Цикл — for (int k0 = mDegree[0]; k0 >= order[0]; --k0)
1069         Если (mCacheMode == this->ON_DEMAND_CACHING && !mCached[k0k1i0i1Index])
1071           Вызывает ComputeTensor(i[0], i[1], k0, k1, k0k1i0i1Index)
1072           Записывает в mCached[k0k1i0i1Index] значение true
1074         Записывает в term значение term * u[0] + mTensor[k0k1i0i1Index--] * mDCoefficient[0][ell0--]
1076       Записывает в result значение result * u[1] + term * mDCoefficient[1][ell1--]
1077       Операция — --k1i0i1Index
1081   Объявляет — Real adjust(1);
1082   Цикл — for (int dim = 0; dim < 2; ++dim)
1084     Обновляет adjust операцией *= с mPowerDSDT[dim][order[dim]]
1086   Записывает в result значение result * adjust
1088 Возвращает result
```

<a id="sym-643046"></a>

## gte::IntpBSplineUniform::IsValid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1093 · function

```
bool gte::IntpBSplineUniform::IsValid()
```

AST · строки 1093–1106

```
1097 Цикл — for (int dim = 0; dim < 2; ++dim)
1099   Если (mControls->GetSize(dim) <= mDegree[dim] + 1)
1101     Вызывает LogError("Incompatible degree and number of controls.")
1102     Возвращает false
1105 Возвращает true
```

<a id="sym-643047"></a>

## gte::IntpBSplineUniform::ComputeTensor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1108 · function

```
void gte::IntpBSplineUniform::ComputeTensor(int r0,int r1,int c0,int c1,int index)
```

AST · строки 1108–1122

```
1110 Объявляет — auto element = mCTZero;
1111 Цикл — for (int j1 = 0; j1 <= mDegree[1]; ++j1)
1113   Объявляет — Real blend1 = mBlender[1][c1 + mDegreeP1[1] * j1];
1114   Цикл — for (int j0 = 0; j0 <= mDegree[0]; ++j0)
1116     Объявляет — Real blend0 = mBlender[0][c0 + mDegreeP1[0] * j0];
1117     Объявляет — Real blend01 = blend0 * blend1;
1118     Записывает в element значение element + (*mControls)(r0 + j0, r1 + j1) * blend01
1121 Записывает в mTensor[index] значение element
```

<a id="sym-643048"></a>

## gte::IntpBSplineUniform::InitializeTensors

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1124 · function

```
void gte::IntpBSplineUniform::InitializeTensors()
```

AST · строки 1124–1156

```
1126 Объявляет — int numCached = 1;
1127 Цикл — for (int dim = 0; dim < 2; ++dim)
1129   Записывает в mNumTRows[dim] значение mNumControls[dim] - mDegree[dim]
1130   Записывает в mNumTCols[dim] значение mDegreeP1[dim]
1131   Обновляет numCached операцией *= с mNumTRows[dim] * mNumTCols[dim]
1133 Вызывает mTensor.resize(numCached)
1134 Вызывает mCached.resize(numCached)
1135 Если (mCacheMode == this->PRE_CACHING)
1137   Цикл — for (int r1 = 0, index = 0; r1 < mNumTRows[1]; ++r1)
1139     Цикл — for (int r0 = 0; r0 < mNumTRows[0]; ++r0)
1141       Цикл — for (int c1 = 0; c1 < mNumTCols[1]; ++c1)
1143         Цикл — for (int c0 = 0; c0 < mNumTCols[0]; ++c0, ++index)
1145           Вызывает ComputeTensor(r0, r1, c0, c1, index)
1150   Вызывает std::fill(mCached.begin(), mCached.end(), true)
1152 Иначе
1154   Вызывает std::fill(mCached.begin(), mCached.end(), false)
```

<a id="sym-643049"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1194 · function

```
gte::IntpBSplineUniform::IntpBSplineUniform(std::array<int,3> const & degrees,Controls const & controls,typename Controls::Type ctZero,int cacheMode)
```

AST · строки 1194–1234

```
1196 Инициализирует — : IntpBSplineUniformShared<Real, Controls>(), mDegree(degrees), mControls(&controls), mCTZero(ctZero), mCacheMode(cacheMode), mValid(IsValid())
1204 Если (!mValid)
1206   Завершает вызов без значения
1209 Цикл — for (int dim = 0; dim < 3; ++dim)
1211   Записывает в mDegreeP1[dim] значение mDegree[dim] + 1
1212   Записывает в mNumControls[dim] значение mControls->GetSize(dim)
1213   Записывает в mTMin[dim] значение (Real)-0.5
1214   Записывает в mTMax[dim] значение static_cast<Real>(mNumControls[dim]) - (Real)0.5
1215   Записывает в mNumTRows[dim] значение 0
1216   Записывает в mNumTCols[dim] значение 0
1217   Вызывает this->ComputeBlendingMatrix(mDegree[dim], mBlender[dim])
1218   Вызывает this->ComputeDCoefficients(mDegree[dim], mDCoefficient[dim], mLMax[dim])
1219   Вызывает this->ComputePowers(mDegree[dim], mNumControls[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim])
1222 Если (mCacheMode == this->NO_CACHING)
1224   Цикл — for (int dim = 0; dim < 3; ++dim)
1226     Вызывает mPhi[dim].resize(mDegreeP1[dim])
1229 Иначе
1231   Вызывает InitializeTensors()
```

<a id="sym-643050"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1237 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform const &)
```

Явное объявление · строки 1237–1237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643051"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1238 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform const &)
```

Явное объявление · строки 1238–1238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643052"></a>

## gte::IntpBSplineUniform::IntpBSplineUniform

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1239 · prototype

```
gte::IntpBSplineUniform::IntpBSplineUniform(IntpBSplineUniform &&)
```

Явное объявление · строки 1239–1239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643053"></a>

## gte::IntpBSplineUniform::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1240 · prototype

```
IntpBSplineUniform & gte::IntpBSplineUniform::operator =(IntpBSplineUniform &&)
```

Явное объявление · строки 1240–1240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643054"></a>

## gte::IntpBSplineUniform::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1243 · function

```
int gte::IntpBSplineUniform::GetDegree(int dim) const
```

Возвращает результат индексирования mDegree значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mDegree.

AST · строки 1243–1243

```
1243 Возвращает mDegree[dim]
```

<a id="sym-643055"></a>

## gte::IntpBSplineUniform::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1244 · function

```
int gte::IntpBSplineUniform::GetNumControls(int dim) const
```

Возвращает результат индексирования mNumControls значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mNumControls.

AST · строки 1244–1244

```
1244 Возвращает mNumControls[dim]
```

<a id="sym-643056"></a>

## gte::IntpBSplineUniform::GetTMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1245 · function

```
Real gte::IntpBSplineUniform::GetTMin(int dim) const
```

Возвращает результат индексирования mTMin значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mTMin.

AST · строки 1245–1245

```
1245 Возвращает mTMin[dim]
```

<a id="sym-643057"></a>

## gte::IntpBSplineUniform::GetTMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1246 · function

```
Real gte::IntpBSplineUniform::GetTMax(int dim) const
```

Возвращает результат индексирования mTMax значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mTMax.

AST · строки 1246–1246

```
1246 Возвращает mTMax[dim]
```

<a id="sym-643058"></a>

## gte::IntpBSplineUniform::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1254 · function

```
Controls::Type gte::IntpBSplineUniform::Evaluate(std::array<int,3> const & order,std::array<Real,3> const & t)
```

AST · строки 1254–1347

```
1257 Объявляет — auto result = mCTZero;
1258 Если (mValid && 0 <= order[0] && order[0] <= mDegree[0] && 0 <= order[1] && order[1] <= mDegree[1] && 0 <= order[2] && order[2] <= mDegree[2])
1263   Объявляет — std::array<int, 3> i;
1264   Объявляет — std::array<Real, 3> u;
1265   Цикл — for (int dim = 0; dim < 3; ++dim)
1267     Вызывает this->GetKey(t[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim][1], mNumControls[dim], mDegree[dim], i[dim], u[dim])
1271   Если (mCacheMode == this->NO_CACHING)
1273     Цикл — for (int dim = 0; dim < 3; ++dim)
1275       Объявляет — int jIndex = 0;
1276       Цикл — for (int j = 0; j <= mDegree[dim]; ++j)
1278         Объявляет — int kjIndex = mDegree[dim] + jIndex;
1279         Объявляет — int ell = mLMax[dim][order[dim]];
1280         Записывает в mPhi[dim][j] значение (Real)0
1281         Цикл — for (int k = mDegree[dim]; k >= order[dim]; --k)
1283           Записывает в mPhi[dim][j] значение mPhi[dim][j] * u[dim] + mBlender[dim][kjIndex--] * mDCoefficient[dim][ell--]
1286         Обновляет jIndex операцией += с mDegreeP1[dim]
1290     Цикл — for (int j2 = 0; j2 <= mDegree[2]; ++j2)
1292       Объявляет — Real phi2 = mPhi[2][j2];
1293       Цикл — for (int j1 = 0; j1 <= mDegree[1]; ++j1)
1295         Объявляет — Real phi1 = mPhi[1][j1];
1296         Объявляет — Real phi12 = phi1 * phi2;
1297         Цикл — for (int j0 = 0; j0 <= mDegree[0]; ++j0)
1299           Объявляет — Real phi0 = mPhi[0][j0];
1300           Объявляет — Real phi012 = phi0 * phi12;
1301           Записывает в result значение result + (*mControls)(i[0] + j0, i[1] + j1, i[2] + j2) * phi012
1306   Иначе
1308     Объявляет — int i0i1i2Index = mNumTCols[2] * (i[0] + mNumTRows[0] * (i[1] + mNumTRows[1] * i[2]));
1309     Объявляет — int k2i0i1i2Index = mDegree[2] + i0i1i2Index;
1310     Объявляет — int ell2 = mLMax[2][order[2]];
1311     Цикл — for (int k2 = mDegree[2]; k2 >= order[2]; --k2)
1313       Объявляет — int k1k2i0i1i2Index = mDegree[1] + mNumTCols[1] * k2i0i1i2Index;
1314       Объявляет — int ell1 = mLMax[1][order[1]];
1315       Объявляет — auto term1 = mCTZero;
1316       Цикл — for (int k1 = mDegree[1]; k1 >= order[1]; --k1)
1318         Объявляет — int k0k1k2i0i1i2Index = mDegree[0] + mNumTCols[0] * k1k2i0i1i2Index;
1319         Объявляет — int ell0 = mLMax[0][order[0]];
1320         Объявляет — auto term0 = mCTZero;
1321         Цикл — for (int k0 = mDegree[0]; k0 >= order[0]; --k0)
1323           Если (mCacheMode == this->ON_DEMAND_CACHING && !mCached[k0k1k2i0i1i2Index])
1325             Вызывает ComputeTensor(i[0], i[1], i[2], k0, k1, k2, k0k1k2i0i1i2Index)
1326             Записывает в mCached[k0k1k2i0i1i2Index] значение true
1329           Записывает в term0 значение term0 * u[0] + mTensor[k0k1k2i0i1i2Index--] * mDCoefficient[0][ell0--]
1331         Записывает в term1 значение term1 * u[1] + term0 * mDCoefficient[1][ell1--]
1332         Операция — --k1k2i0i1i2Index
1334       Записывает в result значение result * u[2] + term1 * mDCoefficient[2][ell2--]
1335       Операция — --k2i0i1i2Index
1339   Объявляет — Real adjust(1);
1340   Цикл — for (int dim = 0; dim < 3; ++dim)
1342     Обновляет adjust операцией *= с mPowerDSDT[dim][order[dim]]
1344   Записывает в result значение result * adjust
1346 Возвращает result
```

<a id="sym-643059"></a>

## gte::IntpBSplineUniform::IsValid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1352 · function

```
bool gte::IntpBSplineUniform::IsValid()
```

AST · строки 1352–1365

```
1356 Цикл — for (int dim = 0; dim < 3; ++dim)
1358   Если (mControls->GetSize(dim) <= mDegree[dim] + 1)
1360     Вызывает LogError("Incompatible degree and number of controls.")
1361     Возвращает false
1364 Возвращает true
```

<a id="sym-643060"></a>

## gte::IntpBSplineUniform::ComputeTensor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1367 · function

```
void gte::IntpBSplineUniform::ComputeTensor(int r0,int r1,int r2,int c0,int c1,int c2,int index)
```

AST · строки 1367–1386

```
1369 Объявляет — auto element = mCTZero;
1370 Цикл — for (int j2 = 0; j2 <= mDegree[2]; ++j2)
1372   Объявляет — Real blend2 = mBlender[2][c2 + mDegreeP1[2] * j2];
1373   Цикл — for (int j1 = 0; j1 <= mDegree[1]; ++j1)
1375     Объявляет — Real blend1 = mBlender[1][c1 + mDegreeP1[1] * j1];
1376     Объявляет — Real blend12 = blend1 * blend2;
1377     Цикл — for (int j0 = 0; j0 <= mDegree[0]; ++j0)
1379       Объявляет — Real blend0 = mBlender[0][c0 + mDegreeP1[0] * j0];
1380       Объявляет — Real blend012 = blend0 * blend12;
1381       Записывает в element значение element + (*mControls)(r0 + j0, r1 + j1, r2 + j2) * blend012
1385 Записывает в mTensor[index] значение element
```

<a id="sym-643061"></a>

## gte::IntpBSplineUniform::InitializeTensors

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 1388 · function

```
void gte::IntpBSplineUniform::InitializeTensors()
```

AST · строки 1388–1426

```
1390 Объявляет — int numCached = 1;
1391 Цикл — for (int dim = 0; dim < 3; ++dim)
1393   Записывает в mNumTRows[dim] значение mNumControls[dim] - mDegree[dim]
1394   Записывает в mNumTCols[dim] значение mDegreeP1[dim]
1395   Обновляет numCached операцией *= с mNumTRows[dim] * mNumTCols[dim]
1397 Вызывает mTensor.resize(numCached)
1398 Вызывает mCached.resize(numCached)
1399 Если (mCacheMode == this->PRE_CACHING)
1401   Цикл — for (int r2 = 0, index = 0; r2 < mNumTRows[2]; ++r2)
1403     Цикл — for (int r1 = 0; r1 < mNumTRows[1]; ++r1)
1405       Цикл — for (int r0 = 0; r0 < mNumTRows[0]; ++r0)
1407         Цикл — for (int c2 = 0; c2 < mNumTCols[2]; ++c2)
1409           Цикл — for (int c1 = 0; c1 < mNumTCols[1]; ++c1)
1411             Цикл — for (int c0 = 0; c0 < mNumTCols[0]; ++c0, ++index)
1413               Вызывает ComputeTensor(r0, r1, r2, c0, c1, c2, index)
1420   Вызывает std::fill(mCached.begin(), mCached.end(), true)
1422 Иначе
1424   Вызывает std::fill(mCached.begin(), mCached.end(), false)
```

<a id="sym-643062"></a>

## gte::IntpBicubic2::IntpBicubic2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 28 · prototype

```
gte::IntpBicubic2::IntpBicubic2(int xBound,int yBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real const * F,bool catmullRom)
```

[Разбор связанной реализации](symbols-0644.md#sym-643075)

Комментарий исходника

```
Construction.
```

<a id="sym-643063"></a>

## gte::IntpBicubic2::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 32 · prototype

```
int gte::IntpBicubic2::GetXBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643076)

Комментарий исходника

```
Member access.
```

<a id="sym-643064"></a>

## gte::IntpBicubic2::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 33 · prototype

```
int gte::IntpBicubic2::GetYBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643077)

<a id="sym-643065"></a>

## gte::IntpBicubic2::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 34 · prototype

```
int gte::IntpBicubic2::GetQuantity() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643078)

<a id="sym-643066"></a>

## gte::IntpBicubic2::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 35 · prototype

```
Real const * gte::IntpBicubic2::GetF() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643079)

<a id="sym-643067"></a>

## gte::IntpBicubic2::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 36 · prototype

```
Real gte::IntpBicubic2::GetXMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643080)

<a id="sym-643068"></a>

## gte::IntpBicubic2::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 37 · prototype

```
Real gte::IntpBicubic2::GetXMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643081)

<a id="sym-643069"></a>

## gte::IntpBicubic2::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 38 · prototype

```
Real gte::IntpBicubic2::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643082)

<a id="sym-643070"></a>

## gte::IntpBicubic2::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 39 · prototype

```
Real gte::IntpBicubic2::GetYMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643083)

<a id="sym-643071"></a>

## gte::IntpBicubic2::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 40 · prototype

```
Real gte::IntpBicubic2::GetYMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643084)

<a id="sym-643072"></a>

## gte::IntpBicubic2::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 41 · prototype

```
Real gte::IntpBicubic2::GetYSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643085)

<a id="sym-643073"></a>

## gte::IntpBicubic2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 49 · prototype

```
Real gte::IntpBicubic2::operator ()(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643086)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax and ymin <= y <= ymax.  The first operator
is for function evaluation.  The second operator is for function or
derivative evaluations.  The xOrder argument is the order of the
x-derivative and the yOrder argument is the order of the y-derivative.
Both orders are zero to get the function value itself.
```

<a id="sym-643074"></a>

## gte::IntpBicubic2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 50 · prototype

```
Real gte::IntpBicubic2::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643087)

<a id="sym-643075"></a>

## gte::IntpBicubic2::IntpBicubic2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 62 · function

```
gte::IntpBicubic2::IntpBicubic2(int xBound,int yBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real const * F,bool catmullRom)
```

AST · строки 62–122

```
64 Инициализирует — : mXBound(xBound), mYBound(yBound), mQuantity(xBound * yBound), mXMin(xMin), mXSpacing(xSpacing), mYMin(yMin), mYSpacing(ySpacing), mF(F)
76 Вызывает LogAssert(mXBound >= 3 && mYBound >= 3 && mF, "Invalid input.")
77 Вызывает LogAssert(mXSpacing > (Real)0 && mYSpacing > (Real)0, "Invalid input.")
79 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(mXBound - 1)
80 Записывает в mInvXSpacing значение ((Real)1) / mXSpacing
81 Записывает в mYMax значение mYMin + mYSpacing * static_cast<Real>(mYBound - 1)
82 Записывает в mInvYSpacing значение ((Real)1) / mYSpacing
84 Если (catmullRom)
86   Записывает в mBlend[0][0] значение (Real)0
87   Записывает в mBlend[0][1] значение (Real)-0.5
88   Записывает в mBlend[0][2] значение (Real)1
89   Записывает в mBlend[0][3] значение (Real)-0.5
90   Записывает в mBlend[1][0] значение (Real)1
91   Записывает в mBlend[1][1] значение (Real)0
92   Записывает в mBlend[1][2] значение (Real)-2.5
93   Записывает в mBlend[1][3] значение (Real)1.5
94   Записывает в mBlend[2][0] значение (Real)0
95   Записывает в mBlend[2][1] значение (Real)0.5
96   Записывает в mBlend[2][2] значение (Real)2
97   Записывает в mBlend[2][3] значение (Real)-1.5
98   Записывает в mBlend[3][0] значение (Real)0
99   Записывает в mBlend[3][1] значение (Real)0
100   Записывает в mBlend[3][2] значение (Real)-0.5
101   Записывает в mBlend[3][3] значение (Real)0.5
103 Иначе
105   Записывает в mBlend[0][0] значение (Real)1 / (Real)6
106   Записывает в mBlend[0][1] значение (Real)-3 / (Real)6
107   Записывает в mBlend[0][2] значение (Real)3 / (Real)6
108   Записывает в mBlend[0][3] значение (Real)-1 / (Real)6
108   Операция — ;
109   Записывает в mBlend[1][0] значение (Real)4 / (Real)6
110   Записывает в mBlend[1][1] значение (Real)0 / (Real)6
111   Записывает в mBlend[1][2] значение (Real)-6 / (Real)6
112   Записывает в mBlend[1][3] значение (Real)3 / (Real)6
113   Записывает в mBlend[2][0] значение (Real)1 / (Real)6
114   Записывает в mBlend[2][1] значение (Real)3 / (Real)6
115   Записывает в mBlend[2][2] значение (Real)3 / (Real)6
116   Записывает в mBlend[2][3] значение (Real)-3 / (Real)6
117   Записывает в mBlend[3][0] значение (Real)0 / (Real)6
118   Записывает в mBlend[3][1] значение (Real)0 / (Real)6
119   Записывает в mBlend[3][2] значение (Real)0 / (Real)6
120   Записывает в mBlend[3][3] значение (Real)1 / (Real)6
```

<a id="sym-643076"></a>

## gte::IntpBicubic2::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 125 · function

```
int gte::IntpBicubic2::GetXBound() const
```

AST · строки 125–128

```
127 Возвращает mXBound
```

<a id="sym-643077"></a>

## gte::IntpBicubic2::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 131 · function

```
int gte::IntpBicubic2::GetYBound() const
```

AST · строки 131–134

```
133 Возвращает mYBound
```

<a id="sym-643078"></a>

## gte::IntpBicubic2::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 137 · function

```
int gte::IntpBicubic2::GetQuantity() const
```

AST · строки 137–140

```
139 Возвращает mQuantity
```

<a id="sym-643079"></a>

## gte::IntpBicubic2::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 143 · function

```
Real const * gte::IntpBicubic2::GetF() const
```

AST · строки 143–146

```
145 Возвращает mF
```

<a id="sym-643080"></a>

## gte::IntpBicubic2::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 149 · function

```
Real gte::IntpBicubic2::GetXMin() const
```

AST · строки 149–152

```
151 Возвращает mXMin
```

<a id="sym-643081"></a>

## gte::IntpBicubic2::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 155 · function

```
Real gte::IntpBicubic2::GetXMax() const
```

AST · строки 155–158

```
157 Возвращает mXMax
```

<a id="sym-643082"></a>

## gte::IntpBicubic2::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 161 · function

```
Real gte::IntpBicubic2::GetXSpacing() const
```

AST · строки 161–164

```
163 Возвращает mXSpacing
```

<a id="sym-643083"></a>

## gte::IntpBicubic2::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 167 · function

```
Real gte::IntpBicubic2::GetYMin() const
```

AST · строки 167–170

```
169 Возвращает mYMin
```

<a id="sym-643084"></a>

## gte::IntpBicubic2::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 173 · function

```
Real gte::IntpBicubic2::GetYMax() const
```

AST · строки 173–176

```
175 Возвращает mYMax
```

<a id="sym-643085"></a>

## gte::IntpBicubic2::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 179 · function

```
Real gte::IntpBicubic2::GetYSpacing() const
```

AST · строки 179–182

```
181 Возвращает mYSpacing
```

<a id="sym-643086"></a>

## gte::IntpBicubic2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 185 · function

```
Real gte::IntpBicubic2::operator ()(Real x,Real y) const
```

AST · строки 185–269

```
188 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
189 Объявляет — int ix = static_cast<int>(xIndex);
190 Если (ix < 0)
192   Записывает в ix значение 0
194 Иначе
194   Если (ix >= mXBound)
196     Записывает в ix значение mXBound - 1
200 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
201 Объявляет — int iy = static_cast<int>(yIndex);
202 Если (iy < 0)
204   Записывает в iy значение 0
206 Иначе
206   Если (iy >= mYBound)
208     Записывает в iy значение mYBound - 1
211 Объявляет — Real U[4];
212 Записывает в U[0] значение (Real)1
213 Записывает в U[1] значение xIndex - ix
214 Записывает в U[2] значение U[1] * U[1]
215 Записывает в U[3] значение U[1] * U[2]
217 Объявляет — Real V[4];
218 Записывает в V[0] значение (Real)1
219 Записывает в V[1] значение yIndex - iy
220 Записывает в V[2] значение V[1] * V[1]
221 Записывает в V[3] значение V[1] * V[2]
224 Объявляет — Real P[4], Q[4];
225 Цикл — for (int row = 0; row < 4; ++row)
227   Записывает в P[row] значение (Real)0
228   Записывает в Q[row] значение (Real)0
229   Цикл — for (int col = 0; col < 4; ++col)
231     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
232     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
237 Операция — --ix
238 Операция — --iy
239 Объявляет — Real result = (Real)0;
240 Цикл — for (int row = 0; row < 4; ++row)
242   Объявляет — int yClamp = iy + row;
243   Если (yClamp < 0)
245     Записывает в yClamp значение 0
247   Иначе
247     Если (yClamp > mYBound - 1)
249       Записывает в yClamp значение mYBound - 1
252   Цикл — for (int col = 0; col < 4; ++col)
254     Объявляет — int xClamp = ix + col;
255     Если (xClamp < 0)
257       Записывает в xClamp значение 0
259     Иначе
259       Если (xClamp > mXBound - 1)
261         Записывает в xClamp значение mXBound - 1
264     Обновляет result операцией += с P[col] * Q[row] * mF[xClamp + mXBound * yClamp]
268 Возвращает result
```

<a id="sym-643087"></a>

## gte::IntpBicubic2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBicubic2.h, строка 272 · function

```
Real gte::IntpBicubic2::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

AST · строки 272–422

```
276 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
277 Объявляет — int ix = static_cast<int>(xIndex);
278 Если (ix < 0)
280   Записывает в ix значение 0
282 Иначе
282   Если (ix >= mXBound)
284     Записывает в ix значение mXBound - 1
288 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
289 Объявляет — int iy = static_cast<int>(yIndex);
290 Если (iy < 0)
292   Записывает в iy значение 0
294 Иначе
294   Если (iy >= mYBound)
296     Записывает в iy значение mYBound - 1
299 Объявляет — Real U[4], dx, xMult;
300 Выбор ветви — switch (xOrder)
302   Ветка 0
303     Записывает в dx значение xIndex - ix
304     Записывает в U[0] значение (Real)1
305     Записывает в U[1] значение dx
306     Записывает в U[2] значение dx * U[1]
307     Записывает в U[3] значение dx * U[2]
308     Записывает в xMult значение (Real)1
309     Выходит из ближайшего цикла или switch — break;
310   Ветка 1
311     Записывает в dx значение xIndex - ix
312     Записывает в U[0] значение (Real)0
313     Записывает в U[1] значение (Real)1
314     Записывает в U[2] значение ((Real)2) * dx
315     Записывает в U[3] значение ((Real)3) * dx * dx
316     Записывает в xMult значение mInvXSpacing
317     Выходит из ближайшего цикла или switch — break;
318   Ветка 2
319     Записывает в dx значение xIndex - ix
320     Записывает в U[0] значение (Real)0
321     Записывает в U[1] значение (Real)0
322     Записывает в U[2] значение (Real)2
323     Записывает в U[3] значение (Real)6 * dx
324     Записывает в xMult значение mInvXSpacing * mInvXSpacing
325     Выходит из ближайшего цикла или switch — break;
326   Ветка 3
327     Записывает в U[0] значение (Real)0
328     Записывает в U[1] значение (Real)0
329     Записывает в U[2] значение (Real)0
330     Записывает в U[3] значение (Real)6
331     Записывает в xMult значение mInvXSpacing * mInvXSpacing * mInvXSpacing
332     Выходит из ближайшего цикла или switch — break;
333   Ветка default
334     Возвращает (Real)0
337 Объявляет — Real V[4], dy, yMult;
338 Выбор ветви — switch (yOrder)
340   Ветка 0
341     Записывает в dy значение yIndex - iy
342     Записывает в V[0] значение (Real)1
343     Записывает в V[1] значение dy
344     Записывает в V[2] значение dy * V[1]
345     Записывает в V[3] значение dy * V[2]
346     Записывает в yMult значение (Real)1
347     Выходит из ближайшего цикла или switch — break;
348   Ветка 1
349     Записывает в dy значение yIndex - iy
350     Записывает в V[0] значение (Real)0
351     Записывает в V[1] значение (Real)1
352     Записывает в V[2] значение ((Real)2) * dy
353     Записывает в V[3] значение ((Real)3) * dy * dy
354     Записывает в yMult значение mInvYSpacing
355     Выходит из ближайшего цикла или switch — break;
356   Ветка 2
357     Записывает в dy значение yIndex - iy
358     Записывает в V[0] значение (Real)0
359     Записывает в V[1] значение (Real)0
360     Записывает в V[2] значение (Real)2
361     Записывает в V[3] значение ((Real)6) * dy
362     Записывает в yMult значение mInvYSpacing * mInvYSpacing
363     Выходит из ближайшего цикла или switch — break;
364   Ветка 3
365     Записывает в V[0] значение (Real)0
366     Записывает в V[1] значение (Real)0
367     Записывает в V[2] значение (Real)0
368     Записывает в V[3] значение (Real)6
369     Записывает в yMult значение mInvYSpacing * mInvYSpacing * mInvYSpacing
370     Выходит из ближайшего цикла или switch — break;
371   Ветка default
372     Возвращает (Real)0
376 Объявляет — Real P[4], Q[4];
377 Цикл — for (int row = 0; row < 4; ++row)
379   Записывает в P[row] значение (Real)0
380   Записывает в Q[row] значение (Real)0
381   Цикл — for (int col = 0; col < 4; ++col)
383     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
384     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
389 Операция — --ix
390 Операция — --iy
391 Объявляет — Real result = (Real)0;
392 Цикл — for (int row = 0; row < 4; ++row)
394   Объявляет — int yClamp = iy + row;
395   Если (yClamp < 0)
397     Записывает в yClamp значение 0
399   Иначе
399     Если (yClamp > mYBound - 1)
401       Записывает в yClamp значение mYBound - 1
404   Цикл — for (int col = 0; col < 4; ++col)
406     Объявляет — int xClamp = ix + col;
407     Если (xClamp < 0)
409       Записывает в xClamp значение 0
411     Иначе
411       Если (xClamp > mXBound - 1)
413         Записывает в xClamp значение mXBound - 1
416     Обновляет result операцией += с P[col] * Q[row] * mF[xClamp + mXBound * yClamp]
419 Обновляет result операцией *= с xMult * yMult
421 Возвращает result
```

<a id="sym-643088"></a>

## gte::IntpBilinear2::IntpBilinear2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 25 · prototype

```
gte::IntpBilinear2::IntpBilinear2(int xBound,int yBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real const * F)
```

[Разбор связанной реализации](symbols-0644.md#sym-643101)

Комментарий исходника

```
Construction.
```

<a id="sym-643089"></a>

## gte::IntpBilinear2::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 29 · prototype

```
int gte::IntpBilinear2::GetXBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643102)

Комментарий исходника

```
Member access.
```

<a id="sym-643090"></a>

## gte::IntpBilinear2::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 30 · prototype

```
int gte::IntpBilinear2::GetYBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643103)

<a id="sym-643091"></a>

## gte::IntpBilinear2::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 31 · prototype

```
int gte::IntpBilinear2::GetQuantity() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643104)

<a id="sym-643092"></a>

## gte::IntpBilinear2::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 32 · prototype

```
Real const * gte::IntpBilinear2::GetF() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643105)

<a id="sym-643093"></a>

## gte::IntpBilinear2::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 33 · prototype

```
Real gte::IntpBilinear2::GetXMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643106)

<a id="sym-643094"></a>

## gte::IntpBilinear2::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 34 · prototype

```
Real gte::IntpBilinear2::GetXMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643107)

<a id="sym-643095"></a>

## gte::IntpBilinear2::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 35 · prototype

```
Real gte::IntpBilinear2::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643108)

<a id="sym-643096"></a>

## gte::IntpBilinear2::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 36 · prototype

```
Real gte::IntpBilinear2::GetYMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643109)

<a id="sym-643097"></a>

## gte::IntpBilinear2::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 37 · prototype

```
Real gte::IntpBilinear2::GetYMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643110)

<a id="sym-643098"></a>

## gte::IntpBilinear2::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 38 · prototype

```
Real gte::IntpBilinear2::GetYSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643111)

<a id="sym-643099"></a>

## gte::IntpBilinear2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 46 · prototype

```
Real gte::IntpBilinear2::operator ()(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643112)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax and ymin <= y <= ymax.  The first operator
is for function evaluation.  The second operator is for function or
derivative evaluations.  The xOrder argument is the order of the
x-derivative and the yOrder argument is the order of the y-derivative.
Both orders are zero to get the function value itself.
```

<a id="sym-643100"></a>

## gte::IntpBilinear2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 47 · prototype

```
Real gte::IntpBilinear2::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643113)

<a id="sym-643101"></a>

## gte::IntpBilinear2::IntpBilinear2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 59 · function

```
gte::IntpBilinear2::IntpBilinear2(int xBound,int yBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real const * F)
```

AST · строки 59–84

```
61 Инициализирует — : mXBound(xBound), mYBound(yBound), mQuantity(xBound * yBound), mXMin(xMin), mXSpacing(xSpacing), mYMin(yMin), mYSpacing(ySpacing), mF(F)
72 Вызывает LogAssert(mXBound >= 2 && mYBound >= 2 && mF, "Invalid input.")
73 Вызывает LogAssert(mXSpacing > (Real)0 && mYSpacing > (Real)0, "Invalid input.")
75 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(mXBound - 1)
76 Записывает в mInvXSpacing значение ((Real)1) / mXSpacing
77 Записывает в mYMax значение mYMin + mYSpacing * static_cast<Real>(mYBound - 1)
78 Записывает в mInvYSpacing значение ((Real)1) / mYSpacing
80 Записывает в mBlend[0][0] значение (Real)1
81 Записывает в mBlend[0][1] значение (Real)-1
82 Записывает в mBlend[1][0] значение (Real)0
83 Записывает в mBlend[1][1] значение (Real)1
```

<a id="sym-643102"></a>

## gte::IntpBilinear2::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 87 · function

```
int gte::IntpBilinear2::GetXBound() const
```

AST · строки 87–90

```
89 Возвращает mXBound
```

<a id="sym-643103"></a>

## gte::IntpBilinear2::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 93 · function

```
int gte::IntpBilinear2::GetYBound() const
```

AST · строки 93–96

```
95 Возвращает mYBound
```

<a id="sym-643104"></a>

## gte::IntpBilinear2::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 99 · function

```
int gte::IntpBilinear2::GetQuantity() const
```

AST · строки 99–102

```
101 Возвращает mQuantity
```

<a id="sym-643105"></a>

## gte::IntpBilinear2::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 105 · function

```
Real const * gte::IntpBilinear2::GetF() const
```

AST · строки 105–108

```
107 Возвращает mF
```

<a id="sym-643106"></a>

## gte::IntpBilinear2::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 111 · function

```
Real gte::IntpBilinear2::GetXMin() const
```

AST · строки 111–114

```
113 Возвращает mXMin
```

<a id="sym-643107"></a>

## gte::IntpBilinear2::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 117 · function

```
Real gte::IntpBilinear2::GetXMax() const
```

AST · строки 117–120

```
119 Возвращает mXMax
```

<a id="sym-643108"></a>

## gte::IntpBilinear2::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 123 · function

```
Real gte::IntpBilinear2::GetXSpacing() const
```

AST · строки 123–126

```
125 Возвращает mXSpacing
```

<a id="sym-643109"></a>

## gte::IntpBilinear2::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 129 · function

```
Real gte::IntpBilinear2::GetYMin() const
```

AST · строки 129–132

```
131 Возвращает mYMin
```

<a id="sym-643110"></a>

## gte::IntpBilinear2::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 135 · function

```
Real gte::IntpBilinear2::GetYMax() const
```

AST · строки 135–138

```
137 Возвращает mYMax
```

<a id="sym-643111"></a>

## gte::IntpBilinear2::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 141 · function

```
Real gte::IntpBilinear2::GetYSpacing() const
```

AST · строки 141–144

```
143 Возвращает mYSpacing
```

<a id="sym-643112"></a>

## gte::IntpBilinear2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 147 · function

```
Real gte::IntpBilinear2::operator ()(Real x,Real y) const
```

AST · строки 147–217

```
150 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
151 Объявляет — int ix = static_cast<int>(xIndex);
152 Если (ix < 0)
154   Записывает в ix значение 0
156 Иначе
156   Если (ix >= mXBound)
158     Записывает в ix значение mXBound - 1
162 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
163 Объявляет — int iy = static_cast<int>(yIndex);
164 Если (iy < 0)
166   Записывает в iy значение 0
168 Иначе
168   Если (iy >= mYBound)
170     Записывает в iy значение mYBound - 1
173 Объявляет — Real U[2];
174 Записывает в U[0] значение (Real)1
175 Записывает в U[1] значение xIndex - ix
177 Объявляет — Real V[2];
178 Записывает в V[0] значение (Real)1.0
179 Записывает в V[1] значение yIndex - iy
182 Объявляет — Real P[2], Q[2];
183 Цикл — for (int row = 0; row < 2; ++row)
185   Записывает в P[row] значение (Real)0
186   Записывает в Q[row] значение (Real)0
187   Цикл — for (int col = 0; col < 2; ++col)
189     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
190     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
195 Объявляет — Real result = (Real)0;
196 Цикл — for (int row = 0; row < 2; ++row)
198   Объявляет — int yClamp = iy + row;
199   Если (yClamp >= mYBound)
201     Записывает в yClamp значение mYBound - 1
204   Цикл — for (int col = 0; col < 2; ++col)
206     Объявляет — int xClamp = ix + col;
207     Если (xClamp >= mXBound)
209       Записывает в xClamp значение mXBound - 1
212     Обновляет result операцией += с P[col] * Q[row] * mF[xClamp + mXBound * yClamp]
216 Возвращает result
```

<a id="sym-643113"></a>

## gte::IntpBilinear2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBilinear2.h, строка 220 · function

```
Real gte::IntpBilinear2::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

AST · строки 220–322

```
224 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
225 Объявляет — int ix = static_cast<int>(xIndex);
226 Если (ix < 0)
228   Записывает в ix значение 0
230 Иначе
230   Если (ix >= mXBound)
232     Записывает в ix значение mXBound - 1
236 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
237 Объявляет — int iy = static_cast<int>(yIndex);
238 Если (iy < 0)
240   Записывает в iy значение 0
242 Иначе
242   Если (iy >= mYBound)
244     Записывает в iy значение mYBound - 1
247 Объявляет — Real U[2], dx, xMult;
248 Выбор ветви — switch (xOrder)
250   Ветка 0
251     Записывает в dx значение xIndex - ix
252     Записывает в U[0] значение (Real)1
253     Записывает в U[1] значение dx
254     Записывает в xMult значение (Real)1
255     Выходит из ближайшего цикла или switch — break;
256   Ветка 1
257     Записывает в dx значение xIndex - ix
258     Записывает в U[0] значение (Real)0
259     Записывает в U[1] значение (Real)1
260     Записывает в xMult значение mInvXSpacing
261     Выходит из ближайшего цикла или switch — break;
262   Ветка default
263     Возвращает (Real)0
266 Объявляет — Real V[2], dy, yMult;
267 Выбор ветви — switch (yOrder)
269   Ветка 0
270     Записывает в dy значение yIndex - iy
271     Записывает в V[0] значение (Real)1
272     Записывает в V[1] значение dy
273     Записывает в yMult значение (Real)1
274     Выходит из ближайшего цикла или switch — break;
275   Ветка 1
276     Записывает в dy значение yIndex - iy
277     Записывает в V[0] значение (Real)0
278     Записывает в V[1] значение (Real)1
279     Записывает в yMult значение mInvYSpacing
280     Выходит из ближайшего цикла или switch — break;
281   Ветка default
282     Возвращает (Real)0
286 Объявляет — Real P[2], Q[2];
287 Цикл — for (int row = 0; row < 2; ++row)
289   Записывает в P[row] значение (Real)0
290   Записывает в Q[row] значение (Real)0
291   Цикл — for (int col = 0; col < 2; ++col)
293     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
294     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
299 Объявляет — Real result = (Real)0;
300 Цикл — for (int row = 0; row < 2; ++row)
302   Объявляет — int yClamp = iy + row;
303   Если (yClamp >= mYBound)
305     Записывает в yClamp значение mYBound - 1
308   Цикл — for (int col = 0; col < 2; ++col)
310     Объявляет — int xClamp = ix + col;
311     Если (xClamp >= mXBound)
313       Записывает в xClamp значение mXBound - 1
316     Обновляет result операцией += с P[col] * Q[row] * mF[xClamp + mXBound * yClamp]
319 Обновляет result операцией *= с xMult * yMult
321 Возвращает result
```

<a id="sym-643114"></a>

## gte::IntpLinearNonuniform2::IntpLinearNonuniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform2.h, строка 32 · prototype

```
gte::IntpLinearNonuniform2::IntpLinearNonuniform2(TriangleMesh const & mesh,Real const * F)
```

[Разбор связанной реализации](symbols-0644.md#sym-643116)

Комментарий исходника

```
Construction.
```

<a id="sym-643115"></a>

## gte::IntpLinearNonuniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform2.h, строка 37 · prototype

```
bool gte::IntpLinearNonuniform2::operator ()(Vector2<Real> const & P,Real & F) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643117)

Комментарий исходника

```
Linear interpolation.  The return value is 'true' if and only if the
input point P is in the convex hull of the input vertices, in which
case the interpolation is valid.
```

<a id="sym-643116"></a>

## gte::IntpLinearNonuniform2::IntpLinearNonuniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform2.h, строка 46 · function

```
gte::IntpLinearNonuniform2::IntpLinearNonuniform2(TriangleMesh const & mesh,Real const * F)
```

AST · строки 46–53

```
48 Инициализирует — : mMesh(&mesh), mF(F)
52 Вызывает LogAssert(mF != nullptr, "Invalid input.")
```

<a id="sym-643117"></a>

## gte::IntpLinearNonuniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform2.h, строка 56 · function

```
bool gte::IntpLinearNonuniform2::operator ()(Vector2<Real> const & P,Real & F) const
```

AST · строки 56–81

```
59 Объявляет — int t = mMesh->GetContainingTriangle(P);
60 Если (t == -1)
63   Возвращает false
68 Объявляет — std::array<Real, 3> bary;
69 Если (!mMesh->GetBarycentrics(t, P, bary))
71   Вызывает LogWarning("P is in a needle-like or degenerate triangle.")
72   Возвращает false
76 Объявляет — std::array<int, 3> indices;
77 Вызывает mMesh->GetIndices(t, indices)
78 Записывает в F значение bary[0] * mF[indices[0]] + bary[1] * mF[indices[1]] + bary[2] * mF[indices[2]]
80 Возвращает true
```

<a id="sym-643118"></a>

## gte::IntpLinearNonuniform3::IntpLinearNonuniform3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform3.h, строка 31 · prototype

```
gte::IntpLinearNonuniform3::IntpLinearNonuniform3(TetrahedronMesh const & mesh,Real const * F)
```

[Разбор связанной реализации](symbols-0644.md#sym-643120)

Комментарий исходника

```
Construction.
```

<a id="sym-643119"></a>

## gte::IntpLinearNonuniform3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform3.h, строка 36 · prototype

```
bool gte::IntpLinearNonuniform3::operator ()(Vector3<Real> const & P,Real & F) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643121)

Комментарий исходника

```
Linear interpolation.  The return value is 'true' if and only if the
input point is in the convex hull of the input vertices, in which case
the interpolation is valid.
```

<a id="sym-643120"></a>

## gte::IntpLinearNonuniform3::IntpLinearNonuniform3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform3.h, строка 45 · function

```
gte::IntpLinearNonuniform3::IntpLinearNonuniform3(TetrahedronMesh const & mesh,Real const * F)
```

AST · строки 45–52

```
47 Инициализирует — : mMesh(&mesh), mF(F)
51 Вызывает LogAssert(mF != nullptr, "Invalid input.")
```

<a id="sym-643121"></a>

## gte::IntpLinearNonuniform3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpLinearNonuniform3.h, строка 55 · function

```
bool gte::IntpLinearNonuniform3::operator ()(Vector3<Real> const & P,Real & F) const
```

AST · строки 55–80

```
58 Объявляет — int t = mMesh->GetContainingTetrahedron(P);
59 Если (t == -1)
62   Возвращает false
67 Объявляет — std::array<Real, 4> bary;
68 Если (!mMesh->GetBarycentrics(t, P, bary))
70   Вызывает LogWarning("P is in a needle-like, flat, or degenerate tetrahedron.")
71   Возвращает false
75 Объявляет — std::array<int, 4> indices;
76 Вызывает mMesh->GetIndices(t, indices)
77 Записывает в F значение bary[0] * mF[indices[0]] + bary[1] * mF[indices[1]] + bary[2] * mF[indices[2]] + bary[3] * mF[indices[4]]
79 Возвращает true
```

<a id="sym-643122"></a>

## gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 52 · prototype

```
gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2(TriangleMesh const & mesh,Real const * F,Real spatialDelta)
```

[Разбор связанной реализации](symbols-0644.md#sym-643129)

<a id="sym-643123"></a>

## gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 55 · prototype

```
gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2(TriangleMesh const & mesh,Real const * F,Real const * FX,Real const * FY)
```

[Разбор связанной реализации](symbols-0644.md#sym-643130)

<a id="sym-643124"></a>

## gte::IntpQuadraticNonuniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 61 · prototype

```
bool gte::IntpQuadraticNonuniform2::operator ()(Vector2<Real> const & P,Real & F,Real & FX,Real & FY) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643131)

Комментарий исходника

```
Quadratic interpolation.  The return value is 'true' if and only if the
input point is in the convex hull of the input vertices, in which case
the interpolation is valid.
```

<a id="sym-643125"></a>

## gte::IntpQuadraticNonuniform2::EstimateDerivatives

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 65 · prototype

```
void gte::IntpQuadraticNonuniform2::EstimateDerivatives(Real spatialDelta)
```

[Разбор связанной реализации](symbols-0644.md#sym-643132)

<a id="sym-643126"></a>

## gte::IntpQuadraticNonuniform2::ProcessTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 66 · prototype

```
void gte::IntpQuadraticNonuniform2::ProcessTriangles()
```

[Разбор связанной реализации](symbols-0644.md#sym-643133)

<a id="sym-643127"></a>

## gte::IntpQuadraticNonuniform2::ComputeCrossEdgeIntersections

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 67 · prototype

```
void gte::IntpQuadraticNonuniform2::ComputeCrossEdgeIntersections(int t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643134)

<a id="sym-643128"></a>

## gte::IntpQuadraticNonuniform2::ComputeCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 68 · prototype

```
void gte::IntpQuadraticNonuniform2::ComputeCoefficients(int t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643135)

<a id="sym-643129"></a>

## gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 95 · function

```
gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2(TriangleMesh const & mesh,Real const * F,Real spatialDelta)
```

AST · строки 95–105

```
97 Инициализирует — : mMesh(&mesh), mF(F), mFX(nullptr), mFY(nullptr)
103 Вызывает EstimateDerivatives(spatialDelta)
104 Вызывает ProcessTriangles()
```

<a id="sym-643130"></a>

## gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 108 · function

```
gte::IntpQuadraticNonuniform2::IntpQuadraticNonuniform2(TriangleMesh const & mesh,Real const * F,Real const * FX,Real const * FY)
```

AST · строки 108–117

```
110 Инициализирует — : mMesh(&mesh), mF(F), mFX(FX), mFY(FY)
116 Вызывает ProcessTriangles()
```

<a id="sym-643131"></a>

## gte::IntpQuadraticNonuniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 120 · function

```
bool gte::IntpQuadraticNonuniform2::operator ()(Vector2<Real> const & P,Real & F,Real & FX,Real & FY) const
```

AST · строки 120–239

```
123 Объявляет — int t = mMesh->GetContainingTriangle(P);
124 Если (t == -1)
127   Возвращает false
131 Объявляет — std::array<Vector2<Real>, 3> V;
132 Вызывает mMesh->GetVertices(t, V)
135 Объявляет — TriangleData const& tData = mTData[t];
139 Объявляет — Vector2<Real> sub0 = tData.center;
140 Объявляет — Vector2<Real> sub1;
141 Объявляет — Vector2<Real> sub2 = tData.intersect[2];
142 Объявляет — Vector3<Real> bary;
143 Объявляет — int index;
145 Объявляет — Real const zero = (Real)0, one = (Real)1;
146 Объявляет — AlignedBox3<Real> barybox({ zero, zero, zero }, { one, one, one });
147 Объявляет — DCPQuery<Real, Vector3<Real>, AlignedBox3<Real>> pbQuery;
148 Объявляет — int minIndex = 0;
149 Объявляет — Real minDistance = (Real)-1;
150 Объявляет — Vector3<Real> minBary;
151 Объявляет — Vector2<Real> minSub0, minSub1, minSub2;
153 Цикл — for (index = 1; index <= 6; ++index)
155   Записывает в sub1 значение sub2
156   Если (index % 2)
158     Записывает в sub2 значение V[index / 2]
160   Иначе
162     Записывает в sub2 значение tData.intersect[index / 2 - 1]
165   Объявляет — bool valid = ComputeBarycentrics(P, sub0, sub1, sub2, &bary[0]);
166   Если (valid && zero <= bary[0] && bary[0] <= one && zero <= bary[1] && bary[1] <= one && zero <= bary[2] && bary[2] <= one)
172     Выходит из ближайшего цикла или switch — break;
180   Объявляет — Real distance = pbQuery(bary, barybox).distance;
181   Если (minIndex == 0 || distance < minDistance)
183     Записывает в minDistance значение distance
184     Записывает в minIndex значение index
185     Записывает в minBary значение bary
186     Записывает в minSub0 значение sub0
187     Записывает в minSub1 значение sub1
188     Записывает в minSub2 значение sub2
194 Если (index > 6)
196   Записывает в index значение minIndex
197   Записывает в bary значение minBary
198   Записывает в sub0 значение minSub0
199   Записывает в sub1 значение minSub1
200   Записывает в sub2 значение minSub2
204 Объявляет — Real bez[6] = { tData.coeff[0], tData.coeff[12 + index], tData.coeff[13 + (index % 6)], tData.coeff[index], tData.coeff[6 + index], tData.coeff[1 + (index % 6)] };
215 Записывает в F значение bary[0] * (bez[0] * bary[0] + bez[1] * bary[1] + bez[2] * bary[2]) + bary[1] * (bez[1] * bary[0] + bez[3] * bary[1] + bez[4] * bary[2]) + bary[2] * (bez[2] * bary[0] + bez[4] * bary[1] + bez[5] * bary[2])
220 Объявляет — Real FU = ((Real)2)*(bez[0] * bary[0] + bez[1] * bary[1] + bez[2] * bary[2]);
222 Объявляет — Real FV = ((Real)2)*(bez[1] * bary[0] + bez[3] * bary[1] + bez[4] * bary[2]);
224 Объявляет — Real FW = ((Real)2)*(bez[2] * bary[0] + bez[4] * bary[1] + bez[5] * bary[2]);
226 Объявляет — Real duw = FU - FW;
227 Объявляет — Real dvw = FV - FW;
230 Объявляет — Real m00 = sub0[0] - sub2[0];
231 Объявляет — Real m10 = sub0[1] - sub2[1];
232 Объявляет — Real m01 = sub1[0] - sub2[0];
233 Объявляет — Real m11 = sub1[1] - sub2[1];
234 Объявляет — Real inv = ((Real)1) / (m00*m11 - m10*m01);
236 Записывает в FX значение inv*(m11*duw - m10*dvw)
237 Записывает в FY значение inv*(m00*dvw - m01*duw)
238 Возвращает true
```

<a id="sym-643132"></a>

## gte::IntpQuadraticNonuniform2::EstimateDerivatives

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 242 · function

```
void gte::IntpQuadraticNonuniform2::EstimateDerivatives(Real spatialDelta)
```

AST · строки 242–305

```
245 Объявляет — int numVertices = mMesh->GetNumVertices();
246 Объявляет — Vector2<Real> const* vertices = mMesh->GetVertices();
247 Объявляет — int numTriangles = mMesh->GetNumTriangles();
248 Объявляет — int const* indices = mMesh->GetIndices();
250 Вызывает mFXStorage.resize(numVertices)
251 Вызывает mFYStorage.resize(numVertices)
252 Объявляет — std::vector<Real> FZ(numVertices);
253 Вызывает std::fill(mFXStorage.begin(), mFXStorage.end(), (Real)0)
254 Вызывает std::fill(mFYStorage.begin(), mFYStorage.end(), (Real)0)
255 Вызывает std::fill(FZ.begin(), FZ.end(), (Real)0)
257 Записывает в mFX значение &mFXStorage[0]
258 Записывает в mFY значение &mFYStorage[0]
261 Цикл — for (int t = 0; t < numTriangles; ++t)
264   Объявляет — int v0 = *indices++;
265   Объявляет — int v1 = *indices++;
266   Объявляет — int v2 = *indices++;
269   Объявляет — Real dx1 = vertices[v1][0] - vertices[v0][0];
270   Объявляет — Real dy1 = vertices[v1][1] - vertices[v0][1];
271   Объявляет — Real dz1 = mF[v1] - mF[v0];
272   Объявляет — Real dx2 = vertices[v2][0] - vertices[v0][0];
273   Объявляет — Real dy2 = vertices[v2][1] - vertices[v0][1];
274   Объявляет — Real dz2 = mF[v2] - mF[v0];
275   Объявляет — Real nx = dy1*dz2 - dy2*dz1;
276   Объявляет — Real ny = dz1*dx2 - dz2*dx1;
277   Объявляет — Real nz = dx1*dy2 - dx2*dy1;
278   Если (nz < (Real)0)
280     Записывает в nx значение -nx
281     Записывает в ny значение -ny
282     Записывает в nz значение -nz
285   Обновляет mFXStorage[v0] операцией += с nx
285   Обновляет mFYStorage[v0] операцией += с ny
285   Обновляет FZ[v0] операцией += с nz
286   Обновляет mFXStorage[v1] операцией += с nx
286   Обновляет mFYStorage[v1] операцией += с ny
286   Обновляет FZ[v1] операцией += с nz
287   Обновляет mFXStorage[v2] операцией += с nx
287   Обновляет mFYStorage[v2] операцией += с ny
287   Обновляет FZ[v2] операцией += с nz
291 Цикл — for (int i = 0; i < numVertices; ++i)
293   Если (FZ[i] != (Real)0)
295     Объявляет — Real inv = -spatialDelta / FZ[i];
296     Обновляет mFXStorage[i] операцией *= с inv
297     Обновляет mFYStorage[i] операцией *= с inv
299   Иначе
301     Записывает в mFXStorage[i] значение (Real)0
302     Записывает в mFYStorage[i] значение (Real)0
```

<a id="sym-643133"></a>

## gte::IntpQuadraticNonuniform2::ProcessTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 308 · function

```
void gte::IntpQuadraticNonuniform2::ProcessTriangles()
```

AST · строки 308–341

```
315 Объявляет — Vector2<Real> const* vertices = mMesh->GetVertices();
316 Объявляет — int numTriangles = mMesh->GetNumTriangles();
317 Объявляет — int const* indices = mMesh->GetIndices();
318 Вызывает mTData.resize(numTriangles)
319 Объявляет — int t;
320 Цикл — for (t = 0; t < numTriangles; ++t)
322   Объявляет — int v0 = *indices++;
323   Объявляет — int v1 = *indices++;
324   Объявляет — int v2 = *indices++;
325   Объявляет — Circle2<Real> circle;
326   Вызывает Inscribe(vertices[v0], vertices[v1], vertices[v2], circle)
327   Записывает в mTData[t].center значение circle.center
331 Цикл — for (t = 0; t < numTriangles; ++t)
333   Вызывает ComputeCrossEdgeIntersections(t)
337 Цикл — for (t = 0; t < numTriangles; ++t)
339   Вызывает ComputeCoefficients(t)
```

<a id="sym-643134"></a>

## gte::IntpQuadraticNonuniform2::ComputeCrossEdgeIntersections

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 345 · function

```
void gte::IntpQuadraticNonuniform2::ComputeCrossEdgeIntersections(int t)
```

AST · строки 345–378

```
348 Объявляет — std::array<Vector2<Real>, 3> V;
349 Вызывает mMesh->GetVertices(t, V)
352 Объявляет — TriangleData& tData = mTData[t];
353 Объявляет — std::array<int, 3> adjacencies;
354 Вызывает mMesh->GetAdjacencies(t, adjacencies)
355 Цикл — for (int j0 = 2, j1 = 0; j1 < 3; j0 = j1++)
357   Объявляет — int a = adjacencies[j0];
358   Если (a >= 0)
361     Объявляет — Vector2<Real> U = mTData[a].center;
362     Объявляет — Real m00 = V[j0][1] - V[j1][1];
363     Объявляет — Real m01 = V[j1][0] - V[j0][0];
364     Объявляет — Real m10 = tData.center[1] - U[1];
365     Объявляет — Real m11 = U[0] - tData.center[0];
366     Объявляет — Real r0 = m00*V[j0][0] + m01*V[j0][1];
367     Объявляет — Real r1 = m10*tData.center[0] + m11*tData.center[1];
368     Объявляет — Real invDet = ((Real)1) / (m00*m11 - m01*m10);
369     Записывает в tData.intersect[j0][0] значение (m11*r0 - m01*r1)*invDet
370     Записывает в tData.intersect[j0][1] значение (m00*r1 - m10*r0)*invDet
372   Иначе
375     Записывает в tData.intersect[j0] значение ((Real)0.5)*(V[j0] + V[j1])
```

<a id="sym-643135"></a>

## gte::IntpQuadraticNonuniform2::ComputeCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpQuadraticNonuniform2.h, строка 381 · function

```
void gte::IntpQuadraticNonuniform2::ComputeCoefficients(int t)
```

AST · строки 381–485

```
384 Объявляет — std::array<Vector2<Real>, 3> V;
385 Вызывает mMesh->GetVertices(t, V)
388 Объявляет — TriangleData& tData = mTData[t];
391 Объявляет — std::array<int, 3> indices;
392 Вызывает mMesh->GetIndices(t, indices)
393 Объявляет — Jet jet[3];
394 Цикл — for (int j = 0; j < 3; ++j)
396   Объявляет — int k = indices[j];
397   Записывает в jet[j].F значение mF[k]
398   Записывает в jet[j].FX значение mFX[k]
399   Записывает в jet[j].FY значение mFY[k]
403 Объявляет — std::array<int, 3> adjacencies;
404 Вызывает mMesh->GetAdjacencies(t, adjacencies)
405 Объявляет — Vector2<Real> U[3];
406 Цикл — for (int j0 = 2, j1 = 0; j1 < 3; j0 = j1++)
408   Объявляет — int a = adjacencies[j0];
409   Если (a >= 0)
412     Записывает в U[j0] значение mTData[a].center
414   Иначе
417     Записывает в U[j0] значение ((Real)0.5)*(V[j0] + V[j1])
422 Объявляет — std::array<Real, 3> cenT, cen0, cen1, cen2;
423 Вызывает mMesh->GetBarycentrics(t, tData.center, cenT)
424 Вызывает mMesh->GetBarycentrics(t, U[0], cen0)
425 Вызывает mMesh->GetBarycentrics(t, U[1], cen1)
426 Вызывает mMesh->GetBarycentrics(t, U[2], cen2)
428 Объявляет — Real alpha = (cenT[1] * cen1[0] - cenT[0] * cen1[1]) / (cen1[0] - cenT[0]);
430 Объявляет — Real beta = (cenT[2] * cen2[1] - cenT[1] * cen2[2]) / (cen2[1] - cenT[1]);
432 Объявляет — Real gamma = (cenT[0] * cen0[2] - cenT[2] * cen0[0]) / (cen0[2] - cenT[2]);
434 Объявляет — Real oneMinusAlpha = (Real)1 - alpha;
435 Объявляет — Real oneMinusBeta = (Real)1 - beta;
436 Объявляет — Real oneMinusGamma = (Real)1 - gamma;
438 Объявляет — Real tmp, A[9], B[9];
440 Записывает в tmp значение cenT[0] * V[0][0] + cenT[1] * V[1][0] + cenT[2] * V[2][0]
441 Записывает в A[0] значение ((Real)0.5)*(tmp - V[0][0])
442 Записывает в A[1] значение ((Real)0.5)*(tmp - V[1][0])
443 Записывает в A[2] значение ((Real)0.5)*(tmp - V[2][0])
444 Записывает в A[3] значение ((Real)0.5)*beta*(V[2][0] - V[0][0])
445 Записывает в A[4] значение ((Real)0.5)*oneMinusGamma*(V[1][0] - V[0][0])
446 Записывает в A[5] значение ((Real)0.5)*gamma*(V[0][0] - V[1][0])
447 Записывает в A[6] значение ((Real)0.5)*oneMinusAlpha*(V[2][0] - V[1][0])
448 Записывает в A[7] значение ((Real)0.5)*alpha*(V[1][0] - V[2][0])
449 Записывает в A[8] значение ((Real)0.5)*oneMinusBeta*(V[0][0] - V[2][0])
451 Записывает в tmp значение cenT[0] * V[0][1] + cenT[1] * V[1][1] + cenT[2] * V[2][1]
452 Записывает в B[0] значение ((Real)0.5)*(tmp - V[0][1])
453 Записывает в B[1] значение ((Real)0.5)*(tmp - V[1][1])
454 Записывает в B[2] значение ((Real)0.5)*(tmp - V[2][1])
455 Записывает в B[3] значение ((Real)0.5)*beta*(V[2][1] - V[0][1])
456 Записывает в B[4] значение ((Real)0.5)*oneMinusGamma*(V[1][1] - V[0][1])
457 Записывает в B[5] значение ((Real)0.5)*gamma*(V[0][1] - V[1][1])
458 Записывает в B[6] значение ((Real)0.5)*oneMinusAlpha*(V[2][1] - V[1][1])
459 Записывает в B[7] значение ((Real)0.5)*alpha*(V[1][1] - V[2][1])
460 Записывает в B[8] значение ((Real)0.5)*oneMinusBeta*(V[0][1] - V[2][1])
463 Записывает в tData.coeff[2] значение jet[0].F
464 Записывает в tData.coeff[4] значение jet[1].F
465 Записывает в tData.coeff[6] значение jet[2].F
467 Записывает в tData.coeff[14] значение jet[0].F + A[0] * jet[0].FX + B[0] * jet[0].FY
468 Записывает в tData.coeff[7] значение jet[0].F + A[3] * jet[0].FX + B[3] * jet[0].FY
469 Записывает в tData.coeff[8] значение jet[0].F + A[4] * jet[0].FX + B[4] * jet[0].FY
470 Записывает в tData.coeff[16] значение jet[1].F + A[1] * jet[1].FX + B[1] * jet[1].FY
471 Записывает в tData.coeff[9] значение jet[1].F + A[5] * jet[1].FX + B[5] * jet[1].FY
472 Записывает в tData.coeff[10] значение jet[1].F + A[6] * jet[1].FX + B[6] * jet[1].FY
473 Записывает в tData.coeff[18] значение jet[2].F + A[2] * jet[2].FX + B[2] * jet[2].FY
474 Записывает в tData.coeff[11] значение jet[2].F + A[7] * jet[2].FX + B[7] * jet[2].FY
475 Записывает в tData.coeff[12] значение jet[2].F + A[8] * jet[2].FX + B[8] * jet[2].FY
477 Записывает в tData.coeff[5] значение alpha*tData.coeff[10] + oneMinusAlpha*tData.coeff[11]
478 Записывает в tData.coeff[17] значение alpha*tData.coeff[16] + oneMinusAlpha*tData.coeff[18]
479 Записывает в tData.coeff[1] значение beta*tData.coeff[12] + oneMinusBeta*tData.coeff[7]
480 Записывает в tData.coeff[13] значение beta*tData.coeff[18] + oneMinusBeta*tData.coeff[14]
481 Записывает в tData.coeff[3] значение gamma*tData.coeff[8] + oneMinusGamma*tData.coeff[9]
482 Записывает в tData.coeff[15] значение gamma*tData.coeff[14] + oneMinusGamma*tData.coeff[16]
483 Записывает в tData.coeff[0] значение cenT[0] * tData.coeff[14] + cenT[1] * tData.coeff[16] + cenT[2] * tData.coeff[18]
```

<a id="sym-643136"></a>

## gte::IntpSphere2::~IntpSphere2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 31 · prototype

```
gte::IntpSphere2::~IntpSphere2()
```

[Разбор связанной реализации](symbols-0644.md#sym-643140)

Комментарий исходника

```
Construction and destruction.  For complete spherical coverage, include
the two antipodal (theta,phi) points (-pi,0,F(-pi,0)) and
(-pi,pi,F(-pi,pi)) in the input data.  These correspond to the sphere
poles x = 0, y = 0, and |z| = 1.
```

<a id="sym-643137"></a>

## gte::IntpSphere2::IntpSphere2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 32 · prototype

```
gte::IntpSphere2::IntpSphere2(int numPoints,InputType const * theta,InputType const * phi,InputType const * F)
```

[Разбор связанной реализации](symbols-0644.md#sym-643141)

<a id="sym-643138"></a>

## gte::IntpSphere2::GetSphericalCoordinates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 41 · prototype

```
void gte::IntpSphere2::GetSphericalCoordinates(InputType x,InputType y,InputType z,InputType & theta,InputType & phi)
```

[Разбор связанной реализации](symbols-0644.md#sym-643142)

Комментарий исходника

```
Spherical coordinates are
x = cos(theta)*sin(phi)
y = sin(theta)*sin(phi)
z = cos(phi)
for -pi <= theta <= pi, 0 <= phi <= pi.  The application can use this
function to convert unit length vectors (x,y,z) to (theta,phi).
```

<a id="sym-643139"></a>

## gte::IntpSphere2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 47 · prototype

```
bool gte::IntpSphere2::operator ()(InputType theta,InputType phi,InputType & F) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643143)

Комментарий исходника

```
The return value is 'true' if and only if the input point is in the
convex hull of the input (theta,pi) array, in which case the
interpolation is valid.
```

<a id="sym-643140"></a>

## gte::IntpSphere2::~IntpSphere2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 61 · function

```
gte::IntpSphere2::~IntpSphere2()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-643141"></a>

## gte::IntpSphere2::IntpSphere2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 66 · function

```
gte::IntpSphere2::IntpSphere2(int numPoints,InputType const * theta,InputType const * phi,InputType const * F)
```

AST · строки 66–98

```
68 Инициализирует — : mMesh(mDelaunay)
73 Объявляет — int totalPoints = 3 * numPoints;
74 Вызывает mWrapAngles.resize(totalPoints)
75 Вызывает mWrapF.resize(totalPoints)
76 Цикл — for (int i = 0; i < numPoints; ++i)
78   Записывает в mWrapAngles[i][0] значение theta[i]
79   Записывает в mWrapAngles[i][1] значение phi[i]
80   Записывает в mWrapF[i] значение F[i]
84 Объявляет — int i0 = 0, i1 = numPoints, i2 = 2 * numPoints;
85 Цикл — for (/**/; i0 < numPoints; ++i0, ++i1, ++i2)
87   Записывает в mWrapAngles[i1][0] значение mWrapAngles[i0][0] + (InputType)GTE_C_TWO_PI
88   Записывает в mWrapAngles[i2][0] значение mWrapAngles[i0][0] - (InputType)GTE_C_TWO_PI
89   Записывает в mWrapAngles[i1][1] значение mWrapAngles[i0][1]
90   Записывает в mWrapAngles[i2][1] значение mWrapAngles[i0][1]
91   Записывает в mWrapF[i1] значение mWrapF[i0]
92   Записывает в mWrapF[i2] значение mWrapF[i0]
95 Вызывает mDelaunay(totalPoints, &mWrapAngles[0], (ComputeType)0)
96 Записывает в mInterp значение std::make_unique<IntpQuadraticNonuniform2<InputType, TriangleMesh>>( mMesh, &mWrapF[0], (InputType)1)
```

<a id="sym-643142"></a>

## gte::IntpSphere2::GetSphericalCoordinates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 102 · function

```
void gte::IntpSphere2::GetSphericalCoordinates(InputType x,InputType y,InputType z,InputType & theta,InputType & phi)
```

AST · строки 102–126

```
108 Если (z < (InputType)1)
110   Если (z > -(InputType)1)
112     Записывает в theta значение std::atan2(y, x)
113     Записывает в phi значение std::acos(z)
115   Иначе
117     Записывает в theta значение -(InputType)GTE_C_PI
118     Записывает в phi значение (InputType)GTE_C_PI
121 Иначе
123   Записывает в theta значение -(InputType)GTE_C_PI
124   Записывает в phi значение (InputType)0
```

<a id="sym-643143"></a>

## gte::IntpSphere2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpSphere2.h, строка 129 · function

```
bool gte::IntpSphere2::operator ()(InputType theta,InputType phi,InputType & F) const
```

AST · строки 129–135

```
132 Объявляет — Vector2<InputType> angles{ theta, phi };
133 Объявляет — InputType thetaDeriv, phiDeriv;
134 Возвращает (*mInterp)(angles, F, thetaDeriv, phiDeriv)
```

<a id="sym-643144"></a>

## gte::IntpThinPlateSpline2::IntpThinPlateSpline2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 31 · prototype

```
gte::IntpThinPlateSpline2::IntpThinPlateSpline2(int numPoints,Real const * X,Real const * Y,Real const * F,Real smooth,bool transformToUnitSquare)
```

[Разбор связанной реализации](symbols-0644.md#sym-643149)

Комментарий исходника

```
Construction.  Data points are (x,y,f(x,y)).  The smoothing parameter
must be nonnegative.
```

<a id="sym-643145"></a>

## gte::IntpThinPlateSpline2::IsInitialized

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 37 · prototype

```
bool gte::IntpThinPlateSpline2::IsInitialized() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643150)

Комментарий исходника

```
Check this after the constructor call to see whether the thin plate
spline coefficients were successfully computed.  If so, then calls to
operator()(Real,Real) will work properly.
```

<a id="sym-643146"></a>

## gte::IntpThinPlateSpline2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 41 · prototype

```
Real gte::IntpThinPlateSpline2::operator ()(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643151)

Комментарий исходника

```
Evaluate the interpolator.  If IsInitialized() returns 'false', the
operator will return std::numeric_limits<Real>::max().
```

<a id="sym-643147"></a>

## gte::IntpThinPlateSpline2::ComputeFunctional

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 46 · prototype

```
Real gte::IntpThinPlateSpline2::ComputeFunctional() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643152)

Комментарий исходника

```
Compute the functional value a^T*M*a when lambda is zero or
lambda*w^T*(M+lambda*I)*w when lambda is positive.  See the thin plate
splines PDF for a description of these quantities.
```

<a id="sym-643148"></a>

## gte::IntpThinPlateSpline2::Kernel

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 50 · prototype

```
Real gte::IntpThinPlateSpline2::Kernel(Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643153)

Комментарий исходника

```
Kernel(t) = t^2 * log(t^2)
```

<a id="sym-643149"></a>

## gte::IntpThinPlateSpline2::IntpThinPlateSpline2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 73 · function

```
gte::IntpThinPlateSpline2::IntpThinPlateSpline2(int numPoints,Real const * X,Real const * Y,Real const * F,Real smooth,bool transformToUnitSquare)
```

AST · строки 73–222

```
75 Инициализирует — : mNumPoints(numPoints), mX(numPoints), mY(numPoints), mSmooth(smooth), mA(numPoints), mInitialized(false)
83 Если (numPoints < 3 || !X || !Y || !F || smooth < (Real)0)
85   Вызывает LogError("Invalid input.")
86   Завершает вызов без значения
89 Объявляет — int i, row, col;
91 Если (transformToUnitSquare)
96   Объявляет — auto extreme = std::minmax_element(X, X + mNumPoints);
97   Записывает в mXMin значение *extreme.first
98   Записывает в mXMax значение *extreme.second
99   Записывает в mXInvRange значение ((Real)1) / (mXMax - mXMin)
100   Цикл — for (i = 0; i < mNumPoints; ++i)
102     Записывает в mX[i] значение (X[i] - mXMin) * mXInvRange
105   Записывает в extreme значение std::minmax_element(Y, Y + mNumPoints)
106   Записывает в mYMin значение *extreme.first
107   Записывает в mYMax значение *extreme.second
108   Записывает в mYInvRange значение ((Real)1) / (mYMax - mYMin)
109   Цикл — for (i = 0; i < mNumPoints; ++i)
111     Записывает в mY[i] значение (Y[i] - mYMin) * mYInvRange
114 Иначе
119   Записывает в mXMin значение (Real)0
120   Записывает в mXMax значение (Real)1
121   Записывает в mXInvRange значение (Real)1
122   Записывает в mYMin значение (Real)0
123   Записывает в mYMax значение (Real)1
124   Записывает в mYInvRange значение (Real)1
125   Вызывает std::copy(X, X + mNumPoints, mX.begin())
126   Вызывает std::copy(Y, Y + mNumPoints, mY.begin())
130 Объявляет — GMatrix<Real> AMat(mNumPoints, mNumPoints);
131 Цикл — for (row = 0; row < mNumPoints; ++row)
133   Цикл — for (col = 0; col < mNumPoints; ++col)
135     Если (row == col)
137       Записывает в AMat(row, col) значение mSmooth
139     Иначе
141       Объявляет — Real dx = mX[row] - mX[col];
142       Объявляет — Real dy = mY[row] - mY[col];
143       Объявляет — Real t = std::sqrt(dx*dx + dy*dy);
144       Записывает в AMat(row, col) значение Kernel(t)
150 Объявляет — GMatrix<Real> BMat(mNumPoints, 3);
151 Цикл — for (row = 0; row < mNumPoints; ++row)
153   Записывает в BMat(row, 0) значение (Real)1
154   Записывает в BMat(row, 1) значение mX[row]
155   Записывает в BMat(row, 2) значение mY[row]
159 Объявляет — bool invertible;
160 Объявляет — GMatrix<Real> invAMat = Inverse(AMat, &invertible);
161 Если (!invertible)
163   Завершает вызов без значения
167 Объявляет — GMatrix<Real> PMat = MultiplyATB(BMat, invAMat);
170 Объявляет — GMatrix<Real> QMat = PMat * BMat;
173 Объявляет — GMatrix<Real> invQMat = Inverse(QMat, &invertible);
174 Если (!invertible)
176   Завершает вызов без значения
180 Объявляет — Real prod[3];
181 Цикл — for (row = 0; row < 3; ++row)
183   Записывает в prod[row] значение (Real)0
184   Цикл — for (i = 0; i < mNumPoints; ++i)
186     Обновляет prod[row] операцией += с PMat(row, i) * F[i]
191 Цикл — for (row = 0; row < 3; ++row)
193   Записывает в mB[row] значение (Real)0
194   Цикл — for (i = 0; i < 3; ++i)
196     Обновляет mB[row] операцией += с invQMat(row, i) * prod[i]
201 Объявляет — std::vector<Real> tmp(mNumPoints);
202 Цикл — for (row = 0; row < mNumPoints; ++row)
204   Записывает в tmp[row] значение F[row]
205   Цикл — for (i = 0; i < 3; ++i)
207     Обновляет tmp[row] операцией -= с BMat(row, i) * mB[i]
212 Цикл — for (row = 0; row < mNumPoints; ++row)
214   Записывает в mA[row] значение (Real)0
215   Цикл — for (i = 0; i < mNumPoints; ++i)
217     Обновляет mA[row] операцией += с invAMat(row, i) * tmp[i]
221 Записывает в mInitialized значение true
```

<a id="sym-643150"></a>

## gte::IntpThinPlateSpline2::IsInitialized

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 225 · function

```
bool gte::IntpThinPlateSpline2::IsInitialized() const
```

AST · строки 225–228

```
227 Возвращает mInitialized
```

<a id="sym-643151"></a>

## gte::IntpThinPlateSpline2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 231 · function

```
Real gte::IntpThinPlateSpline2::operator ()(Real x,Real y) const
```

AST · строки 231–251

```
233 Если (mInitialized)
236   Записывает в x значение (x - mXMin) * mXInvRange
237   Записывает в y значение (y - mYMin) * mYInvRange
239   Объявляет — Real result = mB[0] + mB[1] * x + mB[2] * y;
240   Цикл — for (int i = 0; i < mNumPoints; ++i)
242     Объявляет — Real dx = x - mX[i];
243     Объявляет — Real dy = y - mY[i];
244     Объявляет — Real t = std::sqrt(dx*dx + dy*dy);
245     Обновляет result операцией += с mA[i] * Kernel(t)
247   Возвращает result
250 Возвращает std::numeric_limits<Real>::max()
```

<a id="sym-643152"></a>

## gte::IntpThinPlateSpline2::ComputeFunctional

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 254 · function

```
Real gte::IntpThinPlateSpline2::ComputeFunctional() const
```

AST · строки 254–281

```
256 Объявляет — Real functional = (Real)0;
257 Цикл — for (int row = 0; row < mNumPoints; ++row)
259   Цикл — for (int col = 0; col < mNumPoints; ++col)
261     Если (row == col)
263       Обновляет functional операцией += с mSmooth * mA[row] * mA[col]
265     Иначе
267       Объявляет — Real dx = mX[row] - mX[col];
268       Объявляет — Real dy = mY[row] - mY[col];
269       Объявляет — Real t = std::sqrt(dx * dx + dy * dy);
270       Обновляет functional операцией += с Kernel(t) * mA[row] * mA[col]
275 Если (mSmooth > (Real)0)
277   Обновляет functional операцией *= с mSmooth
280 Возвращает functional
```

<a id="sym-643153"></a>

## gte::IntpThinPlateSpline2::Kernel

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline2.h, строка 284 · function

```
Real gte::IntpThinPlateSpline2::Kernel(Real t)
```

AST · строки 284–292

```
286 Если (t > (Real)0)
288   Объявляет — Real t2 = t * t;
289   Возвращает t2 * std::log(t2)
291 Возвращает (Real)0
```

<a id="sym-643154"></a>

## gte::IntpThinPlateSpline3::IntpThinPlateSpline3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 31 · prototype

```
gte::IntpThinPlateSpline3::IntpThinPlateSpline3(int numPoints,Real const * X,Real const * Y,Real const * Z,Real const * F,Real smooth,bool transformToUnitCube)
```

[Разбор связанной реализации](symbols-0644.md#sym-643159)

Комментарий исходника

```
Construction.  Data points are (x,y,z,f(x,y,z)).  The smoothing parameter
must be nonnegative
```

<a id="sym-643155"></a>

## gte::IntpThinPlateSpline3::IsInitialized

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 37 · prototype

```
bool gte::IntpThinPlateSpline3::IsInitialized() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643160)

Комментарий исходника

```
Check this after the constructor call to see whether the thin plate
spline coefficients were successfully computed.  If so, then calls to
operator()(Real,Real,Real) will work properly.
```

<a id="sym-643156"></a>

## gte::IntpThinPlateSpline3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 41 · prototype

```
Real gte::IntpThinPlateSpline3::operator ()(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643161)

Комментарий исходника

```
Evaluate the interpolator.  If IsInitialized()returns 'false', the
operator will return std::numeric_limits<Real>::max().
```

<a id="sym-643157"></a>

## gte::IntpThinPlateSpline3::ComputeFunctional

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 46 · prototype

```
Real gte::IntpThinPlateSpline3::ComputeFunctional() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643162)

Комментарий исходника

```
Compute the functional value a^T*M*a when lambda is zero or
lambda*w^T*(M+lambda*I)*w when lambda is positive.  See the thin plate
splines PDF for a description of these quantities.
```

<a id="sym-643158"></a>

## gte::IntpThinPlateSpline3::Kernel

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 50 · prototype

```
Real gte::IntpThinPlateSpline3::Kernel(Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643163)

Комментарий исходника

```
Kernel(t) = -|t|
```

<a id="sym-643159"></a>

## gte::IntpThinPlateSpline3::IntpThinPlateSpline3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 75 · function

```
gte::IntpThinPlateSpline3::IntpThinPlateSpline3(int numPoints,Real const * X,Real const * Y,Real const * Z,Real const * F,Real smooth,bool transformToUnitCube)
```

AST · строки 75–241

```
78 Инициализирует — : mNumPoints(numPoints), mX(numPoints), mY(numPoints), mZ(numPoints), mSmooth(smooth), mA(numPoints), mInitialized(false)
87 Если (numPoints < 4 || !X || !Y || !Z || !F || smooth < (Real)0)
89   Вызывает LogError("Invalid input.")
90   Завершает вызов без значения
93 Объявляет — int i, row, col;
95 Если (transformToUnitCube)
100   Объявляет — auto extreme = std::minmax_element(X, X + mNumPoints);
101   Записывает в mXMin значение *extreme.first
102   Записывает в mXMax значение *extreme.second
103   Записывает в mXInvRange значение ((Real)1) / (mXMax - mXMin)
104   Цикл — for (i = 0; i < mNumPoints; ++i)
106     Записывает в mX[i] значение (X[i] - mXMin) * mXInvRange
109   Записывает в extreme значение std::minmax_element(Y, Y + mNumPoints)
110   Записывает в mYMin значение *extreme.first
111   Записывает в mYMax значение *extreme.second
112   Записывает в mYInvRange значение ((Real)1) / (mYMax - mYMin)
113   Цикл — for (i = 0; i < mNumPoints; ++i)
115     Записывает в mY[i] значение (Y[i] - mYMin) * mYInvRange
118   Записывает в extreme значение std::minmax_element(Z, Z + mNumPoints)
119   Записывает в mZMin значение *extreme.first
120   Записывает в mZMax значение *extreme.second
121   Записывает в mZInvRange значение ((Real)1) / (mZMax - mZMin)
122   Цикл — for (i = 0; i < mNumPoints; ++i)
124     Записывает в mZ[i] значение (Z[i] - mZMin) * mZInvRange
127 Иначе
132   Записывает в mXMin значение (Real)0
133   Записывает в mXMax значение (Real)1
134   Записывает в mXInvRange значение (Real)1
135   Записывает в mYMin значение (Real)0
136   Записывает в mYMax значение (Real)1
137   Записывает в mYInvRange значение (Real)1
138   Записывает в mZMin значение (Real)0
139   Записывает в mZMax значение (Real)1
140   Записывает в mZInvRange значение (Real)1
141   Вызывает std::copy(X, X + mNumPoints, mX.begin())
142   Вызывает std::copy(Y, Y + mNumPoints, mY.begin())
143   Вызывает std::copy(Z, Z + mNumPoints, mZ.begin())
147 Объявляет — GMatrix<Real> AMat(mNumPoints, mNumPoints);
148 Цикл — for (row = 0; row < mNumPoints; ++row)
150   Цикл — for (col = 0; col < mNumPoints; ++col)
152     Если (row == col)
154       Записывает в AMat(row, col) значение mSmooth
156     Иначе
158       Объявляет — Real dx = mX[row] - mX[col];
159       Объявляет — Real dy = mY[row] - mY[col];
160       Объявляет — Real dz = mZ[row] - mZ[col];
161       Объявляет — Real t = std::sqrt(dx * dx + dy * dy + dz * dz);
162       Записывает в AMat(row, col) значение Kernel(t)
168 Объявляет — GMatrix<Real> BMat(mNumPoints, 4);
169 Цикл — for (row = 0; row < mNumPoints; ++row)
171   Записывает в BMat(row, 0) значение (Real)1
172   Записывает в BMat(row, 1) значение mX[row]
173   Записывает в BMat(row, 2) значение mY[row]
174   Записывает в BMat(row, 3) значение mZ[row]
178 Объявляет — bool invertible;
179 Объявляет — GMatrix<Real> invAMat = Inverse(AMat, &invertible);
180 Если (!invertible)
182   Завершает вызов без значения
186 Объявляет — GMatrix<Real> PMat = MultiplyATB(BMat, invAMat);
189 Объявляет — GMatrix<Real> QMat = PMat * BMat;
192 Объявляет — GMatrix<Real> invQMat = Inverse(QMat, &invertible);
193 Если (!invertible)
195   Завершает вызов без значения
199 Объявляет — Real prod[4];
200 Цикл — for (row = 0; row < 4; ++row)
202   Записывает в prod[row] значение (Real)0
203   Цикл — for (i = 0; i < mNumPoints; ++i)
205     Обновляет prod[row] операцией += с PMat(row, i) * F[i]
210 Цикл — for (row = 0; row < 4; ++row)
212   Записывает в mB[row] значение (Real)0
213   Цикл — for (i = 0; i < 4; ++i)
215     Обновляет mB[row] операцией += с invQMat(row, i) * prod[i]
220 Объявляет — std::vector<Real> tmp(mNumPoints);
221 Цикл — for (row = 0; row < mNumPoints; ++row)
223   Записывает в tmp[row] значение F[row]
224   Цикл — for (i = 0; i < 4; ++i)
226     Обновляет tmp[row] операцией -= с BMat(row, i) * mB[i]
231 Цикл — for (row = 0; row < mNumPoints; ++row)
233   Записывает в mA[row] значение (Real)0
234   Цикл — for (i = 0; i < mNumPoints; ++i)
236     Обновляет mA[row] операцией += с invAMat(row, i) * tmp[i]
240 Записывает в mInitialized значение true
```

<a id="sym-643160"></a>

## gte::IntpThinPlateSpline3::IsInitialized

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 244 · function

```
bool gte::IntpThinPlateSpline3::IsInitialized() const
```

AST · строки 244–247

```
246 Возвращает mInitialized
```

<a id="sym-643161"></a>

## gte::IntpThinPlateSpline3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 250 · function

```
Real gte::IntpThinPlateSpline3::operator ()(Real x,Real y,Real z) const
```

AST · строки 250–272

```
252 Если (mInitialized)
255   Записывает в x значение (x - mXMin) * mXInvRange
256   Записывает в y значение (y - mYMin) * mYInvRange
257   Записывает в z значение (z - mZMin) * mZInvRange
259   Объявляет — Real result = mB[0] + mB[1] * x + mB[2] * y + mB[3] * z;
260   Цикл — for (int i = 0; i < mNumPoints; ++i)
262     Объявляет — Real dx = x - mX[i];
263     Объявляет — Real dy = y - mY[i];
264     Объявляет — Real dz = z - mZ[i];
265     Объявляет — Real t = std::sqrt(dx*dx + dy*dy + dz*dz);
266     Обновляет result операцией += с mA[i] * Kernel(t)
268   Возвращает result
271 Возвращает std::numeric_limits<Real>::max()
```

<a id="sym-643162"></a>

## gte::IntpThinPlateSpline3::ComputeFunctional

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 275 · function

```
Real gte::IntpThinPlateSpline3::ComputeFunctional() const
```

AST · строки 275–303

```
277 Объявляет — Real functional = (Real)0;
278 Цикл — for (int row = 0; row < mNumPoints; ++row)
280   Цикл — for (int col = 0; col < mNumPoints; ++col)
282     Если (row == col)
284       Обновляет functional операцией += с mSmooth * mA[row] * mA[col]
286     Иначе
288       Объявляет — Real dx = mX[row] - mX[col];
289       Объявляет — Real dy = mY[row] - mY[col];
290       Объявляет — Real dz = mZ[row] - mZ[col];
291       Объявляет — Real t = std::sqrt(dx * dx + dy * dy + dz * dz);
292       Обновляет functional операцией += с Kernel(t) * mA[row] * mA[col]
297 Если (mSmooth > (Real)0)
299   Обновляет functional операцией *= с mSmooth
302 Возвращает functional
```

<a id="sym-643163"></a>

## gte::IntpThinPlateSpline3::Kernel

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpThinPlateSpline3.h, строка 306 · function

```
Real gte::IntpThinPlateSpline3::Kernel(Real t)
```

AST · строки 306–309

```
308 Возвращает -std::abs(t)
```

<a id="sym-643164"></a>

## gte::IntpTricubic3::IntpTricubic3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 29 · prototype

```
gte::IntpTricubic3::IntpTricubic3(int xBound,int yBound,int zBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real zMin,Real zSpacing,Real const * F,bool catmullRom)
```

[Разбор связанной реализации](symbols-0644.md#sym-643181)

Комментарий исходника

```
Construction.
```

<a id="sym-643165"></a>

## gte::IntpTricubic3::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 34 · prototype

```
int gte::IntpTricubic3::GetXBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643182)

Комментарий исходника

```
Member access.
```

<a id="sym-643166"></a>

## gte::IntpTricubic3::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 35 · prototype

```
int gte::IntpTricubic3::GetYBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643183)

<a id="sym-643167"></a>

## gte::IntpTricubic3::GetZBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 36 · prototype

```
int gte::IntpTricubic3::GetZBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643184)

<a id="sym-643168"></a>

## gte::IntpTricubic3::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 37 · prototype

```
int gte::IntpTricubic3::GetQuantity() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643185)

<a id="sym-643169"></a>

## gte::IntpTricubic3::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 38 · prototype

```
Real const * gte::IntpTricubic3::GetF() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643186)

<a id="sym-643170"></a>

## gte::IntpTricubic3::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 39 · prototype

```
Real gte::IntpTricubic3::GetXMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643187)

<a id="sym-643171"></a>

## gte::IntpTricubic3::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 40 · prototype

```
Real gte::IntpTricubic3::GetXMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643188)

<a id="sym-643172"></a>

## gte::IntpTricubic3::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 41 · prototype

```
Real gte::IntpTricubic3::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643189)

<a id="sym-643173"></a>

## gte::IntpTricubic3::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 42 · prototype

```
Real gte::IntpTricubic3::GetYMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643190)

<a id="sym-643174"></a>

## gte::IntpTricubic3::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 43 · prototype

```
Real gte::IntpTricubic3::GetYMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643191)

<a id="sym-643175"></a>

## gte::IntpTricubic3::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 44 · prototype

```
Real gte::IntpTricubic3::GetYSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643192)

<a id="sym-643176"></a>

## gte::IntpTricubic3::GetZMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 45 · prototype

```
Real gte::IntpTricubic3::GetZMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643193)

<a id="sym-643177"></a>

## gte::IntpTricubic3::GetZMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 46 · prototype

```
Real gte::IntpTricubic3::GetZMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643194)

<a id="sym-643178"></a>

## gte::IntpTricubic3::GetZSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 47 · prototype

```
Real gte::IntpTricubic3::GetZSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643195)

<a id="sym-643179"></a>

## gte::IntpTricubic3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 56 · prototype

```
Real gte::IntpTricubic3::operator ()(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643196)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax, ymin <= y <= ymax, and zmin <= z <= zmax.
The first operator is for function evaluation.  The second operator is
for function or derivative evaluations.  The xOrder argument is the
order of the x-derivative, the yOrder argument is the order of the
y-derivative, and the zOrder argument is the order of the z-derivative.
All orders are zero to get the function value itself.
```

<a id="sym-643180"></a>

## gte::IntpTricubic3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 57 · prototype

```
Real gte::IntpTricubic3::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643197)

<a id="sym-643181"></a>

## gte::IntpTricubic3::IntpTricubic3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 71 · function

```
gte::IntpTricubic3::IntpTricubic3(int xBound,int yBound,int zBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real zMin,Real zSpacing,Real const * F,bool catmullRom)
```

AST · строки 71–139

```
74 Инициализирует — : mXBound(xBound), mYBound(yBound), mZBound(zBound), mQuantity(xBound * yBound * zBound), mXMin(xMin), mXSpacing(xSpacing), mYMin(yMin), mYSpacing(ySpacing), mZMin(zMin), mZSpacing(zSpacing), mF(F)
89 Вызывает LogAssert(mXBound >= 4 && mYBound >= 4 && mZBound >= 4 && mF, "Invalid input.")
91 Вызывает LogAssert(mXSpacing > (Real)0 && mYSpacing > (Real)0 && mZSpacing > (Real)0, "Invalid input.")
94 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(mXBound - 1)
95 Записывает в mInvXSpacing значение ((Real)1) / mXSpacing
96 Записывает в mYMax значение mYMin + mYSpacing * static_cast<Real>(mYBound - 1)
97 Записывает в mInvYSpacing значение ((Real)1) / mYSpacing
98 Записывает в mZMax значение mZMin + mZSpacing * static_cast<Real>(mZBound - 1)
99 Записывает в mInvZSpacing значение ((Real)1) / mZSpacing
101 Если (catmullRom)
103   Записывает в mBlend[0][0] значение (Real)0
104   Записывает в mBlend[0][1] значение (Real)-0.5
105   Записывает в mBlend[0][2] значение (Real)1
106   Записывает в mBlend[0][3] значение (Real)-0.5
107   Записывает в mBlend[1][0] значение (Real)1
108   Записывает в mBlend[1][1] значение (Real)0
109   Записывает в mBlend[1][2] значение (Real)-2.5
110   Записывает в mBlend[1][3] значение (Real)1.5
111   Записывает в mBlend[2][0] значение (Real)0
112   Записывает в mBlend[2][1] значение (Real)0.5
113   Записывает в mBlend[2][2] значение (Real)2
114   Записывает в mBlend[2][3] значение (Real)-1.5
115   Записывает в mBlend[3][0] значение (Real)0
116   Записывает в mBlend[3][1] значение (Real)0
117   Записывает в mBlend[3][2] значение (Real)-0.5
118   Записывает в mBlend[3][3] значение (Real)0.5
120 Иначе
122   Записывает в mBlend[0][0] значение (Real)1 / (Real)6
123   Записывает в mBlend[0][1] значение (Real)-3 / (Real)6
124   Записывает в mBlend[0][2] значение (Real)3 / (Real)6
125   Записывает в mBlend[0][3] значение (Real)-1 / (Real)6
125   Операция — ;
126   Записывает в mBlend[1][0] значение (Real)4 / (Real)6
127   Записывает в mBlend[1][1] значение (Real)0 / (Real)6
128   Записывает в mBlend[1][2] значение (Real)-6 / (Real)6
129   Записывает в mBlend[1][3] значение (Real)3 / (Real)6
130   Записывает в mBlend[2][0] значение (Real)1 / (Real)6
131   Записывает в mBlend[2][1] значение (Real)3 / (Real)6
132   Записывает в mBlend[2][2] значение (Real)3 / (Real)6
133   Записывает в mBlend[2][3] значение (Real)-3 / (Real)6
134   Записывает в mBlend[3][0] значение (Real)0 / (Real)6
135   Записывает в mBlend[3][1] значение (Real)0 / (Real)6
136   Записывает в mBlend[3][2] значение (Real)0 / (Real)6
137   Записывает в mBlend[3][3] значение (Real)1 / (Real)6
```

<a id="sym-643182"></a>

## gte::IntpTricubic3::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 142 · function

```
int gte::IntpTricubic3::GetXBound() const
```

AST · строки 142–145

```
144 Возвращает mXBound
```

<a id="sym-643183"></a>

## gte::IntpTricubic3::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 148 · function

```
int gte::IntpTricubic3::GetYBound() const
```

AST · строки 148–151

```
150 Возвращает mYBound
```

<a id="sym-643184"></a>

## gte::IntpTricubic3::GetZBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 154 · function

```
int gte::IntpTricubic3::GetZBound() const
```

AST · строки 154–157

```
156 Возвращает mZBound
```

<a id="sym-643185"></a>

## gte::IntpTricubic3::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 160 · function

```
int gte::IntpTricubic3::GetQuantity() const
```

AST · строки 160–163

```
162 Возвращает mQuantity
```

<a id="sym-643186"></a>

## gte::IntpTricubic3::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 166 · function

```
Real const * gte::IntpTricubic3::GetF() const
```

AST · строки 166–169

```
168 Возвращает mF
```

<a id="sym-643187"></a>

## gte::IntpTricubic3::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 172 · function

```
Real gte::IntpTricubic3::GetXMin() const
```

AST · строки 172–175

```
174 Возвращает mXMin
```

<a id="sym-643188"></a>

## gte::IntpTricubic3::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 178 · function

```
Real gte::IntpTricubic3::GetXMax() const
```

AST · строки 178–181

```
180 Возвращает mXMax
```

<a id="sym-643189"></a>

## gte::IntpTricubic3::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 184 · function

```
Real gte::IntpTricubic3::GetXSpacing() const
```

AST · строки 184–187

```
186 Возвращает mXSpacing
```

<a id="sym-643190"></a>

## gte::IntpTricubic3::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 190 · function

```
Real gte::IntpTricubic3::GetYMin() const
```

AST · строки 190–193

```
192 Возвращает mYMin
```

<a id="sym-643191"></a>

## gte::IntpTricubic3::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 196 · function

```
Real gte::IntpTricubic3::GetYMax() const
```

AST · строки 196–199

```
198 Возвращает mYMax
```

<a id="sym-643192"></a>

## gte::IntpTricubic3::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 202 · function

```
Real gte::IntpTricubic3::GetYSpacing() const
```

AST · строки 202–205

```
204 Возвращает mYSpacing
```

<a id="sym-643193"></a>

## gte::IntpTricubic3::GetZMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 208 · function

```
Real gte::IntpTricubic3::GetZMin() const
```

AST · строки 208–211

```
210 Возвращает mZMin
```

<a id="sym-643194"></a>

## gte::IntpTricubic3::GetZMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 214 · function

```
Real gte::IntpTricubic3::GetZMax() const
```

AST · строки 214–217

```
216 Возвращает mZMax
```

<a id="sym-643195"></a>

## gte::IntpTricubic3::GetZSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 220 · function

```
Real gte::IntpTricubic3::GetZSpacing() const
```

AST · строки 220–223

```
222 Возвращает mZSpacing
```

<a id="sym-643196"></a>

## gte::IntpTricubic3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 226 · function

```
Real gte::IntpTricubic3::operator ()(Real x,Real y,Real z) const
```

AST · строки 226–346

```
229 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
230 Объявляет — int ix = static_cast<int>(xIndex);
231 Если (ix < 0)
233   Записывает в ix значение 0
235 Иначе
235   Если (ix >= mXBound)
237     Записывает в ix значение mXBound - 1
241 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
242 Объявляет — int iy = static_cast<int>(yIndex);
243 Если (iy < 0)
245   Записывает в iy значение 0
247 Иначе
247   Если (iy >= mYBound)
249     Записывает в iy значение mYBound - 1
253 Объявляет — Real zIndex = (z - mZMin) * mInvZSpacing;
254 Объявляет — int iz = static_cast<int>(zIndex);
255 Если (iz < 0)
257   Записывает в iz значение 0
259 Иначе
259   Если (iz >= mZBound)
261     Записывает в iz значение mZBound - 1
264 Объявляет — Real U[4];
265 Записывает в U[0] значение (Real)1
266 Записывает в U[1] значение xIndex - ix
267 Записывает в U[2] значение U[1] * U[1]
268 Записывает в U[3] значение U[1] * U[2]
270 Объявляет — Real V[4];
271 Записывает в V[0] значение (Real)1
272 Записывает в V[1] значение yIndex - iy
273 Записывает в V[2] значение V[1] * V[1]
274 Записывает в V[3] значение V[1] * V[2]
276 Объявляет — Real W[4];
277 Записывает в W[0] значение (Real)1
278 Записывает в W[1] значение zIndex - iz
279 Записывает в W[2] значение W[1] * W[1]
280 Записывает в W[3] значение W[1] * W[2]
283 Объявляет — Real P[4], Q[4], R[4];
284 Цикл — for (int row = 0; row < 4; ++row)
286   Записывает в P[row] значение (Real)0
287   Записывает в Q[row] значение (Real)0
288   Записывает в R[row] значение (Real)0
289   Цикл — for (int col = 0; col < 4; ++col)
291     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
292     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
293     Обновляет R[row] операцией += с mBlend[row][col] * W[col]
299 Операция — --ix
300 Операция — --iy
301 Операция — --iz
302 Объявляет — Real result = (Real)0;
303 Цикл — for (int slice = 0; slice < 4; ++slice)
305   Объявляет — int zClamp = iz + slice;
306   Если (zClamp < 0)
308     Записывает в zClamp значение 0
310   Иначе
310     Если (zClamp > mZBound - 1)
312       Записывает в zClamp значение mZBound - 1
315   Цикл — for (int row = 0; row < 4; ++row)
317     Объявляет — int yClamp = iy + row;
318     Если (yClamp < 0)
320       Записывает в yClamp значение 0
322     Иначе
322       Если (yClamp > mYBound - 1)
324         Записывает в yClamp значение mYBound - 1
327     Цикл — for (int col = 0; col < 4; ++col)
329       Объявляет — int xClamp = ix + col;
330       Если (xClamp < 0)
332         Записывает в xClamp значение 0
334       Иначе
334         Если (xClamp > mXBound - 1)
336           Записывает в xClamp значение mXBound - 1
339       Обновляет result операцией += с P[col] * Q[row] * R[slice] * mF[xClamp + mXBound * (yClamp + mYBound * zClamp)]
345 Возвращает result
```

<a id="sym-643197"></a>

## gte::IntpTricubic3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTricubic3.h, строка 349 · function

```
Real gte::IntpTricubic3::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

AST · строки 349–567

```
353 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
354 Объявляет — int ix = static_cast<int>(xIndex);
355 Если (ix < 0)
357   Записывает в ix значение 0
359 Иначе
359   Если (ix >= mXBound)
361     Записывает в ix значение mXBound - 1
365 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
366 Объявляет — int iy = static_cast<int>(yIndex);
367 Если (iy < 0)
369   Записывает в iy значение 0
371 Иначе
371   Если (iy >= mYBound)
373     Записывает в iy значение mYBound - 1
377 Объявляет — Real zIndex = (z - mZMin) * mInvZSpacing;
378 Объявляет — int iz = static_cast<int>(zIndex);
379 Если (iz < 0)
381   Записывает в iz значение 0
383 Иначе
383   Если (iz >= mZBound)
385     Записывает в iz значение mZBound - 1
388 Объявляет — Real U[4], dx, xMult;
389 Выбор ветви — switch (xOrder)
391   Ветка 0
392     Записывает в dx значение xIndex - ix
393     Записывает в U[0] значение (Real)1
394     Записывает в U[1] значение dx
395     Записывает в U[2] значение dx * U[1]
396     Записывает в U[3] значение dx * U[2]
397     Записывает в xMult значение (Real)1
398     Выходит из ближайшего цикла или switch — break;
399   Ветка 1
400     Записывает в dx значение xIndex - ix
401     Записывает в U[0] значение (Real)0
402     Записывает в U[1] значение (Real)1
403     Записывает в U[2] значение ((Real)2) * dx
404     Записывает в U[3] значение ((Real)3) * dx * dx
405     Записывает в xMult значение mInvXSpacing
406     Выходит из ближайшего цикла или switch — break;
407   Ветка 2
408     Записывает в dx значение xIndex - ix
409     Записывает в U[0] значение (Real)0
410     Записывает в U[1] значение (Real)0
411     Записывает в U[2] значение (Real)2
412     Записывает в U[3] значение ((Real)6) * dx
413     Записывает в xMult значение mInvXSpacing * mInvXSpacing
414     Выходит из ближайшего цикла или switch — break;
415   Ветка 3
416     Записывает в U[0] значение (Real)0
417     Записывает в U[1] значение (Real)0
418     Записывает в U[2] значение (Real)0
419     Записывает в U[3] значение (Real)6
420     Записывает в xMult значение mInvXSpacing * mInvXSpacing * mInvXSpacing
421     Выходит из ближайшего цикла или switch — break;
422   Ветка default
423     Возвращает (Real)0
426 Объявляет — Real V[4], dy, yMult;
427 Выбор ветви — switch (yOrder)
429   Ветка 0
430     Записывает в dy значение yIndex - iy
431     Записывает в V[0] значение (Real)1
432     Записывает в V[1] значение dy
433     Записывает в V[2] значение dy * V[1]
434     Записывает в V[3] значение dy * V[2]
435     Записывает в yMult значение (Real)1
436     Выходит из ближайшего цикла или switch — break;
437   Ветка 1
438     Записывает в dy значение yIndex - iy
439     Записывает в V[0] значение (Real)0
440     Записывает в V[1] значение (Real)1
441     Записывает в V[2] значение ((Real)2) * dy
442     Записывает в V[3] значение ((Real)3) * dy * dy
443     Записывает в yMult значение mInvYSpacing
444     Выходит из ближайшего цикла или switch — break;
445   Ветка 2
446     Записывает в dy значение yIndex - iy
447     Записывает в V[0] значение (Real)0
448     Записывает в V[1] значение (Real)0
449     Записывает в V[2] значение (Real)2
450     Записывает в V[3] значение ((Real)6) * dy
451     Записывает в yMult значение mInvYSpacing * mInvYSpacing
452     Выходит из ближайшего цикла или switch — break;
453   Ветка 3
454     Записывает в V[0] значение (Real)0
455     Записывает в V[1] значение (Real)0
456     Записывает в V[2] значение (Real)0
457     Записывает в V[3] значение (Real)6
458     Записывает в yMult значение mInvYSpacing * mInvYSpacing * mInvYSpacing
459     Выходит из ближайшего цикла или switch — break;
460   Ветка default
461     Возвращает (Real)0
464 Объявляет — Real W[4], dz, zMult;
465 Выбор ветви — switch (zOrder)
467   Ветка 0
468     Записывает в dz значение zIndex - iz
469     Записывает в W[0] значение (Real)1
470     Записывает в W[1] значение dz
471     Записывает в W[2] значение dz * W[1]
472     Записывает в W[3] значение dz * W[2]
473     Записывает в zMult значение (Real)1
474     Выходит из ближайшего цикла или switch — break;
475   Ветка 1
476     Записывает в dz значение zIndex - iz
477     Записывает в W[0] значение (Real)0
478     Записывает в W[1] значение (Real)1
479     Записывает в W[2] значение ((Real)2) * dz
480     Записывает в W[3] значение ((Real)3) * dz * dz
481     Записывает в zMult значение mInvZSpacing
482     Выходит из ближайшего цикла или switch — break;
483   Ветка 2
484     Записывает в dz значение zIndex - iz
485     Записывает в W[0] значение (Real)0
486     Записывает в W[1] значение (Real)0
487     Записывает в W[2] значение (Real)2
488     Записывает в W[3] значение ((Real)6) * dz
489     Записывает в zMult значение mInvZSpacing * mInvZSpacing
490     Выходит из ближайшего цикла или switch — break;
491   Ветка 3
492     Записывает в W[0] значение (Real)0
493     Записывает в W[1] значение (Real)0
494     Записывает в W[2] значение (Real)0
495     Записывает в W[3] значение (Real)6
496     Записывает в zMult значение mInvZSpacing * mInvZSpacing * mInvZSpacing
497     Выходит из ближайшего цикла или switch — break;
498   Ветка default
499     Возвращает (Real)0
503 Объявляет — Real P[4], Q[4], R[4];
504 Цикл — for (int row = 0; row < 4; ++row)
506   Записывает в P[row] значение (Real)0
507   Записывает в Q[row] значение (Real)0
508   Записывает в R[row] значение (Real)0
509   Цикл — for (int col = 0; col < 4; ++col)
511     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
512     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
513     Обновляет R[row] операцией += с mBlend[row][col] * W[col]
519 Операция — --ix
520 Операция — --iy
521 Операция — --iz
522 Объявляет — Real result = (Real)0;
523 Цикл — for (int slice = 0; slice < 4; ++slice)
525   Объявляет — int zClamp = iz + slice;
526   Если (zClamp < 0)
528     Записывает в zClamp значение 0
530   Иначе
530     Если (zClamp > mZBound - 1)
532       Записывает в zClamp значение mZBound - 1
535   Цикл — for (int row = 0; row < 4; ++row)
537     Объявляет — int yClamp = iy + row;
538     Если (yClamp < 0)
540       Записывает в yClamp значение 0
542     Иначе
542       Если (yClamp > mYBound - 1)
544         Записывает в yClamp значение mYBound - 1
547     Цикл — for (int col = 0; col < 4; ++col)
549       Объявляет — int xClamp = ix + col;
550       Если (xClamp < 0)
552         Записывает в xClamp значение 0
554       Иначе
554         Если (xClamp > mXBound - 1)
556           Записывает в xClamp значение mXBound - 1
559       Обновляет result операцией += с P[col] * Q[row] * R[slice] * mF[xClamp + mXBound * (yClamp + mYBound * zClamp)]
564 Обновляет result операцией *= с xMult * yMult * zMult
566 Возвращает result
```

<a id="sym-643198"></a>

## gte::IntpTrilinear3::IntpTrilinear3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 26 · prototype

```
gte::IntpTrilinear3::IntpTrilinear3(int xBound,int yBound,int zBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real zMin,Real zSpacing,Real const * F)
```

[Разбор связанной реализации](symbols-0644.md#sym-643215)

Комментарий исходника

```
Construction.
```

<a id="sym-643199"></a>

## gte::IntpTrilinear3::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 31 · prototype

```
int gte::IntpTrilinear3::GetXBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643216)

Комментарий исходника

```
Member access.
```

<a id="sym-643200"></a>

## gte::IntpTrilinear3::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 32 · prototype

```
int gte::IntpTrilinear3::GetYBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643217)

<a id="sym-643201"></a>

## gte::IntpTrilinear3::GetZBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 33 · prototype

```
int gte::IntpTrilinear3::GetZBound() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643218)

<a id="sym-643202"></a>

## gte::IntpTrilinear3::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 34 · prototype

```
int gte::IntpTrilinear3::GetQuantity() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643219)

<a id="sym-643203"></a>

## gte::IntpTrilinear3::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 35 · prototype

```
Real const * gte::IntpTrilinear3::GetF() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643220)

<a id="sym-643204"></a>

## gte::IntpTrilinear3::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 36 · prototype

```
Real gte::IntpTrilinear3::GetXMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643221)

<a id="sym-643205"></a>

## gte::IntpTrilinear3::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 37 · prototype

```
Real gte::IntpTrilinear3::GetXMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643222)

<a id="sym-643206"></a>

## gte::IntpTrilinear3::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 38 · prototype

```
Real gte::IntpTrilinear3::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643223)

<a id="sym-643207"></a>

## gte::IntpTrilinear3::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 39 · prototype

```
Real gte::IntpTrilinear3::GetYMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643224)

<a id="sym-643208"></a>

## gte::IntpTrilinear3::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 40 · prototype

```
Real gte::IntpTrilinear3::GetYMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643225)

<a id="sym-643209"></a>

## gte::IntpTrilinear3::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 41 · prototype

```
Real gte::IntpTrilinear3::GetYSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643226)

<a id="sym-643210"></a>

## gte::IntpTrilinear3::GetZMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 42 · prototype

```
Real gte::IntpTrilinear3::GetZMin() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643227)

<a id="sym-643211"></a>

## gte::IntpTrilinear3::GetZMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 43 · prototype

```
Real gte::IntpTrilinear3::GetZMax() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643228)

<a id="sym-643212"></a>

## gte::IntpTrilinear3::GetZSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 44 · prototype

```
Real gte::IntpTrilinear3::GetZSpacing() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643229)

<a id="sym-643213"></a>

## gte::IntpTrilinear3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 53 · prototype

```
Real gte::IntpTrilinear3::operator ()(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643230)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax, ymin <= y <= ymax, and zmin <= z <= zmax.
The first operator is for function evaluation.  The second operator is
for function or derivative evaluations.  The xOrder argument is the
order of the x-derivative, the yOrder argument is the order of the
y-derivative, and the zOrder argument is the order of the z-derivative.
All orders are zero to get the function value itself.
```

<a id="sym-643214"></a>

## gte::IntpTrilinear3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 54 · prototype

```
Real gte::IntpTrilinear3::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643231)

<a id="sym-643215"></a>

## gte::IntpTrilinear3::IntpTrilinear3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 68 · function

```
gte::IntpTrilinear3::IntpTrilinear3(int xBound,int yBound,int zBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real zMin,Real zSpacing,Real const * F)
```

AST · строки 68–102

```
71 Инициализирует — : mXBound(xBound), mYBound(yBound), mZBound(zBound), mQuantity(xBound * yBound * zBound), mXMin(xMin), mXSpacing(xSpacing), mYMin(yMin), mYSpacing(ySpacing), mZMin(zMin), mZSpacing(zSpacing), mF(F)
86 Вызывает LogAssert(mXBound >= 2 && mYBound >= 2 && mZBound >= 2 && mF, "Invalid input.")
88 Вызывает LogAssert(mXSpacing > (Real)0 && mYSpacing > (Real)0 && mZSpacing > (Real)0, "Invalid input.")
91 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(mXBound - 1)
92 Записывает в mInvXSpacing значение ((Real)1) / mXSpacing
93 Записывает в mYMax значение mYMin + mYSpacing * static_cast<Real>(mYBound - 1)
94 Записывает в mInvYSpacing значение ((Real)1) / mYSpacing
95 Записывает в mZMax значение mZMin + mZSpacing * static_cast<Real>(mZBound - 1)
96 Записывает в mInvZSpacing значение ((Real)1) / mZSpacing
98 Записывает в mBlend[0][0] значение (Real)1
99 Записывает в mBlend[0][1] значение (Real)-1
100 Записывает в mBlend[1][0] значение (Real)0
101 Записывает в mBlend[1][1] значение (Real)1
```

<a id="sym-643216"></a>

## gte::IntpTrilinear3::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 105 · function

```
int gte::IntpTrilinear3::GetXBound() const
```

AST · строки 105–108

```
107 Возвращает mXBound
```

<a id="sym-643217"></a>

## gte::IntpTrilinear3::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 111 · function

```
int gte::IntpTrilinear3::GetYBound() const
```

AST · строки 111–114

```
113 Возвращает mYBound
```

<a id="sym-643218"></a>

## gte::IntpTrilinear3::GetZBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 117 · function

```
int gte::IntpTrilinear3::GetZBound() const
```

AST · строки 117–120

```
119 Возвращает mZBound
```

<a id="sym-643219"></a>

## gte::IntpTrilinear3::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 123 · function

```
int gte::IntpTrilinear3::GetQuantity() const
```

AST · строки 123–126

```
125 Возвращает mQuantity
```

<a id="sym-643220"></a>

## gte::IntpTrilinear3::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 129 · function

```
Real const * gte::IntpTrilinear3::GetF() const
```

AST · строки 129–132

```
131 Возвращает mF
```

<a id="sym-643221"></a>

## gte::IntpTrilinear3::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 135 · function

```
Real gte::IntpTrilinear3::GetXMin() const
```

AST · строки 135–138

```
137 Возвращает mXMin
```

<a id="sym-643222"></a>

## gte::IntpTrilinear3::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 141 · function

```
Real gte::IntpTrilinear3::GetXMax() const
```

AST · строки 141–144

```
143 Возвращает mXMax
```

<a id="sym-643223"></a>

## gte::IntpTrilinear3::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 147 · function

```
Real gte::IntpTrilinear3::GetXSpacing() const
```

AST · строки 147–150

```
149 Возвращает mXSpacing
```

<a id="sym-643224"></a>

## gte::IntpTrilinear3::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 153 · function

```
Real gte::IntpTrilinear3::GetYMin() const
```

AST · строки 153–156

```
155 Возвращает mYMin
```

<a id="sym-643225"></a>

## gte::IntpTrilinear3::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 159 · function

```
Real gte::IntpTrilinear3::GetYMax() const
```

AST · строки 159–162

```
161 Возвращает mYMax
```

<a id="sym-643226"></a>

## gte::IntpTrilinear3::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 165 · function

```
Real gte::IntpTrilinear3::GetYSpacing() const
```

AST · строки 165–168

```
167 Возвращает mYSpacing
```

<a id="sym-643227"></a>

## gte::IntpTrilinear3::GetZMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 171 · function

```
Real gte::IntpTrilinear3::GetZMin() const
```

AST · строки 171–174

```
173 Возвращает mZMin
```

<a id="sym-643228"></a>

## gte::IntpTrilinear3::GetZMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 177 · function

```
Real gte::IntpTrilinear3::GetZMax() const
```

AST · строки 177–180

```
179 Возвращает mZMax
```

<a id="sym-643229"></a>

## gte::IntpTrilinear3::GetZSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 183 · function

```
Real gte::IntpTrilinear3::GetZSpacing() const
```

AST · строки 183–186

```
185 Возвращает mZSpacing
```

<a id="sym-643230"></a>

## gte::IntpTrilinear3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 189 · function

```
Real gte::IntpTrilinear3::operator ()(Real x,Real y,Real z) const
```

AST · строки 189–288

```
192 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
193 Объявляет — int ix = static_cast<int>(xIndex);
194 Если (ix < 0)
196   Записывает в ix значение 0
198 Иначе
198   Если (ix >= mXBound)
200     Записывает в ix значение mXBound - 1
204 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
205 Объявляет — int iy = static_cast<int>(yIndex);
206 Если (iy < 0)
208   Записывает в iy значение 0
210 Иначе
210   Если (iy >= mYBound)
212     Записывает в iy значение mYBound - 1
216 Объявляет — Real zIndex = (z - mZMin) * mInvZSpacing;
217 Объявляет — int iz = static_cast<int>(zIndex);
218 Если (iz < 0)
220   Записывает в iz значение 0
222 Иначе
222   Если (iz >= mZBound)
224     Записывает в iz значение mZBound - 1
227 Объявляет — Real U[2];
228 Записывает в U[0] значение (Real)1
229 Записывает в U[1] значение xIndex - ix
231 Объявляет — Real V[2];
232 Записывает в V[0] значение (Real)1
233 Записывает в V[1] значение yIndex - iy
235 Объявляет — Real W[2];
236 Записывает в W[0] значение (Real)1
237 Записывает в W[1] значение zIndex - iz
240 Объявляет — Real P[2], Q[2], R[2];
241 Цикл — for (int row = 0; row < 2; ++row)
243   Записывает в P[row] значение (Real)0
244   Записывает в Q[row] значение (Real)0
245   Записывает в R[row] значение (Real)0
246   Цикл — for (int col = 0; col < 2; ++col)
248     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
249     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
250     Обновляет R[row] операцией += с mBlend[row][col] * W[col]
256 Объявляет — Real result = (Real)0;
257 Цикл — for (int slice = 0; slice < 2; ++slice)
259   Объявляет — int zClamp = iz + slice;
260   Если (zClamp >= mZBound)
262     Записывает в zClamp значение mZBound - 1
265   Цикл — for (int row = 0; row < 2; ++row)
267     Объявляет — int yClamp = iy + row;
268     Если (yClamp >= mYBound)
270       Записывает в yClamp значение mYBound - 1
273     Цикл — for (int col = 0; col < 2; ++col)
275       Объявляет — int xClamp = ix + col;
276       Если (xClamp >= mXBound)
278         Записывает в xClamp значение mXBound - 1
281       Обновляет result операцией += с P[col] * Q[row] * R[slice] * mF[xClamp + mXBound * (yClamp + mYBound * zClamp)]
287 Возвращает result
```

<a id="sym-643231"></a>

## gte::IntpTrilinear3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpTrilinear3.h, строка 291 · function

```
Real gte::IntpTrilinear3::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

AST · строки 291–437

```
295 Объявляет — Real xIndex = (x - mXMin) * mInvXSpacing;
296 Объявляет — int ix = static_cast<int>(xIndex);
297 Если (ix < 0)
299   Записывает в ix значение 0
301 Иначе
301   Если (ix >= mXBound)
303     Записывает в ix значение mXBound - 1
307 Объявляет — Real yIndex = (y - mYMin) * mInvYSpacing;
308 Объявляет — int iy = static_cast<int>(yIndex);
309 Если (iy < 0)
311   Записывает в iy значение 0
313 Иначе
313   Если (iy >= mYBound)
315     Записывает в iy значение mYBound - 1
319 Объявляет — Real zIndex = (z - mZMin) * mInvZSpacing;
320 Объявляет — int iz = static_cast<int>(zIndex);
321 Если (iz < 0)
323   Записывает в iz значение 0
325 Иначе
325   Если (iz >= mZBound)
327     Записывает в iz значение mZBound - 1
330 Объявляет — Real U[2], dx, xMult;
331 Выбор ветви — switch (xOrder)
333   Ветка 0
334     Записывает в dx значение xIndex - ix
335     Записывает в U[0] значение (Real)1
336     Записывает в U[1] значение dx
337     Записывает в xMult значение (Real)1
338     Выходит из ближайшего цикла или switch — break;
339   Ветка 1
340     Записывает в dx значение xIndex - ix
341     Записывает в U[0] значение (Real)0
342     Записывает в U[1] значение (Real)1
343     Записывает в xMult значение mInvXSpacing
344     Выходит из ближайшего цикла или switch — break;
345   Ветка default
346     Возвращает (Real)0
349 Объявляет — Real V[2], dy, yMult;
350 Выбор ветви — switch (yOrder)
352   Ветка 0
353     Записывает в dy значение yIndex - iy
354     Записывает в V[0] значение (Real)1
355     Записывает в V[1] значение dy
356     Записывает в yMult значение (Real)1
357     Выходит из ближайшего цикла или switch — break;
358   Ветка 1
359     Записывает в dy значение yIndex - iy
360     Записывает в V[0] значение (Real)0
361     Записывает в V[1] значение (Real)1
362     Записывает в yMult значение mInvYSpacing
363     Выходит из ближайшего цикла или switch — break;
364   Ветка default
365     Возвращает (Real)0
368 Объявляет — Real W[2], dz, zMult;
369 Выбор ветви — switch (zOrder)
371   Ветка 0
372     Записывает в dz значение zIndex - iz
373     Записывает в W[0] значение (Real)1
374     Записывает в W[1] значение dz
375     Записывает в zMult значение (Real)1
376     Выходит из ближайшего цикла или switch — break;
377   Ветка 1
378     Записывает в dz значение zIndex - iz
379     Записывает в W[0] значение (Real)0
380     Записывает в W[1] значение (Real)1
381     Записывает в zMult значение mInvZSpacing
382     Выходит из ближайшего цикла или switch — break;
383   Ветка default
384     Возвращает (Real)0
388 Объявляет — Real P[2], Q[2], R[2];
389 Цикл — for (int row = 0; row < 2; ++row)
391   Записывает в P[row] значение (Real)0
392   Записывает в Q[row] значение (Real)0
393   Записывает в R[row] значение (Real)0
394   Цикл — for (int col = 0; col < 2; ++col)
396     Обновляет P[row] операцией += с mBlend[row][col] * U[col]
397     Обновляет Q[row] операцией += с mBlend[row][col] * V[col]
398     Обновляет R[row] операцией += с mBlend[row][col] * W[col]
404 Объявляет — Real result = (Real)0;
405 Цикл — for (int slice = 0; slice < 2; ++slice)
407   Объявляет — int zClamp = iz + slice;
408   Если (zClamp >= mZBound)
410     Записывает в zClamp значение mZBound - 1
413   Цикл — for (int row = 0; row < 2; ++row)
415     Объявляет — int yClamp = iy + row;
416     Если (yClamp >= mYBound)
418       Записывает в yClamp значение mYBound - 1
421     Цикл — for (int col = 0; col < 2; ++col)
423       Объявляет — int xClamp = ix + col;
424       Если (xClamp >= mXBound)
426         Записывает в xClamp значение mXBound - 1
429       Обновляет result операцией += с P[col] * Q[row] * R[slice] * mF[xClamp + mXBound * (yClamp + mYBound * zClamp)]
434 Обновляет result операцией *= с xMult * yMult * zMult
436 Возвращает result
```

<a id="sym-643232"></a>

## gte::IntpVectorField2::~IntpVectorField2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpVectorField2.h, строка 25 · prototype

```
gte::IntpVectorField2::~IntpVectorField2()
```

[Разбор связанной реализации](symbols-0644.md#sym-643235)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-643233"></a>

## gte::IntpVectorField2::IntpVectorField2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpVectorField2.h, строка 26 · prototype

```
gte::IntpVectorField2::IntpVectorField2(int numPoints,Vector2<InputType> const * domain,Vector2<InputType> const * range)
```

[Разбор связанной реализации](symbols-0644.md#sym-643236)

<a id="sym-643234"></a>

## gte::IntpVectorField2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpVectorField2.h, строка 32 · prototype

```
bool gte::IntpVectorField2::operator ()(Vector2<InputType> const & input,Vector2<InputType> & output) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643237)

Комментарий исходника

```
The return value is 'true' if and only if (xIn,yIn) is in the convex
hull of the input domain points, in which case the interpolation is
valid.
```

<a id="sym-643235"></a>

## gte::IntpVectorField2::~IntpVectorField2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpVectorField2.h, строка 48 · function

```
gte::IntpVectorField2::~IntpVectorField2()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-643236"></a>

## gte::IntpVectorField2::IntpVectorField2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpVectorField2.h, строка 53 · function

```
gte::IntpVectorField2::IntpVectorField2(int numPoints,Vector2<InputType> const * domain,Vector2<InputType> const * range)
```

AST · строки 53–81

```
56 Инициализирует — : mMesh(mDelaunay)
62 Вызывает mXRange.resize(numPoints)
63 Вызывает mYRange.resize(numPoints)
64 Цикл — for (int i = 0; i < numPoints; ++i)
66   Записывает в mXRange[i] значение range[i][0]
67   Записывает в mYRange[i] значение range[i][1]
71 Вызывает mDelaunay(numPoints, &domain[0], (ComputeType)0)
74 Записывает в mXInterp значение std::make_unique<IntpQuadraticNonuniform2<InputType, TriangleMesh>>( mMesh, &mXRange[0], (InputType)1)
79 Записывает в mYInterp значение std::make_unique<IntpQuadraticNonuniform2<InputType, TriangleMesh>>( mMesh, &mYRange[0], (InputType)1)
```

<a id="sym-643237"></a>

## gte::IntpVectorField2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpVectorField2.h, строка 84 · function

```
bool gte::IntpVectorField2::operator ()(Vector2<InputType> const & input,Vector2<InputType> & output) const
```

AST · строки 84–90

```
87 Объявляет — InputType xDeriv, yDeriv;
88 Возвращает (*mXInterp)(input, output[0], xDeriv, yDeriv) && (*mYInterp)(input, output[1], xDeriv, yDeriv)
```

<a id="sym-643238"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2AlignedBox2.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(AlignedBox2<Real> const & box0,AlignedBox2<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643240)

<a id="sym-643239"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2AlignedBox2.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(AlignedBox2<Real> const & box0,AlignedBox2<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643241)

<a id="sym-643240"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2AlignedBox2.h, строка 53 · function

```
TIQuery<Real,AlignedBox2<Real>,AlignedBox2<Real>>::Result gte::TIQuery::operator ()(AlignedBox2<Real> const & box0,AlignedBox2<Real> const & box1)
```

AST · строки 53–67

```
56 Объявляет — Result result;
57 Цикл — for (int i = 0; i < 2; i++)
59   Если (box0.max[i] < box1.min[i] || box0.min[i] > box1.max[i])
61     Записывает в result.intersect значение false
62     Возвращает result
65 Записывает в result.intersect значение true
66 Возвращает result
```

<a id="sym-643241"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2AlignedBox2.h, строка 71 · function

```
FIQuery<Real,AlignedBox2<Real>,AlignedBox2<Real>>::Result gte::FIQuery::operator ()(AlignedBox2<Real> const & box0,AlignedBox2<Real> const & box1)
```

AST · строки 71–106

```
74 Объявляет — Result result;
75 Цикл — for (int i = 0; i < 2; i++)
77   Если (box0.max[i] < box1.min[i] || box0.min[i] > box1.max[i])
79     Записывает в result.intersect значение false
80     Возвращает result
84 Цикл — for (int i = 0; i < 2; i++)
86   Если (box0.max[i] <= box1.max[i])
88     Записывает в result.box.max[i] значение box0.max[i]
90   Иначе
92     Записывает в result.box.max[i] значение box1.max[i]
95   Если (box0.min[i] <= box1.min[i])
97     Записывает в result.box.min[i] значение box1.min[i]
99   Иначе
101     Записывает в result.box.min[i] значение box0.min[i]
104 Записывает в result.intersect значение true
105 Возвращает result
```

<a id="sym-643242"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 35 · function

```
Result gte::TIQuery::operator ()(AlignedBox2<Real> const & box,Circle2<Real> const & circle)
```

AST · строки 35–42

```
37 Объявляет — DCPQuery<Real, Vector2<Real>, AlignedBox2<Real>> pbQuery;
38 Объявляет — auto pbResult = pbQuery(circle.center, box);
39 Объявляет — Result result;
40 Записывает в result.intersect значение (pbResult.sqrDistance <= circle.radius * circle.radius)
41 Возвращает result
```

<a id="sym-643243"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 80 · function

```
Result gte::FIQuery::operator ()(AlignedBox2<Real> const & box,Vector2<Real> const & boxVelocity,Circle2<Real> const & circle,Vector2<Real> const & circleVelocity)
```

AST · строки 80–126

```
83 Объявляет — Result result = { 0, (Real)0, { (Real)0, (Real)0 } };
88 Объявляет — Vector2<Real> boxCenter = (box.max + box.min) * (Real)0.5;
89 Объявляет — Vector2<Real> extent = (box.max - box.min) * (Real)0.5;
90 Объявляет — Vector2<Real> C = circle.center - boxCenter;
91 Объявляет — Vector2<Real> V = circleVelocity - boxVelocity;
95 Объявляет — Real sign[2];
96 Цикл — for (int i = 0; i < 2; ++i)
98   Если (C[i] >= (Real)0)
100     Записывает в sign[i] значение (Real)1
102   Иначе
104     Записывает в C[i] значение -C[i]
105     Записывает в V[i] значение -V[i]
106     Записывает в sign[i] значение (Real)-1
110 Вызывает DoQuery(extent, C, circle.radius, V, result)
112 Если (result.intersectionType != 0)
115   Цикл — for (int i = 0; i < 2; ++i)
117     Если (sign[i] < (Real)0)
119       Записывает в result.contactPoint[i] значение -result.contactPoint[i]
123   Обновляет result.contactPoint операцией += с boxCenter
125 Возвращает result
```

<a id="sym-643244"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 129 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & K,Vector2<Real> const & C,Real radius,Vector2<Real> const & V,Result & result)
```

AST · строки 129–184

```
132 Объявляет — Vector2<Real> delta = C - K;
133 Если (delta[1] <= radius)
135   Если (delta[0] <= radius)
137     Если (delta[1] <= (Real)0)
139       Если (delta[0] <= (Real)0)
141         Вызывает InteriorOverlap(C, result)
143       Иначе
145         Вызывает EdgeOverlap(0, 1, K, C, delta, radius, result)
148     Иначе
150       Если (delta[0] <= (Real)0)
152         Вызывает EdgeOverlap(1, 0, K, C, delta, radius, result)
154       Иначе
156         Если (Dot(delta, delta) <= radius * radius)
158           Вызывает VertexOverlap(K, delta, radius, result)
160         Иначе
162           Вызывает VertexSeparated(K, delta, V, radius, result)
168   Иначе
170     Вызывает EdgeUnbounded(0, 1, K, C, radius, delta, V, result)
173 Иначе
175   Если (delta[0] <= radius)
177     Вызывает EdgeUnbounded(1, 0, K, C, radius, delta, V, result)
179   Иначе
181     Вызывает VertexUnbounded(K, C, radius, delta, V, result)
```

<a id="sym-643245"></a>

## gte::FIQuery::InteriorOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 187 · function

```
void gte::FIQuery::InteriorOverlap(Vector2<Real> const & C,Result & result)
```

AST · строки 187–192

```
189 Записывает в result.intersectionType значение -1
190 Записывает в result.contactTime значение (Real)0
191 Записывает в result.contactPoint значение C
```

<a id="sym-643246"></a>

## gte::FIQuery::EdgeOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 194 · function

```
void gte::FIQuery::EdgeOverlap(int i0,int i1,Vector2<Real> const & K,Vector2<Real> const & C,Vector2<Real> const & delta,Real radius,Result & result)
```

AST · строки 194–201

```
197 Записывает в result.intersectionType значение (delta[i0] < radius ? -1 : 1)
198 Записывает в result.contactTime значение (Real)0
199 Записывает в result.contactPoint[i0] значение K[i0]
200 Записывает в result.contactPoint[i1] значение C[i1]
```

<a id="sym-643247"></a>

## gte::FIQuery::VertexOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 203 · function

```
void gte::FIQuery::VertexOverlap(Vector2<Real> const & K0,Vector2<Real> const & delta,Real radius,Result & result)
```

AST · строки 203–211

```
206 Объявляет — Real sqrDistance = delta[0] * delta[0] + delta[1] * delta[1];
207 Объявляет — Real sqrRadius = radius * radius;
208 Записывает в result.intersectionType значение (sqrDistance < sqrRadius ? -1 : 1)
209 Записывает в result.contactTime значение (Real)0
210 Записывает в result.contactPoint значение K0
```

<a id="sym-643248"></a>

## gte::FIQuery::VertexSeparated

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 213 · function

```
void gte::FIQuery::VertexSeparated(Vector2<Real> const & K0,Vector2<Real> const & delta0,Vector2<Real> const & V,Real radius,Result & result)
```

AST · строки 213–227

```
216 Объявляет — Real q0 = -Dot(V, delta0);
217 Если (q0 > (Real)0)
219   Объявляет — Real dotVPerpD0 = Dot(V, Perp(delta0));
220   Объявляет — Real q2 = Dot(V, V);
221   Объявляет — Real q1 = radius * radius * q2 - dotVPerpD0 * dotVPerpD0;
222   Если (q1 >= (Real)0)
224     Вызывает IntersectsVertex(0, 1, K0, q0, q1, q2, result)
```

<a id="sym-643249"></a>

## gte::FIQuery::EdgeUnbounded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 229 · function

```
void gte::FIQuery::EdgeUnbounded(int i0,int i1,Vector2<Real> const & K0,Vector2<Real> const & C,Real radius,Vector2<Real> const & delta0,Vector2<Real> const & V,Result & result)
```

AST · строки 229–269

```
232 Если (V[i0] < (Real)0)
234   Объявляет — Real dotVPerpD0 = V[i0] * delta0[i1] - V[i1] * delta0[i0];
235   Если (radius * V[i1] + dotVPerpD0 >= (Real)0)
237     Объявляет — Vector2<Real> K1, delta1;
238     Записывает в K1[i0] значение K0[i0]
239     Записывает в K1[i1] значение -K0[i1]
240     Записывает в delta1[i0] значение C[i0] - K1[i0]
241     Записывает в delta1[i1] значение C[i1] - K1[i1]
242     Объявляет — Real dotVPerpD1 = V[i0] * delta1[i1] - V[i1] * delta1[i0];
243     Если (radius * V[i1] + dotVPerpD1 <= (Real)0)
245       Вызывает IntersectsEdge(i0, i1, K0, C, radius, V, result)
247     Иначе
249       Объявляет — Real q2 = Dot(V, V);
250       Объявляет — Real q1 = radius * radius * q2 - dotVPerpD1 * dotVPerpD1;
251       Если (q1 >= (Real)0)
253         Объявляет — Real q0 = -(V[i0] * delta1[i0] + V[i1] * delta1[i1]);
254         Вызывает IntersectsVertex(i0, i1, K1, q0, q1, q2, result)
258   Иначе
260     Объявляет — Real q2 = Dot(V, V);
261     Объявляет — Real q1 = radius * radius * q2 - dotVPerpD0 * dotVPerpD0;
262     Если (q1 >= (Real)0)
264       Объявляет — Real q0 = -(V[i0] * delta0[i0] + V[i1] * delta0[i1]);
265       Вызывает IntersectsVertex(i0, i1, K0, q0, q1, q2, result)
```

<a id="sym-643250"></a>

## gte::FIQuery::VertexUnbounded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 271 · function

```
void gte::FIQuery::VertexUnbounded(Vector2<Real> const & K0,Vector2<Real> const & C,Real radius,Vector2<Real> const & delta0,Vector2<Real> const & V,Result & result)
```

AST · строки 271–328

```
274 Если (V[0] < (Real)0 && V[1] < (Real)0)
276   Объявляет — Real dotVPerpD0 = Dot(V, Perp(delta0));
277   Если (radius * V[0] - dotVPerpD0 <= (Real)0)
279     Если (-radius * V[1] - dotVPerpD0 >= (Real)0)
281       Объявляет — Real q2 = Dot(V, V);
282       Объявляет — Real q1 = radius * radius * q2 - dotVPerpD0 * dotVPerpD0;
283       Объявляет — Real q0 = -Dot(V, delta0);
284       Вызывает IntersectsVertex(0, 1, K0, q0, q1, q2, result)
286     Иначе
288       Объявляет — Vector2<Real> K1{ K0[0], -K0[1] };
289       Объявляет — Vector2<Real> delta1 = C - K1;
290       Объявляет — Real dotVPerpD1 = Dot(V, Perp(delta1));
291       Если (-radius * V[1] - dotVPerpD1 >= (Real)0)
293         Вызывает IntersectsEdge(0, 1, K0, C, radius, V, result)
295       Иначе
297         Объявляет — Real q2 = Dot(V, V);
298         Объявляет — Real q1 = radius * radius * q2 - dotVPerpD1 * dotVPerpD1;
299         Если (q1 >= (Real)0)
301           Объявляет — Real q0 = -Dot(V, delta1);
302           Вызывает IntersectsVertex(0, 1, K1, q0, q1, q2, result)
307   Иначе
309     Объявляет — Vector2<Real> K2{ -K0[0], K0[1] };
310     Объявляет — Vector2<Real> delta2 = C - K2;
311     Объявляет — Real dotVPerpD2 = Dot(V, Perp(delta2));
312     Если (radius * V[0] - dotVPerpD2 <= (Real)0)
314       Вызывает IntersectsEdge(1, 0, K0, C, radius, V, result)
316     Иначе
318       Объявляет — Real q2 = Dot(V, V);
319       Объявляет — Real q1 = radius * radius * q2 - dotVPerpD2 * dotVPerpD2;
320       Если (q1 >= (Real)0)
322         Объявляет — Real q0 = -Dot(V, delta2);
323         Вызывает IntersectsVertex(1, 0, K2, q0, q1, q2, result)
```

<a id="sym-643251"></a>

## gte::FIQuery::IntersectsVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 330 · function

```
void gte::FIQuery::IntersectsVertex(int i0,int i1,Vector2<Real> const & K,Real q0,Real q1,Real q2,Result & result)
```

AST · строки 330–337

```
333 Записывает в result.intersectionType значение +1
334 Записывает в result.contactTime значение (q0 - std::sqrt(q1)) / q2
335 Записывает в result.contactPoint[i0] значение K[i0]
336 Записывает в result.contactPoint[i1] значение K[i1]
```

<a id="sym-643252"></a>

## gte::FIQuery::IntersectsEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2Circle2.h, строка 339 · function

```
void gte::FIQuery::IntersectsEdge(int i0,int i1,Vector2<Real> const & K0,Vector2<Real> const & C,Real radius,Vector2<Real> const & V,Result & result)
```

AST · строки 339–346

```
342 Записывает в result.intersectionType значение +1
343 Записывает в result.contactTime значение (K0[i0] + radius - C[i0]) / V[i0]
344 Записывает в result.contactPoint[i0] значение K0[i0]
345 Записывает в result.contactPoint[i1] значение C[i1] + result.contactTime * V[i1]
```

<a id="sym-643253"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2OrientedBox2.h, строка 38 · prototype

```
Result gte::TIQuery::operator ()(AlignedBox2<Real> const & box0,OrientedBox2<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643254)

<a id="sym-643254"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox2OrientedBox2.h, строка 45 · function

```
TIQuery<Real,AlignedBox2<Real>,OrientedBox2<Real>>::Result gte::TIQuery::operator ()(AlignedBox2<Real> const & box0,OrientedBox2<Real> const & box1)
```

AST · строки 45–107

```
48 Объявляет — Result result;
52 Объявляет — Vector2<Real> C0, E0;
53 Вызывает box0.GetCenteredForm(C0, E0)
56 Объявляет — Vector2<Real> const& C1 = box1.center;
57 Объявляет — Vector2<Real> const* A1 = &box1.axis[0];
58 Объявляет — Vector2<Real> const& E1 = box1.extent;
61 Объявляет — Vector2<Real> D = C1 - C0;
63 Объявляет — Real absDot01[2][2], rSum;
66 Записывает в absDot01[0][0] значение std::abs(A1[0][0])
67 Записывает в absDot01[0][1] значение std::abs(A1[1][0])
68 Записывает в rSum значение E0[0] + E1[0] * absDot01[0][0] + E1[1] * absDot01[0][1]
69 Если (std::abs(D[0]) > rSum)
71   Записывает в result.intersect значение false
72   Записывает в result.separating значение 0
73   Возвращает result
77 Записывает в absDot01[1][0] значение std::abs(A1[0][1])
78 Записывает в absDot01[1][1] значение std::abs(A1[1][1])
79 Записывает в rSum значение E0[1] + E1[0] * absDot01[1][0] + E1[1] * absDot01[1][1]
80 Если (std::abs(D[1]) > rSum)
82   Записывает в result.intersect значение false
83   Записывает в result.separating значение 1
84   Возвращает result
88 Записывает в rSum значение E1[0] + E0[0] * absDot01[0][0] + E0[1] * absDot01[1][0]
89 Если (std::abs(Dot(A1[0], D)) > rSum)
91   Записывает в result.intersect значение false
92   Записывает в result.separating значение 2
93   Возвращает result
97 Записывает в rSum значение E1[1] + E0[0] * absDot01[0][1] + E0[1] * absDot01[1][1]
98 Если (std::abs(Dot(A1[1], D)) > rSum)
100   Записывает в result.intersect значение false
101   Записывает в result.separating значение 3
102   Возвращает result
105 Записывает в result.intersect значение true
106 Возвращает result
```

<a id="sym-643255"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3AlignedBox3.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box0,AlignedBox3<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643257)

<a id="sym-643256"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3AlignedBox3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(AlignedBox3<Real> const & box0,AlignedBox3<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643258)

<a id="sym-643257"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3AlignedBox3.h, строка 53 · function

```
TIQuery<Real,AlignedBox3<Real>,AlignedBox3<Real>>::Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box0,AlignedBox3<Real> const & box1)
```

AST · строки 53–67

```
56 Объявляет — Result result;
57 Цикл — for (int i = 0; i < 3; i++)
59   Если (box0.max[i] < box1.min[i] || box0.min[i] > box1.max[i])
61     Записывает в result.intersect значение false
62     Возвращает result
65 Записывает в result.intersect значение true
66 Возвращает result
```

<a id="sym-643258"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3AlignedBox3.h, строка 71 · function

```
FIQuery<Real,AlignedBox3<Real>,AlignedBox3<Real>>::Result gte::FIQuery::operator ()(AlignedBox3<Real> const & box0,AlignedBox3<Real> const & box1)
```

AST · строки 71–106

```
74 Объявляет — Result result;
75 Цикл — for (int i = 0; i < 3; i++)
77   Если (box0.max[i] < box1.min[i] || box0.min[i] > box1.max[i])
79     Записывает в result.intersect значение false
80     Возвращает result
84 Цикл — for (int i = 0; i < 3; i++)
86   Если (box0.max[i] <= box1.max[i])
88     Записывает в result.box.max[i] значение box0.max[i]
90   Иначе
92     Записывает в result.box.max[i] значение box1.max[i]
95   Если (box0.min[i] <= box1.min[i])
97     Записывает в result.box.min[i] значение box1.min[i]
99   Иначе
101     Записывает в result.box.min[i] значение box0.min[i]
104 Записывает в result.intersect значение true
105 Возвращает result
```

<a id="sym-643259"></a>

## gte::TIQuery::TIQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 40 · function

```
gte::TIQuery::TIQuery()
```

AST · строки 40–162

```
41 Инициализирует — : mNumCandidateEdges(0)
46 Записывает в mEdges[ 0] значение { 0, 1 }
47 Записывает в mEdges[ 1] значение { 1, 3 }
48 Записывает в mEdges[ 2] значение { 2, 3 }
49 Записывает в mEdges[ 3] значение { 0, 2 }
50 Записывает в mEdges[ 4] значение { 4, 5 }
51 Записывает в mEdges[ 5] значение { 5, 7 }
52 Записывает в mEdges[ 6] значение { 6, 7 }
53 Записывает в mEdges[ 7] значение { 4, 6 }
54 Записывает в mEdges[ 8] значение { 0, 4 }
55 Записывает в mEdges[ 9] значение { 1, 5 }
56 Записывает в mEdges[10] значение { 3, 7 }
57 Записывает в mEdges[11] значение { 2, 6 }
66 Записывает в mFaces[0] значение { { 0, 4, 6, 2 }, { 8, 7, 11, 3 } }
67 Записывает в mFaces[1] значение { { 1, 3, 7, 5 }, { 1, 10, 5, 9 } }
68 Записывает в mFaces[2] значение { { 0, 1, 5, 4 }, { 0, 9, 4, 8 } }
69 Записывает в mFaces[3] значение { { 2, 6, 7, 3 }, { 11, 6, 10, 2 } }
70 Записывает в mFaces[4] значение { { 0, 2, 3, 1 }, { 3, 2, 1, 0 } }
71 Записывает в mFaces[5] значение { { 4, 5, 7, 6 }, { 4, 5, 6, 7 } }
74 Объявляет — std::array<size_t, 2> ezero = {{ 0, 0 }};
75 Вызывает mCandidateEdges.fill(ezero)
76 Цикл — for (size_t r = 0; r < MAX_VERTICES; ++r)
78   Вызывает mAdjacencyMatrix[r].fill(0)
81 Записывает в mConfiguration[ 0] значение &TIQuery::NNNN_0
82 Записывает в mConfiguration[ 1] значение &TIQuery::NNNZ_1
83 Записывает в mConfiguration[ 2] значение &TIQuery::NNNP_2
84 Записывает в mConfiguration[ 3] значение &TIQuery::NNZN_3
85 Записывает в mConfiguration[ 4] значение &TIQuery::NNZZ_4
86 Записывает в mConfiguration[ 5] значение &TIQuery::NNZP_5
87 Записывает в mConfiguration[ 6] значение &TIQuery::NNPN_6
88 Записывает в mConfiguration[ 7] значение &TIQuery::NNPZ_7
89 Записывает в mConfiguration[ 8] значение &TIQuery::NNPP_8
90 Записывает в mConfiguration[ 9] значение &TIQuery::NZNN_9
91 Записывает в mConfiguration[10] значение &TIQuery::NZNZ_10
92 Записывает в mConfiguration[11] значение &TIQuery::NZNP_11
93 Записывает в mConfiguration[12] значение &TIQuery::NZZN_12
94 Записывает в mConfiguration[13] значение &TIQuery::NZZZ_13
95 Записывает в mConfiguration[14] значение &TIQuery::NZZP_14
96 Записывает в mConfiguration[15] значение &TIQuery::NZPN_15
97 Записывает в mConfiguration[16] значение &TIQuery::NZPZ_16
98 Записывает в mConfiguration[17] значение &TIQuery::NZPP_17
99 Записывает в mConfiguration[18] значение &TIQuery::NPNN_18
100 Записывает в mConfiguration[19] значение &TIQuery::NPNZ_19
101 Записывает в mConfiguration[20] значение &TIQuery::NPNP_20
102 Записывает в mConfiguration[21] значение &TIQuery::NPZN_21
103 Записывает в mConfiguration[22] значение &TIQuery::NPZZ_22
104 Записывает в mConfiguration[23] значение &TIQuery::NPZP_23
105 Записывает в mConfiguration[24] значение &TIQuery::NPPN_24
106 Записывает в mConfiguration[25] значение &TIQuery::NPPZ_25
107 Записывает в mConfiguration[26] значение &TIQuery::NPPP_26
108 Записывает в mConfiguration[27] значение &TIQuery::ZNNN_27
109 Записывает в mConfiguration[28] значение &TIQuery::ZNNZ_28
110 Записывает в mConfiguration[29] значение &TIQuery::ZNNP_29
111 Записывает в mConfiguration[30] значение &TIQuery::ZNZN_30
112 Записывает в mConfiguration[31] значение &TIQuery::ZNZZ_31
113 Записывает в mConfiguration[32] значение &TIQuery::ZNZP_32
114 Записывает в mConfiguration[33] значение &TIQuery::ZNPN_33
115 Записывает в mConfiguration[34] значение &TIQuery::ZNPZ_34
116 Записывает в mConfiguration[35] значение &TIQuery::ZNPP_35
117 Записывает в mConfiguration[36] значение &TIQuery::ZZNN_36
118 Записывает в mConfiguration[37] значение &TIQuery::ZZNZ_37
119 Записывает в mConfiguration[38] значение &TIQuery::ZZNP_38
120 Записывает в mConfiguration[39] значение &TIQuery::ZZZN_39
121 Записывает в mConfiguration[40] значение &TIQuery::ZZZZ_40
122 Записывает в mConfiguration[41] значение &TIQuery::ZZZP_41
123 Записывает в mConfiguration[42] значение &TIQuery::ZZPN_42
124 Записывает в mConfiguration[43] значение &TIQuery::ZZPZ_43
125 Записывает в mConfiguration[44] значение &TIQuery::ZZPP_44
126 Записывает в mConfiguration[45] значение &TIQuery::ZPNN_45
127 Записывает в mConfiguration[46] значение &TIQuery::ZPNZ_46
128 Записывает в mConfiguration[47] значение &TIQuery::ZPNP_47
129 Записывает в mConfiguration[48] значение &TIQuery::ZPZN_48
130 Записывает в mConfiguration[49] значение &TIQuery::ZPZZ_49
131 Записывает в mConfiguration[50] значение &TIQuery::ZPZP_50
132 Записывает в mConfiguration[51] значение &TIQuery::ZPPN_51
133 Записывает в mConfiguration[52] значение &TIQuery::ZPPZ_52
134 Записывает в mConfiguration[53] значение &TIQuery::ZPPP_53
135 Записывает в mConfiguration[54] значение &TIQuery::PNNN_54
136 Записывает в mConfiguration[55] значение &TIQuery::PNNZ_55
137 Записывает в mConfiguration[56] значение &TIQuery::PNNP_56
138 Записывает в mConfiguration[57] значение &TIQuery::PNZN_57
139 Записывает в mConfiguration[58] значение &TIQuery::PNZZ_58
140 Записывает в mConfiguration[59] значение &TIQuery::PNZP_59
141 Записывает в mConfiguration[60] значение &TIQuery::PNPN_60
142 Записывает в mConfiguration[61] значение &TIQuery::PNPZ_61
143 Записывает в mConfiguration[62] значение &TIQuery::PNPP_62
144 Записывает в mConfiguration[63] значение &TIQuery::PZNN_63
145 Записывает в mConfiguration[64] значение &TIQuery::PZNZ_64
146 Записывает в mConfiguration[65] значение &TIQuery::PZNP_65
147 Записывает в mConfiguration[66] значение &TIQuery::PZZN_66
148 Записывает в mConfiguration[67] значение &TIQuery::PZZZ_67
149 Записывает в mConfiguration[68] значение &TIQuery::PZZP_68
150 Записывает в mConfiguration[69] значение &TIQuery::PZPN_69
151 Записывает в mConfiguration[70] значение &TIQuery::PZPZ_70
152 Записывает в mConfiguration[71] значение &TIQuery::PZPP_71
153 Записывает в mConfiguration[72] значение &TIQuery::PPNN_72
154 Записывает в mConfiguration[73] значение &TIQuery::PPNZ_73
155 Записывает в mConfiguration[74] значение &TIQuery::PPNP_74
156 Записывает в mConfiguration[75] значение &TIQuery::PPZN_75
157 Записывает в mConfiguration[76] значение &TIQuery::PPZZ_76
158 Записывает в mConfiguration[77] значение &TIQuery::PPZP_77
159 Записывает в mConfiguration[78] значение &TIQuery::PPPN_78
160 Записывает в mConfiguration[79] значение &TIQuery::PPPZ_79
161 Записывает в mConfiguration[80] значение &TIQuery::PPPP_80
```

<a id="sym-643260"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 164 · function

```
Result gte::TIQuery::operator ()(AlignedBox<3,Real> const & box,Cone<3,Real> const & cone)
```

AST · строки 164–216

```
166 Объявляет — Result result;
173 Объявляет — Real boxMinHeight(0), boxMaxHeight(0);
174 Вызывает ComputeBoxHeightInterval(box, cone, boxMinHeight, boxMaxHeight)
175 Если (boxMaxHeight <= cone.minHeight || boxMinHeight >= cone.maxHeight)
179   Записывает в result.intersect значение false
180   Возвращает result
185 Если (ConeAxisIntersectsBox(box, cone))
187   Записывает в result.intersect значение true
188   Возвращает result
196 Если (BoxFullyInConeSlab(box, boxMinHeight, boxMaxHeight, cone))
198   Записывает в result.intersect значение CandidatesHavePointInsideCone(cone)
199   Возвращает result
203 Вызывает ClearCandidates()
208 Вызывает ComputeCandidatesOnBoxEdges(cone)
212 Вызывает ComputeCandidatesOnBoxFaces()
214 Записывает в result.intersect значение CandidatesHavePointInsideCone(cone)
215 Возвращает result
```

<a id="sym-643261"></a>

## gte::TIQuery::ComputeBoxHeightInterval

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 293 · function

```
void gte::TIQuery::ComputeBoxHeightInterval(AlignedBox<3,Real> const & box,Cone<3,Real> const & cone,Real & boxMinHeight,Real & boxMaxHeight)
```

AST · строки 293–305

```
296 Объявляет — Vector<3, Real> C, e;
297 Вызывает box.GetCenteredForm(C, e)
298 Объявляет — Vector<3, Real> const& V = cone.ray.origin;
299 Объявляет — Vector<3, Real> const& U = cone.ray.direction;
300 Объявляет — Vector<3, Real> CmV = C - V;
301 Объявляет — Real DdCmV = Dot(U, CmV);
302 Объявляет — Real radius = e[0] * std::abs(U[0]) + e[1] * std::abs(U[1]) + e[2] * std::abs(U[2]);
303 Записывает в boxMinHeight значение DdCmV - radius
304 Записывает в boxMaxHeight значение DdCmV + radius
```

<a id="sym-643262"></a>

## gte::TIQuery::ConeAxisIntersectsBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 307 · function

```
bool gte::TIQuery::ConeAxisIntersectsBox(AlignedBox<3,Real> const & box,Cone<3,Real> const & cone)
```

AST · строки 307–332

```
309 Если (cone.maxHeight < std::numeric_limits<Real>::max())
311   Объявляет — Segment<3, Real> segment;
312   Записывает в segment.p[0] значение cone.ray.origin + cone.minHeight * cone.ray.direction
313   Записывает в segment.p[1] значение cone.ray.origin + cone.maxHeight * cone.ray.direction
314   Объявляет — auto sbResult = TIQuery<Real, Segment<3, Real>, AlignedBox<3, Real>>()(segment, box);
315   Если (sbResult.intersect)
317     Возвращает true
320 Иначе
322   Объявляет — Ray<3, Real> ray;
323   Записывает в ray.origin значение cone.ray.origin + cone.minHeight * cone.ray.direction
324   Записывает в ray.direction значение cone.ray.direction
325   Объявляет — auto rbResult = TIQuery<Real, Ray<3, Real>, AlignedBox<3, Real>>()(ray, box);
326   Если (rbResult.intersect)
328     Возвращает true
331 Возвращает false
```

<a id="sym-643263"></a>

## gte::TIQuery::BoxFullyInConeSlab

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 334 · function

```
bool gte::TIQuery::BoxFullyInConeSlab(AlignedBox<3,Real> const & box,Real boxMinHeight,Real boxMaxHeight,Cone<3,Real> const & cone)
```

AST · строки 334–358

```
337 Записывает в mVertices[0] значение { box.min[0], box.min[1], box.min[2] }
338 Записывает в mVertices[1] значение { box.max[0], box.min[1], box.min[2] }
339 Записывает в mVertices[2] значение { box.min[0], box.max[1], box.min[2] }
340 Записывает в mVertices[3] значение { box.max[0], box.max[1], box.min[2] }
341 Записывает в mVertices[4] значение { box.min[0], box.min[1], box.max[2] }
342 Записывает в mVertices[5] значение { box.max[0], box.min[1], box.max[2] }
343 Записывает в mVertices[6] значение { box.min[0], box.max[1], box.max[2] }
344 Записывает в mVertices[7] значение { box.max[0], box.max[1], box.max[2] }
345 Цикл — for (int i = 0; i < NUM_BOX_VERTICES; ++i)
347   Обновляет mVertices[i] операцией -= с cone.ray.origin
350 Если (cone.minHeight <= boxMinHeight && boxMaxHeight <= cone.maxHeight)
353   Вызывает std::copy(mEdges.begin(), mEdges.end(), mCandidateEdges.begin())
354   Записывает в mNumCandidateEdges значение 12
355   Возвращает true
357 Возвращает false
```

<a id="sym-643264"></a>

## gte::TIQuery::HasPointInsideCone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 360 · function

```
bool gte::TIQuery::HasPointInsideCone(Vector<3,Real> const & P0,Vector<3,Real> const & P1,Cone<3,Real> const & cone)
```

AST · строки 360–412

```
372 Объявляет — Vector<3, Real> const& U = cone.ray.direction;
375 Объявляет — Real g = Dot(U, P0) - cone.cosAngle * Length(P0);
376 Если (g > (Real)0)
379   Возвращает true
382 Записывает в g значение Dot(U, P1) - cone.cosAngle * Length(P1)
383 Если (g > (Real)0)
386   Возвращает true
390 Объявляет — Vector<3, Real> E = P1 - P0;
391 Объявляет — Vector<3, Real> crossP0U = Cross(P0, U);
392 Объявляет — Vector<3, Real> crossP0E = Cross(P0, E);
393 Объявляет — Real dphi0 = Dot(crossP0E, crossP0U);
394 Если (dphi0 > (Real)0)
396   Объявляет — Vector3<Real> crossP1U = Cross(P1, U);
397   Объявляет — Real dphi1 = Dot(crossP0E, crossP1U);
398   Если (dphi1 < (Real)0)
400     Объявляет — Real t = dphi0 / (dphi0 - dphi1);
401     Объявляет — Vector<3, Real> PMax = P0 + t * E;
402     Записывает в g значение Dot(U, PMax) - cone.cosAngle * Length(PMax)
403     Если (g > (Real)0)
406       Возвращает true
411 Возвращает false
```

<a id="sym-643265"></a>

## gte::TIQuery::CandidatesHavePointInsideCone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 414 · function

```
bool gte::TIQuery::CandidatesHavePointInsideCone(Cone<3,Real> const & cone) const
```

AST · строки 414–427

```
416 Цикл — for (size_t i = 0; i < mNumCandidateEdges; ++i)
418   Объявляет — auto const& edge = mCandidateEdges[i];
419   Объявляет — Vector<3, Real> const& P0 = mVertices[edge[0]];
420   Объявляет — Vector<3, Real> const& P1 = mVertices[edge[1]];
421   Если (HasPointInsideCone(P0, P1, cone))
423     Возвращает true
426 Возвращает false
```

<a id="sym-643266"></a>

## gte::TIQuery::ComputeCandidatesOnBoxEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 429 · function

```
void gte::TIQuery::ComputeCandidatesOnBoxEdges(Cone<3,Real> const & cone)
```

AST · строки 429–507

```
431 Цикл — for (size_t i = 0; i < NUM_BOX_VERTICES; ++i)
433   Объявляет — Real h = Dot(cone.ray.direction, mVertices[i]);
434   Записывает в mProjectionMin[i] значение cone.minHeight - h
435   Записывает в mProjectionMax[i] значение h - cone.maxHeight
438 Объявляет — size_t v0 = VERTEX_MIN_BASE, v1 = VERTEX_MAX_BASE;
439 Цикл — for (size_t i = 0; i < NUM_BOX_EDGES; ++i, ++v0, ++v1)
441   Объявляет — auto const& edge = mEdges[i];
449   Объявляет — Real p0Min = mProjectionMin[edge[0]];
450   Объявляет — Real p1Min = mProjectionMin[edge[1]];
451   Объявляет — bool clipMin = (p0Min < (Real)0 && p1Min > (Real)0) || (p0Min > (Real)0 && p1Min < (Real)0);
452   Если (clipMin)
454     Записывает в mVertices[v0] значение (p1Min * mVertices[edge[0]] - p0Min * mVertices[edge[1]]) / (p1Min - p0Min)
458   Объявляет — Real p0Max = mProjectionMax[edge[0]];
459   Объявляет — Real p1Max = mProjectionMax[edge[1]];
460   Объявляет — bool clipMax = (p0Max < (Real)0 && p1Max > (Real)0) || (p0Max > (Real)0 && p1Max < (Real)0);
461   Если (clipMax)
463     Записывает в mVertices[v1] значение (p1Max * mVertices[edge[0]] - p0Max * mVertices[edge[1]]) / (p1Max - p0Max)
467   Если (clipMin)
469     Если (clipMax)
471       Вызывает InsertEdge(v0, v1)
473     Иначе
475       Если (p0Min < (Real)0)
477         Вызывает InsertEdge(edge[0], v0)
479       Иначе
481         Вызывает InsertEdge(edge[1], v0)
485   Иначе
485     Если (clipMax)
487       Если (p0Max < (Real)0)
489         Вызывает InsertEdge(edge[0], v1)
491       Иначе
493         Вызывает InsertEdge(edge[1], v1)
496     Иначе
501       Если (p0Min <= (Real)0 && p1Min <= (Real)0 && p0Max <= (Real)0 && p1Max <= (Real)0)
503         Вызывает InsertEdge(edge[0], edge[1])
```

<a id="sym-643267"></a>

## gte::TIQuery::ComputeCandidatesOnBoxFaces

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 509 · function

```
void gte::TIQuery::ComputeCandidatesOnBoxFaces()
```

AST с фрагментами · строки 509–541

```
511 Объявляет — Real p0, p1, p2, p3;
512 Объявляет — size_t b0, b1, b2, b3, index;
513 Цикл — for (size_t i = 0; i < NUM_BOX_FACES; ++i)
515   Объявляет — auto const& face = mFaces[i];
518   Записывает в p0 значение mProjectionMin[face.v[0]]
519   Записывает в p1 значение mProjectionMin[face.v[1]]
520   Записывает в p2 значение mProjectionMin[face.v[2]]
521   Записывает в p3 значение mProjectionMin[face.v[3]]
522   Записывает в b0 значение (p0 < (Real)0 ? 0 : (p0 > (Real)0 ? 2 : 1))
523   Записывает в b1 значение (p1 < (Real)0 ? 0 : (p1 > (Real)0 ? 2 : 1))
524   Записывает в b2 значение (p2 < (Real)0 ? 0 : (p2 > (Real)0 ? 2 : 1))
525   Записывает в b3 значение (p3 < (Real)0 ? 0 : (p3 > (Real)0 ? 2 : 1))
526   Записывает в index значение b3 + 3 * (b2 + 3 * (b1 + 3 * b0))
527   Вызывает (this->*mConfiguration[index])(VERTEX_MIN_BASE, face)
530   Записывает в p0 значение mProjectionMax[face.v[0]]
531   Записывает в p1 значение mProjectionMax[face.v[1]]
532   Записывает в p2 значение mProjectionMax[face.v[2]]
533   Записывает в p3 значение mProjectionMax[face.v[3]]
534   Записывает в b0 значение (p0 < (Real)0 ? 0 : (p0 > (Real)0 ? 2 : 1))
535   Записывает в b1 значение (p1 < (Real)0 ? 0 : (p1 > (Real)0 ? 2 : 1))
536   Записывает в b2 значение (p2 < (Real)0 ? 0 : (p2 > (Real)0 ? 2 : 1))
537   Записывает в b3 значение (p3 < (Real)0 ? 0 : (p3 > (Real)0 ? 2 : 1))
538   Записывает в index значение b3 + 3 * (b2 + 3 * (b1 + 3 * b0))
539   Вызывает (this->*mConfiguration[index])(VERTEX_MAX_BASE, face)
```

<a id="sym-643268"></a>

## gte::TIQuery::ClearCandidates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 543 · function

```
void gte::TIQuery::ClearCandidates()
```

AST · строки 543–552

```
545 Цикл — for (size_t i = 0; i < mNumCandidateEdges; ++i)
547   Объявляет — auto const& edge = mCandidateEdges[i];
548   Записывает в mAdjacencyMatrix[edge[0]][edge[1]] значение 0
549   Записывает в mAdjacencyMatrix[edge[1]][edge[0]] значение 0
551 Записывает в mNumCandidateEdges значение 0
```

<a id="sym-643269"></a>

## gte::TIQuery::InsertEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 554 · function

```
void gte::TIQuery::InsertEdge(size_t v0,size_t v1)
```

AST · строки 554–563

```
556 Если (mAdjacencyMatrix[v0][v1] == 0)
558   Записывает в mAdjacencyMatrix[v0][v1] значение 1
559   Записывает в mAdjacencyMatrix[v1][v0] значение 1
560   Записывает в mCandidateEdges[mNumCandidateEdges] значение { v0, v1 }
561   Операция — ++mNumCandidateEdges
```

<a id="sym-643270"></a>

## gte::TIQuery::NNNN_0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 570 · function

```
void gte::TIQuery::NNNN_0(size_t,Face const &)
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-643271"></a>

## gte::TIQuery::NNNZ_1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 574 · function

```
void gte::TIQuery::NNNZ_1(size_t,Face const &)
```

AST · строки 574–576

```
575 Пустое тело функции.
```

<a id="sym-643272"></a>

## gte::TIQuery::NNNP_2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 578 · function

```
void gte::TIQuery::NNNP_2(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], base + face.e[3]. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает InsertEdge(base + face.e[2], base + face.e[3])
```

<a id="sym-643273"></a>

## gte::TIQuery::NNZN_3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 583 · function

```
void gte::TIQuery::NNZN_3(size_t,Face const &)
```

AST · строки 583–585

```
584 Пустое тело функции.
```

<a id="sym-643274"></a>

## gte::TIQuery::NNZZ_4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 587 · function

```
void gte::TIQuery::NNZZ_4(size_t,Face const &)
```

AST · строки 587–589

```
588 Пустое тело функции.
```

<a id="sym-643275"></a>

## gte::TIQuery::NNZP_5

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 591 · function

```
void gte::TIQuery::NNZP_5(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[2], base + face.e[3]. Сам вызов записан как отдельная инструкция.

AST · строки 591–594

```
593 Вызывает InsertEdge(face.v[2], base + face.e[3])
```

<a id="sym-643276"></a>

## gte::TIQuery::NNPN_6

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 596 · function

```
void gte::TIQuery::NNPN_6(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[1], base + face.e[2]. Сам вызов записан как отдельная инструкция.

AST · строки 596–599

```
598 Вызывает InsertEdge(base + face.e[1], base + face.e[2])
```

<a id="sym-643277"></a>

## gte::TIQuery::NNPZ_7

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 601 · function

```
void gte::TIQuery::NNPZ_7(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[1], face.v[3]. Сам вызов записан как отдельная инструкция.

AST · строки 601–604

```
603 Вызывает InsertEdge(base + face.e[1], face.v[3])
```

<a id="sym-643278"></a>

## gte::TIQuery::NNPP_8

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 606 · function

```
void gte::TIQuery::NNPP_8(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[1], base + face.e[3]. Сам вызов записан как отдельная инструкция.

AST · строки 606–609

```
608 Вызывает InsertEdge(base + face.e[1], base + face.e[3])
```

<a id="sym-643279"></a>

## gte::TIQuery::NZNN_9

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 611 · function

```
void gte::TIQuery::NZNN_9(size_t,Face const &)
```

AST · строки 611–613

```
612 Пустое тело функции.
```

<a id="sym-643280"></a>

## gte::TIQuery::NZNZ_10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 615 · function

```
void gte::TIQuery::NZNZ_10(size_t,Face const &)
```

AST · строки 615–617

```
616 Пустое тело функции.
```

<a id="sym-643281"></a>

## gte::TIQuery::NZNP_11

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 619 · function

```
void gte::TIQuery::NZNP_11(size_t base,Face const & face)
```

AST · строки 619–623

```
621 Вызывает InsertEdge(base + face.e[2], face.v[3])
622 Вызывает InsertEdge(base + face.e[3], face.v[3])
```

<a id="sym-643282"></a>

## gte::TIQuery::NZZN_12

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 625 · function

```
void gte::TIQuery::NZZN_12(size_t,Face const &)
```

AST · строки 625–627

```
626 Пустое тело функции.
```

<a id="sym-643283"></a>

## gte::TIQuery::NZZZ_13

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 629 · function

```
void gte::TIQuery::NZZZ_13(size_t,Face const &)
```

AST · строки 629–631

```
630 Пустое тело функции.
```

<a id="sym-643284"></a>

## gte::TIQuery::NZZP_14

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 633 · function

```
void gte::TIQuery::NZZP_14(size_t base,Face const & face)
```

AST · строки 633–637

```
635 Вызывает InsertEdge(face.v[2], face.v[3])
636 Вызывает InsertEdge(base + face.e[3], face.v[3])
```

<a id="sym-643285"></a>

## gte::TIQuery::NZPN_15

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 639 · function

```
void gte::TIQuery::NZPN_15(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], face.v[1]. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает InsertEdge(base + face.e[2], face.v[1])
```

<a id="sym-643286"></a>

## gte::TIQuery::NZPZ_16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 644 · function

```
void gte::TIQuery::NZPZ_16(size_t,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[1], face.v[3]. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает InsertEdge(face.v[1], face.v[3])
```

<a id="sym-643287"></a>

## gte::TIQuery::NZPP_17

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 649 · function

```
void gte::TIQuery::NZPP_17(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[3], face.v[1]. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает InsertEdge(base + face.e[3], face.v[1])
```

<a id="sym-643288"></a>

## gte::TIQuery::NPNN_18

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 654 · function

```
void gte::TIQuery::NPNN_18(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[0], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 654–657

```
656 Вызывает InsertEdge(base + face.e[0], base + face.e[1])
```

<a id="sym-643289"></a>

## gte::TIQuery::NPNZ_19

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 659 · function

```
void gte::TIQuery::NPNZ_19(size_t base,Face const & face)
```

AST · строки 659–663

```
661 Вызывает InsertEdge(base + face.e[0], face.v[1])
662 Вызывает InsertEdge(base + face.e[1], face.v[1])
```

<a id="sym-643290"></a>

## gte::TIQuery::NPNP_20

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 665 · function

```
void gte::TIQuery::NPNP_20(size_t base,Face const & face)
```

AST · строки 665–671

```
667 Вызывает InsertEdge(base + face.e[0], face.v[1])
668 Вызывает InsertEdge(base + face.e[1], face.v[1])
669 Вызывает InsertEdge(base + face.e[2], face.v[3])
670 Вызывает InsertEdge(base + face.e[3], face.v[3])
```

<a id="sym-643291"></a>

## gte::TIQuery::NPZN_21

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 673 · function

```
void gte::TIQuery::NPZN_21(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[0], face.v[2]. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает InsertEdge(base + face.e[0], face.v[2])
```

<a id="sym-643292"></a>

## gte::TIQuery::NPZZ_22

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 678 · function

```
void gte::TIQuery::NPZZ_22(size_t base,Face const & face)
```

AST · строки 678–682

```
680 Вызывает InsertEdge(base + face.e[0], face.v[1])
681 Вызывает InsertEdge(face.v[1], face.v[2])
```

<a id="sym-643293"></a>

## gte::TIQuery::NPZP_23

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 684 · function

```
void gte::TIQuery::NPZP_23(size_t base,Face const & face)
```

AST · строки 684–690

```
686 Вызывает InsertEdge(base + face.e[0], face.v[1])
687 Вызывает InsertEdge(face.v[1], face.v[2])
688 Вызывает InsertEdge(base + face.e[3], face.v[2])
689 Вызывает InsertEdge(face.v[2], face.v[3])
```

<a id="sym-643294"></a>

## gte::TIQuery::NPPN_24

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 692 · function

```
void gte::TIQuery::NPPN_24(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[0], base + face.e[2]. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает InsertEdge(base + face.e[0], base + face.e[2])
```

<a id="sym-643295"></a>

## gte::TIQuery::NPPZ_25

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 697 · function

```
void gte::TIQuery::NPPZ_25(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[0], face.v[3]. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает InsertEdge(base + face.e[0], face.v[3])
```

<a id="sym-643296"></a>

## gte::TIQuery::NPPP_26

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 702 · function

```
void gte::TIQuery::NPPP_26(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[0], base + face.e[3]. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает InsertEdge(base + face.e[0], base + face.e[3])
```

<a id="sym-643297"></a>

## gte::TIQuery::ZNNN_27

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 707 · function

```
void gte::TIQuery::ZNNN_27(size_t,Face const &)
```

AST · строки 707–709

```
708 Пустое тело функции.
```

<a id="sym-643298"></a>

## gte::TIQuery::ZNNZ_28

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 711 · function

```
void gte::TIQuery::ZNNZ_28(size_t,Face const &)
```

AST · строки 711–713

```
712 Пустое тело функции.
```

<a id="sym-643299"></a>

## gte::TIQuery::ZNNP_29

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 715 · function

```
void gte::TIQuery::ZNNP_29(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], face.v[0]. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает InsertEdge(base + face.e[2], face.v[0])
```

<a id="sym-643300"></a>

## gte::TIQuery::ZNZN_30

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 720 · function

```
void gte::TIQuery::ZNZN_30(size_t,Face const &)
```

AST · строки 720–722

```
721 Пустое тело функции.
```

<a id="sym-643301"></a>

## gte::TIQuery::ZNZZ_31

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 724 · function

```
void gte::TIQuery::ZNZZ_31(size_t,Face const &)
```

AST · строки 724–726

```
725 Пустое тело функции.
```

<a id="sym-643302"></a>

## gte::TIQuery::ZNZP_32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 728 · function

```
void gte::TIQuery::ZNZP_32(size_t,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[0], face.v[2]. Сам вызов записан как отдельная инструкция.

AST · строки 728–731

```
730 Вызывает InsertEdge(face.v[0], face.v[2])
```

<a id="sym-643303"></a>

## gte::TIQuery::ZNPN_33

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 733 · function

```
void gte::TIQuery::ZNPN_33(size_t base,Face const & face)
```

AST · строки 733–737

```
735 Вызывает InsertEdge(base + face.e[1], face.v[2])
736 Вызывает InsertEdge(base + face.e[2], face.v[2])
```

<a id="sym-643304"></a>

## gte::TIQuery::ZNPZ_34

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 739 · function

```
void gte::TIQuery::ZNPZ_34(size_t base,Face const & face)
```

AST · строки 739–743

```
741 Вызывает InsertEdge(base + face.e[1], face.v[2])
742 Вызывает InsertEdge(face.v[2], face.v[3])
```

<a id="sym-643305"></a>

## gte::TIQuery::ZNPP_35

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 745 · function

```
void gte::TIQuery::ZNPP_35(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[0], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 745–748

```
747 Вызывает InsertEdge(face.v[0], base + face.e[1])
```

<a id="sym-643306"></a>

## gte::TIQuery::ZZNN_36

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 750 · function

```
void gte::TIQuery::ZZNN_36(size_t,Face const &)
```

AST · строки 750–752

```
751 Пустое тело функции.
```

<a id="sym-643307"></a>

## gte::TIQuery::ZZNZ_37

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 754 · function

```
void gte::TIQuery::ZZNZ_37(size_t,Face const &)
```

AST · строки 754–756

```
755 Пустое тело функции.
```

<a id="sym-643308"></a>

## gte::TIQuery::ZZNP_38

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 758 · function

```
void gte::TIQuery::ZZNP_38(size_t base,Face const & face)
```

AST · строки 758–762

```
760 Вызывает InsertEdge(face.v[0], face.v[3])
761 Вызывает InsertEdge(face.v[3], base + face.e[2])
```

<a id="sym-643309"></a>

## gte::TIQuery::ZZZN_39

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 764 · function

```
void gte::TIQuery::ZZZN_39(size_t,Face const &)
```

AST · строки 764–766

```
765 Пустое тело функции.
```

<a id="sym-643310"></a>

## gte::TIQuery::ZZZZ_40

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 768 · function

```
void gte::TIQuery::ZZZZ_40(size_t,Face const &)
```

AST · строки 768–770

```
769 Пустое тело функции.
```

<a id="sym-643311"></a>

## gte::TIQuery::ZZZP_41

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 772 · function

```
void gte::TIQuery::ZZZP_41(size_t,Face const & face)
```

AST · строки 772–776

```
774 Вызывает InsertEdge(face.v[0], face.v[3])
775 Вызывает InsertEdge(face.v[3], face.v[2])
```

<a id="sym-643312"></a>

## gte::TIQuery::ZZPN_42

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 778 · function

```
void gte::TIQuery::ZZPN_42(size_t base,Face const & face)
```

AST · строки 778–782

```
780 Вызывает InsertEdge(face.v[1], face.v[2])
781 Вызывает InsertEdge(face.v[2], base + face.e[2])
```

<a id="sym-643313"></a>

## gte::TIQuery::ZZPZ_43

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 784 · function

```
void gte::TIQuery::ZZPZ_43(size_t,Face const & face)
```

AST · строки 784–788

```
786 Вызывает InsertEdge(face.v[1], face.v[2])
787 Вызывает InsertEdge(face.v[2], face.v[3])
```

<a id="sym-643314"></a>

## gte::TIQuery::ZZPP_44

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 790 · function

```
void gte::TIQuery::ZZPP_44(size_t,Face const &)
```

AST · строки 790–792

```
791 Пустое тело функции.
```

<a id="sym-643315"></a>

## gte::TIQuery::ZPNN_45

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 794 · function

```
void gte::TIQuery::ZPNN_45(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[0], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает InsertEdge(face.v[0], base + face.e[1])
```

<a id="sym-643316"></a>

## gte::TIQuery::ZPNZ_46

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 799 · function

```
void gte::TIQuery::ZPNZ_46(size_t base,Face const & face)
```

AST · строки 799–803

```
801 Вызывает InsertEdge(face.v[0], face.v[1])
802 Вызывает InsertEdge(face.v[1], base + face.e[1])
```

<a id="sym-643317"></a>

## gte::TIQuery::ZPNP_47

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 805 · function

```
void gte::TIQuery::ZPNP_47(size_t base,Face const & face)
```

AST · строки 805–811

```
807 Вызывает InsertEdge(face.v[0], face.v[1])
808 Вызывает InsertEdge(face.v[1], base + face.e[1])
809 Вызывает InsertEdge(base + face.e[2], face.v[3])
810 Вызывает InsertEdge(face.v[3], face.v[0])
```

<a id="sym-643318"></a>

## gte::TIQuery::ZPZN_48

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 813 · function

```
void gte::TIQuery::ZPZN_48(size_t,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[0], face.v[2]. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает InsertEdge(face.v[0], face.v[2])
```

<a id="sym-643319"></a>

## gte::TIQuery::ZPZZ_49

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 818 · function

```
void gte::TIQuery::ZPZZ_49(size_t,Face const & face)
```

AST · строки 818–822

```
820 Вызывает InsertEdge(face.v[0], face.v[1])
821 Вызывает InsertEdge(face.v[1], face.v[2])
```

<a id="sym-643320"></a>

## gte::TIQuery::ZPZP_50

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 824 · function

```
void gte::TIQuery::ZPZP_50(size_t,Face const &)
```

AST · строки 824–826

```
825 Пустое тело функции.
```

<a id="sym-643321"></a>

## gte::TIQuery::ZPPN_51

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 828 · function

```
void gte::TIQuery::ZPPN_51(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[0], base + face.e[2]. Сам вызов записан как отдельная инструкция.

AST · строки 828–831

```
830 Вызывает InsertEdge(face.v[0], base + face.e[2])
```

<a id="sym-643322"></a>

## gte::TIQuery::ZPPZ_52

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 833 · function

```
void gte::TIQuery::ZPPZ_52(size_t,Face const &)
```

AST · строки 833–835

```
834 Пустое тело функции.
```

<a id="sym-643323"></a>

## gte::TIQuery::ZPPP_53

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 837 · function

```
void gte::TIQuery::ZPPP_53(size_t,Face const &)
```

AST · строки 837–839

```
838 Пустое тело функции.
```

<a id="sym-643324"></a>

## gte::TIQuery::PNNN_54

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 841 · function

```
void gte::TIQuery::PNNN_54(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[3], base + face.e[0]. Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает InsertEdge(base + face.e[3], base + face.e[0])
```

<a id="sym-643325"></a>

## gte::TIQuery::PNNZ_55

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 846 · function

```
void gte::TIQuery::PNNZ_55(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[3], base + face.e[0]. Сам вызов записан как отдельная инструкция.

AST · строки 846–849

```
848 Вызывает InsertEdge(face.v[3], base + face.e[0])
```

<a id="sym-643326"></a>

## gte::TIQuery::PNNP_56

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 851 · function

```
void gte::TIQuery::PNNP_56(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], base + face.e[0]. Сам вызов записан как отдельная инструкция.

AST · строки 851–854

```
853 Вызывает InsertEdge(base + face.e[2], base + face.e[0])
```

<a id="sym-643327"></a>

## gte::TIQuery::PNZN_57

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 856 · function

```
void gte::TIQuery::PNZN_57(size_t base,Face const & face)
```

AST · строки 856–860

```
858 Вызывает InsertEdge(base + face.e[3], face.v[0])
859 Вызывает InsertEdge(face.v[0], base + face.e[0])
```

<a id="sym-643328"></a>

## gte::TIQuery::PNZZ_58

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 862 · function

```
void gte::TIQuery::PNZZ_58(size_t base,Face const & face)
```

AST · строки 862–866

```
864 Вызывает InsertEdge(face.v[3], face.v[0])
865 Вызывает InsertEdge(face.v[0], base + face.e[0])
```

<a id="sym-643329"></a>

## gte::TIQuery::PNZP_59

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 868 · function

```
void gte::TIQuery::PNZP_59(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[2], base + face.e[0]. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает InsertEdge(face.v[2], base + face.e[0])
```

<a id="sym-643330"></a>

## gte::TIQuery::PNPN_60

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 873 · function

```
void gte::TIQuery::PNPN_60(size_t base,Face const & face)
```

AST · строки 873–879

```
875 Вызывает InsertEdge(base + face.e[3], face.v[0])
876 Вызывает InsertEdge(face.v[0], base + face.e[0])
877 Вызывает InsertEdge(base + face.e[1], face.v[2])
878 Вызывает InsertEdge(face.v[2], base + face.e[2])
```

<a id="sym-643331"></a>

## gte::TIQuery::PNPZ_61

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 881 · function

```
void gte::TIQuery::PNPZ_61(size_t base,Face const & face)
```

AST · строки 881–887

```
883 Вызывает InsertEdge(face.v[3], face.v[0])
884 Вызывает InsertEdge(face.v[0], base + face.e[0])
885 Вызывает InsertEdge(base + face.e[1], face.v[2])
886 Вызывает InsertEdge(face.v[2], face.v[3])
```

<a id="sym-643332"></a>

## gte::TIQuery::PNPP_62

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 889 · function

```
void gte::TIQuery::PNPP_62(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[0], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 889–892

```
891 Вызывает InsertEdge(base + face.e[0], base + face.e[1])
```

<a id="sym-643333"></a>

## gte::TIQuery::PZNN_63

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 894 · function

```
void gte::TIQuery::PZNN_63(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[3], face.v[1]. Сам вызов записан как отдельная инструкция.

AST · строки 894–897

```
896 Вызывает InsertEdge(base + face.e[3], face.v[1])
```

<a id="sym-643334"></a>

## gte::TIQuery::PZNZ_64

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 899 · function

```
void gte::TIQuery::PZNZ_64(size_t,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[3], face.v[1]. Сам вызов записан как отдельная инструкция.

AST · строки 899–902

```
901 Вызывает InsertEdge(face.v[3], face.v[1])
```

<a id="sym-643335"></a>

## gte::TIQuery::PZNP_65

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 904 · function

```
void gte::TIQuery::PZNP_65(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], face.v[1]. Сам вызов записан как отдельная инструкция.

AST · строки 904–907

```
906 Вызывает InsertEdge(base + face.e[2], face.v[1])
```

<a id="sym-643336"></a>

## gte::TIQuery::PZZN_66

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 909 · function

```
void gte::TIQuery::PZZN_66(size_t base,Face const & face)
```

AST · строки 909–913

```
911 Вызывает InsertEdge(base + face.e[3], face.v[0])
912 Вызывает InsertEdge(face.v[0], face.v[1])
```

<a id="sym-643337"></a>

## gte::TIQuery::PZZZ_67

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 915 · function

```
void gte::TIQuery::PZZZ_67(size_t,Face const &)
```

AST · строки 915–917

```
916 Пустое тело функции.
```

<a id="sym-643338"></a>

## gte::TIQuery::PZZP_68

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 919 · function

```
void gte::TIQuery::PZZP_68(size_t,Face const &)
```

AST · строки 919–921

```
920 Пустое тело функции.
```

<a id="sym-643339"></a>

## gte::TIQuery::PZPN_69

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 923 · function

```
void gte::TIQuery::PZPN_69(size_t base,Face const & face)
```

AST · строки 923–929

```
925 Вызывает InsertEdge(base + face.e[3], face.v[0])
926 Вызывает InsertEdge(face.v[0], face.v[1])
927 Вызывает InsertEdge(face.v[1], face.v[2])
928 Вызывает InsertEdge(face.v[2], base + face.e[2])
```

<a id="sym-643340"></a>

## gte::TIQuery::PZPZ_70

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 931 · function

```
void gte::TIQuery::PZPZ_70(size_t,Face const &)
```

AST · строки 931–933

```
932 Пустое тело функции.
```

<a id="sym-643341"></a>

## gte::TIQuery::PZPP_71

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 935 · function

```
void gte::TIQuery::PZPP_71(size_t,Face const &)
```

AST · строки 935–937

```
936 Пустое тело функции.
```

<a id="sym-643342"></a>

## gte::TIQuery::PPNN_72

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 939 · function

```
void gte::TIQuery::PPNN_72(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[3], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 939–942

```
941 Вызывает InsertEdge(base + face.e[3], base + face.e[1])
```

<a id="sym-643343"></a>

## gte::TIQuery::PPNZ_73

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 944 · function

```
void gte::TIQuery::PPNZ_73(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами face.v[3], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 944–947

```
946 Вызывает InsertEdge(face.v[3], base + face.e[1])
```

<a id="sym-643344"></a>

## gte::TIQuery::PPNP_74

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 949 · function

```
void gte::TIQuery::PPNP_74(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], base + face.e[1]. Сам вызов записан как отдельная инструкция.

AST · строки 949–952

```
951 Вызывает InsertEdge(base + face.e[2], base + face.e[1])
```

<a id="sym-643345"></a>

## gte::TIQuery::PPZN_75

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 954 · function

```
void gte::TIQuery::PPZN_75(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[2], face.v[2]. Сам вызов записан как отдельная инструкция.

AST · строки 954–957

```
956 Вызывает InsertEdge(base + face.e[2], face.v[2])
```

<a id="sym-643346"></a>

## gte::TIQuery::PPZZ_76

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 959 · function

```
void gte::TIQuery::PPZZ_76(size_t,Face const &)
```

AST · строки 959–961

```
960 Пустое тело функции.
```

<a id="sym-643347"></a>

## gte::TIQuery::PPZP_77

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 963 · function

```
void gte::TIQuery::PPZP_77(size_t,Face const &)
```

AST · строки 963–965

```
964 Пустое тело функции.
```

<a id="sym-643348"></a>

## gte::TIQuery::PPPN_78

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 967 · function

```
void gte::TIQuery::PPPN_78(size_t base,Face const & face)
```

Передаёт управление InsertEdge с аргументами base + face.e[3], base + face.e[2]. Сам вызов записан как отдельная инструкция.

AST · строки 967–970

```
969 Вызывает InsertEdge(base + face.e[3], base + face.e[2])
```

<a id="sym-643349"></a>

## gte::TIQuery::PPPZ_79

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 972 · function

```
void gte::TIQuery::PPPZ_79(size_t,Face const &)
```

AST · строки 972–974

```
973 Пустое тело функции.
```

<a id="sym-643350"></a>

## gte::TIQuery::PPPP_80

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cone3.h, строка 976 · function

```
void gte::TIQuery::PPPP_80(size_t,Face const &)
```

AST · строки 976–978

```
977 Пустое тело функции.
```

<a id="sym-643351"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cylinder3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643352)

<a id="sym-643352"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Cylinder3.h, строка 38 · function

```
TIQuery<Real,AlignedBox3<Real>,Cylinder3<Real>>::Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box,Cylinder3<Real> const & cylinder)
```

AST · строки 38–124

```
41 Объявляет — Result result;
45 Объявляет — Vector3<Real> corner = box.max - box.min;
46 Объявляет — Vector3<Real> origin = cylinder.axis.origin - box.min;
47 Объявляет — Vector3<Real> direction = cylinder.axis.direction;
50 Объявляет — Real halfHeight = cylinder.height * (Real)0.5;
51 Объявляет — Matrix3x3<Real> P = (Matrix3x3<Real>::Identity() - OuterProduct(direction, direction));
52 Объявляет — Vector3<Real> C = -(P * origin);
53 Объявляет — Real originDotDirection = Dot(origin, direction);
55 Объявляет — Matrix<5, 3, Real> A;
56 Вызывает A.SetRow(0, { (Real)-1, (Real) 0, (Real) 0 })
57 Вызывает A.SetRow(1, { (Real) 0, (Real)-1, (Real) 0 })
58 Вызывает A.SetRow(2, { (Real) 0, (Real) 0, (Real)-1 })
59 Вызывает A.SetRow(3, direction)
60 Вызывает A.SetRow(4, -direction)
62 Объявляет — Vector<5, Real> B = { -corner[0], -corner[1], -corner[2], originDotDirection - halfHeight, -originDotDirection - halfHeight };
71 Объявляет — std::array<std::array<Real, 8>, 8> M;
72 Цикл — for (int r = 0; r < 3; ++r)
74   Цикл — for (int c = 0; c < 3; ++c)
76     Записывает в M[r][c] значение P(r, c)
79   Цикл — for (int c = 3, i = 0; c < 8; ++c, ++i)
81     Записывает в M[r][c] значение -A(i, r)
85 Цикл — for (int r = 3, i = 0; r < 8; ++r, ++i)
87   Цикл — for (int c = 0; c < 3; ++c)
89     Записывает в M[r][c] значение A(i, c)
92   Цикл — for (int c = 3; c < 8; ++c)
94     Записывает в M[r][c] значение (Real)0
98 Объявляет — std::array<Real, 8> q;
99 Цикл — for (int r = 0; r < 3; ++r)
101   Записывает в q[r] значение C[r]
104 Цикл — for (int r = 3, i = 0; r < 8; ++r, ++i)
106   Записывает в q[r] значение -B[i]
109 Объявляет — std::array<Real, 8> w, z;
110 Объявляет — LCPSolver<Real, 8> LCP;
111 Если (LCP.Solve(q, M, w, z))
113   Объявляет — Vector3<Real> zSolution{ z[0], z[1], z[2] };
114   Объявляет — Vector3<Real> diff = zSolution - origin;
115   Объявляет — Real qform = Dot(diff, P * diff);
116   Записывает в result.intersect значение (qform <= cylinder.radius * cylinder.radius)
118 Иначе
120   Записывает в result.intersect значение false
123 Возвращает result
```

<a id="sym-643353"></a>

## gte::TIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3OrientedBox3.h, строка 53 · prototype

```
gte::TIQuery::Result::Result(Real inEpsilon=(Real)0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643355) · [вариант 2](symbols-0644.md#sym-643585)

Комментарий исходника

```
The 'epsilon' value must be nonnegative.
```

<a id="sym-643354"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3OrientedBox3.h, строка 60 · prototype

```
Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643356)

<a id="sym-643355"></a>

## gte::TIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3OrientedBox3.h, строка 67 · function

```
gte::TIQuery::Result::Result(Real inEpsilon)
```

AST · строки 67–77

```
69 Если (inEpsilon >= (Real)0)
71   Записывает в epsilon значение inEpsilon
73 Иначе
75   Записывает в epsilon значение (Real)0
```

<a id="sym-643356"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3OrientedBox3.h, строка 81 · function

```
TIQuery<Real,AlignedBox3<Real>,OrientedBox3<Real>>::Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

AST · строки 81–333

```
84 Объявляет — Result result;
88 Объявляет — Vector3<Real> C0, E0;
89 Вызывает box0.GetCenteredForm(C0, E0)
92 Объявляет — Vector3<Real> const& C1 = box1.center;
93 Объявляет — Vector3<Real> const* A1 = &box1.axis[0];
94 Объявляет — Vector3<Real> const& E1 = box1.extent;
96 Объявляет — Real const cutoff = (Real)1 - result.epsilon;
97 Объявляет — bool existsParallelPair = false;
100 Объявляет — Vector3<Real> D = C1 - C0;
102 Объявляет — Real dot01[3][3];
103 Объявляет — Real absDot01[3][3];
104 Объявляет — Real r0, r1, r;
105 Объявляет — Real r01;
108 Цикл — for (int i = 0; i < 3; ++i)
110   Записывает в dot01[0][i] значение A1[i][0]
111   Записывает в absDot01[0][i] значение std::abs(A1[i][0])
112   Если (absDot01[0][i] >= cutoff)
114     Записывает в existsParallelPair значение true
117 Записывает в r значение std::abs(D[0])
118 Записывает в r1 значение E1[0] * absDot01[0][0] + E1[1] * absDot01[0][1] + E1[2] * absDot01[0][2]
119 Записывает в r01 значение E0[0] + r1
120 Если (r > r01)
122   Записывает в result.intersect значение false
123   Записывает в result.separating[0] значение 0
124   Записывает в result.separating[1] значение -1
125   Возвращает result
129 Цикл — for (int i = 0; i < 3; ++i)
131   Записывает в dot01[1][i] значение A1[i][1]
132   Записывает в absDot01[1][i] значение std::abs(A1[i][1])
133   Если (absDot01[1][i] >= cutoff)
135     Записывает в existsParallelPair значение true
138 Записывает в r значение std::abs(D[1])
139 Записывает в r1 значение E1[0] * absDot01[1][0] + E1[1] * absDot01[1][1] + E1[2] * absDot01[1][2]
140 Записывает в r01 значение E0[1] + r1
141 Если (r > r01)
143   Записывает в result.intersect значение false
144   Записывает в result.separating[0] значение 1
145   Записывает в result.separating[1] значение -1
146   Возвращает result
150 Цикл — for (int i = 0; i < 3; ++i)
152   Записывает в dot01[2][i] значение A1[i][2]
153   Записывает в absDot01[2][i] значение std::abs(A1[i][2])
154   Если (absDot01[2][i] >= cutoff)
156     Записывает в existsParallelPair значение true
159 Записывает в r значение std::abs(D[2])
160 Записывает в r1 значение E1[0] * absDot01[2][0] + E1[1] * absDot01[2][1] + E1[2] * absDot01[2][2]
161 Записывает в r01 значение E0[2] + r1
162 Если (r > r01)
164   Записывает в result.intersect значение false
165   Записывает в result.separating[0] значение 2
166   Записывает в result.separating[1] значение -1
167   Возвращает result
171 Записывает в r значение std::abs(Dot(D, A1[0]))
172 Записывает в r0 значение E0[0] * absDot01[0][0] + E0[1] * absDot01[1][0] + E0[2] * absDot01[2][0]
173 Записывает в r01 значение r0 + E1[0]
174 Если (r > r01)
176   Записывает в result.intersect значение false
177   Записывает в result.separating[0] значение -1
178   Записывает в result.separating[1] значение 0
179   Возвращает result
183 Записывает в r значение std::abs(Dot(D, A1[1]))
184 Записывает в r0 значение E0[0] * absDot01[0][1] + E0[1] * absDot01[1][1] + E0[2] * absDot01[2][1]
185 Записывает в r01 значение r0 + E1[1]
186 Если (r > r01)
188   Записывает в result.intersect значение false
189   Записывает в result.separating[0] значение -1
190   Записывает в result.separating[1] значение 1
191   Возвращает result
195 Записывает в r значение std::abs(Dot(D, A1[2]))
196 Записывает в r0 значение E0[0] * absDot01[0][2] + E0[1] * absDot01[1][2] + E0[2] * absDot01[2][2]
197 Записывает в r01 значение r0 + E1[2]
198 Если (r > r01)
200   Записывает в result.intersect значение false
201   Записывает в result.separating[0] значение -1
202   Записывает в result.separating[1] значение 2
203   Возвращает result
208 Если (existsParallelPair)
210   Записывает в result.intersect значение true
211   Возвращает result
215 Записывает в r значение std::abs(D[2] * dot01[1][0] - D[1] * dot01[2][0])
216 Записывает в r0 значение E0[1] * absDot01[2][0] + E0[2] * absDot01[1][0]
217 Записывает в r1 значение E1[1] * absDot01[0][2] + E1[2] * absDot01[0][1]
218 Записывает в r01 значение r0 + r1
219 Если (r > r01)
221   Записывает в result.intersect значение false
222   Записывает в result.separating[0] значение 0
223   Записывает в result.separating[1] значение 0
224   Возвращает result
228 Записывает в r значение std::abs(D[2] * dot01[1][1] - D[1] * dot01[2][1])
229 Записывает в r0 значение E0[1] * absDot01[2][1] + E0[2] * absDot01[1][1]
230 Записывает в r1 значение E1[0] * absDot01[0][2] + E1[2] * absDot01[0][0]
231 Записывает в r01 значение r0 + r1
232 Если (r > r01)
234   Записывает в result.intersect значение false
235   Записывает в result.separating[0] значение 0
236   Записывает в result.separating[1] значение 1
237   Возвращает result
241 Записывает в r значение std::abs(D[2] * dot01[1][2] - D[1] * dot01[2][2])
242 Записывает в r0 значение E0[1] * absDot01[2][2] + E0[2] * absDot01[1][2]
243 Записывает в r1 значение E1[0] * absDot01[0][1] + E1[1] * absDot01[0][0]
244 Записывает в r01 значение r0 + r1
245 Если (r > r01)
247   Записывает в result.intersect значение false
248   Записывает в result.separating[0] значение 0
249   Записывает в result.separating[1] значение 2
250   Возвращает result
254 Записывает в r значение std::abs(D[0] * dot01[2][0] - D[2] * dot01[0][0])
255 Записывает в r0 значение E0[0] * absDot01[2][0] + E0[2] * absDot01[0][0]
256 Записывает в r1 значение E1[1] * absDot01[1][2] + E1[2] * absDot01[1][1]
257 Записывает в r01 значение r0 + r1
258 Если (r > r01)
260   Записывает в result.intersect значение false
261   Записывает в result.separating[0] значение 1
262   Записывает в result.separating[1] значение 0
263   Возвращает result
267 Записывает в r значение std::abs(D[0] * dot01[2][1] - D[2] * dot01[0][1])
268 Записывает в r0 значение E0[0] * absDot01[2][1] + E0[2] * absDot01[0][1]
269 Записывает в r1 значение E1[0] * absDot01[1][2] + E1[2] * absDot01[1][0]
270 Записывает в r01 значение r0 + r1
271 Если (r > r01)
273   Записывает в result.intersect значение false
274   Записывает в result.separating[0] значение 1
275   Записывает в result.separating[1] значение 1
276   Возвращает result
280 Записывает в r значение std::abs(D[0] * dot01[2][2] - D[2] * dot01[0][2])
281 Записывает в r0 значение E0[0] * absDot01[2][2] + E0[2] * absDot01[0][2]
282 Записывает в r1 значение E1[0] * absDot01[1][1] + E1[1] * absDot01[1][0]
283 Записывает в r01 значение r0 + r1
284 Если (r > r01)
286   Записывает в result.intersect значение false
287   Записывает в result.separating[0] значение 1
288   Записывает в result.separating[1] значение 2
289   Возвращает result
293 Записывает в r значение std::abs(D[1] * dot01[0][0] - D[0] * dot01[1][0])
294 Записывает в r0 значение E0[0] * absDot01[1][0] + E0[1] * absDot01[0][0]
295 Записывает в r1 значение E1[1] * absDot01[2][2] + E1[2] * absDot01[2][1]
296 Записывает в r01 значение r0 + r1
297 Если (r > r01)
299   Записывает в result.intersect значение false
300   Записывает в result.separating[0] значение 2
301   Записывает в result.separating[1] значение 0
302   Возвращает result
306 Записывает в r значение std::abs(D[1] * dot01[0][1] - D[0] * dot01[1][1])
307 Записывает в r0 значение E0[0] * absDot01[1][1] + E0[1] * absDot01[0][1]
308 Записывает в r1 значение E1[0] * absDot01[2][2] + E1[2] * absDot01[2][0]
309 Записывает в r01 значение r0 + r1
310 Если (r > r01)
312   Записывает в result.intersect значение false
313   Записывает в result.separating[0] значение 2
314   Записывает в result.separating[1] значение 1
315   Возвращает result
319 Записывает в r значение std::abs(D[1] * dot01[0][2] - D[0] * dot01[1][2])
320 Записывает в r0 значение E0[0] * absDot01[1][2] + E0[1] * absDot01[0][2]
321 Записывает в r1 значение E1[0] * absDot01[2][1] + E1[1] * absDot01[2][0]
322 Записывает в r01 значение r0 + r1
323 Если (r > r01)
325   Записывает в result.intersect значение false
326   Записывает в result.separating[0] значение 2
327   Записывает в result.separating[1] значение 2
328   Возвращает result
331 Записывает в result.intersect значение true
332 Возвращает result
```

<a id="sym-643357"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 34 · function

```
Result gte::TIQuery::operator ()(AlignedBox3<Real> const & box,Sphere3<Real> const & sphere)
```

AST · строки 34–41

```
36 Объявляет — DCPQuery<Real, Vector3<Real>, AlignedBox3<Real>> pbQuery;
37 Объявляет — auto pbResult = pbQuery(sphere.center, box);
38 Объявляет — Result result;
39 Записывает в result.intersect значение (pbResult.sqrDistance <= sphere.radius * sphere.radius)
40 Возвращает result
```

<a id="sym-643358"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 79 · function

```
Result gte::FIQuery::operator ()(AlignedBox3<Real> const & box,Vector3<Real> const & boxVelocity,Sphere3<Real> const & sphere,Vector3<Real> const & sphereVelocity)
```

AST · строки 79–141

```
82 Объявляет — Result result = { 0, (Real)0, { (Real)0, (Real)0, (Real)0 } };
87 Объявляет — Vector3<Real> boxCenter = (box.max + box.min) * (Real)0.5;
88 Объявляет — Vector3<Real> extent = (box.max - box.min) * (Real)0.5;
89 Объявляет — Vector3<Real> C = sphere.center - boxCenter;
90 Объявляет — Vector3<Real> V = sphereVelocity - boxVelocity;
94 Объявляет — AlignedBox3<Real> superBox;
95 Цикл — for (int i = 0; i < 3; ++i)
97   Записывает в superBox.max[i] значение extent[i] + sphere.radius
98   Записывает в superBox.min[i] значение -superBox.max[i]
100 Объявляет — TIQuery<Real, Ray3<Real>, AlignedBox3<Real>> rbQuery;
101 Объявляет — auto rbResult = rbQuery(Ray3<Real>(C, V), superBox);
102 Если (!rbResult.intersect)
104   Возвращает result
109 Объявляет — Real sign[3];
110 Цикл — for (int i = 0; i < 3; ++i)
112   Если (C[i] >= (Real)0)
114     Записывает в sign[i] значение (Real)1
116   Иначе
118     Записывает в C[i] значение -C[i]
119     Записывает в V[i] значение -V[i]
120     Записывает в sign[i] значение (Real)-1
124 Вызывает DoQuery(extent, C, sphere.radius, V, result)
126 Если (result.intersectionType != 0)
129   Цикл — for (int i = 0; i < 3; ++i)
131     Если (sign[i] < (Real)0)
133       Записывает в result.contactPoint[i] значение -result.contactPoint[i]
137   Обновляет result.contactPoint операцией += с boxCenter
140 Возвращает result
```

<a id="sym-643359"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 147 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & V,Result & result)
```

AST · строки 147–292

```
150 Объявляет — Vector3<Real> delta = C - K;
151 Если (delta[2] <= radius)
153   Если (delta[1] <= radius)
155     Если (delta[0] <= radius)
157       Если (delta[2] <= (Real)0)
159         Если (delta[1] <= (Real)0)
161           Если (delta[0] <= (Real)0)
163             Вызывает InteriorOverlap(C, result)
165           Иначе
168             Вызывает FaceOverlap(0, 1, 2, K, C, radius, delta, result)
171         Иначе
173           Если (delta[0] <= (Real)0)
176             Вызывает FaceOverlap(1, 2, 0, K, C, radius, delta, result)
178           Иначе
181             Если (delta[0] * delta[0] + delta[1] * delta[1] <= radius * radius)
183               Вызывает EdgeOverlap(0, 1, 2, K, C, radius, delta, result)
185             Иначе
187               Вызывает EdgeSeparated(0, 1, 2, K, C, radius, delta, V, result)
192       Иначе
194         Если (delta[1] <= (Real)0)
196           Если (delta[0] <= (Real)0)
199             Вызывает FaceOverlap(2, 0, 1, K, C, radius, delta, result)
201           Иначе
204             Если (delta[0] * delta[0] + delta[2] * delta[2] <= radius * radius)
206               Вызывает EdgeOverlap(2, 0, 1, K, C, radius, delta, result)
208             Иначе
210               Вызывает EdgeSeparated(2, 0, 1, K, C, radius, delta, V, result)
214         Иначе
216           Если (delta[0] <= (Real)0)
219             Если (delta[1] * delta[1] + delta[2] * delta[2] <= radius * radius)
221               Вызывает EdgeOverlap(1, 2, 0, K, C, radius, delta, result)
223             Иначе
225               Вызывает EdgeSeparated(1, 2, 0, K, C, radius, delta, V, result)
228           Иначе
231             Если (Dot(delta, delta) <= radius * radius)
233               Вызывает VertexOverlap(K, radius, delta, result)
235             Иначе
237               Вызывает VertexSeparated(K, radius, delta, V, result)
243     Иначе
246       Вызывает FaceUnbounded(0, 1, 2, K, C, radius, delta, V, result)
249   Иначе
251     Если (delta[0] <= radius)
254       Вызывает FaceUnbounded(1, 2, 0, K, C, radius, delta, V, result)
256     Иначе
259       Вызывает EdgeUnbounded(0, 1, 2, K, C, radius, delta, V, result)
263 Иначе
265   Если (delta[1] <= radius)
267     Если (delta[0] <= radius)
270       Вызывает FaceUnbounded(2, 0, 1, K, C, radius, delta, V, result)
272     Иначе
275       Вызывает EdgeUnbounded(2, 0, 1, K, C, radius, delta, V, result)
278   Иначе
280     Если (delta[0] <= radius)
283       Вызывает EdgeUnbounded(1, 2, 0, K, C, radius, delta, V, result)
285     Иначе
288       Вызывает VertexUnbounded(K, C, radius, delta, V, result)
```

<a id="sym-643360"></a>

## gte::FIQuery::InteriorOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 295 · function

```
void gte::FIQuery::InteriorOverlap(Vector3<Real> const & C,Result & result)
```

AST · строки 295–300

```
297 Записывает в result.intersectionType значение -1
298 Записывает в result.contactTime значение (Real)0
299 Записывает в result.contactPoint значение C
```

<a id="sym-643361"></a>

## gte::FIQuery::VertexOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 302 · function

```
void gte::FIQuery::VertexOverlap(Vector3<Real> const & K,Real radius,Vector3<Real> const & delta,Result & result)
```

AST · строки 302–308

```
305 Записывает в result.intersectionType значение (Dot(delta, delta) < radius * radius ? -1 : 1)
306 Записывает в result.contactTime значение (Real)0
307 Записывает в result.contactPoint значение K
```

<a id="sym-643362"></a>

## gte::FIQuery::EdgeOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 310 · function

```
void gte::FIQuery::EdgeOverlap(int i0,int i1,int i2,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Result & result)
```

AST · строки 310–319

```
314 Записывает в result.intersectionType значение (delta[i0] * delta[i0] + delta[i1] * delta[i1] < radius * radius ? -1 : 1)
315 Записывает в result.contactTime значение (Real)0
316 Записывает в result.contactPoint[i0] значение K[i0]
317 Записывает в result.contactPoint[i1] значение K[i1]
318 Записывает в result.contactPoint[i2] значение C[i2]
```

<a id="sym-643363"></a>

## gte::FIQuery::FaceOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 321 · function

```
void gte::FIQuery::FaceOverlap(int i0,int i1,int i2,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Result & result)
```

AST · строки 321–330

```
325 Записывает в result.intersectionType значение (delta[i0] < radius ? -1 : 1)
326 Записывает в result.contactTime значение (Real)0
327 Записывает в result.contactPoint[i0] значение K[i0]
328 Записывает в result.contactPoint[i1] значение C[i1]
329 Записывает в result.contactPoint[i2] значение C[i2]
```

<a id="sym-643364"></a>

## gte::FIQuery::VertexSeparated

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 332 · function

```
void gte::FIQuery::VertexSeparated(Vector3<Real> const & K,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 332–339

```
335 Если (V[0] < (Real)0 || V[1] < (Real)0 || V[2] < (Real)0)
337   Вызывает DoQueryRayRoundedVertex(K, radius, delta, V, result)
```

<a id="sym-643365"></a>

## gte::FIQuery::EdgeSeparated

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 341 · function

```
void gte::FIQuery::EdgeSeparated(int i0,int i1,int i2,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 341–349

```
345 Если (V[i0] < (Real)0 || V[i1] < (Real)0)
347   Вызывает DoQueryRayRoundedEdge(i0, i1, i2, K, C, radius, delta, V, result)
```

<a id="sym-643366"></a>

## gte::FIQuery::VertexUnbounded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 351 · function

```
void gte::FIQuery::VertexUnbounded(Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 351–378

```
354 Если (V[0] < (Real)0 && V[1] < (Real)0 && V[2] < (Real)0)
358   Объявляет — Real T = (radius - delta[0]) / V[0];
359   Объявляет — int j0 = 0;
360   Объявляет — Real temp = (radius - delta[1]) / V[1];
361   Если (temp > T)
363     Записывает в T значение temp
364     Записывает в j0 значение 1
366   Записывает в temp значение (radius - delta[2]) / V[2]
367   Если (temp > T)
369     Записывает в T значение temp
370     Записывает в j0 значение 2
374   Объявляет — int j1 = (j0 + 1) % 3;
375   Объявляет — int j2 = (j1 + 1) % 3;
376   Вызывает DoQueryRayRoundedFace(j0, j1, j2, K, C, radius, delta, V, result)
```

<a id="sym-643367"></a>

## gte::FIQuery::EdgeUnbounded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 380 · function

```
void gte::FIQuery::EdgeUnbounded(int i0,int i1,int,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 380–402

```
384 Если (V[i0] < (Real)0 && V[i1] < (Real)0)
388   Объявляет — Real T = (radius - delta[i0]) / V[i0];
389   Объявляет — int j0 = i0;
390   Объявляет — Real temp = (radius - delta[i1]) / V[i1];
391   Если (temp > T)
393     Записывает в T значение temp
394     Записывает в j0 значение i1
398   Объявляет — int j1 = (j0 + 1) % 3;
399   Объявляет — int j2 = (j1 + 1) % 3;
400   Вызывает DoQueryRayRoundedFace(j0, j1, j2, K, C, radius, delta, V, result)
```

<a id="sym-643368"></a>

## gte::FIQuery::FaceUnbounded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 404 · function

```
void gte::FIQuery::FaceUnbounded(int i0,int i1,int i2,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 404–412

```
408 Если (V[i0] < (Real)0)
410   Вызывает DoQueryRayRoundedFace(i0, i1, i2, K, C, radius, delta, V, result)
```

<a id="sym-643369"></a>

## gte::FIQuery::DoQueryRayRoundedVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 414 · function

```
void gte::FIQuery::DoQueryRayRoundedVertex(Vector3<Real> const & K,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 414–433

```
417 Объявляет — Real a1 = Dot(V, delta);
418 Если (a1 < (Real)0)
421   Объявляет — Real a0 = Dot(delta, delta) - radius * radius;
422   Объявляет — Real a2 = Dot(V, V);
423   Объявляет — Real adiscr = a1 * a1 - a2 * a0;
424   Если (adiscr >= (Real)0)
428     Записывает в result.intersectionType значение 1
429     Записывает в result.contactTime значение -(a1 + std::sqrt(adiscr)) / a2
430     Записывает в result.contactPoint значение K
```

<a id="sym-643370"></a>

## gte::FIQuery::DoQueryRayRoundedEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 435 · function

```
void gte::FIQuery::DoQueryRayRoundedEdge(int i0,int i1,int i2,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 435–489

```
439 Объявляет — Real b1 = V[i0] * delta[i0] + V[i1] * delta[i1];
440 Если (b1 < (Real)0)
443   Объявляет — Real b0 = delta[i0] * delta[i0] + delta[i1] * delta[i1] - radius * radius;
444   Объявляет — Real b2 = V[i0] * V[i0] + V[i1] * V[i1];
445   Объявляет — Real bdiscr = b1 * b1 - b2 * b0;
446   Если (bdiscr >= (Real)0)
448     Объявляет — Real T = -(b1 + std::sqrt(bdiscr)) / b2;
449     Объявляет — Real p2 = C[i2] + T * V[i2];
450     Если (-K[i2] <= p2)
452       Если (p2 <= K[i2])
457         Записывает в result.intersectionType значение 1
458         Записывает в result.contactTime значение T
459         Записывает в result.contactPoint[i0] значение K[i0]
460         Записывает в result.contactPoint[i1] значение K[i1]
461         Записывает в result.contactPoint[i2] значение p2
463       Иначе
469         Вызывает DoQueryRayRoundedVertex(K, radius, delta, V, result)
472     Иначе
478       Объявляет — Vector3<Real> otherK, otherDelta;
479       Записывает в otherK[i0] значение K[i0]
480       Записывает в otherK[i1] значение K[i1]
481       Записывает в otherK[i2] значение -K[i2]
482       Записывает в otherDelta[i0] значение C[i0] - otherK[i0]
483       Записывает в otherDelta[i1] значение C[i1] - otherK[i1]
484       Записывает в otherDelta[i2] значение C[i2] - otherK[i2]
485       Вызывает DoQueryRayRoundedVertex(otherK, radius, otherDelta, V, result)
```

<a id="sym-643371"></a>

## gte::FIQuery::DoQueryRayRoundedFace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrAlignedBox3Sphere3.h, строка 491 · function

```
void gte::FIQuery::DoQueryRayRoundedFace(int i0,int i1,int i2,Vector3<Real> const & K,Vector3<Real> const & C,Real radius,Vector3<Real> const & delta,Vector3<Real> const & V,Result & result)
```

AST · строки 491–593

```
495 Объявляет — Vector3<Real> otherK, otherDelta;
497 Объявляет — Real T = (radius - delta[i0]) / V[i0];
498 Объявляет — Real p1 = C[i1] + T * V[i1];
499 Объявляет — Real p2 = C[i2] + T * V[i2];
501 Если (p1 < -K[i1])
505   Записывает в otherK[i0] значение K[i0]
506   Записывает в otherK[i1] значение -K[i1]
507   Записывает в otherK[i2] значение K[i2]
508   Записывает в otherDelta[i0] значение C[i0] - otherK[i0]
509   Записывает в otherDelta[i1] значение C[i1] - otherK[i1]
510   Записывает в otherDelta[i2] значение C[i2] - otherK[i2]
511   Вызывает DoQueryRayRoundedEdge(i0, i1, i2, otherK, C, radius, otherDelta, V, result)
512   Если (result.intersectionType == 0)
514     Если (p2 < -K[i2])
518       Записывает в otherK[i0] значение K[i0]
519       Записывает в otherK[i1] значение K[i1]
520       Записывает в otherK[i2] значение -K[i2]
521       Записывает в otherDelta[i0] значение C[i0] - otherK[i0]
522       Записывает в otherDelta[i1] значение C[i1] - otherK[i1]
523       Записывает в otherDelta[i2] значение C[i2] - otherK[i2]
524       Вызывает DoQueryRayRoundedEdge(i2, i0, i1, otherK, C, radius, otherDelta, V, result)
526     Иначе
526       Если (p2 > K[i2])
530         Вызывает DoQueryRayRoundedEdge(i2, i0, i1, K, C, radius, delta, V, result)
534 Иначе
534   Если (p1 <= K[i1])
536     Если (p2 < -K[i2])
540       Записывает в otherK[i0] значение K[i0]
541       Записывает в otherK[i1] значение K[i1]
542       Записывает в otherK[i2] значение -K[i2]
543       Записывает в otherDelta[i0] значение C[i0] - otherK[i0]
544       Записывает в otherDelta[i1] значение C[i1] - otherK[i1]
545       Записывает в otherDelta[i2] значение C[i2] - otherK[i2]
546       Вызывает DoQueryRayRoundedEdge(i2, i0, i1, otherK, C, radius, otherDelta, V, result)
548     Иначе
548       Если (p2 <= K[i2])
553         Записывает в result.intersectionType значение 1
554         Записывает в result.contactTime значение T
555         Записывает в result.contactPoint[i0] значение K[i0]
556         Записывает в result.contactPoint[i1] значение p1
557         Записывает в result.contactPoint[i2] значение p2
559       Иначе
563         Вызывает DoQueryRayRoundedEdge(i2, i0, i1, K, C, radius, delta, V, result)
566   Иначе
570     Вызывает DoQueryRayRoundedEdge(i0, i1, i2, K, C, radius, delta, V, result)
571     Если (result.intersectionType == 0)
573       Если (p2 < -K[i2])
577         Записывает в otherK[i0] значение K[i0]
578         Записывает в otherK[i1] значение K[i1]
579         Записывает в otherK[i2] значение -K[i2]
580         Записывает в otherDelta[i0] значение C[i0] - otherK[i0]
581         Записывает в otherDelta[i1] значение C[i1] - otherK[i1]
582         Записывает в otherDelta[i2] значение C[i2] - otherK[i2]
583         Вызывает DoQueryRayRoundedEdge(i2, i0, i1, otherK, C, radius, otherDelta, V, result)
585       Иначе
585         Если (p2 > K[i2])
589           Вызывает DoQueryRayRoundedEdge(i2, i0, i1, K, C, radius, delta, V, result)
```

<a id="sym-643372"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrArc2Arc2.h, строка 42 · prototype

```
Result gte::FIQuery::operator ()(Arc2<Real> const & arc0,Arc2<Real> const & arc1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643373)

<a id="sym-643373"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrArc2Arc2.h, строка 48 · function

```
FIQuery<Real,Arc2<Real>,Arc2<Real>>::Result gte::FIQuery::operator ()(Arc2<Real> const & arc0,Arc2<Real> const & arc1)
```

AST · строки 48–209

```
52 Объявляет — Result result;
53 Записывает в result.intersect значение false
55 Объявляет — Circle2<Real> circle0(arc0.center, arc0.radius);
56 Объявляет — Circle2<Real> circle1(arc1.center, arc1.radius);
57 Объявляет — FIQuery<Real, Circle2<Real>, Circle2<Real>> ccQuery;
58 Объявляет — auto ccResult = ccQuery(circle0, circle1);
59 Если (!ccResult.intersect)
62   Записывает в result.configuration значение NO_INTERSECTION
63   Возвращает result
66 Если (ccResult.numIntersections == std::numeric_limits<int>::max())
71   Если (arc1.Contains(arc0.end[0]))
73     Записывает в result.intersect значение true
74     Если (arc1.Contains(arc0.end[1]))
76       Если (arc0.Contains(arc1.end[0]) && arc0.Contains(arc1.end[1]))
78         Если (arc0.end[0] == arc1.end[0] && arc0.end[1] == arc1.end[1])
81           Записывает в result.configuration значение COCIRCULAR_ONE_ARC
82           Записывает в result.arc[0] значение arc0
84         Иначе
87           Если (arc0.end[0] != arc1.end[1])
89             Если (arc1.end[0] != arc0.end[1])
93               Записывает в result.configuration значение COCIRCULAR_TWO_ARCS
94               Записывает в result.arc[0] значение Arc2<Real>(arc0.center, arc0.radius, arc0.end[0], arc1.end[1])
95               Записывает в result.arc[1] значение Arc2<Real>(arc0.center, arc0.radius, arc1.end[0], arc0.end[1])
97             Иначе
101               Записывает в result.configuration значение COCIRCULAR_ONE_POINT_ONE_ARC
102               Записывает в result.point[0] значение arc0.end[1]
103               Записывает в result.arc[0] значение Arc2<Real>(arc0.center, arc0.radius, arc0.end[0], arc1.end[1])
106           Иначе
108             Если (arc1.end[0] != arc0.end[1])
112               Записывает в result.configuration значение COCIRCULAR_ONE_POINT_ONE_ARC
113               Записывает в result.point[0] значение arc0.end[0]
114               Записывает в result.arc[0] значение Arc2<Real>(arc0.center, arc0.radius, arc1.end[0], arc0.end[1])
116             Иначе
119               Записывает в result.configuration значение COCIRCULAR_TWO_POINTS
120               Записывает в result.point[0] значение arc0.end[0]
121               Записывает в result.point[1] значение arc0.end[1]
126       Иначе
129         Записывает в result.configuration значение COCIRCULAR_ONE_ARC
130         Записывает в result.arc[0] значение arc0
133     Иначе
135       Если (arc0.end[0] != arc1.end[1])
138         Записывает в result.configuration значение COCIRCULAR_ONE_ARC
139         Записывает в result.arc[0] значение Arc2<Real>(arc0.center, arc0.radius, arc0.end[0], arc1.end[1])
141       Иначе
144         Записывает в result.configuration значение COCIRCULAR_ONE_POINT
145         Записывает в result.point[0] значение arc0.end[0]
148     Возвращает result
151   Если (arc1.Contains(arc0.end[1]))
153     Записывает в result.intersect значение true
154     Если (arc0.end[1] != arc1.end[0])
157       Записывает в result.configuration значение COCIRCULAR_ONE_ARC
158       Записывает в result.arc[0] значение Arc2<Real>(arc0.center, arc0.radius, arc1.end[0], arc0.end[1])
160     Иначе
163       Записывает в result.configuration значение COCIRCULAR_ONE_POINT
164       Записывает в result.point[0] значение arc1.end[0]
166     Возвращает result
169   Если (arc0.Contains(arc1.end[0]))
172     Записывает в result.intersect значение true
173     Записывает в result.configuration значение COCIRCULAR_ONE_ARC
174     Записывает в result.arc[0] значение arc1
176   Иначе
179     Записывает в result.configuration значение NO_INTERSECTION
181   Возвращает result
185 Объявляет — int numIntersections = 0;
186 Цикл — for (int i = 0; i < ccResult.numIntersections; ++i)
188   Если (arc0.Contains(ccResult.point[i]) && arc1.Contains(ccResult.point[i]))
190     Записывает в result.point[numIntersections++] значение ccResult.point[i]
191     Записывает в result.intersect значение true
195 Если (numIntersections == 2)
197   Записывает в result.configuration значение NONCOCIRCULAR_TWO_POINTS
199 Иначе
199   Если (numIntersections == 1)
201     Записывает в result.configuration значение NONCOCIRCULAR_ONE_POINT
203   Иначе
205     Записывает в result.configuration значение NO_INTERSECTION
208 Возвращает result
```

<a id="sym-643374"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCapsule3Capsule3.h, строка 26 · prototype

```
Result gte::TIQuery::operator ()(Capsule3<Real> const & capsule0,Capsule3<Real> const & capsule1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643375)

<a id="sym-643375"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCapsule3Capsule3.h, строка 33 · function

```
TIQuery<Real,Capsule3<Real>,Capsule3<Real>>::Result gte::TIQuery::operator ()(Capsule3<Real> const & capsule0,Capsule3<Real> const & capsule1)
```

AST · строки 33–42

```
36 Объявляет — Result result;
37 Объявляет — DCPQuery<Real, Segment3<Real>, Segment3<Real>> ssQuery;
38 Объявляет — auto ssResult = ssQuery(capsule0.segment, capsule1.segment);
39 Объявляет — Real rSum = capsule0.radius + capsule1.radius;
40 Записывает в result.intersect значение (ssResult.distance <= rSum)
41 Возвращает result
```

<a id="sym-643376"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCircle2Arc2.h, строка 38 · prototype

```
Result gte::FIQuery::operator ()(Circle2<Real> const & circle,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643377)

<a id="sym-643377"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCircle2Arc2.h, строка 44 · function

```
FIQuery<Real,Circle2<Real>,Arc2<Real>>::Result gte::FIQuery::operator ()(Circle2<Real> const & circle,Arc2<Real> const & arc)
```

AST · строки 44–79

```
47 Объявляет — Result result;
49 Объявляет — Circle2<Real> circleOfArc(arc.center, arc.radius);
50 Объявляет — FIQuery<Real, Circle2<Real>, Circle2<Real>> ccQuery;
51 Объявляет — auto ccResult = ccQuery(circle, circleOfArc);
52 Если (!ccResult.intersect)
54   Записывает в result.intersect значение false
55   Записывает в result.numIntersections значение 0
56   Возвращает result
59 Если (ccResult.numIntersections == std::numeric_limits<int>::max())
62   Записывает в result.intersect значение true
63   Записывает в result.numIntersections значение std::numeric_limits<int>::max()
64   Записывает в result.arc значение arc
65   Возвращает result
69 Цикл — for (int i = 0; i < ccResult.numIntersections; ++i)
71   Записывает в result.numIntersections значение 0
72   Если (arc.Contains(ccResult.point[i]))
74     Записывает в result.point[result.numIntersections++] значение ccResult.point[i]
75     Записывает в result.intersect значение true
78 Возвращает result
```

<a id="sym-643378"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCircle2Circle2.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Circle2<Real> const & circle0,Circle2<Real> const & circle1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643380)

<a id="sym-643379"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCircle2Circle2.h, строка 54 · prototype

```
Result gte::FIQuery::operator ()(Circle2<Real> const & circle0,Circle2<Real> const & circle1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643381)

<a id="sym-643380"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCircle2Circle2.h, строка 61 · function

```
TIQuery<Real,Circle2<Real>,Circle2<Real>>::Result gte::TIQuery::operator ()(Circle2<Real> const & circle0,Circle2<Real> const & circle1)
```

AST · строки 61–68

```
64 Объявляет — Result result;
65 Объявляет — Vector2<Real> diff = circle0.center - circle1.center;
66 Записывает в result.intersect значение (Length(diff) <= circle0.radius + circle1.radius)
67 Возвращает result
```

<a id="sym-643381"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrCircle2Circle2.h, строка 72 · function

```
FIQuery<Real,Circle2<Real>,Circle2<Real>>::Result gte::FIQuery::operator ()(Circle2<Real> const & circle0,Circle2<Real> const & circle1)
```

AST · строки 72–169

```
97 Объявляет — Result result;
99 Объявляет — Vector2<Real> U = circle1.center - circle0.center;
100 Объявляет — Real USqrLen = Dot(U, U);
101 Объявляет — Real R0 = circle0.radius, R1 = circle1.radius;
102 Объявляет — Real R0mR1 = R0 - R1;
103 Если (USqrLen == (Real)0 && R0mR1 == (Real)0)
106   Записывает в result.intersect значение true
107   Записывает в result.numIntersections значение std::numeric_limits<int>::max()
108   Записывает в result.circle значение circle0
109   Возвращает result
112 Объявляет — Real R0mR1Sqr = R0mR1*R0mR1;
113 Если (USqrLen < R0mR1Sqr)
116   Записывает в result.intersect значение false
117   Записывает в result.numIntersections значение 0
118   Возвращает result
121 Объявляет — Real R0pR1 = R0 + R1;
122 Объявляет — Real R0pR1Sqr = R0pR1*R0pR1;
123 Если (USqrLen > R0pR1Sqr)
126   Записывает в result.intersect значение false
127   Записывает в result.numIntersections значение 0
128   Возвращает result
131 Если (USqrLen < R0pR1Sqr)
133   Если (R0mR1Sqr < USqrLen)
135     Объявляет — Real invUSqrLen = ((Real)1) / USqrLen;
136     Объявляет — Real s = ((Real)0.5)*((R0*R0 - R1*R1)*invUSqrLen + (Real)1);
137     Объявляет — Vector2<Real> tmp = circle0.center + s*U;
141     Объявляет — Real discr = R0*R0*invUSqrLen - s*s;
142     Если (discr < (Real)0)
144       Записывает в discr значение (Real)0
146     Объявляет — Real t = std::sqrt(discr);
147     Объявляет — Vector2<Real> V{ U[1], -U[0] };
148     Записывает в result.point[0] значение tmp - t*V
149     Записывает в result.point[1] значение tmp + t*V
150     Записывает в result.numIntersections значение (t >(Real)0 ? 2 : 1)
152   Иначе
155     Записывает в result.numIntersections значение 1
156     Записывает в result.point[0] значение circle0.center + (R0 / R0mR1)*U
159 Иначе
162   Записывает в result.numIntersections значение 1
163   Записывает в result.point[0] значение circle0.center + (R0 / R0pR1)*U
167 Записывает в result.intersect значение true
168 Возвращает result
```

<a id="sym-643382"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrConvexPolygonHyperplane.h, строка 46 · function

```
Result gte::TIQuery::operator ()(std::vector<Vector<N,Real>> const & polygon,Hyperplane<N,Real> const & hyperplane)
```

AST · строки 46–127

```
48 Объявляет — Result result;
50 Объявляет — size_t const numVertices = polygon.size();
51 Если (numVertices < 3)
54   Записывает в result.intersect значение false
55   Записывает в result.configuration значение Configuration::INVALID_POLYGON
56   Возвращает result
60 Объявляет — size_t numPositive = 0, numNegative = 0, numZero = 0;
61 Цикл — for (size_t i = 0; i < numVertices; ++i)
63   Объявляет — Real h = Dot(hyperplane.normal, polygon[i]) - hyperplane.constant;
64   Если (h > (Real)0)
66     Операция — ++numPositive
68   Иначе
68     Если (h < (Real)0)
70       Операция — ++numNegative
72     Иначе
74       Операция — ++numZero
78 Если (numPositive > 0)
80   Если (numNegative > 0)
82     Записывает в result.intersect значение true
83     Записывает в result.configuration значение Configuration::SPLIT
85   Иначе
85     Если (numZero == 0)
87       Записывает в result.intersect значение false
88       Записывает в result.configuration значение Configuration::POSITIVE_SIDE_STRICT
90     Иначе
90       Если (numZero == 1)
92         Записывает в result.intersect значение true
93         Записывает в result.configuration значение Configuration::POSITIVE_SIDE_VERTEX
95       Иначе
97         Записывает в result.intersect значение true
98         Записывает в result.configuration значение Configuration::POSITIVE_SIDE_EDGE
101 Иначе
101   Если (numNegative > 0)
103     Если (numZero == 0)
105       Записывает в result.intersect значение false
106       Записывает в result.configuration значение Configuration::NEGATIVE_SIDE_STRICT
108     Иначе
108       Если (numZero == 1)
111         Записывает в result.intersect значение true
112         Записывает в result.configuration значение Configuration::NEGATIVE_SIDE_VERTEX
114       Иначе
116         Записывает в result.intersect значение true
117         Записывает в result.configuration значение Configuration::NEGATIVE_SIDE_EDGE
120   Иначе
122     Записывает в result.intersect значение true
123     Записывает в result.configuration значение Configuration::CONTAINED
126 Возвращает result
```

<a id="sym-643383"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrConvexPolygonHyperplane.h, строка 165 · function

```
Result gte::FIQuery::operator ()(std::vector<Vector<N,Real>> const & polygon,Hyperplane<N,Real> const & hyperplane)
```

AST · строки 165–303

```
167 Объявляет — Result result;
169 Объявляет — size_t const numVertices = polygon.size();
170 Если (numVertices < 3)
173   Записывает в result.configuration значение Configuration::INVALID_POLYGON
174   Возвращает result
185 Объявляет — std::vector<Real> height(numVertices);
186 Объявляет — std::vector<size_t> zeroHeightIndices;
187 Вызывает zeroHeightIndices.reserve(numVertices)
188 Объявляет — size_t numPositive = 0, numNegative = 0;
189 Объявляет — Real maxPosHeight = -std::numeric_limits<Real>::max();
190 Объявляет — Real maxNegHeight = std::numeric_limits<Real>::max();
191 Объявляет — size_t maxPosIndex = std::numeric_limits<size_t>::max();
192 Объявляет — size_t maxNegIndex = std::numeric_limits<size_t>::max();
193 Цикл — for (size_t i = 0; i < numVertices; ++i)
195   Записывает в height[i] значение Dot(hyperplane.normal, polygon[i]) - hyperplane.constant
196   Если (height[i] > (Real)0)
198     Операция — ++numPositive
199     Если (height[i] > maxPosHeight)
201       Записывает в maxPosHeight значение height[i]
202       Записывает в maxPosIndex значение i
205   Иначе
205     Если (height[i] < (Real)0)
207       Операция — ++numNegative
208       Если (height[i] < maxNegHeight)
210         Записывает в maxNegHeight значение height[i]
211         Записывает в maxNegIndex значение i
214     Иначе
216       Вызывает zeroHeightIndices.push_back(i)
220 Если (numPositive > 0)
222   Если (numNegative > 0)
224     Записывает в result.configuration значение Configuration::SPLIT
226     Объявляет — bool doSwap = (maxPosHeight < -maxNegHeight);
227     Если (doSwap)
229       Перебор — for (auto& h : height)
231         Записывает в h значение -h
233       Вызывает std::swap(maxPosIndex, maxNegIndex)
236     Вызывает SplitPolygon(polygon, height, maxPosIndex, result)
238     Если (doSwap)
240       Вызывает std::swap(result.positivePolygon, result.negativePolygon)
243   Иначе
245     Объявляет — size_t numZero = zeroHeightIndices.size();
246     Если (numZero == 0)
248       Записывает в result.configuration значение Configuration::POSITIVE_SIDE_STRICT
250     Иначе
250       Если (numZero == 1)
252         Записывает в result.configuration значение Configuration::POSITIVE_SIDE_VERTEX
253         Записывает в result.intersection значение { polygon[zeroHeightIndices[0]] }
258       Иначе
260         Записывает в result.configuration значение Configuration::POSITIVE_SIDE_EDGE
261         Записывает в result.intersection значение { polygon[zeroHeightIndices[0]], polygon[zeroHeightIndices[1]] }
267     Записывает в result.positivePolygon значение polygon
270 Иначе
270   Если (numNegative > 0)
272     Объявляет — size_t numZero = zeroHeightIndices.size();
273     Если (numZero == 0)
275       Записывает в result.configuration значение Configuration::NEGATIVE_SIDE_STRICT
277     Иначе
277       Если (numZero == 1)
279         Записывает в result.configuration значение Configuration::NEGATIVE_SIDE_VERTEX
280         Записывает в result.intersection значение { polygon[zeroHeightIndices[0]] }
285       Иначе
287         Записывает в result.configuration значение Configuration::NEGATIVE_SIDE_EDGE
288         Записывает в result.intersection значение { polygon[zeroHeightIndices[0]], polygon[zeroHeightIndices[1]] }
294     Записывает в result.negativePolygon значение polygon
296   Иначе
298     Записывает в result.configuration значение Configuration::CONTAINED
299     Записывает в result.intersection значение polygon
302 Возвращает result
```

<a id="sym-643384"></a>

## gte::FIQuery::SplitPolygon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrConvexPolygonHyperplane.h, строка 306 · function

```
void gte::FIQuery::SplitPolygon(std::vector<Vector<N,Real>> const & polygon,std::vector<Real> const & height,size_t maxPosIndex,Result & result)
```

AST · строки 306–400

```
311 Объявляет — size_t const numVertices = polygon.size();
312 Объявляет — std::list<Vector<N, Real>> positiveList;
313 Вызывает positiveList.push_back(polygon[maxPosIndex])
314 Объявляет — size_t end0 = maxPosIndex;
315 Объявляет — size_t end0prev = std::numeric_limits<size_t>::max();
316 Цикл — for (size_t i = 0; i < numVertices; ++i)
318   Записывает в end0prev значение (end0 + numVertices - 1) % numVertices
319   Если (height[end0prev] >= (Real)0)
321     Вызывает positiveList.push_front(polygon[end0prev])
322     Записывает в end0 значение end0prev
324   Иначе
326     Выходит из ближайшего цикла или switch — break;
330 Объявляет — size_t end1 = maxPosIndex;
331 Объявляет — size_t end1next = std::numeric_limits<size_t>::max();
332 Цикл — for (size_t i = 0; i < numVertices; ++i)
334   Записывает в end1next значение (end1 + 1) % numVertices
335   Если (height[end1next] >= (Real)0)
337     Вызывает positiveList.push_back(polygon[end1next])
338     Записывает в end1 значение end1next
340   Иначе
342     Выходит из ближайшего цикла или switch — break;
346 Объявляет — size_t index = end1next;
347 Объявляет — std::list<Vector<N, Real>> negativeList;
348 Цикл — for (size_t i = 0; i < numVertices; ++i)
350   Вызывает negativeList.push_back(polygon[index])
351   Записывает в index значение (index + 1) % numVertices
352   Если (index == end0)
354     Выходит из ближайшего цикла или switch — break;
359 Если (height[end0] > (Real)0)
361   Объявляет — Real t = -height[end0prev] / (height[end0] - height[end0prev]);
362   Объявляет — Real omt = (Real)1 - t;
363   Объявляет — Vector<N, Real> V = omt * polygon[end0prev] + t * polygon[end0];
364   Вызывает positiveList.push_front(V)
365   Вызывает negativeList.push_back(V)
366   Вызывает result.intersection.push_back(V)
368 Иначе
370   Вызывает negativeList.push_back(polygon[end0])
371   Вызывает result.intersection.push_back(polygon[end0])
374 Если (height[end1] > (Real)0)
376   Объявляет — Real t = -height[end1next] / (height[end1] - height[end1next]);
377   Объявляет — Real omt = (Real)1 - t;
378   Объявляет — Vector<N, Real> V = omt * polygon[end1next] + t * polygon[end1];
379   Вызывает positiveList.push_back(V)
380   Вызывает negativeList.push_front(V)
381   Вызывает result.intersection.push_back(V)
383 Иначе
385   Вызывает negativeList.push_front(polygon[end1])
386   Вызывает result.intersection.push_back(polygon[end1])
389 Вызывает result.positivePolygon.reserve(positiveList.size())
390 Перебор — for (auto const& p : positiveList)
392   Вызывает result.positivePolygon.push_back(p)
395 Вызывает result.negativePolygon.reserve(negativeList.size())
396 Перебор — for (auto const& p : negativeList)
398   Вызывает result.negativePolygon.push_back(p)
```

<a id="sym-643385"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrDisk2Sector2.h, строка 48 · prototype

```
Result gte::TIQuery::operator ()(Circle2<Real> const & disk,Sector2<Real> const & sector)
```

[Разбор связанной реализации](symbols-0644.md#sym-643386)

<a id="sym-643386"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrDisk2Sector2.h, строка 53 · function

```
TIQuery<Real,Circle2<Real>,Sector2<Real>>::Result gte::TIQuery::operator ()(Circle2<Real> const & disk,Sector2<Real> const & sector)
```

AST · строки 53–183

```
56 Объявляет — Result result;
59 Объявляет — Vector2<Real> CmV = disk.center - sector.vertex;
60 Объявляет — Real sqrLengthCmV = Dot(CmV, CmV);
61 Объявляет — Real lengthCmV = std::sqrt(sqrLengthCmV);
62 Если (lengthCmV > disk.radius + sector.radius)
65   Записывает в result.intersect значение false
66   Возвращает result
71 Объявляет — Vector2<Real> U = sector.vertex - (disk.radius / sector.sinAngle) * sector.direction;
72 Объявляет — Vector2<Real> CmU = disk.center - U;
73 Объявляет — Real lengthCmU = Length(CmU);
74 Если (Dot(sector.direction, CmU) < lengthCmU * sector.cosAngle)
77   Записывает в result.intersect значение false
78   Возвращает result
81 Объявляет — Real dotDirCmV = Dot(sector.direction, CmV);
82 Если (-dotDirCmV >= lengthCmV * sector.sinAngle)
85   Если (lengthCmV <= disk.radius)
89     Записывает в result.intersect значение true
91   Иначе
94     Записывает в result.intersect значение false
96   Возвращает result
107 Объявляет — Vector2<Real> U0 { +sector.cosAngle * sector.direction[0] + sector.sinAngle * sector.direction[1], -sector.sinAngle * sector.direction[0] + sector.cosAngle * sector.direction[1] };
112 Объявляет — Real dp0 = Dot(U0, CmV);
113 Объявляет — Real discr0 = disk.radius * disk.radius + dp0 * dp0 - sqrLengthCmV;
114 Если (discr0 >= (Real)0)
120   Объявляет — Real tmin = dp0 - std::sqrt(discr0);
121   Если (sector.radius >= tmin)
124     Записывает в result.intersect значение true
125     Возвращает result
127   Иначе
133     Если (dotDirCmV <= lengthCmV * sector.cosAngle)
136       Записывает в result.intersect значение false
137       Возвращает result
145 Объявляет — Vector2<Real> U1 { +sector.cosAngle * sector.direction[0] - sector.sinAngle * sector.direction[1], +sector.sinAngle * sector.direction[0] + sector.cosAngle * sector.direction[1] };
150 Объявляет — Real dp1 = Dot(U1, CmV);
151 Объявляет — Real discr1 = disk.radius * disk.radius + dp1 * dp1 - sqrLengthCmV;
152 Если (discr1 >= (Real)0)
158   Объявляет — Real tmin = dp1 - std::sqrt(discr1);
159   Если (sector.radius >= tmin)
161     Записывает в result.intersect значение true
162     Возвращает result
164   Иначе
170     Если (dotDirCmV <= lengthCmV * sector.cosAngle)
173       Записывает в result.intersect значение false
174       Возвращает result
181 Записывает в result.intersect значение true
182 Возвращает result
```

<a id="sym-643387"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 54 · prototype

```
int gte::TIQuery::operator ()(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643411)

Комментарий исходника

```
The ellipse axes are already normalized, which most likely introduced
rounding errors.
```

<a id="sym-643388"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 58 · prototype

```
void gte::TIQuery::GetRoots(Real d0,Real c0,int & numRoots,Real * roots)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643412) · [вариант 2](symbols-0644.md#sym-643442)

Употребления имени в той же области · [строка 338](symbols-0644.md#sym-643411) · [строка 237](symbols-0644.md#sym-643441)

<a id="sym-643389"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 59 · prototype

```
void gte::TIQuery::GetRoots(Real d0,Real d1,Real c0,Real c1,int & numRoots,Real * roots)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643413) · [вариант 2](symbols-0644.md#sym-643443)

Употребления имени в той же области · [строка 338](symbols-0644.md#sym-643411) · [строка 237](symbols-0644.md#sym-643441)

<a id="sym-643390"></a>

## gte::TIQuery::Classify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 62 · prototype

```
int gte::TIQuery::Classify(Real minSqrDistance,Real maxSqrDistance,Real d0c0pd1c1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643416)

<a id="sym-643391"></a>

## gte::FIQuery::FIQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 71 · prototype

```
gte::FIQuery::FIQuery()
```

[Разбор связанной реализации](symbols-0644.md#sym-643417)

Комментарий исходника

```
The queries find the intersections (if any) of the ellipses treated as
hollow objects.  The implementations use the same concepts.
```

<a id="sym-643392"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 89 · prototype

```
Result gte::FIQuery::operator ()(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643418)

Комментарий исходника

```
The ellipse axes are already normalized, which most likely introduced
rounding errors.
```

<a id="sym-643393"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 95 · prototype

```
Result gte::FIQuery::operator ()(Vector2<Real> const & center0,Vector2<Real> const axis0[2],Vector2<Real> const & sqrExtent0,Vector2<Real> const & center1,Vector2<Real> const axis1[2],Vector2<Real> const & sqrExtent1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643419)

Комментарий исходника

```
The axis directions do not have to be unit length.  The quadratic
equations are constructed according to the details of the PDF document
about the intersection of ellipses.
```

<a id="sym-643394"></a>

## gte::FIQuery::AreaOfIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 127 · prototype

```
AreaResult gte::FIQuery::AreaOfIntersection(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643428)

Комментарий исходника

```
The ellipse axes are already normalized, which most likely introduced
rounding errors.
```

<a id="sym-643395"></a>

## gte::FIQuery::AreaOfIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 133 · prototype

```
AreaResult gte::FIQuery::AreaOfIntersection(Vector2<Real> const & center0,Vector2<Real> const axis0[2],Vector2<Real> const & sqrExtent0,Vector2<Real> const & center1,Vector2<Real> const axis1[2],Vector2<Real> const & sqrExtent1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643429)

Комментарий исходника

```
The axis directions do not have to be unit length.  The positive
definite matrices are constructed according to the details of the PDF
documentabout the intersection of ellipses.
```

<a id="sym-643396"></a>

## gte::FIQuery::ToCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 141 · prototype

```
void gte::FIQuery::ToCoefficients(Vector2<Real> const & center,Vector2<Real> const axis[2],Vector2<Real> const & SqrExtent,std::array<Real,5> & coeff)
```

[Разбор связанной реализации](symbols-0644.md#sym-643420)

Комментарий исходника

```
Compute the coefficients of the quadratic equation but with the
y^2-coefficient of 1.
```

<a id="sym-643397"></a>

## gte::FIQuery::DoRootFinding

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 145 · prototype

```
void gte::FIQuery::DoRootFinding(Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643421)

<a id="sym-643398"></a>

## gte::FIQuery::D4NotZeroEBarNotZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 146 · prototype

```
void gte::FIQuery::D4NotZeroEBarNotZero(Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643422)

<a id="sym-643399"></a>

## gte::FIQuery::D4NotZeroEBarZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 147 · prototype

```
void gte::FIQuery::D4NotZeroEBarZero(Real const & xbar,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643423)

<a id="sym-643400"></a>

## gte::FIQuery::D4ZeroD2NotZeroE2NotZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 148 · prototype

```
void gte::FIQuery::D4ZeroD2NotZeroE2NotZero(Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643424)

<a id="sym-643401"></a>

## gte::FIQuery::D4ZeroD2NotZeroE2Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 149 · prototype

```
void gte::FIQuery::D4ZeroD2NotZeroE2Zero(Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643425)

<a id="sym-643402"></a>

## gte::FIQuery::D4ZeroD2Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 150 · prototype

```
void gte::FIQuery::D4ZeroD2Zero(Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643426)

<a id="sym-643403"></a>

## gte::FIQuery::SpecialIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 153 · prototype

```
void gte::FIQuery::SpecialIntersection(Real const & x,bool transverse,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643427)

Комментарий исходника

```
Helper function for D4ZeroD2Zero.
```

<a id="sym-643404"></a>

## gte::FIQuery::FinishEllipseInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 171 · prototype

```
void gte::FIQuery::FinishEllipseInfo(EllipseInfo & E)
```

[Разбор связанной реализации](symbols-0644.md#sym-643430)

Комментарий исходника

```
The axis, extent, and sqrExtent members of E must be set before this
function is called.
```

<a id="sym-643405"></a>

## gte::FIQuery::AreaDispatch

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 173 · prototype

```
void gte::FIQuery::AreaDispatch(EllipseInfo const & E0,EllipseInfo const & E1,AreaResult & ar)
```

[Разбор связанной реализации](symbols-0644.md#sym-643431)

<a id="sym-643406"></a>

## gte::FIQuery::AreaCS

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 176 · prototype

```
void gte::FIQuery::AreaCS(EllipseInfo const & E0,EllipseInfo const & E1,AreaResult & ar)
```

[Разбор связанной реализации](symbols-0644.md#sym-643432)

<a id="sym-643407"></a>

## gte::FIQuery::Area2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 179 · prototype

```
void gte::FIQuery::Area2(EllipseInfo const & E0,EllipseInfo const & E1,int i0,int i1,AreaResult & ar)
```

[Разбор связанной реализации](symbols-0644.md#sym-643433)

<a id="sym-643408"></a>

## gte::FIQuery::Area4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 182 · prototype

```
void gte::FIQuery::Area4(EllipseInfo const & E0,EllipseInfo const & E1,AreaResult & ar)
```

[Разбор связанной реализации](symbols-0644.md#sym-643434)

<a id="sym-643409"></a>

## gte::FIQuery::ComputeAreaChordRegion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 185 · prototype

```
Real gte::FIQuery::ComputeAreaChordRegion(EllipseInfo const & E,Vector2<Real> const & P0mC,Vector2<Real> const & P1mC)
```

[Разбор связанной реализации](symbols-0644.md#sym-643435)

<a id="sym-643410"></a>

## gte::FIQuery::ComputeIntegral

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 188 · prototype

```
Real gte::FIQuery::ComputeIntegral(EllipseInfo const & E,Real const & theta)
```

[Разбор связанной реализации](symbols-0644.md#sym-643436)

<a id="sym-643411"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 212 · function

```
int gte::TIQuery::operator ()(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1)
```

AST · строки 212–364

```
215 Объявляет — Real const zero = 0, one = 1;
218 Объявляет — Vector2<Real> K0 = ellipse0.center;
219 Объявляет — Matrix2x2<Real> R0;
220 Вызывает R0.SetCol(0, ellipse0.axis[0])
221 Вызывает R0.SetCol(1, ellipse0.axis[1])
222 Объявляет — Matrix2x2<Real> D0{ one / (ellipse0.extent[0] * ellipse0.extent[0]), zero, zero, one / (ellipse0.extent[1] * ellipse0.extent[1]) };
227 Объявляет — Vector2<Real> K1 = ellipse1.center;
228 Объявляет — Matrix2x2<Real> R1;
229 Вызывает R1.SetCol(0, ellipse1.axis[0])
230 Вызывает R1.SetCol(1, ellipse1.axis[1])
231 Объявляет — Matrix2x2<Real> D1{ one / (ellipse1.extent[0] * ellipse1.extent[0]), zero, zero, one / (ellipse1.extent[1] * ellipse1.extent[1]) };
236 Объявляет — Matrix2x2<Real> D0NegHalf{ ellipse0.extent[0], zero, zero, ellipse0.extent[1] };
239 Объявляет — Matrix2x2<Real> D0Half{ one / ellipse0.extent[0], zero, zero, one / ellipse0.extent[1] };
242 Объявляет — Vector2<Real> K2 = D0Half*((K1 - K0)*R0);
245 Объявляет — Matrix2x2<Real> R1TR0D0NegHalf = MultiplyATB(R1, R0 * D0NegHalf);
246 Объявляет — Matrix2x2<Real> M2 = MultiplyATB(R1TR0D0NegHalf, D1) * R1TR0D0NegHalf;
249 Объявляет — SymmetricEigensolver2x2<Real> es;
250 Объявляет — std::array<Real, 2> D;
251 Объявляет — std::array<std::array<Real, 2>, 2> evec;
252 Вызывает es(M2(0, 0), M2(0, 1), M2(1, 1), +1, D, evec)
253 Объявляет — Matrix2x2<Real> R;
254 Вызывает R.SetCol(0, evec[0])
255 Вызывает R.SetCol(1, evec[1])
258 Объявляет — Vector2<Real> K = K2 * R;
266 Объявляет — Real minSqrDistance = std::numeric_limits<Real>::max();
267 Объявляет — Real maxSqrDistance = zero;
269 Если (K == Vector2<Real>::Zero())
273   Цикл — for (int i = 0; i < 2; ++i)
275     Объявляет — Real invD = one / D[i];
276     Если (invD < minSqrDistance)
278       Записывает в minSqrDistance значение invD
280     Если (invD > maxSqrDistance)
282       Записывает в maxSqrDistance значение invD
285   Возвращает Classify(minSqrDistance, maxSqrDistance, zero)
293 Объявляет — Real d0 = D[0], d1 = D[1];
294 Объявляет — Real c0 = K[0] * K[0], c1 = K[1] * K[1];
298 Объявляет — std::vector<std::pair<Real, Real>> param(2);
299 Если (d0 >= d1)
301   Записывает в param[0] значение std::make_pair(d0, c0)
302   Записывает в param[1] значение std::make_pair(d1, c1)
304 Иначе
306   Записывает в param[0] значение std::make_pair(d1, c1)
307   Записывает в param[1] значение std::make_pair(d0, c0)
310 Объявляет — std::vector<std::pair<Real, Real>> valid;
311 Вызывает valid.reserve(2)
312 Если (param[0].first > param[1].first)
315   Цикл — for (int i = 0; i < 2; ++i)
317     Если (param[i].second > zero)
319       Вызывает valid.push_back(param[i])
323 Иначе
326   Обновляет param[0].second операцией += с param[1].second
327   Если (param[0].second > zero)
329     Вызывает valid.push_back(param[0])
333 Объявляет — size_t numValid = valid.size();
334 Объявляет — int numRoots = 0;
335 Объявляет — Real roots[4];
336 Если (numValid == 2)
338   Вызывает GetRoots(valid[0].first, valid[1].first, valid[0].second, valid[1].second, numRoots, roots)
341 Иначе
341   Если (numValid == 1)
343     Вызывает GetRoots(valid[0].first, valid[0].second, numRoots, roots)
347 Цикл — for (int i = 0; i < numRoots; ++i)
349   Объявляет — Real s = roots[i];
350   Объявляет — Real p0 = d0 * K[0] * s / (d0 * s - (Real)1);
351   Объявляет — Real p1 = d1 * K[1] * s / (d1 * s - (Real)1);
352   Объявляет — Real sqrDistance = p0 * p0 + p1 * p1;
353   Если (sqrDistance < minSqrDistance)
355     Записывает в minSqrDistance значение sqrDistance
357   Если (sqrDistance > maxSqrDistance)
359     Записывает в maxSqrDistance значение sqrDistance
363 Возвращает Classify(minSqrDistance, maxSqrDistance, d0 * c0 + d1 * c1)
```

<a id="sym-643412"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 367 · function

```
void gte::TIQuery::GetRoots(Real d0,Real c0,int & numRoots,Real * roots)
```

AST · строки 367–377

```
371 Объявляет — Real const one = (Real)1;
372 Объявляет — Real temp = std::sqrt(d0*c0);
373 Объявляет — Real inv = one / d0;
374 Записывает в numRoots значение 2
375 Записывает в roots[0] значение (one - temp) * inv
376 Записывает в roots[1] значение (one + temp) * inv
```

<a id="sym-643413"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 380 · function

```
void gte::TIQuery::GetRoots(Real d0,Real d1,Real c0,Real c1,int & numRoots,Real * roots)
```

AST · строки 380–486

```
386 Объявляет — Real const zero = 0, one = (Real)1;
387 Объявляет — Real d0c0 = d0 * c0;
388 Объявляет — Real d1c1 = d1 * c1;
389 Объявляет — Real sum = d0c0 + d1c1;
390 Объявляет — Real sqrtsum = std::sqrt(sum);
392 Объявляет — std::function<Real(Real)> F = [&one, d0, d1, d0c0, d1c1](Real s) { Real invN0 = one / (d0*s - one); Real invN1 = one / (d1*s - one); Real term0 = d0c0 * invN0 * invN0; Real term1 = d1c1 * invN1 * invN1; Real f = term0 + term1 - one; return f; };
402 Объявляет — std::function<Real(Real)> DF = [&one, d0, d1, d0c0, d1c1](Real s) { Real const two = 2; Real invN0 = one / (d0*s - one); Real invN1 = one / (d1*s - one); Real term0 = d0 * d0c0 * invN0 * invN0 * invN0; Real term1 = d1 * d1c1 * invN1 * invN1 * invN1; Real df = -two * (term0 + term1); return df; };
413 Объявляет — unsigned int const maxIterations = (unsigned int)( 3 + std::numeric_limits<Real>::digits - std::numeric_limits<Real>::min_exponent);
416 Объявляет — unsigned int iterations;
417 Записывает в numRoots значение 0
419 Объявляет — Real invD0 = one / d0;
420 Объявляет — Real invD1 = one / d1;
421 Объявляет — Real smin, smax, s, fval;
425 Записывает в smax значение invD0
426 Записывает в fval значение sum - one
427 Если (fval > zero)
429   Записывает в smin значение (one - sqrtsum) * invD1
430   Записывает в fval значение F(smin)
431   Вызывает LogAssert(fval <= zero, "Unexpected condition.")
433 Иначе
435   Записывает в smin значение zero
437 Записывает в iterations значение RootsBisection<Real>::Find(F, smin, smax, -one, one, maxIterations, s)
439 Записывает в fval значение F(s)
440 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
441 Записывает в roots[numRoots++] значение s
451 Объявляет — Real const oneThird = (Real)(1.0 / 3.0);
452 Объявляет — Real rho = std::pow(d0 * d0c0 / (d1 * d1c1), oneThird);
453 Объявляет — Real smid = (one + rho) / (d0 + rho * d1);
454 Объявляет — Real fmid = F(smid);
455 Если (fmid <= zero)
459   Записывает в iterations значение RootsBisection<Real>::Find(F, invD0, smid, one, -one, maxIterations, s)
461   Записывает в fval значение F(s)
462   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
463   Записывает в roots[numRoots++] значение s
464   Записывает в iterations значение RootsBisection<Real>::Find(F, smid, invD1, -one, one, maxIterations, s)
466   Записывает в fval значение F(s)
467   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
468   Записывает в roots[numRoots++] значение s
470 Иначе
470   Если (fmid == zero)
472     Записывает в roots[numRoots++] значение smid
477 Записывает в smin значение invD1
478 Записывает в smax значение (one + sqrtsum) * invD1
479 Записывает в fval значение F(smax)
480 Вызывает LogAssert(fval <= zero, "Unexpected condition.")
481 Записывает в iterations значение RootsBisection<Real>::Find(F, smin, smax, one, -one, maxIterations, s)
483 Записывает в fval значение F(s)
484 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
485 Записывает в roots[numRoots++] значение s
```

<a id="sym-643414"></a>

## gte::TIQuery::GetRoots::__anon756b004c0302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 393 · function

```
gte::TIQuery::GetRoots::__anon756b004c0302(Real s)
```

Лямбда AST · строки 393–400

```
392 Захват лямбды — [&one, d0, d1, d0c0, d1c1]
394 Объявляет — Real invN0 = one / (d0*s - one);
395 Объявляет — Real invN1 = one / (d1*s - one);
396 Объявляет — Real term0 = d0c0 * invN0 * invN0;
397 Объявляет — Real term1 = d1c1 * invN1 * invN1;
398 Объявляет — Real f = term0 + term1 - one;
399 Возвращает f
```

<a id="sym-643415"></a>

## gte::TIQuery::GetRoots::__anon756b004c0402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 403 · function

```
gte::TIQuery::GetRoots::__anon756b004c0402(Real s)
```

Лямбда AST · строки 403–411

```
402 Захват лямбды — [&one, d0, d1, d0c0, d1c1]
404 Объявляет — Real const two = 2;
405 Объявляет — Real invN0 = one / (d0*s - one);
406 Объявляет — Real invN1 = one / (d1*s - one);
407 Объявляет — Real term0 = d0 * d0c0 * invN0 * invN0 * invN0;
408 Объявляет — Real term1 = d1 * d1c1 * invN1 * invN1 * invN1;
409 Объявляет — Real df = -two * (term0 + term1);
410 Возвращает df
```

<a id="sym-643416"></a>

## gte::TIQuery::Classify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 489 · function

```
int gte::TIQuery::Classify(Real minSqrDistance,Real maxSqrDistance,Real d0c0pd1c1)
```

AST · строки 489–538

```
492 Объявляет — Real const one = (Real)1;
494 Если (maxSqrDistance < one)
496   Возвращает ELLIPSE0_STRICTLY_CONTAINS_ELLIPSE1
498 Иначе
498   Если (maxSqrDistance > one)
500     Если (minSqrDistance < one)
502       Возвращает ELLIPSES_OVERLAP
504     Иначе
504       Если (minSqrDistance > one)
506         Если (d0c0pd1c1 > one)
508           Возвращает ELLIPSES_SEPARATED
510         Иначе
512           Возвращает ELLIPSE1_STRICTLY_CONTAINS_ELLIPSE0
515       Иначе
517         Если (d0c0pd1c1 > one)
519           Возвращает ELLIPSE0_OUTSIDE_ELLIPSE1_BUT_TANGENT
521         Иначе
523           Возвращает ELLIPSE1_CONTAINS_ELLIPSE0_BUT_TANGENT
527   Иначе
529     Если (minSqrDistance < one)
531       Возвращает ELLIPSE0_CONTAINS_ELLIPSE1_BUT_TANGENT
533     Иначе
535       Возвращает ELLIPSES_EQUAL
```

<a id="sym-643417"></a>

## gte::FIQuery::FIQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 545 · function

```
gte::FIQuery::FIQuery()
```

AST · строки 545–553

```
546 Инициализирует — : mZero((Real)0), mOne((Real)1), mTwo((Real)2), mPi((Real)GTE_C_PI), mTwoPi((Real)GTE_C_TWO_PI)
552 Пустое тело функции.
```

<a id="sym-643418"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 561 · function

```
FIQuery<Real,Ellipse2<Real>,Ellipse2<Real>>::Result gte::FIQuery::operator ()(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1)
```

AST · строки 561–589

```
564 Объявляет — Vector2<Real> rCenter, rAxis[2], rSqrExtent;
566 Записывает в rCenter значение { ellipse0.center[0], ellipse0.center[1] }
567 Записывает в rAxis[0] значение { ellipse0.axis[0][0], ellipse0.axis[0][1] }
568 Записывает в rAxis[1] значение { ellipse0.axis[1][0], ellipse0.axis[1][1] }
569 Записывает в rSqrExtent значение { ellipse0.extent[0] * ellipse0.extent[0], ellipse0.extent[1] * ellipse0.extent[1] }
574 Вызывает ToCoefficients(rCenter, rAxis, rSqrExtent, mA)
576 Записывает в rCenter значение { ellipse1.center[0], ellipse1.center[1] }
577 Записывает в rAxis[0] значение { ellipse1.axis[0][0], ellipse1.axis[0][1] }
578 Записывает в rAxis[1] значение { ellipse1.axis[1][0], ellipse1.axis[1][1] }
579 Записывает в rSqrExtent значение { ellipse1.extent[0] * ellipse1.extent[0], ellipse1.extent[1] * ellipse1.extent[1] }
584 Вызывает ToCoefficients(rCenter, rAxis, rSqrExtent, mB)
586 Объявляет — Result result;
587 Вызывает DoRootFinding(result)
588 Возвращает result
```

<a id="sym-643419"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 593 · function

```
FIQuery<Real,Ellipse2<Real>,Ellipse2<Real>>::Result gte::FIQuery::operator ()(Vector2<Real> const & center0,Vector2<Real> const axis0[2],Vector2<Real> const & sqrExtent0,Vector2<Real> const & center1,Vector2<Real> const axis1[2],Vector2<Real> const & sqrExtent1)
```

AST · строки 593–615

```
598 Объявляет — Vector2<Real> rCenter, rAxis[2], rSqrExtent;
600 Записывает в rCenter значение { center0[0], center0[1] }
601 Записывает в rAxis[0] значение { axis0[0][0], axis0[0][1] }
602 Записывает в rAxis[1] значение { axis0[1][0], axis0[1][1] }
603 Записывает в rSqrExtent значение { sqrExtent0[0], sqrExtent0[1] }
604 Вызывает ToCoefficients(rCenter, rAxis, rSqrExtent, mA)
606 Записывает в rCenter значение { center1[0], center1[1] }
607 Записывает в rAxis[0] значение { axis1[0][0], axis1[0][1] }
608 Записывает в rAxis[1] значение { axis1[1][0], axis1[1][1] }
609 Записывает в rSqrExtent значение { sqrExtent1[0], sqrExtent1[1] }
610 Вызывает ToCoefficients(rCenter, rAxis, rSqrExtent, mB)
612 Объявляет — Result result;
613 Вызывает DoRootFinding(result)
614 Возвращает result
```

<a id="sym-643420"></a>

## gte::FIQuery::ToCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 618 · function

```
void gte::FIQuery::ToCoefficients(Vector2<Real> const & center,Vector2<Real> const axis[2],Vector2<Real> const & sqrExtent,std::array<Real,5> & coeff)
```

AST · строки 618–636

```
622 Объявляет — Real denom0 = Dot(axis[0], axis[0]) * sqrExtent[0];
623 Объявляет — Real denom1 = Dot(axis[1], axis[1]) * sqrExtent[1];
624 Объявляет — Matrix2x2<Real> outer0 = OuterProduct(axis[0], axis[0]);
625 Объявляет — Matrix2x2<Real> outer1 = OuterProduct(axis[1], axis[1]);
626 Объявляет — Matrix2x2<Real> A = outer0 / denom0 + outer1 / denom1;
627 Объявляет — Vector2<Real> product = A * center;
628 Объявляет — Vector2<Real> B = -mTwo * product;
629 Объявляет — Real const& denom = A(1, 1);
630 Записывает в coeff[0] значение (Dot(center, product) - mOne) / denom
631 Записывает в coeff[1] значение B[0] / denom
632 Записывает в coeff[2] значение B[1] / denom
633 Записывает в coeff[3] значение A(0, 0) / denom
634 Записывает в coeff[4] значение mTwo * A(0, 1) / denom
```

<a id="sym-643421"></a>

## gte::FIQuery::DoRootFinding

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 639 · function

```
void gte::FIQuery::DoRootFinding(Result & result)
```

AST · строки 639–699

```
642 Объявляет — bool allZero = true;
643 Цикл — for (int i = 0; i < 5; ++i)
645   Записывает в mD[i] значение mA[i] - mB[i]
646   Если (mD[i] != mZero)
648     Записывает в allZero значение false
651 Если (allZero)
653   Записывает в result.intersect значение false
654   Записывает в result.numPoints значение std::numeric_limits<int>::max()
655   Завершает вызов без значения
658 Записывает в result.numPoints значение 0
660 Записывает в mA2Div2 значение mA[2] / mTwo
661 Записывает в mA4Div2 значение mA[4] / mTwo
662 Записывает в mC[0] значение mA[0] - mA2Div2 * mA2Div2
663 Записывает в mC[1] значение mA[1] - mA2Div2 * mA[4]
664 Записывает в mC[2] значение mA[3] - mA4Div2 * mA4Div2
665 Записывает в mE[0] значение mD[0] - mA2Div2 * mD[2]
666 Записывает в mE[1] значение mD[1] - mA2Div2 * mD[4] - mA4Div2 * mD[2]
667 Записывает в mE[2] значение mD[3] - mA4Div2 * mD[4]
669 Если (mD[4] != mZero)
671   Объявляет — Real xbar = -mD[2] / mD[4];
672   Объявляет — Real ebar = mE[0] + xbar * (mE[1] + xbar * mE[2]);
673   Если (ebar != mZero)
675     Вызывает D4NotZeroEBarNotZero(result)
677   Иначе
679     Вызывает D4NotZeroEBarZero(xbar, result)
682 Иначе
682   Если (mD[2] != mZero)
684     Если (mE[2] != mZero)
686       Вызывает D4ZeroD2NotZeroE2NotZero(result)
688     Иначе
690       Вызывает D4ZeroD2NotZeroE2Zero(result)
693   Иначе
695     Вызывает D4ZeroD2Zero(result)
698 Записывает в result.intersect значение (result.numPoints > 0)
```

<a id="sym-643422"></a>

## gte::FIQuery::D4NotZeroEBarNotZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 702 · function

```
void gte::FIQuery::D4NotZeroEBarNotZero(Result & result)
```

AST · строки 702–732

```
706 Объявляет — Real d2d2 = mD[2] * mD[2], d2d4 = mD[2] * mD[4], d4d4 = mD[4] * mD[4];
707 Объявляет — Real e0e0 = mE[0] * mE[0], e0e1 = mE[0] * mE[1], e0e2 = mE[0] * mE[2];
708 Объявляет — Real e1e1 = mE[1] * mE[1], e1e2 = mE[1] * mE[2], e2e2 = mE[2] * mE[2];
709 Объявляет — std::array<Real, 5> f = { mC[0] * d2d2 + e0e0, mC[1] * d2d2 + mTwo * (mC[0] * d2d4 + e0e1), mC[2] * d2d2 + mC[0] * d4d4 + e1e1 + mTwo * (mC[1] * d2d4 + e0e2), mC[1] * d4d4 + mTwo * (mC[2] * d2d4 + e1e2), mC[2] * d4d4 + e2e2 // > 0 };
718 Объявляет — std::map<Real, int> rmMap;
719 Вызывает RootsPolynomial<Real>::template SolveQuartic<Real>(f[0], f[1], f[2], f[3], f[4], rmMap)
724 Перебор — for (auto const& rm : rmMap)
726   Объявляет — Real const& x = rm.first;
727   Объявляет — Real w = -(mE[0] + x * (mE[1] + x * mE[2])) / (mD[2] + mD[4] * x);
728   Объявляет — Real y = w - (mA2Div2 + x * mA4Div2);
729   Записывает в result.points[result.numPoints] значение { x, y }
730   Записывает в result.isTransverse[result.numPoints++] значение (rm.second == 1)
```

<a id="sym-643423"></a>

## gte::FIQuery::D4NotZeroEBarZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 735 · function

```
void gte::FIQuery::D4NotZeroEBarZero(Real const & xbar,Result & result)
```

AST · строки 735–787

```
740 Объявляет — Real translate, w, y;
743 Объявляет — Real ncbar = -(mC[0] + xbar * (mC[1] + xbar * mC[2]));
744 Если (ncbar >= mZero)
746   Записывает в translate значение mA2Div2 + xbar * mA4Div2
747   Записывает в w значение std::sqrt(ncbar)
748   Записывает в y значение w - translate
749   Записывает в result.points[result.numPoints] значение { xbar, y }
750   Если (w > mZero)
752     Записывает в result.isTransverse[result.numPoints++] значение true
753     Записывает в w значение -w
754     Записывает в y значение w - translate
755     Записывает в result.points[result.numPoints] значение { xbar, y }
756     Записывает в result.isTransverse[result.numPoints++] значение true
758   Иначе
760     Записывает в result.isTransverse[result.numPoints++] значение false
765 Объявляет — std::array<Real, 2> h;
766 Записывает в h[1] значение mE[2] / mD[4]
767 Записывает в h[0] значение (mE[1] - mD[2] * h[1]) / mD[4]
768 Объявляет — std::array<Real, 3> f = { mC[0] + h[0] * h[0], mC[1] + mTwo * h[0] * h[1], mC[2] + h[1] * h[1] // > 0 };
775 Объявляет — std::map<Real, int> rmMap;
776 Вызывает RootsPolynomial<Real>::template SolveQuadratic<Real>(f[0], f[1], f[2], rmMap)
778 Перебор — for (auto const& rm : rmMap)
780   Объявляет — Real const& x = rm.first;
781   Записывает в translate значение mA2Div2 + x * mA4Div2
782   Записывает в w значение -(h[0] + x * h[1])
783   Записывает в y значение w - translate
784   Записывает в result.points[result.numPoints] значение { x, y }
785   Записывает в result.isTransverse[result.numPoints++] значение (rm.second == 1)
```

<a id="sym-643424"></a>

## gte::FIQuery::D4ZeroD2NotZeroE2NotZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 790 · function

```
void gte::FIQuery::D4ZeroD2NotZeroE2NotZero(Result & result)
```

AST · строки 790–815

```
793 Объявляет — Real d2d2 = mD[2] * mD[2];
794 Объявляет — std::array<Real, 5> f = { mC[0] * d2d2 + mE[0] * mE[0], mC[1] * d2d2 + mTwo * mE[0] * mE[1], mC[2] * d2d2 + mE[1] * mE[1] + mTwo * mE[0] * mE[2], mTwo * mE[1] * mE[2], mE[2] * mE[2] // > 0 };
803 Объявляет — std::map<Real, int> rmMap;
804 Вызывает RootsPolynomial<Real>::template SolveQuartic<Real>(f[0], f[1], f[2], f[3], f[4], rmMap)
806 Перебор — for (auto const& rm : rmMap)
808   Объявляет — Real const& x = rm.first;
809   Объявляет — Real translate = mA2Div2 + x * mA4Div2;
810   Объявляет — Real w = -(mE[0] + x * (mE[1] + x * mE[2])) / mD[2];
811   Объявляет — Real y = w - translate;
812   Записывает в result.points[result.numPoints] значение { x, y }
813   Записывает в result.isTransverse[result.numPoints++] значение (rm.second == 1)
```

<a id="sym-643425"></a>

## gte::FIQuery::D4ZeroD2NotZeroE2Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 818 · function

```
void gte::FIQuery::D4ZeroD2NotZeroE2Zero(Result & result)
```

AST · строки 818–841

```
821 Объявляет — Real d2d2 = mD[2] * mD[2];
822 Объявляет — std::array<Real, 3> f = { mC[0] * d2d2 + mE[0] * mE[0], mC[1] * d2d2 + mTwo * mE[0] * mE[1], mC[2] * d2d2 + mE[1] * mE[1] };
829 Объявляет — std::map<Real, int> rmMap;
830 Вызывает RootsPolynomial<Real>::template SolveQuadratic<Real>(f[0], f[1], f[2], rmMap)
832 Перебор — for (auto const& rm : rmMap)
834   Объявляет — Real const& x = rm.first;
835   Объявляет — Real translate = mA2Div2 + x * mA4Div2;
836   Объявляет — Real w = -(mE[0] + x * mE[1]) / mD[2];
837   Объявляет — Real y = w - translate;
838   Записывает в result.points[result.numPoints] значение { x, y }
839   Записывает в result.isTransverse[result.numPoints++] значение (rm.second == 1)
```

<a id="sym-643426"></a>

## gte::FIQuery::D4ZeroD2Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 844 · function

```
void gte::FIQuery::D4ZeroD2Zero(Result & result)
```

AST · строки 844–994

```
850 Если (mE[2] != mZero)
854   Объявляет — std::array<Real, 2> f = { mE[0] / mE[2], mE[1] / mE[2] };
856   Объявляет — Real mid = -f[1] / mTwo;
857   Объявляет — Real discr = mid * mid - f[0];
858   Если (discr > mZero)
868     Объявляет — Real sqrtDiscr = std::sqrt(discr);
869     Объявляет — std::array<Real, 2> g = { mC[0] - mC[2] * f[0], mC[1] - mC[2] * f[1] };
875     Если (g[1] > mZero)
878       Объявляет — Real r = -g[0] / g[1] - mid;
881       Если (r >= mZero)
883         Объявляет — Real rsqr = r * r;
884         Если (discr < rsqr)
886           Вызывает SpecialIntersection(mid + sqrtDiscr, true, result)
888         Иначе
888           Если (discr == rsqr)
890             Вызывает SpecialIntersection(mid + sqrtDiscr, false, result)
895       Если (r > mZero)
897         Вызывает SpecialIntersection(mid - sqrtDiscr, true, result)
899       Иначе
901         Объявляет — Real rsqr = r * r;
902         Если (discr > rsqr)
904           Вызывает SpecialIntersection(mid - sqrtDiscr, true, result)
906         Иначе
906           Если (discr == rsqr)
908             Вызывает SpecialIntersection(mid - sqrtDiscr, false, result)
912     Иначе
912       Если (g[1] < mZero)
915         Объявляет — Real r = -g[0] / g[1] - mid;
918         Если (r <= mZero)
920           Объявляет — Real rsqr = r * r;
921           Если (discr < rsqr)
923             Вызывает SpecialIntersection(mid - sqrtDiscr, true, result)
925           Иначе
927             Вызывает SpecialIntersection(mid - sqrtDiscr, false, result)
932         Если (r < mZero)
934           Вызывает SpecialIntersection(mid + sqrtDiscr, true, result)
936         Иначе
938           Объявляет — Real rsqr = r * r;
939           Если (discr > rsqr)
941             Вызывает SpecialIntersection(mid + sqrtDiscr, true, result)
943           Иначе
943             Если (discr == rsqr)
945               Вызывает SpecialIntersection(mid + sqrtDiscr, false, result)
949       Иначе
953         Если (g[0] < mZero)
956           Вызывает SpecialIntersection(mid - sqrtDiscr, true, result)
957           Вызывает SpecialIntersection(mid + sqrtDiscr, true, result)
959         Иначе
959           Если (g[0] == mZero)
962             Вызывает SpecialIntersection(mid - sqrtDiscr, false, result)
963             Вызывает SpecialIntersection(mid + sqrtDiscr, false, result)
967   Иначе
967     Если (discr == mZero)
970       Объявляет — Real nchat = -(mC[0] + mid * (mC[1] + mid * mC[2]));
971       Если (nchat > mZero)
973         Вызывает SpecialIntersection(mid, true, result)
975       Иначе
975         Если (nchat == mZero)
977           Вызывает SpecialIntersection(mid, false, result)
981 Иначе
981   Если (mE[1] != mZero)
983     Объявляет — Real xhat = -mE[0] / mE[1];
984     Объявляет — Real nchat = -(mC[0] + xhat * (mC[1] + xhat * mC[2]));
985     Если (nchat > mZero)
987       Вызывает SpecialIntersection(xhat, true, result)
989     Иначе
989       Если (nchat == mZero)
991         Вызывает SpecialIntersection(xhat, false, result)
```

<a id="sym-643427"></a>

## gte::FIQuery::SpecialIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 997 · function

```
void gte::FIQuery::SpecialIntersection(Real const & x,bool transverse,Result & result)
```

AST · строки 997–1027

```
1000 Если (transverse)
1002   Объявляет — Real translate = mA2Div2 + x * mA4Div2;
1003   Объявляет — Real nc = -(mC[0] + x * (mC[1] + x * mC[2]));
1004   Если (nc < mZero)
1008     Записывает в nc значение mZero
1011   Объявляет — Real w = std::sqrt(nc);
1012   Объявляет — Real y = w - translate;
1013   Записывает в result.points[result.numPoints] значение { x, y }
1014   Записывает в result.isTransverse[result.numPoints++] значение true
1015   Записывает в w значение -w
1016   Записывает в y значение w - translate
1017   Записывает в result.points[result.numPoints] значение { x, y }
1018   Записывает в result.isTransverse[result.numPoints++] значение true
1020 Иначе
1023   Объявляет — Real y = -(mA2Div2 + x * mA4Div2);
1024   Записывает в result.points[result.numPoints] значение { x, y }
1025   Записывает в result.isTransverse[result.numPoints++] значение false
```

<a id="sym-643428"></a>

## gte::FIQuery::AreaOfIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1035 · function

```
FIQuery<Real,Ellipse2<Real>,Ellipse2<Real>>::AreaResult gte::FIQuery::AreaOfIntersection(Ellipse2<Real> const & ellipse0,Ellipse2<Real> const & ellipse1)
```

AST · строки 1035–1058

```
1038 Объявляет — EllipseInfo E0;
1039 Записывает в E0.center значение ellipse0.center
1040 Записывает в E0.axis значение ellipse0.axis
1041 Записывает в E0.extent значение ellipse0.extent
1042 Записывает в E0.sqrExtent значение ellipse0.extent * ellipse0.extent
1043 Вызывает FinishEllipseInfo(E0)
1045 Объявляет — EllipseInfo E1;
1046 Записывает в E1.center значение ellipse1.center
1047 Записывает в E1.axis значение ellipse1.axis
1048 Записывает в E1.extent значение ellipse1.extent
1049 Записывает в E1.sqrExtent значение ellipse1.extent * ellipse0.extent
1050 Вызывает FinishEllipseInfo(E1)
1052 Объявляет — AreaResult ar;
1053 Записывает в ar.configuration значение 0
1054 Записывает в ar.findResult значение operator()(ellipse0, ellipse1)
1055 Записывает в ar.area значение mZero
1056 Вызывает AreaDispatch(E0, E1, ar)
1057 Возвращает ar
```

<a id="sym-643429"></a>

## gte::FIQuery::AreaOfIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1062 · function

```
FIQuery<Real,Ellipse2<Real>,Ellipse2<Real>>::AreaResult gte::FIQuery::AreaOfIntersection(Vector2<Real> const & center0,Vector2<Real> const axis0[2],Vector2<Real> const & sqrExtent0,Vector2<Real> const & center1,Vector2<Real> const axis1[2],Vector2<Real> const & sqrExtent1)
```

AST · строки 1062–1096

```
1067 Объявляет — EllipseInfo E0;
1068 Записывает в E0.center значение center0
1069 Записывает в E0.axis значение { axis0[0], axis0[1] }
1070 Записывает в E0.extent значение { std::sqrt(sqrExtent0[0]), std::sqrt(sqrExtent0[1]) }
1075 Записывает в E0.sqrExtent значение sqrExtent0
1076 Вызывает FinishEllipseInfo(E0)
1078 Объявляет — EllipseInfo E1;
1079 Записывает в E1.center значение center1
1080 Записывает в E1.axis значение { axis1[0], axis1[1] }
1081 Записывает в E1.extent значение { std::sqrt(sqrExtent1[0]), std::sqrt(sqrExtent1[1]) }
1086 Записывает в E1.sqrExtent значение sqrExtent1
1087 Вызывает FinishEllipseInfo(E1)
1089 Объявляет — AreaResult ar;
1090 Записывает в ar.configuration значение 0
1091 Записывает в ar.findResult значение operator()(center0, axis0, sqrExtent0, center1, axis1, sqrExtent1)
1093 Записывает в ar.area значение mZero
1094 Вызывает AreaDispatch(E0, E1, ar)
1095 Возвращает ar
```

<a id="sym-643430"></a>

## gte::FIQuery::FinishEllipseInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1099 · function

```
void gte::FIQuery::FinishEllipseInfo(EllipseInfo & E)
```

AST · строки 1099–1110

```
1102 Записывает в E.M значение OuterProduct(E.axis[0], E.axis[0]) / (E.sqrExtent[0] * Dot(E.axis[0], E.axis[0]))
1104 Обновляет E.M операцией += с OuterProduct(E.axis[1], E.axis[1]) / (E.sqrExtent[1] * Dot(E.axis[1], E.axis[1]))
1106 Записывает в E.AB значение E.extent[0] * E.extent[1]
1107 Записывает в E.halfAB значение E.AB / mTwo
1108 Записывает в E.BpA значение E.extent[1] + E.extent[0]
1109 Записывает в E.BmA значение E.extent[1] - E.extent[0]
```

<a id="sym-643431"></a>

## gte::FIQuery::AreaDispatch

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1113 · function

```
void gte::FIQuery::AreaDispatch(EllipseInfo const & E0,EllipseInfo const & E1,AreaResult & ar)
```

AST · строки 1113–1164

```
1116 Если (ar.findResult.intersect)
1118   Если (ar.findResult.numPoints == 1)
1121     Вызывает AreaCS(E0, E1, ar)
1123   Иначе
1123     Если (ar.findResult.numPoints == 2)
1125       Если (ar.findResult.isTransverse[0])
1128         Вызывает Area2(E0, E1, 0, 1, ar)
1130       Иначе
1134         Вызывает AreaCS(E0, E1, ar)
1137     Иначе
1137       Если (ar.findResult.numPoints == 3)
1141         Если (!ar.findResult.isTransverse[0])
1143           Вызывает Area2(E0, E1, 1, 2, ar)
1145         Иначе
1145           Если (!ar.findResult.isTransverse[1])
1147             Вызывает Area2(E0, E1, 2, 0, ar)
1149           Иначе
1151             Вызывает Area2(E0, E1, 0, 1, ar)
1154       Иначе
1156         Вызывает Area4(E0, E1, ar)
1159 Иначе
1162   Вызывает AreaCS(E0, E1, ar)
```

<a id="sym-643432"></a>

## gte::FIQuery::AreaCS

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1167 · function

```
void gte::FIQuery::AreaCS(EllipseInfo const & E0,EllipseInfo const & E1,AreaResult & ar)
```

AST · строки 1167–1204

```
1170 Если (ar.findResult.numPoints <= 1)
1172   Объявляет — Vector2<Real> diff = E0.center - E1.center;
1173   Объявляет — Real qform0 = Dot(diff, E0.M * diff);
1174   Объявляет — Real qform1 = Dot(diff, E1.M * diff);
1175   Если (qform0 > mOne && qform1 > mOne)
1180     Записывает в ar.configuration значение AreaResult::ELLIPSES_ARE_SEPARATED
1181     Записывает в ar.area значение mZero
1183   Иначе
1187     Если (E0.AB < E1.AB)
1189       Записывает в ar.configuration значение AreaResult::E1_CONTAINS_E0
1190       Записывает в ar.area значение mPi * E0.AB
1192     Иначе
1194       Записывает в ar.configuration значение AreaResult::E0_CONTAINS_E1
1195       Записывает в ar.area значение mPi * E1.AB
1199 Иначе
1201   Записывает в ar.configuration значение AreaResult::ELLIPSES_ARE_EQUAL
1202   Записывает в ar.area значение mPi * E0.AB
```

<a id="sym-643433"></a>

## gte::FIQuery::Area2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1207 · function

```
void gte::FIQuery::Area2(EllipseInfo const & E0,EllipseInfo const & E1,int i0,int i1,AreaResult & ar)
```

AST · строки 1207–1241

```
1211 Записывает в ar.configuration значение AreaResult::ONE_CHORD_REGION
1214 Объявляет — Vector2<Real> const& P0 = ar.findResult.points[i0];
1215 Объявляет — Vector2<Real> const& P1 = ar.findResult.points[i1];
1218 Объявляет — Vector2<Real> P0mC0 = P0 - E0.center, P0mC1 = P0 - E1.center;
1219 Объявляет — Vector2<Real> P1mC0 = P1 - E0.center, P1mC1 = P1 - E1.center;
1223 Объявляет — Vector2<Real> N0 = E0.M * P0mC0, N1 = E1.M * P0mC1;
1224 Объявляет — Real dotperp = DotPerp(N1, N0);
1227 Если (dotperp > mZero)
1230   Записывает в ar.area значение ComputeAreaChordRegion(E0, P0mC0, P1mC0) + ComputeAreaChordRegion(E1, P1mC1, P0mC1)
1234 Иначе
1237   Записывает в ar.area значение ComputeAreaChordRegion(E0, P1mC0, P0mC0) + ComputeAreaChordRegion(E1, P0mC1, P1mC1)
```

<a id="sym-643434"></a>

## gte::FIQuery::Area4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1244 · function

```
void gte::FIQuery::Area4(EllipseInfo const & E0,EllipseInfo const & E1,AreaResult & ar)
```

AST · строки 1244–1307

```
1247 Записывает в ar.configuration значение AreaResult::FOUR_CHORD_REGION
1255 Объявляет — std::multimap<Real, int> ordering;
1256 Объявляет — int i;
1257 Цикл — for (i = 0; i < 4; ++i)
1259   Объявляет — Vector2<Real> PmC = ar.findResult.points[i] - E0.center;
1260   Объявляет — Real x = Dot(E0.axis[0], PmC);
1261   Объявляет — Real y = Dot(E0.axis[1], PmC);
1262   Объявляет — Real theta = std::atan2(y, x);
1263   Вызывает ordering.insert(std::make_pair(theta, i))
1266 Объявляет — std::array<int, 4> permute;
1267 Записывает в i значение 0
1268 Перебор — for (auto const& element : ordering)
1270   Записывает в permute[i++] значение element.second
1274 Объявляет — Vector2<Real> diag20 = ar.findResult.points[permute[2]] - ar.findResult.points[permute[0]];
1276 Объявляет — Vector2<Real> diag31 = ar.findResult.points[permute[3]] - ar.findResult.points[permute[1]];
1278 Записывает в ar.area значение std::abs(DotPerp(diag20, diag31)) / mTwo
1283 Цикл — for (int i0 = 3, i1 = 0; i1 < 4; i0 = i1++)
1286   Объявляет — Vector2<Real> const& P0 = ar.findResult.points[permute[i0]];
1287   Объявляет — Vector2<Real> const& P1 = ar.findResult.points[permute[i1]];
1290   Объявляет — Vector2<Real> P0mC0 = P0 - E0.center, P0mC1 = P0 - E1.center;
1291   Объявляет — Vector2<Real> P1mC0 = P1 - E0.center, P1mC1 = P1 - E1.center;
1294   Объявляет — Vector2<Real> N0 = E0.M * P0mC0, N1 = E1.M * P0mC1;
1295   Объявляет — Real dotperp = DotPerp(N1, N0);
1296   Если (dotperp > mZero)
1299     Обновляет ar.area операцией += с ComputeAreaChordRegion(E0, P0mC0, P1mC0)
1301   Иначе
1304     Обновляет ar.area операцией += с ComputeAreaChordRegion(E1, P0mC1, P1mC1)
```

<a id="sym-643435"></a>

## gte::FIQuery::ComputeAreaChordRegion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1310 · function

```
Real gte::FIQuery::ComputeAreaChordRegion(EllipseInfo const & E,Vector2<Real> const & P0mC,Vector2<Real> const & P1mC)
```

AST · строки 1310–1355

```
1315 Объявляет — Real x0 = Dot(E.axis[0], P0mC);
1316 Объявляет — Real y0 = Dot(E.axis[1], P0mC);
1317 Объявляет — Real theta0 = std::atan2(y0, x0);
1318 Объявляет — Real x1 = Dot(E.axis[0], P1mC);
1319 Объявляет — Real y1 = Dot(E.axis[1], P1mC);
1320 Объявляет — Real theta1 = std::atan2(y1, x1);
1324 Если (theta1 < theta0)
1326   Обновляет theta1 операцией += с mTwoPi
1330 Объявляет — Real triArea = std::abs(DotPerp(P0mC, P1mC)) / mTwo;
1333 Объявляет — Real dtheta = theta1 - theta0;
1334 Объявляет — Real F0, F1, sectorArea;
1335 Если (dtheta <= mPi)
1339   Записывает в F0 значение ComputeIntegral(E, theta0)
1340   Записывает в F1 значение ComputeIntegral(E, theta1)
1341   Записывает в sectorArea значение F1 - F0
1342   Возвращает sectorArea - triArea
1344 Иначе
1349   Обновляет theta0 операцией += с mTwoPi
1350   Записывает в F0 значение ComputeIntegral(E, theta0)
1351   Записывает в F1 значение ComputeIntegral(E, theta1)
1352   Записывает в sectorArea значение F0 - F1
1353   Возвращает mPi * E.AB - (sectorArea - triArea)
```

<a id="sym-643436"></a>

## gte::FIQuery::ComputeIntegral

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipse2Ellipse2.h, строка 1358 · function

```
Real gte::FIQuery::ComputeIntegral(EllipseInfo const & E,Real const & theta)
```

AST · строки 1358–1366

```
1361 Объявляет — Real twoTheta = mTwo * theta;
1362 Объявляет — Real sn = std::sin(twoTheta);
1363 Объявляет — Real cs = std::cos(twoTheta);
1364 Объявляет — Real arg = E.BmA * sn / (E.BpA + E.BmA * cs);
1365 Возвращает E.halfAB * (theta - std::atan(arg))
```

<a id="sym-643437"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 44 · prototype

```
Result gte::TIQuery::operator ()(Ellipsoid3<Real> const & ellipsoid0,Ellipsoid3<Real> const & ellipsoid1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643441)

<a id="sym-643438"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 48 · prototype

```
void gte::TIQuery::GetRoots(Real d0,Real c0,int & numRoots,Real * roots)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643412) · [вариант 2](symbols-0644.md#sym-643442)

Употребления имени в той же области · [строка 338](symbols-0644.md#sym-643411) · [строка 237](symbols-0644.md#sym-643441)

<a id="sym-643439"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 49 · prototype

```
void gte::TIQuery::GetRoots(Real d0,Real d1,Real c0,Real c1,int & numRoots,Real * roots)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643413) · [вариант 2](symbols-0644.md#sym-643443)

Употребления имени в той же области · [строка 338](symbols-0644.md#sym-643411) · [строка 237](symbols-0644.md#sym-643441)

<a id="sym-643440"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 51 · prototype

```
void gte::TIQuery::GetRoots(Real d0,Real d1,Real d2,Real c0,Real c1,Real c2,int & numRoots,Real * roots)
```

[Разбор связанной реализации](symbols-0644.md#sym-643446)

<a id="sym-643441"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 58 · function

```
TIQuery<Real,Ellipsoid3<Real>,Ellipsoid3<Real>>::Result gte::TIQuery::operator ()(Ellipsoid3<Real> const & ellipsoid0,Ellipsoid3<Real> const & ellipsoid1)
```

AST · строки 58–301

```
61 Объявляет — Result result;
63 Объявляет — Real const zero = (Real)0;
64 Объявляет — Real const one = (Real)1;
67 Объявляет — Vector3<Real> K0 = ellipsoid0.center;
68 Объявляет — Matrix3x3<Real> R0;
69 Вызывает R0.SetCol(0, ellipsoid0.axis[0])
70 Вызывает R0.SetCol(1, ellipsoid0.axis[1])
71 Вызывает R0.SetCol(2, ellipsoid0.axis[2])
72 Объявляет — Matrix3x3<Real> D0{ one / (ellipsoid0.extent[0] * ellipsoid0.extent[0]), zero, zero, zero, one / (ellipsoid0.extent[1] * ellipsoid0.extent[1]), zero, zero, zero, one / (ellipsoid0.extent[2] * ellipsoid0.extent[2]) };
78 Объявляет — Vector3<Real> K1 = ellipsoid1.center;
79 Объявляет — Matrix3x3<Real> R1;
80 Вызывает R1.SetCol(0, ellipsoid1.axis[0])
81 Вызывает R1.SetCol(1, ellipsoid1.axis[1])
82 Вызывает R1.SetCol(2, ellipsoid1.axis[2])
83 Объявляет — Matrix3x3<Real> D1{ one / (ellipsoid1.extent[0] * ellipsoid1.extent[0]), zero, zero, zero, one / (ellipsoid1.extent[1] * ellipsoid1.extent[1]), zero, zero, zero, one / (ellipsoid1.extent[2] * ellipsoid1.extent[2]) };
89 Объявляет — Matrix3x3<Real> D0NegHalf{ ellipsoid0.extent[0], zero, zero, zero, ellipsoid0.extent[1], zero, zero, zero, ellipsoid0.extent[2] };
93 Объявляет — Matrix3x3<Real> D0Half{ one / ellipsoid0.extent[0], zero, zero, zero, one / ellipsoid0.extent[1], zero, zero, zero, one / ellipsoid0.extent[2] };
97 Объявляет — Vector3<Real> K2 = D0Half*((K1 - K0)*R0);
100 Объявляет — Matrix3x3<Real> R1TR0D0NegHalf = MultiplyATB(R1, R0*D0NegHalf);
101 Объявляет — Matrix3x3<Real> M2 = MultiplyATB(R1TR0D0NegHalf, D1)*R1TR0D0NegHalf;
104 Объявляет — SymmetricEigensolver3x3<Real> es;
105 Объявляет — std::array<Real, 3> D;
106 Объявляет — std::array<std::array<Real, 3>, 3> evec;
107 Вызывает es(M2(0, 0), M2(0, 1), M2(0, 2), M2(1, 1), M2(1, 2), M2(2, 2), false, +1, D, evec)
109 Объявляет — Matrix3x3<Real> R;
110 Вызывает R.SetCol(0, evec[0])
111 Вызывает R.SetCol(1, evec[1])
112 Вызывает R.SetCol(2, evec[2])
115 Объявляет — Vector3<Real> K = K2*R;
123 Объявляет — Real minSqrDistance = std::numeric_limits<Real>::max();
124 Объявляет — Real maxSqrDistance = zero;
125 Объявляет — int i;
127 Если (K == Vector3<Real>::Zero())
131   Цикл — for (i = 0; i < 3; ++i)
133     Объявляет — Real invD = one / D[i];
134     Если (invD < minSqrDistance)
136       Записывает в minSqrDistance значение invD
138     Если (invD > maxSqrDistance)
140       Записывает в maxSqrDistance значение invD
144   Если (maxSqrDistance < one)
146     Записывает в result.relationship значение ELLIPSOID0_CONTAINS_ELLIPSOID1
148   Иначе
148     Если (minSqrDistance >(Real)1)
150       Записывает в result.relationship значение ELLIPSOID1_CONTAINS_ELLIPSOID0
152     Иначе
154       Записывает в result.relationship значение ELLIPSOIDS_INTERSECTING
156   Записывает в result.intersect значение true
157   Возвращает result
165 Объявляет — Real d0 = D[0], d1 = D[1], d2 = D[2];
166 Объявляет — Real c0 = K[0] * K[0], c1 = K[1] * K[1], c2 = K[2] * K[2];
170 Объявляет — std::vector<std::pair<Real, Real>> param(3);
171 Записывает в param[0] значение std::make_pair(d0, c0)
172 Записывает в param[1] значение std::make_pair(d1, c1)
173 Записывает в param[2] значение std::make_pair(d2, c2)
174 Вызывает std::sort(param.begin(), param.end(), std::greater<std::pair<Real, Real>>())
177 Объявляет — std::vector<std::pair<Real, Real>> valid;
178 Вызывает valid.reserve(3)
179 Если (param[0].first > param[1].first)
181   Если (param[1].first > param[2].first)
184     Цикл — for (i = 0; i < 3; ++i)
186       Если (param[i].second >(Real)0)
188         Вызывает valid.push_back(param[i])
192   Иначе
195     Если (param[0].second > (Real)0)
197       Вызывает valid.push_back(param[0])
199     Обновляет param[1].second операцией += с param[0].second
200     Если (param[1].second > (Real)0)
202       Вызывает valid.push_back(param[1])
206 Иначе
208   Если (param[1].first > param[2].first)
211     Обновляет param[0].second операцией += с param[1].second
212     Если (param[0].second > (Real)0)
214       Вызывает valid.push_back(param[0])
216     Если (param[2].second > (Real)0)
218       Вызывает valid.push_back(param[2])
221   Иначе
224     Обновляет param[0].second операцией += с param[1].second + param[2].second
225     Если (param[0].second > (Real)0)
227       Вызывает valid.push_back(param[0])
232 Объявляет — size_t numValid = valid.size();
233 Объявляет — int numRoots;
234 Объявляет — Real roots[6];
235 Если (numValid == 3)
237   Вызывает GetRoots(valid[0].first, valid[1].first, valid[2].first, valid[0].second, valid[1].second, valid[2].second, numRoots, roots)
241 Иначе
241   Если (numValid == 2)
243     Вызывает GetRoots(valid[0].first, valid[1].first, valid[0].second, valid[1].second, numRoots, roots)
246   Иначе
246     Если (numValid == 1)
248       Вызывает GetRoots(valid[0].first, valid[0].second, numRoots, roots)
250     Иначе
253       Вызывает LogError("Unexpected condition.")
254       Записывает в result.intersect значение true
255       Записывает в result.relationship значение ELLIPSOIDS_INTERSECTING
256       Возвращает result
259 Цикл — for (i = 0; i < numRoots; ++i)
261   Объявляет — Real s = roots[i];
262   Объявляет — Real p0 = d0*K[0] * s / (d0 * s - (Real)1);
263   Объявляет — Real p1 = d1*K[1] * s / (d1 * s - (Real)1);
264   Объявляет — Real p2 = d2*K[2] * s / (d2 * s - (Real)1);
265   Объявляет — Real sqrDistance = p0 * p0 + p1 * p1 + p2 * p2;
266   Если (sqrDistance < minSqrDistance)
268     Записывает в minSqrDistance значение sqrDistance
270   Если (sqrDistance > maxSqrDistance)
272     Записывает в maxSqrDistance значение sqrDistance
276 Если (maxSqrDistance < one)
278   Записывает в result.intersect значение true
279   Записывает в result.relationship значение ELLIPSOID0_CONTAINS_ELLIPSOID1
281 Иначе
281   Если (minSqrDistance >(Real)1)
283     Если (d0 * c0 + d1 * c1 + d2 * c2 > one)
285       Записывает в result.intersect значение false
286       Записывает в result.relationship значение ELLIPSOIDS_SEPARATED
288     Иначе
290       Записывает в result.intersect значение true
291       Записывает в result.relationship значение ELLIPSOID1_CONTAINS_ELLIPSOID0
294   Иначе
296     Записывает в result.intersect значение true
297     Записывает в result.relationship значение ELLIPSOIDS_INTERSECTING
300 Возвращает result
```

<a id="sym-643442"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 304 · function

```
void gte::TIQuery::GetRoots(Real d0,Real c0,int & numRoots,Real * roots)
```

AST · строки 304–314

```
308 Объявляет — Real const one = (Real)1;
309 Объявляет — Real temp = std::sqrt(d0*c0);
310 Объявляет — Real inv = one / d0;
311 Записывает в numRoots значение 2
312 Записывает в roots[0] значение (one - temp) * inv
313 Записывает в roots[1] значение (one + temp) * inv
```

<a id="sym-643443"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 317 · function

```
void gte::TIQuery::GetRoots(Real d0,Real d1,Real c0,Real c1,int & numRoots,Real * roots)
```

AST · строки 317–410

```
323 Объявляет — Real const zero = (Real)0;
324 Объявляет — Real const one = (Real)1;
325 Объявляет — Real const two = (Real)2;
326 Объявляет — Real d0c0 = d0 * c0;
327 Объявляет — Real d1c1 = d1 * c1;
329 Объявляет — std::function<Real(Real)> F = [&one, d0, d1, d0c0, d1c1](Real s) { Real invN0 = one / (d0*s - one); Real invN1 = one / (d1*s - one); Real term0 = d0c0 * invN0 * invN0; Real term1 = d1c1 * invN1 * invN1; Real f = term0 + term1 - one; return f; };
339 Объявляет — std::function<Real(Real)> DF = [&one, &two, d0, d1, d0c0, d1c1](Real s) { Real invN0 = one / (d0*s - one); Real invN1 = one / (d1*s - one); Real term0 = d0 * d0c0 * invN0 * invN0 * invN0; Real term1 = d1 * d1c1 * invN1 * invN1 * invN1; Real df = -two * (term0 + term1); return df; };
349 Объявляет — unsigned int const maxIterations = 1024;
350 Объявляет — unsigned int iterations;
351 Записывает в numRoots значение 0
354 Объявляет — Real const epsilon = (Real)0.001;
355 Объявляет — Real multiplier0 = std::sqrt(two / (one - epsilon));
356 Объявляет — Real multiplier1 = std::sqrt(one / (one + epsilon));
357 Объявляет — Real sqrtd0c0 = std::sqrt(d0c0);
358 Объявляет — Real sqrtd1c1 = std::sqrt(d1c1);
359 Объявляет — Real invD0 = one / d0;
360 Объявляет — Real invD1 = one / d1;
361 Объявляет — Real temp0, temp1, smin, smax, s;
364 Записывает в temp0 значение (one - multiplier0 * sqrtd0c0) * invD0
365 Записывает в temp1 значение (one - multiplier0 * sqrtd1c1) * invD1
366 Записывает в smin значение std::min(temp0, temp1)
367 Вызывает LogAssert(F(smin) < zero, "Unexpected condition.")
368 Записывает в smax значение (one - multiplier1*sqrtd0c0)*invD0
369 Вызывает LogAssert(F(smax) > zero, "Unexpected condition.")
370 Записывает в iterations значение RootsBisection<Real>::Find(F, smin, smax, maxIterations, s)
371 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
372 Записывает в roots[numRoots++] значение s
382 Объявляет — Real smid;
383 Записывает в iterations значение RootsBisection<Real>::Find(DF, invD0, invD1, -one, one, maxIterations, smid)
385 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
386 Если (F(smid) < zero)
390   Записывает в iterations значение RootsBisection<Real>::Find(F, invD0, smid, one, -one, maxIterations, s)
392   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
393   Записывает в roots[numRoots++] значение s
394   Записывает в iterations значение RootsBisection<Real>::Find(F, smid, invD1, -one, one, maxIterations, s)
396   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
397   Записывает в roots[numRoots++] значение s
401 Записывает в temp0 значение (one + multiplier0 * sqrtd0c0) * invD0
402 Записывает в temp1 значение (one + multiplier0 * sqrtd1c1) * invD1
403 Записывает в smax значение std::max(temp0, temp1)
404 Вызывает LogAssert(F(smax) < zero, "Unexpected condition.")
405 Записывает в smin значение (one + multiplier1 * sqrtd1c1) * invD1
406 Вызывает LogAssert(F(smin) > zero, "Unexpected condition.")
407 Записывает в iterations значение RootsBisection<Real>::Find(F, smin, smax, maxIterations, s)
408 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
409 Записывает в roots[numRoots++] значение s
```

<a id="sym-643444"></a>

## gte::TIQuery::GetRoots::__anon0f971afc0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 330 · function

```
gte::TIQuery::GetRoots::__anon0f971afc0202(Real s)
```

Лямбда AST · строки 330–337

```
329 Захват лямбды — [&one, d0, d1, d0c0, d1c1]
331 Объявляет — Real invN0 = one / (d0*s - one);
332 Объявляет — Real invN1 = one / (d1*s - one);
333 Объявляет — Real term0 = d0c0 * invN0 * invN0;
334 Объявляет — Real term1 = d1c1 * invN1 * invN1;
335 Объявляет — Real f = term0 + term1 - one;
336 Возвращает f
```

<a id="sym-643445"></a>

## gte::TIQuery::GetRoots::__anon0f971afc0302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 340 · function

```
gte::TIQuery::GetRoots::__anon0f971afc0302(Real s)
```

Лямбда AST · строки 340–347

```
339 Захват лямбды — [&one, &two, d0, d1, d0c0, d1c1]
341 Объявляет — Real invN0 = one / (d0*s - one);
342 Объявляет — Real invN1 = one / (d1*s - one);
343 Объявляет — Real term0 = d0 * d0c0 * invN0 * invN0 * invN0;
344 Объявляет — Real term1 = d1 * d1c1 * invN1 * invN1 * invN1;
345 Объявляет — Real df = -two * (term0 + term1);
346 Возвращает df
```

<a id="sym-643446"></a>

## gte::TIQuery::GetRoots

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 413 · function

```
void gte::TIQuery::GetRoots(Real d0,Real d1,Real d2,Real c0,Real c1,Real c2,int & numRoots,Real * roots)
```

AST · строки 413–541

```
419 Объявляет — Real const zero = (Real)0;
420 Объявляет — Real const one = (Real)1;
421 Объявляет — Real const three = (Real)3;
422 Объявляет — Real d0c0 = d0 * c0;
423 Объявляет — Real d1c1 = d1 * c1;
424 Объявляет — Real d2c2 = d2 * c2;
426 Объявляет — std::function<Real(Real)> F = [&one, d0, d1, d2, d0c0, d1c1, d2c2](Real s) { Real invN0 = one / (d0*s - one); Real invN1 = one / (d1*s - one); Real invN2 = one / (d2*s - one); Real term0 = d0c0 * invN0 * invN0; Real term1 = d1c1 * invN1 * invN1; Real term2 = d2c2 * invN2 * invN2; Real f = term0 + term1 + term2 - one; return f; };
438 Объявляет — std::function<Real(Real)> DF = [&one, d0, d1, d2, d0c0, d1c1, d2c2](Real s) { Real const two = (Real)2; Real invN0 = one / (d0*s - one); Real invN1 = one / (d1*s - one); Real invN2 = one / (d2*s - one); Real term0 = d0 * d0c0 * invN0 * invN0 * invN0; Real term1 = d1 * d1c1 * invN1 * invN1 * invN1; Real term2 = d2 * d2c2 * invN2 * invN2 * invN2; Real df = -two * (term0 + term1 + term2); return df; };
451 Объявляет — unsigned int const maxIterations = 1024;
452 Объявляет — unsigned int iterations;
453 Записывает в numRoots значение 0
456 Объявляет — Real epsilon = (Real)0.001;
457 Объявляет — Real multiplier0 = std::sqrt(three / (one - epsilon));
458 Объявляет — Real multiplier1 = std::sqrt(one / (one + epsilon));
459 Объявляет — Real sqrtd0c0 = std::sqrt(d0c0);
460 Объявляет — Real sqrtd1c1 = std::sqrt(d1c1);
461 Объявляет — Real sqrtd2c2 = std::sqrt(d2c2);
462 Объявляет — Real invD0 = one / d0;
463 Объявляет — Real invD1 = one / d1;
464 Объявляет — Real invD2 = one / d2;
465 Объявляет — Real temp0, temp1, temp2, smin, smax, s;
468 Записывает в temp0 значение (one - multiplier0*sqrtd0c0)*invD0
469 Записывает в temp1 значение (one - multiplier0*sqrtd1c1)*invD1
470 Записывает в temp2 значение (one - multiplier0*sqrtd2c2)*invD2
471 Записывает в smin значение std::min(std::min(temp0, temp1), temp2)
472 Вызывает LogAssert(F(smin) < zero, "Unexpected condition.")
473 Записывает в smax значение (one - multiplier1*sqrtd0c0)*invD0
474 Вызывает LogAssert(F(smax) > zero, "Unexpected condition.")
475 Записывает в iterations значение RootsBisection<Real>::Find(F, smin, smax, maxIterations, s)
476 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
477 Записывает в roots[numRoots++] значение s
487 Объявляет — Real smid;
488 Записывает в iterations значение RootsBisection<Real>::Find(DF, invD0, invD1, -one, one, maxIterations, smid)
490 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
491 Если (F(smid) < zero)
495   Записывает в iterations значение RootsBisection<Real>::Find(F, invD0, smid, one, -one, maxIterations, s)
497   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
498   Записывает в roots[numRoots++] значение s
499   Записывает в iterations значение RootsBisection<Real>::Find(F, smid, invD1, -one, one, maxIterations, s)
501   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
502   Записывает в roots[numRoots++] значение s
513 Записывает в iterations значение RootsBisection<Real>::Find(DF, invD1, invD2, -one, one, maxIterations, smid)
515 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
516 Если (F(smid) < zero)
520   Записывает в iterations значение RootsBisection<Real>::Find(F, invD1, smid, one, -one, maxIterations, s)
522   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
523   Записывает в roots[numRoots++] значение s
524   Записывает в iterations значение RootsBisection<Real>::Find(F, smid, invD2, -one, one, maxIterations, s)
526   Вызывает LogAssert(iterations > 0, "Unexpected condition.")
527   Записывает в roots[numRoots++] значение s
531 Записывает в temp0 значение (one + multiplier0*sqrtd0c0)*invD0
532 Записывает в temp1 значение (one + multiplier0*sqrtd1c1)*invD1
533 Записывает в temp2 значение (one + multiplier0*sqrtd2c2)*invD2
534 Записывает в smax значение std::max(std::max(temp0, temp1), temp2)
535 Вызывает LogAssert(F(smax) < zero, "Unexpected condition.")
536 Записывает в smin значение (one + multiplier1*sqrtd2c2)*invD2
537 Вызывает LogAssert(F(smin) > zero, "Unexpected condition.")
538 Записывает в iterations значение RootsBisection<Real>::Find(F, smin, smax, maxIterations, s)
539 Вызывает LogAssert(iterations > 0, "Unexpected condition.")
540 Записывает в roots[numRoots++] значение s
```

<a id="sym-643447"></a>

## gte::TIQuery::GetRoots::__anon0f971afc0402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 427 · function

```
gte::TIQuery::GetRoots::__anon0f971afc0402(Real s)
```

Лямбда AST · строки 427–436

```
426 Захват лямбды — [&one, d0, d1, d2, d0c0, d1c1, d2c2]
428 Объявляет — Real invN0 = one / (d0*s - one);
429 Объявляет — Real invN1 = one / (d1*s - one);
430 Объявляет — Real invN2 = one / (d2*s - one);
431 Объявляет — Real term0 = d0c0 * invN0 * invN0;
432 Объявляет — Real term1 = d1c1 * invN1 * invN1;
433 Объявляет — Real term2 = d2c2 * invN2 * invN2;
434 Объявляет — Real f = term0 + term1 + term2 - one;
435 Возвращает f
```

<a id="sym-643448"></a>

## gte::TIQuery::GetRoots::__anon0f971afc0502

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrEllipsoid3Ellipsoid3.h, строка 439 · function

```
gte::TIQuery::GetRoots::__anon0f971afc0502(Real s)
```

Лямбда AST · строки 439–449

```
438 Захват лямбды — [&one, d0, d1, d2, d0c0, d1c1, d2c2]
440 Объявляет — Real const two = (Real)2;
441 Объявляет — Real invN0 = one / (d0*s - one);
442 Объявляет — Real invN1 = one / (d1*s - one);
443 Объявляет — Real invN2 = one / (d2*s - one);
444 Объявляет — Real term0 = d0 * d0c0 * invN0 * invN0 * invN0;
445 Объявляет — Real term1 = d1 * d1c1 * invN1 * invN1 * invN1;
446 Объявляет — Real term2 = d2 * d2c2 * invN2 * invN2 * invN2;
447 Объявляет — Real df = -two * (term0 + term1 + term2);
448 Возвращает df
```

<a id="sym-643449"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace2Polygon2.h, строка 35 · prototype

```
Result gte::FIQuery::operator ()(Halfspace<2,Real> const & halfspace,std::vector<Vector2<Real>> const & polygon)
```

Реализация для этой записи пока не установлена.

<a id="sym-643450"></a>

## gte::FIQuery::vector::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace2Polygon2.h, строка 42 · function

```
FIQuery<Real,Halfspace<2,Real>,std::vector<Vector2<Real>>>::Result gte::FIQuery::vector::operator ()(Halfspace<2,Real> const & halfspace,std::vector<Vector2<Real>> const & polygon)
```

AST · строки 42–165

```
45 Объявляет — Result result;
49 Объявляет — int const numVertices = static_cast<int>(polygon.size());
50 Объявляет — std::vector<Real> distance(numVertices);
51 Объявляет — int positive = 0, negative = 0, positiveIndex = -1;
52 Цикл — for (int i = 0; i < numVertices; ++i)
54   Записывает в distance[i] значение Dot(halfspace.normal, polygon[i]) - halfspace.constant
55   Если (distance[i] > (Real)0)
57     Операция — ++positive
58     Если (positiveIndex == -1)
60       Записывает в positiveIndex значение i
63   Иначе
63     Если (distance[i] < (Real)0)
65       Операция — ++negative
69 Если (positive == 0)
72   Записывает в result.intersect значение false
73   Возвращает result
76 Если (negative == 0)
80   Записывает в result.intersect значение true
81   Возвращает result
85 Объявляет — Vector2<Real> vertex;
86 Объявляет — int curr, prev;
87 Объявляет — Real t;
89 Если (positiveIndex > 0)
92   Записывает в curr значение positiveIndex
93   Записывает в prev значение curr - 1
94   Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
95   Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
96   Вызывает result.polygon.push_back(vertex)
99   Цикл с условием — while (curr < numVertices && distance[curr] >(Real)0)
101     Вызывает result.polygon.push_back(polygon[curr++])
105   Если (curr < numVertices)
107     Записывает в prev значение curr - 1
109   Иначе
111     Записывает в curr значение 0
112     Записывает в prev значение numVertices - 1
114   Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
115   Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
116   Вызывает result.polygon.push_back(vertex)
118 Иначе
121   Записывает в curr значение 0
122   Цикл с условием — while (curr < numVertices && distance[curr] >(Real)0)
124     Вызывает result.polygon.push_back(polygon[curr++])
128   Записывает в prev значение curr - 1
129   Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
130   Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
131   Вызывает result.polygon.push_back(vertex)
134   Цикл с условием — while (curr < numVertices && distance[curr] <= (Real)0)
136     Операция — curr++
140   Если (curr < numVertices)
142     Записывает в prev значение curr - 1
143     Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
144     Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
145     Вызывает result.polygon.push_back(vertex)
148     Цикл с условием — while (curr < numVertices && distance[curr] >(Real)0)
150       Вызывает result.polygon.push_back(polygon[curr++])
153   Иначе
155     Записывает в curr значение 0
156     Записывает в prev значение numVertices - 1
157     Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
158     Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
159     Вызывает result.polygon.push_back(vertex)
163 Записывает в result.intersect значение true
164 Возвращает result
```

<a id="sym-643451"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Capsule3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643452)

<a id="sym-643452"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Capsule3.h, строка 37 · function

```
TIQuery<Real,Halfspace3<Real>,Capsule3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Capsule3<Real> const & capsule)
```

AST · строки 37–53

```
40 Объявляет — Result result;
44 Объявляет — Real e0 = Dot(halfspace.normal, capsule.segment.p[0]) - halfspace.constant;
46 Объявляет — Real e1 = Dot(halfspace.normal, capsule.segment.p[1]) - halfspace.constant;
51 Записывает в result.intersect значение (std::max(e0, e1) + capsule.radius >= (Real)0)
52 Возвращает result
```

<a id="sym-643453"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Cylinder3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643454)

<a id="sym-643454"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Cylinder3.h, строка 37 · function

```
TIQuery<Real,Halfspace3<Real>,Cylinder3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Cylinder3<Real> const & cylinder)
```

AST · строки 37–57

```
40 Объявляет — Result result;
46 Объявляет — Real center = Dot(halfspace.normal, cylinder.axis.origin) - halfspace.constant;
48 Объявляет — Real absNdW = std::abs(Dot(halfspace.normal, cylinder.axis.direction));
49 Объявляет — Real root = std::sqrt(std::max((Real)1, (Real)1 - absNdW * absNdW));
50 Объявляет — Real tmax = center + cylinder.radius*root + ((Real)0.5)*cylinder.height*absNdW;
55 Записывает в result.intersect значение (tmax >= (Real)0)
56 Возвращает result
```

<a id="sym-643455"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Ellipsoid3.h, строка 31 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643456)

<a id="sym-643456"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Ellipsoid3.h, строка 38 · function

```
TIQuery<Real,Halfspace3<Real>,Ellipsoid3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 38–55

```
43 Объявляет — Result result;
44 Объявляет — Matrix3x3<Real> MInverse;
45 Вызывает ellipsoid.GetMInverse(MInverse)
46 Объявляет — Real discr = Dot(halfspace.normal, MInverse * halfspace.normal);
47 Объявляет — Real extent = std::sqrt(std::max(discr, (Real)0));
48 Объявляет — Real center = Dot(halfspace.normal, ellipsoid.center) - halfspace.constant;
49 Объявляет — Real tmax = center + extent;
53 Записывает в result.intersect значение (tmax >= (Real)0)
54 Возвращает result
```

<a id="sym-643457"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3OrientedBox3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643458)

<a id="sym-643458"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3OrientedBox3.h, строка 37 · function

```
TIQuery<Real,Halfspace3<Real>,OrientedBox3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,OrientedBox3<Real> const & box)
```

AST · строки 37–56

```
40 Объявляет — Result result;
44 Объявляет — Real center = Dot(halfspace.normal, box.center) - halfspace.constant;
47 Объявляет — Real radius = std::abs(box.extent[0] * Dot(halfspace.normal, box.axis[0])) + std::abs(box.extent[1] * Dot(halfspace.normal, box.axis[1])) + std::abs(box.extent[2] * Dot(halfspace.normal, box.axis[2]));
54 Записывает в result.intersect значение (center + radius >= (Real)0)
55 Возвращает result
```

<a id="sym-643459"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Segment3.h, строка 31 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Segment3<Real> const & segment)
```

[Разбор связанной реализации](symbols-0644.md#sym-643461)

<a id="sym-643460"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Segment3.h, строка 50 · prototype

```
Result gte::FIQuery::operator ()(Halfspace3<Real> const & halfspace,Segment3<Real> const & segment)
```

[Разбор связанной реализации](symbols-0644.md#sym-643462)

<a id="sym-643461"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Segment3.h, строка 57 · function

```
TIQuery<Real,Halfspace3<Real>,Segment3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Segment3<Real> const & segment)
```

AST · строки 57–74

```
60 Объявляет — Result result;
64 Объявляет — Real s[2];
65 Цикл — for (int i = 0; i < 2; ++i)
67   Записывает в s[i] значение Dot(halfspace.normal, segment.p[i]) - halfspace.constant
72 Записывает в result.intersect значение (std::max(s[0], s[1]) >= (Real)0)
73 Возвращает result
```

<a id="sym-643462"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Segment3.h, строка 78 · function

```
FIQuery<Real,Halfspace3<Real>,Segment3<Real>>::Result gte::FIQuery::operator ()(Halfspace3<Real> const & halfspace,Segment3<Real> const & segment)
```

AST · строки 78–154

```
94 Объявляет — Real s[3];
95 Объявляет — int numPositive = 0, numNegative = 0, numZero = 0;
96 Цикл — for (int i = 0; i < 2; ++i)
98   Записывает в s[i] значение Dot(halfspace.normal, segment.p[i]) - halfspace.constant
99   Если (s[i] >(Real)0)
101     Операция — ++numPositive
103   Иначе
103     Если (s[i] < (Real)0)
105       Операция — ++numNegative
107     Иначе
109       Операция — ++numZero
113 Объявляет — Result result;
115 Если (numNegative == 0)
118   Записывает в result.intersect значение true
119   Записывает в result.numPoints значение 2
120   Записывает в result.point[0] значение segment.p[0]
121   Записывает в result.point[1] значение segment.p[1]
123 Иначе
123   Если (numNegative == 1)
125     Записывает в result.intersect значение true
126     Записывает в result.numPoints значение 1
127     Если (numPositive == 1)
130       Записывает в result.point[0] значение segment.p[0] + (s[0] / (s[0] - s[1]))*(segment.p[1] - segment.p[0])
133     Иначе
136       Если (s[0] == (Real)0)
138         Записывает в result.point[0] значение segment.p[0]
140       Иначе
142         Записывает в result.point[0] значение segment.p[1]
146   Иначе
149     Записывает в result.intersect значение false
150     Записывает в result.numPoints значение 0
153 Возвращает result
```

<a id="sym-643463"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Sphere3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643464)

<a id="sym-643464"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Sphere3.h, строка 37 · function

```
TIQuery<Real,Halfspace3<Real>,Sphere3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Sphere3<Real> const & sphere)
```

AST · строки 37–50

```
40 Объявляет — Result result;
44 Объявляет — Real center = Dot(halfspace.normal, sphere.center) - halfspace.constant;
48 Записывает в result.intersect значение (center + sphere.radius >= (Real)0)
49 Возвращает result
```

<a id="sym-643465"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Triangle3.h, строка 31 · prototype

```
Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643467)

<a id="sym-643466"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Triangle3.h, строка 50 · prototype

```
Result gte::FIQuery::operator ()(Halfspace3<Real> const & halfspace,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643468)

<a id="sym-643467"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Triangle3.h, строка 57 · function

```
TIQuery<Real,Halfspace3<Real>,Triangle3<Real>>::Result gte::TIQuery::operator ()(Halfspace3<Real> const & halfspace,Triangle3<Real> const & triangle)
```

AST · строки 57–74

```
60 Объявляет — Result result;
64 Объявляет — Real s[3];
65 Цикл — for (int i = 0; i < 3; ++i)
67   Записывает в s[i] значение Dot(halfspace.normal, triangle.v[i]) - halfspace.constant
72 Записывает в result.intersect значение (std::max(std::max(s[0], s[1]), s[2]) >= (Real)0)
73 Возвращает result
```

<a id="sym-643468"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrHalfspace3Triangle3.h, строка 78 · function

```
FIQuery<Real,Halfspace3<Real>,Triangle3<Real>>::Result gte::FIQuery::operator ()(Halfspace3<Real> const & halfspace,Triangle3<Real> const & triangle)
```

AST · строки 78–239

```
81 Объявляет — Result result;
100 Объявляет — Real s[3];
101 Объявляет — int numPositive = 0, numNegative = 0, numZero = 0;
102 Цикл — for (int i = 0; i < 3; ++i)
104   Записывает в s[i] значение Dot(halfspace.normal, triangle.v[i]) - halfspace.constant
105   Если (s[i] >(Real)0)
107     Операция — ++numPositive
109   Иначе
109     Если (s[i] < (Real)0)
111       Операция — ++numNegative
113     Иначе
115       Операция — ++numZero
119 Если (numNegative == 0)
122   Записывает в result.intersect значение true
123   Записывает в result.numPoints значение 3
124   Записывает в result.point[0] значение triangle.v[0]
125   Записывает в result.point[1] значение triangle.v[1]
126   Записывает в result.point[2] значение triangle.v[2]
128 Иначе
128   Если (numNegative == 1)
130     Записывает в result.intersect значение true
131     Если (numPositive == 2)
135       Записывает в result.numPoints значение 4
136       Цикл — for (int i0 = 0; i0 < 3; ++i0)
138         Если (s[i0] < (Real)0)
140           Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
141           Записывает в result.point[0] значение triangle.v[i1]
142           Записывает в result.point[1] значение triangle.v[i2]
143           Объявляет — Real t2 = s[i2] / (s[i2] - s[i0]);
144           Объявляет — Real t0 = s[i0] / (s[i0] - s[i1]);
145           Записывает в result.point[2] значение triangle.v[i2] + t2 * (triangle.v[i0] - triangle.v[i2])
147           Записывает в result.point[3] значение triangle.v[i0] + t0 * (triangle.v[i1] - triangle.v[i0])
149           Выходит из ближайшего цикла или switch — break;
153     Иначе
153       Если (numPositive == 1)
157         Записывает в result.numPoints значение 3
158         Цикл — for (int i0 = 0; i0 < 3; ++i0)
160           Если (s[i0] == (Real)0)
162             Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
163             Записывает в result.point[0] значение triangle.v[i0]
164             Объявляет — Real t1 = s[i1] / (s[i1] - s[i2]);
165             Объявляет — Vector3<Real> p = triangle.v[i1] + t1 * (triangle.v[i2] - triangle.v[i1]);
167             Если (s[i1] >(Real)0)
169               Записывает в result.point[1] значение triangle.v[i1]
170               Записывает в result.point[2] значение p
172             Иначе
174               Записывает в result.point[1] значение p
175               Записывает в result.point[2] значение triangle.v[i2]
177             Выходит из ближайшего цикла или switch — break;
181       Иначе
184         Записывает в result.numPoints значение 0
185         Цикл — for (int i = 0; i < 3; ++i)
187           Если (s[i] == (Real)0)
189             Записывает в result.point[result.numPoints++] значение triangle.v[i]
194   Иначе
194     Если (numNegative == 2)
196       Записывает в result.intersect значение true
197       Если (numPositive == 1)
200         Записывает в result.numPoints значение 3
201         Цикл — for (int i0 = 0; i0 < 3; ++i0)
203           Если (s[i0] >(Real)0)
205             Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
206             Записывает в result.point[0] значение triangle.v[i0]
207             Объявляет — Real t0 = s[i0] / (s[i0] - s[i1]);
208             Объявляет — Real t2 = s[i2] / (s[i2] - s[i0]);
209             Записывает в result.point[1] значение triangle.v[i0] + t0 * (triangle.v[i1] - triangle.v[i0])
211             Записывает в result.point[2] значение triangle.v[i2] + t2 * (triangle.v[i0] - triangle.v[i2])
213             Выходит из ближайшего цикла или switch — break;
217       Иначе
220         Записывает в result.numPoints значение 1
221         Цикл — for (int i = 0; i < 3; ++i)
223           Если (s[i] == (Real)0)
225             Записывает в result.point[0] значение triangle.v[i]
226             Выходит из ближайшего цикла или switch — break;
231     Иначе
234       Записывает в result.intersect значение false
235       Записывает в result.numPoints значение 0
238 Возвращает result
```

<a id="sym-643469"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 45 · prototype

```
Result gte::TIQuery::operator ()(std::array<Real,2> const & interval0,std::array<Real,2> const & interval1)
```

Комментарий исходника

```
Static query.
```

<a id="sym-643470"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 49 · prototype

```
Result gte::TIQuery::operator ()(Real maxTime,std::array<Real,2> const & interval0,Real speed0,std::array<Real,2> const & interval1,Real speed1)
```

Комментарий исходника

```
Dynamic query.  Current time is 0, maxTime > 0 is required.
```

<a id="sym-643471"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 85 · prototype

```
Result gte::FIQuery::operator ()(std::array<Real,2> const & interval0,std::array<Real,2> const & interval1)
```

Комментарий исходника

```
Static query.
```

<a id="sym-643472"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 89 · prototype

```
Result gte::FIQuery::operator ()(Real maxTime,std::array<Real,2> const & interval0,Real speed0,std::array<Real,2> const & interval1,Real speed1)
```

Комментарий исходника

```
Dynamic query.  Current time is 0, maxTime > 0 is required.
```

<a id="sym-643473"></a>

## gte::TIQuery::array::array::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 105 · function

```
TIQuery<Real,std::array<Real,2>,std::array<Real,2>>::Result gte::TIQuery::array::array::operator ()(std::array<Real,2> const & interval0,std::array<Real,2> const & interval1)
```

AST · строки 105–113

```
109 Объявляет — Result result;
110 Записывает в result.intersect значение interval0[0] <= interval1[1] && interval0[1] >= interval1[0]
112 Возвращает result
```

<a id="sym-643474"></a>

## gte::TIQuery::array::array::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 117 · function

```
TIQuery<Real,std::array<Real,2>,std::array<Real,2>>::Result gte::TIQuery::array::array::operator ()(Real maxTime,std::array<Real,2> const & interval0,Real speed0,std::array<Real,2> const & interval1,Real speed1)
```

AST · строки 117–179

```
121 Объявляет — Result result;
123 Если (interval0[1] < interval1[0])
126   Объявляет — Real diffSpeed = speed0 - speed1;
127   Если (diffSpeed > (Real)0)
131     Объявляет — Real diffPos = interval1[0] - interval0[1];
132     Объявляет — Real invDiffSpeed = ((Real)1) / diffSpeed;
133     Записывает в result.intersect значение (diffPos <= maxTime*diffSpeed)
134     Записывает в result.firstTime значение diffPos*invDiffSpeed
135     Записывает в result.lastTime значение (interval1[1] - interval0[0])*invDiffSpeed
136     Возвращает result
139 Иначе
139   Если (interval0[0] > interval1[1])
142     Объявляет — Real diffSpeed = speed1 - speed0;
143     Если (diffSpeed > (Real)0)
147       Объявляет — Real diffPos = interval0[0] - interval1[1];
148       Объявляет — Real invDiffSpeed = ((Real)1) / diffSpeed;
149       Записывает в result.intersect значение (diffPos <= maxTime*diffSpeed)
150       Записывает в result.firstTime значение diffPos*invDiffSpeed
151       Записывает в result.lastTime значение (interval0[1] - interval1[0])*invDiffSpeed
152       Возвращает result
155   Иначе
158     Записывает в result.intersect значение true
159     Записывает в result.firstTime значение (Real)0
160     Если (speed1 > speed0)
162       Записывает в result.lastTime значение (interval0[1] - interval1[0])/(speed1 - speed0)
164     Иначе
164       Если (speed1 < speed0)
166         Записывает в result.lastTime значение (interval1[1] - interval0[0])/(speed0 - speed1)
168       Иначе
170         Записывает в result.lastTime значение std::numeric_limits<Real>::max()
172     Возвращает result
175 Записывает в result.intersect значение false
176 Записывает в result.firstTime значение std::numeric_limits<Real>::max()
177 Записывает в result.lastTime значение -std::numeric_limits<Real>::max()
178 Возвращает result
```

<a id="sym-643475"></a>

## gte::FIQuery::array::array::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 185 · function

```
FIQuery<Real,std::array<Real,2>,std::array<Real,2>>::Result gte::FIQuery::array::array::operator ()(std::array<Real,2> const & interval0,std::array<Real,2> const & interval1)
```

AST · строки 185–229

```
189 Объявляет — Result result;
190 Записывает в result.firstTime значение std::numeric_limits<Real>::max()
191 Записывает в result.lastTime значение -std::numeric_limits<Real>::max()
193 Если (interval0[1] < interval1[0] || interval0[0] > interval1[1])
195   Записывает в result.numIntersections значение 0
196   Записывает в result.overlap[0] значение std::numeric_limits<Real>::max()
197   Записывает в result.overlap[1] значение -std::numeric_limits<Real>::max()
199 Иначе
199   Если (interval0[1] > interval1[0])
201     Если (interval0[0] < interval1[1])
203       Записывает в result.numIntersections значение 2
204       Записывает в result.overlap[0] значение (interval0[0] < interval1[0] ? interval1[0] : interval0[0])
206       Записывает в result.overlap[1] значение (interval0[1] > interval1[1] ? interval1[1] : interval0[1])
208       Если (result.overlap[0] == result.overlap[1])
210         Записывает в result.numIntersections значение 1
213     Иначе
215       Записывает в result.numIntersections значение 1
216       Записывает в result.overlap[0] значение interval0[0]
217       Записывает в result.overlap[1] значение result.overlap[0]
220   Иначе
222     Записывает в result.numIntersections значение 1
223     Записывает в result.overlap[0] значение interval0[1]
224     Записывает в result.overlap[1] значение result.overlap[0]
227 Записывает в result.intersect значение (result.numIntersections > 0)
228 Возвращает result
```

<a id="sym-643476"></a>

## gte::FIQuery::array::array::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrIntervals.h, строка 233 · function

```
FIQuery<Real,std::array<Real,2>,std::array<Real,2>>::Result gte::FIQuery::array::array::operator ()(Real maxTime,std::array<Real,2> const & interval0,Real speed0,std::array<Real,2> const & interval1,Real speed1)
```

AST · строки 233–328

```
237 Объявляет — Result result;
239 Если (interval0[1] < interval1[0])
242   Объявляет — Real diffSpeed = speed0 - speed1;
243   Если (diffSpeed > (Real)0)
247     Объявляет — Real diffPos = interval1[0] - interval0[1];
248     Объявляет — Real invDiffSpeed = ((Real)1) / diffSpeed;
249     Записывает в result.intersect значение (diffPos <= maxTime*diffSpeed)
250     Записывает в result.numIntersections значение 1
251     Записывает в result.firstTime значение diffPos*invDiffSpeed
252     Записывает в result.lastTime значение (interval1[1] - interval0[0])*invDiffSpeed
253     Записывает в result.overlap[0] значение interval0[0] + result.firstTime*speed0
254     Записывает в result.overlap[1] значение result.overlap[0]
255     Возвращает result
258 Иначе
258   Если (interval0[0] > interval1[1])
261     Объявляет — Real diffSpeed = speed1 - speed0;
262     Если (diffSpeed > (Real)0)
266       Объявляет — Real diffPos = interval0[0] - interval1[1];
267       Объявляет — Real invDiffSpeed = ((Real)1) / diffSpeed;
268       Записывает в result.intersect значение (diffPos <= maxTime*diffSpeed)
269       Записывает в result.numIntersections значение 1
270       Записывает в result.firstTime значение diffPos*invDiffSpeed
271       Записывает в result.lastTime значение (interval0[1] - interval1[0])*invDiffSpeed
272       Записывает в result.overlap[0] значение interval1[1] + result.firstTime*speed1
273       Записывает в result.overlap[1] значение result.overlap[0]
274       Возвращает result
277   Иначе
280     Записывает в result.intersect значение true
281     Записывает в result.firstTime значение (Real)0
282     Если (speed1 > speed0)
284       Записывает в result.lastTime значение (interval0[1] - interval1[0]) / (speed1 - speed0)
286     Иначе
286       Если (speed1 < speed0)
288         Записывает в result.lastTime значение (interval1[1] - interval0[0]) / (speed0 - speed1)
290       Иначе
292         Записывает в result.lastTime значение std::numeric_limits<Real>::max()
295     Если (interval0[1] > interval1[0])
297       Если (interval0[0] < interval1[1])
299         Записывает в result.numIntersections значение 2
300         Записывает в result.overlap[0] значение (interval0[0] < interval1[0] ? interval1[0] : interval0[0])
302         Записывает в result.overlap[1] значение (interval0[1] > interval1[1] ? interval1[1] : interval0[1])
305       Иначе
307         Записывает в result.numIntersections значение 1
308         Записывает в result.overlap[0] значение interval0[0]
309         Записывает в result.overlap[1] значение result.overlap[0]
312     Иначе
314       Записывает в result.numIntersections значение 1
315       Записывает в result.overlap[0] значение interval0[1]
316       Записывает в result.overlap[1] значение result.overlap[0]
318     Возвращает result
321 Записывает в result.intersect значение false
322 Записывает в result.numIntersections значение 0
323 Записывает в result.overlap[0] значение std::numeric_limits<Real>::max()
324 Записывает в result.overlap[1] значение -std::numeric_limits<Real>::max()
325 Записывает в result.firstTime значение std::numeric_limits<Real>::max()
326 Записывает в result.lastTime значение -std::numeric_limits<Real>::max()
327 Возвращает result
```

<a id="sym-643477"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 35 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,AlignedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643482)

<a id="sym-643478"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 38 · prototype

```
void gte::TIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Vector2<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643483)

<a id="sym-643479"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 55 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,AlignedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643484)

<a id="sym-643480"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 58 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Vector2<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643485)

<a id="sym-643481"></a>

## gte::FIQuery::Clip

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 67 · prototype

```
bool gte::FIQuery::Clip(Real denom,Real numer,Real & t0,Real & t1)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643486) · [вариант 2](symbols-0644.md#sym-643523)

Комментарий исходника

```
Test whether the current clipped segment intersects the current test
plane.  If the return value is 'true', the segment does intersect the
plane and is clipped; otherwise, the segment is culled (no intersection
with box).
```

<a id="sym-643482"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 73 · function

```
TIQuery<Real,Line2<Real>,AlignedBox2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,AlignedBox2<Real> const & box)
```

AST · строки 73–87

```
78 Объявляет — Vector2<Real> boxCenter, boxExtent;
79 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
82 Объявляет — Vector2<Real> lineOrigin = line.origin - boxCenter;
84 Объявляет — Result result;
85 Вызывает DoQuery(lineOrigin, line.direction, boxExtent, result)
86 Возвращает result
```

<a id="sym-643483"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 90 · function

```
void gte::TIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Vector2<Real> const & boxExtent,Result & result)
```

AST · строки 90–99

```
94 Объявляет — Real LHS = std::abs(DotPerp(lineDirection, lineOrigin));
95 Объявляет — Real RHS = boxExtent[0] * std::abs(lineDirection[1]) + boxExtent[1] * std::abs(lineDirection[0]);
98 Записывает в result.intersect значение (LHS <= RHS)
```

<a id="sym-643484"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 103 · function

```
FIQuery<Real,Line2<Real>,AlignedBox2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,AlignedBox2<Real> const & box)
```

AST · строки 103–121

```
108 Объявляет — Vector2<Real> boxCenter, boxExtent;
109 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
112 Объявляет — Vector2<Real> lineOrigin = line.origin - boxCenter;
114 Объявляет — Result result;
115 Вызывает DoQuery(lineOrigin, line.direction, boxExtent, result)
116 Цикл — for (int i = 0; i < result.numIntersections; ++i)
118   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
120 Возвращает result
```

<a id="sym-643485"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 124 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Vector2<Real> const & boxExtent,Result & result)
```

AST · строки 124–159

```
134 Объявляет — Real t0 = -std::numeric_limits<Real>::max();
135 Объявляет — Real t1 = std::numeric_limits<Real>::max();
136 Если (Clip(+lineDirection[0], -lineOrigin[0] - boxExtent[0], t0, t1) && Clip(-lineDirection[0], +lineOrigin[0] - boxExtent[0], t0, t1) && Clip(+lineDirection[1], -lineOrigin[1] - boxExtent[1], t0, t1) && Clip(-lineDirection[1], +lineOrigin[1] - boxExtent[1], t0, t1))
141   Записывает в result.intersect значение true
142   Если (t1 > t0)
144     Записывает в result.numIntersections значение 2
145     Записывает в result.parameter[0] значение t0
146     Записывает в result.parameter[1] значение t1
148   Иначе
150     Записывает в result.numIntersections значение 1
151     Записывает в result.parameter[0] значение t0
152     Записывает в result.parameter[1] значение t0
154   Завершает вызов без значения
157 Записывает в result.intersect значение false
158 Записывает в result.numIntersections значение 0
```

<a id="sym-643486"></a>

## gte::FIQuery::Clip

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2AlignedBox2.h, строка 162 · function

```
bool gte::FIQuery::Clip(Real denom,Real numer,Real & t0,Real & t1)
```

AST · строки 162–193

```
165 Если (denom > (Real)0)
167   Если (numer > denom*t1)
169     Возвращает false
171   Если (numer > denom*t0)
173     Записывает в t0 значение numer / denom
175   Возвращает true
177 Иначе
177   Если (denom < (Real)0)
179     Если (numer > denom*t0)
181       Возвращает false
183     Если (numer > denom*t1)
185       Записывает в t1 значение numer / denom
187     Возвращает true
189   Иначе
191     Возвращает numer <= (Real)0
```

<a id="sym-643487"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Arc2.h, строка 27 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643489)

<a id="sym-643488"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Arc2.h, строка 42 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643490)

<a id="sym-643489"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Arc2.h, строка 48 · function

```
TIQuery<Real,Line2<Real>,Arc2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,Arc2<Real> const & arc)
```

AST · строки 48–56

```
51 Объявляет — Result result;
52 Объявляет — FIQuery<Real, Line2<Real>, Arc2<Real>> laQuery;
53 Объявляет — auto laResult = laQuery(line, arc);
54 Записывает в result.intersect значение laResult.intersect
55 Возвращает result
```

<a id="sym-643490"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Arc2.h, строка 60 · function

```
FIQuery<Real,Line2<Real>,Arc2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,Arc2<Real> const & arc)
```

AST · строки 60–91

```
63 Объявляет — Result result;
65 Объявляет — FIQuery<Real, Line2<Real>, Circle2<Real>> lcQuery;
66 Объявляет — Circle2<Real> circle(arc.center, arc.radius);
67 Объявляет — auto lcResult = lcQuery(line, circle);
68 Если (lcResult.intersect)
71   Записывает в result.numIntersections значение 0
72   Цикл — for (int i = 0; i < lcResult.numIntersections; ++i)
74     Если (arc.Contains(lcResult.point[i]))
76       Записывает в result.intersect значение true
77       Записывает в result.parameter[result.numIntersections] значение lcResult.parameter[i]
79       Записывает в result.point[result.numIntersections++] значение lcResult.point[i]
84 Иначе
86   Записывает в result.intersect значение false
87   Записывает в result.numIntersections значение 0
90 Возвращает result
```

<a id="sym-643491"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Circle2.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,Circle2<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643494)

<a id="sym-643492"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Circle2.h, строка 45 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,Circle2<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643495)

<a id="sym-643493"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Circle2.h, строка 48 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Circle2<Real> const & circle,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643496)

<a id="sym-643494"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Circle2.h, строка 56 · function

```
TIQuery<Real,Line2<Real>,Circle2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,Circle2<Real> const & circle)
```

AST · строки 56–64

```
59 Объявляет — Result result;
60 Объявляет — DCPQuery<Real, Vector2<Real>, Line2<Real>> plQuery;
61 Объявляет — auto plResult = plQuery(circle.center, line);
62 Записывает в result.intersect значение (plResult.distance <= circle.radius)
63 Возвращает result
```

<a id="sym-643495"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Circle2.h, строка 68 · function

```
FIQuery<Real,Line2<Real>,Circle2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,Circle2<Real> const & circle)
```

AST · строки 68–78

```
71 Объявляет — Result result;
72 Вызывает DoQuery(line.origin, line.direction, circle, result)
73 Цикл — for (int i = 0; i < result.numIntersections; ++i)
75   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
77 Возвращает result
```

<a id="sym-643496"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Circle2.h, строка 81 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Circle2<Real> const & circle,Result & result)
```

AST · строки 81–115

```
92 Объявляет — Vector2<Real> diff = lineOrigin - circle.center;
93 Объявляет — Real a0 = Dot(diff, diff) - circle.radius * circle.radius;
94 Объявляет — Real a1 = Dot(lineDirection, diff);
95 Объявляет — Real discr = a1 * a1 - a0;
96 Если (discr > (Real)0)
98   Объявляет — Real root = std::sqrt(discr);
99   Записывает в result.intersect значение true
100   Записывает в result.numIntersections значение 2
101   Записывает в result.parameter[0] значение -a1 - root
102   Записывает в result.parameter[1] значение -a1 + root
104 Иначе
104   Если (discr < (Real)0)
106     Записывает в result.intersect значение false
107     Записывает в result.numIntersections значение 0
109   Иначе
111     Записывает в result.intersect значение true
112     Записывает в result.numIntersections значение 1
113     Записывает в result.parameter[0] значение -a1
```

<a id="sym-643497"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Line2.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line0,Line2<Real> const & line1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643499)

<a id="sym-643498"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Line2.h, строка 58 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line0,Line2<Real> const & line1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643500)

<a id="sym-643499"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Line2.h, строка 64 · function

```
TIQuery<Real,Line2<Real>,Line2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line0,Line2<Real> const & line1)
```

AST · строки 64–105

```
67 Объявляет — Result result;
77 Объявляет — Vector2<Real> diff = line1.origin - line0.origin;
78 Объявляет — Real D0DotPerpD1 = DotPerp(line0.direction, line1.direction);
79 Если (D0DotPerpD1 != (Real)0)
82   Записывает в result.intersect значение true
83   Записывает в result.numIntersections значение 1
85 Иначе
88   Вызывает Normalize(diff)
89   Объявляет — Real diffNDotPerpD1 = DotPerp(diff, line1.direction);
90   Если (diffNDotPerpD1 != (Real)0)
93     Записывает в result.intersect значение false
94     Записывает в result.numIntersections значение 0
96   Иначе
99     Записывает в result.intersect значение true
100     Записывает в result.numIntersections значение std::numeric_limits<int>::max()
104 Возвращает result
```

<a id="sym-643500"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Line2.h, строка 109 · function

```
FIQuery<Real,Line2<Real>,Line2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line0,Line2<Real> const & line1)
```

AST · строки 109–163

```
112 Объявляет — Result result;
122 Объявляет — Vector2<Real> diff = line1.origin - line0.origin;
123 Объявляет — Real D0DotPerpD1 = DotPerp(line0.direction, line1.direction);
124 Если (D0DotPerpD1 != (Real)0)
127   Записывает в result.intersect значение true
128   Записывает в result.numIntersections значение 1
129   Объявляет — Real invD0DotPerpD1 = ((Real)1) / D0DotPerpD1;
130   Объявляет — Real diffDotPerpD0 = DotPerp(diff, line0.direction);
131   Объявляет — Real diffDotPerpD1 = DotPerp(diff, line1.direction);
132   Объявляет — Real s0 = diffDotPerpD1*invD0DotPerpD1;
133   Объявляет — Real s1 = diffDotPerpD0*invD0DotPerpD1;
134   Записывает в result.line0Parameter[0] значение s0
135   Записывает в result.line1Parameter[0] значение s1
136   Записывает в result.point значение line0.origin + s0 * line0.direction
138 Иначе
141   Вызывает Normalize(diff)
142   Объявляет — Real diffNDotPerpD1 = DotPerp(diff, line1.direction);
143   Если (std::abs(diffNDotPerpD1) != (Real)0)
146     Записывает в result.intersect значение false
147     Записывает в result.numIntersections значение 0
149   Иначе
152     Записывает в result.intersect значение true
153     Записывает в result.numIntersections значение std::numeric_limits<int>::max()
154     Объявляет — Real maxReal = std::numeric_limits<Real>::max();
155     Записывает в result.line0Parameter[0] значение -maxReal
156     Записывает в result.line0Parameter[1] значение +maxReal
157     Записывает в result.line1Parameter[0] значение -maxReal
158     Записывает в result.line1Parameter[1] значение +maxReal
162 Возвращает result
```

<a id="sym-643501"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2OrientedBox2.h, строка 35 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643503)

<a id="sym-643502"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2OrientedBox2.h, строка 51 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643504)

<a id="sym-643503"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2OrientedBox2.h, строка 57 · function

```
TIQuery<Real,Line2<Real>,OrientedBox2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,OrientedBox2<Real> const & box)
```

AST · строки 57–76

```
61 Объявляет — Vector2<Real> diff = line.origin - box.center;
62 Объявляет — Vector2<Real> lineOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
67 Объявляет — Vector2<Real> lineDirection { Dot(line.direction, box.axis[0]), Dot(line.direction, box.axis[1]) };
73 Объявляет — Result result;
74 Вызывает this->DoQuery(lineOrigin, lineDirection, box.extent, result)
75 Возвращает result
```

<a id="sym-643504"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2OrientedBox2.h, строка 80 · function

```
FIQuery<Real,Line2<Real>,OrientedBox2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,OrientedBox2<Real> const & box)
```

AST · строки 80–103

```
84 Объявляет — Vector2<Real> diff = line.origin - box.center;
85 Объявляет — Vector2<Real> lineOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
90 Объявляет — Vector2<Real> lineDirection { Dot(line.direction, box.axis[0]), Dot(line.direction, box.axis[1]) };
96 Объявляет — Result result;
97 Вызывает this->DoQuery(lineOrigin, lineDirection, box.extent, result)
98 Цикл — for (int i = 0; i < result.numIntersections; ++i)
100   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
102 Возвращает result
```

<a id="sym-643505"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Ray2.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,Ray2<Real> const & ray)
```

[Разбор связанной реализации](symbols-0644.md#sym-643507)

<a id="sym-643506"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Ray2.h, строка 57 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,Ray2<Real> const & ray)
```

[Разбор связанной реализации](symbols-0644.md#sym-643508)

<a id="sym-643507"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Ray2.h, строка 63 · function

```
TIQuery<Real,Line2<Real>,Ray2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,Ray2<Real> const & ray)
```

AST · строки 63–89

```
66 Объявляет — Result result;
67 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
68 Объявляет — auto llResult = llQuery(line, Line2<Real>(ray.origin, ray.direction));
69 Если (llResult.numIntersections == 1)
72   Если (llResult.line1Parameter[0] >= (Real)0)
74     Записывает в result.intersect значение true
75     Записывает в result.numIntersections значение 1
77   Иначе
79     Записывает в result.intersect значение false
80     Записывает в result.numIntersections значение 0
83 Иначе
85   Записывает в result.intersect значение llResult.intersect
86   Записывает в result.numIntersections значение llResult.numIntersections
88 Возвращает result
```

<a id="sym-643508"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Ray2.h, строка 93 · function

```
FIQuery<Real,Line2<Real>,Ray2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,Ray2<Real> const & ray)
```

AST · строки 93–132

```
96 Объявляет — Result result;
97 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
98 Объявляет — auto llResult = llQuery(line, Line2<Real>(ray.origin, ray.direction));
99 Если (llResult.numIntersections == 1)
102   Если (llResult.line1Parameter[0] >= (Real)0)
104     Записывает в result.intersect значение true
105     Записывает в result.numIntersections значение 1
106     Записывает в result.lineParameter[0] значение llResult.line0Parameter[0]
107     Записывает в result.rayParameter[0] значение llResult.line1Parameter[0]
108     Записывает в result.point значение llResult.point
110   Иначе
112     Записывает в result.intersect значение false
113     Записывает в result.numIntersections значение 0
116 Иначе
116   Если (llResult.numIntersections == std::numeric_limits<int>::max())
118     Записывает в result.intersect значение true
119     Записывает в result.numIntersections значение std::numeric_limits<int>::max()
120     Объявляет — Real maxReal = std::numeric_limits<Real>::max();
121     Записывает в result.lineParameter[0] значение -maxReal
122     Записывает в result.lineParameter[1] значение +maxReal
123     Записывает в result.rayParameter[0] значение (Real)0
124     Записывает в result.rayParameter[1] значение +maxReal
126   Иначе
128     Записывает в result.intersect значение false
129     Записывает в result.numIntersections значение 0
131 Возвращает result
```

<a id="sym-643509"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Segment2.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,Segment2<Real> const & segment)
```

[Разбор связанной реализации](symbols-0644.md#sym-643511)

<a id="sym-643510"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Segment2.h, строка 57 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,Segment2<Real> const & segment)
```

[Разбор связанной реализации](symbols-0644.md#sym-643512)

<a id="sym-643511"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Segment2.h, строка 63 · function

```
TIQuery<Real,Line2<Real>,Segment2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,Segment2<Real> const & segment)
```

AST · строки 63–93

```
66 Объявляет — Result result;
67 Объявляет — Vector2<Real> segOrigin, segDirection;
68 Объявляет — Real segExtent;
69 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
71 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
72 Объявляет — auto llResult = llQuery(line, Line2<Real>(segOrigin, segDirection));
73 Если (llResult.numIntersections == 1)
76   Если (std::abs(llResult.line1Parameter[0]) <= segExtent)
78     Записывает в result.intersect значение true
79     Записывает в result.numIntersections значение 1
81   Иначе
83     Записывает в result.intersect значение false
84     Записывает в result.numIntersections значение 0
87 Иначе
89   Записывает в result.intersect значение llResult.intersect
90   Записывает в result.numIntersections значение llResult.numIntersections
92 Возвращает result
```

<a id="sym-643512"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Segment2.h, строка 97 · function

```
FIQuery<Real,Line2<Real>,Segment2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,Segment2<Real> const & segment)
```

AST · строки 97–140

```
100 Объявляет — Result result;
101 Объявляет — Vector2<Real> segOrigin, segDirection;
102 Объявляет — Real segExtent;
103 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
105 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
106 Объявляет — auto llResult = llQuery(line, Line2<Real>(segOrigin, segDirection));
107 Если (llResult.numIntersections == 1)
110   Если (std::abs(llResult.line1Parameter[0]) <= segExtent)
112     Записывает в result.intersect значение true
113     Записывает в result.numIntersections значение 1
114     Записывает в result.lineParameter[0] значение llResult.line0Parameter[0]
115     Записывает в result.segmentParameter[0] значение llResult.line1Parameter[0]
116     Записывает в result.point значение llResult.point
118   Иначе
120     Записывает в result.intersect значение false
121     Записывает в result.numIntersections значение 0
124 Иначе
124   Если (llResult.numIntersections == std::numeric_limits<int>::max())
126     Записывает в result.intersect значение true
127     Записывает в result.numIntersections значение std::numeric_limits<int>::max()
128     Объявляет — Real maxReal = std::numeric_limits<Real>::max();
129     Записывает в result.lineParameter[0] значение -maxReal
130     Записывает в result.lineParameter[1] значение +maxReal
131     Записывает в result.segmentParameter[0] значение -segExtent
132     Записывает в result.segmentParameter[1] значение +segExtent
134   Иначе
136     Записывает в result.intersect значение false
137     Записывает в result.numIntersections значение 0
139 Возвращает result
```

<a id="sym-643513"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Triangle2.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Line2<Real> const & line,Triangle2<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643516)

<a id="sym-643514"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Triangle2.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Line2<Real> const & line,Triangle2<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643517)

<a id="sym-643515"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Triangle2.h, строка 50 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Triangle2<Real> const & triangle,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643518)

<a id="sym-643516"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Triangle2.h, строка 58 · function

```
TIQuery<Real,Line2<Real>,Triangle2<Real>>::Result gte::TIQuery::operator ()(Line2<Real> const & line,Triangle2<Real> const & triangle)
```

AST · строки 58–105

```
61 Объявляет — Result result;
80 Объявляет — Real s[3];
81 Объявляет — int numPositive = 0, numNegative = 0, numZero = 0;
82 Цикл — for (int i = 0; i < 3; ++i)
84   Объявляет — Vector2<Real> diff = triangle.v[i] - line.origin;
85   Записывает в s[i] значение DotPerp(line.direction, diff)
86   Если (s[i] >(Real)0)
88     Операция — ++numPositive
90   Иначе
90     Если (s[i] < (Real)0)
92       Операция — ++numNegative
94     Иначе
96       Операция — ++numZero
100 Записывает в result.intersect значение (numZero == 0 && (numPositive == 0 || numNegative == 0)) || (numZero == 3)
104 Возвращает result
```

<a id="sym-643517"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Triangle2.h, строка 109 · function

```
FIQuery<Real,Line2<Real>,Triangle2<Real>>::Result gte::FIQuery::operator ()(Line2<Real> const & line,Triangle2<Real> const & triangle)
```

AST · строки 109–119

```
112 Объявляет — Result result;
113 Вызывает DoQuery(line.origin, line.direction, triangle, result)
114 Цикл — for (int i = 0; i < result.numIntersections; ++i)
116   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
118 Возвращает result
```

<a id="sym-643518"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine2Triangle2.h, строка 122 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & lineOrigin,Vector2<Real> const & lineDirection,Triangle2<Real> const & triangle,Result & result)
```

AST · строки 122–240

```
143 Объявляет — Real s[3];
144 Объявляет — int numPositive = 0, numNegative = 0, numZero = 0;
145 Цикл — for (int i = 0; i < 3; ++i)
147   Объявляет — Vector2<Real> diff = triangle.v[i] - lineOrigin;
148   Записывает в s[i] значение DotPerp(lineDirection, diff)
149   Если (s[i] >(Real)0)
151     Операция — ++numPositive
153   Иначе
153     Если (s[i] < (Real)0)
155       Операция — ++numNegative
157     Иначе
159       Операция — ++numZero
163 Если (numZero == 0 && numPositive > 0 && numNegative > 0)
165   Записывает в result.intersect значение true
166   Записывает в result.numIntersections значение 2
167   Объявляет — Real sign = (Real)3 - numPositive * (Real)2;
168   Цикл — for (int i0 = 0; i0 < 3; ++i0)
170     Если (sign * s[i0] >(Real)0)
172       Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
173       Объявляет — Real s1 = s[i1] / (s[i1] - s[i0]);
174       Объявляет — Vector2<Real> p1 = (triangle.v[i1] - lineOrigin) + s1 * (triangle.v[i0] - triangle.v[i1]);
176       Записывает в result.parameter[0] значение Dot(lineDirection, p1)
177       Объявляет — Real s2 = s[i2] / (s[i2] - s[i0]);
178       Объявляет — Vector2<Real> p2 = (triangle.v[i2] - lineOrigin) + s2 * (triangle.v[i0] - triangle.v[i2]);
180       Записывает в result.parameter[1] значение Dot(lineDirection, p2)
181       Выходит из ближайшего цикла или switch — break;
184   Завершает вызов без значения
187 Если (numZero == 1)
189   Записывает в result.intersect значение true
190   Цикл — for (int i0 = 0; i0 < 3; ++i0)
192     Если (s[i0] == (Real)0)
194       Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
195       Записывает в result.parameter[0] значение Dot(lineDirection, triangle.v[i0] - lineOrigin)
197       Если (numPositive == 2 || numNegative == 2)
199         Записывает в result.numIntersections значение 1
202         Записывает в result.parameter[1] значение result.parameter[0]
204       Иначе
206         Записывает в result.numIntersections значение 2
207         Объявляет — Real s1 = s[i1] / (s[i1] - s[i2]);
208         Объявляет — Vector2<Real> p1 = (triangle.v[i1] - lineOrigin) + s1 * (triangle.v[i2] - triangle.v[i1]);
210         Записывает в result.parameter[1] значение Dot(lineDirection, p1)
212       Выходит из ближайшего цикла или switch — break;
215   Завершает вызов без значения
218 Если (numZero == 2)
220   Записывает в result.intersect значение true
221   Записывает в result.numIntersections значение 2
222   Цикл — for (int i0 = 0; i0 < 3; ++i0)
224     Если (s[i0] != (Real)0)
226       Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
227       Записывает в result.parameter[0] значение Dot(lineDirection, triangle.v[i1] - lineOrigin)
229       Записывает в result.parameter[1] значение Dot(lineDirection, triangle.v[i2] - lineOrigin)
231       Выходит из ближайшего цикла или switch — break;
234   Завершает вызов без значения
238 Записывает в result.intersect значение false
239 Записывает в result.numIntersections значение 0
```

<a id="sym-643519"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3AlignedBox3.h, строка 34 · function

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,AlignedBox3<Real> const & box)
```

AST · строки 34–47

```
38 Объявляет — Vector3<Real> boxCenter, boxExtent;
39 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
42 Объявляет — Vector3<Real> lineOrigin = line.origin - boxCenter;
44 Объявляет — Result result;
45 Вызывает DoQuery(lineOrigin, line.direction, boxExtent, result)
46 Возвращает result
```

<a id="sym-643520"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3AlignedBox3.h, строка 50 · function

```
void gte::TIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 50–80

```
53 Объявляет — Vector3<Real> WxD = Cross(lineDirection, lineOrigin);
54 Объявляет — Real absWdU[3] = { std::abs(lineDirection[0]), std::abs(lineDirection[1]), std::abs(lineDirection[2]) };
61 Если (std::abs(WxD[0]) > boxExtent[1] * absWdU[2] + boxExtent[2] * absWdU[1])
63   Записывает в result.intersect значение false
64   Завершает вызов без значения
67 Если (std::abs(WxD[1]) > boxExtent[0] * absWdU[2] + boxExtent[2] * absWdU[0])
69   Записывает в result.intersect значение false
70   Завершает вызов без значения
73 Если (std::abs(WxD[2]) > boxExtent[0] * absWdU[1] + boxExtent[1] * absWdU[0])
75   Записывает в result.intersect значение false
76   Завершает вызов без значения
79 Записывает в result.intersect значение true
```

<a id="sym-643521"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3AlignedBox3.h, строка 95 · function

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,AlignedBox3<Real> const & box)
```

AST · строки 95–112

```
99 Объявляет — Vector3<Real> boxCenter, boxExtent;
100 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
103 Объявляет — Vector3<Real> lineOrigin = line.origin - boxCenter;
105 Объявляет — Result result;
106 Вызывает DoQuery(lineOrigin, line.direction, boxExtent, result)
107 Цикл — for (int i = 0; i < result.numPoints; ++i)
109   Записывает в result.point[i] значение line.origin + result.lineParameter[i] * line.direction
111 Возвращает result
```

<a id="sym-643522"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3AlignedBox3.h, строка 115 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 115–151

```
124 Объявляет — Real t0 = -std::numeric_limits<Real>::max();
125 Объявляет — Real t1 = std::numeric_limits<Real>::max();
126 Если (Clip(+lineDirection[0], -lineOrigin[0] - boxExtent[0], t0, t1) && Clip(-lineDirection[0], +lineOrigin[0] - boxExtent[0], t0, t1) && Clip(+lineDirection[1], -lineOrigin[1] - boxExtent[1], t0, t1) && Clip(-lineDirection[1], +lineOrigin[1] - boxExtent[1], t0, t1) && Clip(+lineDirection[2], -lineOrigin[2] - boxExtent[2], t0, t1) && Clip(-lineDirection[2], +lineOrigin[2] - boxExtent[2], t0, t1))
133   Записывает в result.intersect значение true
134   Если (t1 > t0)
136     Записывает в result.numPoints значение 2
137     Записывает в result.lineParameter[0] значение t0
138     Записывает в result.lineParameter[1] значение t1
140   Иначе
142     Записывает в result.numPoints значение 1
143     Записывает в result.lineParameter[0] значение t0
144     Записывает в result.lineParameter[1] значение t0
146   Завершает вызов без значения
149 Записывает в result.intersect значение false
150 Записывает в result.numPoints значение 0
```

<a id="sym-643523"></a>

## gte::FIQuery::Clip

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3AlignedBox3.h, строка 158 · function

```
bool gte::FIQuery::Clip(Real denom,Real numer,Real & t0,Real & t1)
```

AST · строки 158–188

```
160 Если (denom > (Real)0)
162   Если (numer > denom * t1)
164     Возвращает false
166   Если (numer > denom * t0)
168     Записывает в t0 значение numer / denom
170   Возвращает true
172 Иначе
172   Если (denom < (Real)0)
174     Если (numer > denom * t0)
176       Возвращает false
178     Если (numer > denom * t1)
180       Записывает в t1 значение numer / denom
182     Возвращает true
184   Иначе
186     Возвращает numer <= (Real)0
```

<a id="sym-643524"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Capsule3.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643527)

<a id="sym-643525"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Capsule3.h, строка 47 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643528)

<a id="sym-643526"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Capsule3.h, строка 50 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Capsule3<Real> const & capsule,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643529)

<a id="sym-643527"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Capsule3.h, строка 58 · function

```
TIQuery<Real,Line3<Real>,Capsule3<Real>>::Result gte::TIQuery::operator ()(Line3<Real> const & line,Capsule3<Real> const & capsule)
```

AST · строки 58–66

```
61 Объявляет — Result result;
62 Объявляет — DCPQuery<Real, Line3<Real>, Segment3<Real>> lsQuery;
63 Объявляет — auto lsResult = lsQuery(line, capsule.segment);
64 Записывает в result.intersect значение (lsResult.distance <= capsule.radius)
65 Возвращает result
```

<a id="sym-643528"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Capsule3.h, строка 70 · function

```
FIQuery<Real,Line3<Real>,Capsule3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Capsule3<Real> const & capsule)
```

AST · строки 70–80

```
73 Объявляет — Result result;
74 Вызывает DoQuery(line.origin, line.direction, capsule, result)
75 Цикл — for (int i = 0; i < result.numIntersections; ++i)
77   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
79 Возвращает result
```

<a id="sym-643529"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Capsule3.h, строка 83 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Capsule3<Real> const & capsule,Result & result)
```

AST · строки 83–338

```
89 Записывает в result.intersect значение false
90 Записывает в result.numIntersections значение 0
102 Объявляет — Vector3<Real> segOrigin, segDirection;
103 Объявляет — Real segExtent;
104 Вызывает capsule.segment.GetCenteredForm(segOrigin, segDirection, segExtent)
105 Объявляет — Vector3<Real> basis[3];
106 Записывает в basis[0] значение segDirection
107 Вызывает ComputeOrthogonalComplement(1, basis)
108 Объявляет — Real rSqr = capsule.radius * capsule.radius;
111 Объявляет — Vector3<Real> diff = lineOrigin - segOrigin;
112 Объявляет — Vector3<Real> P{ Dot(basis[1], diff), Dot(basis[2], diff), Dot(basis[0], diff) };
117 Объявляет — Real dz = Dot(basis[0], lineDirection);
118 Если (std::abs(dz) == (Real)1)
122   Объявляет — Real radialSqrDist = rSqr - P[0] * P[0] - P[1] * P[1];
123   Если (radialSqrDist >= (Real)0)
126     Записывает в result.intersect значение true
127     Записывает в result.numIntersections значение 2
128     Объявляет — Real zOffset = std::sqrt(radialSqrDist) + segExtent;
129     Если (dz > (Real)0)
131       Записывает в result.parameter[0] значение -P[2] - zOffset
132       Записывает в result.parameter[1] значение -P[2] + zOffset
134     Иначе
136       Записывает в result.parameter[0] значение P[2] - zOffset
137       Записывает в result.parameter[1] значение P[2] + zOffset
141   Завершает вызов без значения
145 Объявляет — Vector3<Real> D{ Dot(basis[1], lineDirection), Dot(basis[2], lineDirection), dz };
152 Объявляет — Real a0 = P[0] * P[0] + P[1] * P[1] - rSqr;
153 Объявляет — Real a1 = P[0] * D[0] + P[1] * D[1];
154 Объявляет — Real a2 = D[0] * D[0] + D[1] * D[1];
155 Объявляет — Real discr = a1 * a1 - a0 * a2;
156 Если (discr < (Real)0)
160   Завершает вызов без значения
163 Объявляет — Real root, inv, tValue, zValue;
164 Если (discr >(Real)0)
167   Записывает в root значение std::sqrt(discr)
168   Записывает в inv значение ((Real)1) / a2
169   Записывает в tValue значение (-a1 - root) * inv
170   Записывает в zValue значение P[2] + tValue * D[2]
171   Если (std::abs(zValue) <= segExtent)
173     Записывает в result.intersect значение true
174     Записывает в result.parameter[result.numIntersections++] значение tValue
177   Записывает в tValue значение (-a1 + root) * inv
178   Записывает в zValue значение P[2] + tValue * D[2]
179   Если (std::abs(zValue) <= segExtent)
181     Записывает в result.intersect значение true
182     Записывает в result.parameter[result.numIntersections++] значение tValue
185   Если (result.numIntersections == 2)
188     Завершает вызов без значения
191 Иначе
195   Записывает в tValue значение -a1 / a2
196   Записывает в zValue значение P[2] + tValue * D[2]
197   Если (std::abs(zValue) <= segExtent)
199     Записывает в result.intersect значение true
200     Записывает в result.numIntersections значение 1
201     Записывает в result.parameter[0] значение tValue
203     Записывает в result.parameter[1] значение result.parameter[0]
204     Завершает вызов без значения
213 Объявляет — Real PZpE = P[2] + segExtent;
214 Обновляет a1 операцией += с PZpE * D[2]
215 Обновляет a0 операцией += с PZpE * PZpE
216 Записывает в discr значение a1 * a1 - a0
217 Если (discr > (Real)0)
219   Записывает в root значение std::sqrt(discr)
220   Записывает в tValue значение -a1 - root
221   Записывает в zValue значение P[2] + tValue * D[2]
222   Если (zValue <= -segExtent)
224     Записывает в result.parameter[result.numIntersections++] значение tValue
225     Если (result.numIntersections == 2)
227       Записывает в result.intersect значение true
228       Если (result.parameter[0] > result.parameter[1])
230         Вызывает std::swap(result.parameter[0], result.parameter[1])
232       Завершает вызов без значения
236   Записывает в tValue значение -a1 + root
237   Записывает в zValue значение P[2] + tValue * D[2]
238   Если (zValue <= -segExtent)
240     Записывает в result.parameter[result.numIntersections++] значение tValue
241     Если (result.numIntersections == 2)
243       Записывает в result.intersect значение true
244       Если (result.parameter[0] > result.parameter[1])
246         Вызывает std::swap(result.parameter[0], result.parameter[1])
248       Завершает вызов без значения
252 Иначе
252   Если (discr == (Real)0)
254     Записывает в tValue значение -a1
255     Записывает в zValue значение P[2] + tValue * D[2]
256     Если (zValue <= -segExtent)
258       Записывает в result.parameter[result.numIntersections++] значение tValue
259       Если (result.numIntersections == 2)
261         Записывает в result.intersect значение true
262         Если (result.parameter[0] > result.parameter[1])
264           Вызывает std::swap(result.parameter[0], result.parameter[1])
266         Завершает вызов без значения
276 Обновляет a1 операцией -= с ((Real)2) * segExtent * D[2]
277 Обновляет a0 операцией -= с ((Real)4) * segExtent * P[2]
278 Записывает в discr значение a1 * a1 - a0
279 Если (discr > (Real)0)
281   Записывает в root значение std::sqrt(discr)
282   Записывает в tValue значение -a1 - root
283   Записывает в zValue значение P[2] + tValue * D[2]
284   Если (zValue >= segExtent)
286     Записывает в result.parameter[result.numIntersections++] значение tValue
287     Если (result.numIntersections == 2)
289       Записывает в result.intersect значение true
290       Если (result.parameter[0] > result.parameter[1])
292         Вызывает std::swap(result.parameter[0], result.parameter[1])
294       Завершает вызов без значения
298   Записывает в tValue значение -a1 + root
299   Записывает в zValue значение P[2] + tValue * D[2]
300   Если (zValue >= segExtent)
302     Записывает в result.parameter[result.numIntersections++] значение tValue
303     Если (result.numIntersections == 2)
305       Записывает в result.intersect значение true
306       Если (result.parameter[0] > result.parameter[1])
308         Вызывает std::swap(result.parameter[0], result.parameter[1])
310       Завершает вызов без значения
314 Иначе
314   Если (discr == (Real)0)
316     Записывает в tValue значение -a1
317     Записывает в zValue значение P[2] + tValue * D[2]
318     Если (zValue >= segExtent)
320       Записывает в result.parameter[result.numIntersections++] значение tValue
321       Если (result.numIntersections == 2)
323         Записывает в result.intersect значение true
324         Если (result.parameter[0] > result.parameter[1])
326           Вызывает std::swap(result.parameter[0], result.parameter[1])
328         Завершает вызов без значения
333 Если (result.numIntersections == 1)
336   Записывает в result.parameter[1] значение result.parameter[0]
```

<a id="sym-643530"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cone3.h, строка 28 · prototype

```
gte::FIQuery::Result::Result()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643533) · [вариант 2](symbols-0644.md#sym-643564) · [вариант 3](symbols-0644.md#sym-643693) · [вариант 4](symbols-0644.md#sym-643769)

Комментарий исходника

```
Default construction.  Set 'intersect' to false, 'type' to 0,
'parameter' to (0,0), and 'point' to (veczero,veczero).
```

<a id="sym-643531"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cone3.h, строка 53 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Cone3<Real> const & cone)
```

[Разбор связанной реализации](symbols-0644.md#sym-643534)

<a id="sym-643532"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cone3.h, строка 56 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Cone3<Real> const & cone,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643535)

<a id="sym-643533"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cone3.h, строка 63 · function

```
gte::FIQuery::Result::Result()
```

Границы Ctags · строки 63–70

```
68 Вызывает parameter.fill((Real)0)
69 Вызывает point.fill({ (Real)0, (Real)0, (Real)0 })
```

<a id="sym-643534"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cone3.h, строка 74 · function

```
FIQuery<Real,Line3<Real>,Cone3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Cone3<Real> const & cone)
```

AST · строки 74–105

```
77 Объявляет — Result result;
78 Вызывает DoQuery(line.origin, line.direction, cone, result)
79 Выбор ветви — switch (result.type)
81   Ветка 1
82     Записывает в result.point[0] значение line.origin + result.parameter[0] * line.direction
83     Записывает в result.point[1] значение result.point[0]
84     Выходит из ближайшего цикла или switch — break;
85   Ветка 2
86     Записывает в result.point[0] значение line.origin + result.parameter[0] * line.direction
87     Записывает в result.point[1] значение line.origin + result.parameter[1] * line.direction
88     Выходит из ближайшего цикла или switch — break;
89   Ветка 3
90     Записывает в result.point[0] значение line.origin + result.parameter[0] * line.direction
91     Записывает в result.point[1] значение line.direction
92     Выходит из ближайшего цикла или switch — break;
93   Ветка 4
94     Записывает в result.point[0] значение line.origin + result.parameter[1] * line.direction
95     Записывает в result.point[1] значение -line.direction
96     Выходит из ближайшего цикла или switch — break;
97   Ветка 5
98     Записывает в result.point[0] значение line.origin
99     Записывает в result.point[1] значение line.direction
100     Выходит из ближайшего цикла или switch — break;
101   Ветка default
102     Выходит из ближайшего цикла или switch — break;
104 Возвращает result
```

<a id="sym-643535"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cone3.h, строка 108 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Cone3<Real> const & cone,Result & result)
```

AST · строки 108–317

```
133 Объявляет — Vector3<Real> PmV = lineOrigin - cone.ray.origin;
134 Объявляет — Real DdU = Dot(cone.ray.direction, lineDirection);
135 Объявляет — Real DdPmV = Dot(cone.ray.direction, PmV);
136 Объявляет — Real UdPmV = Dot(lineDirection, PmV);
137 Объявляет — Real PmVdPmV = Dot(PmV, PmV);
138 Объявляет — Real cosAngleSqr = cone.cosAngle * cone.cosAngle;
139 Объявляет — Real c2 = DdU * DdU - cosAngleSqr;
140 Объявляет — Real c1 = DdU * DdPmV - cosAngleSqr * UdPmV;
141 Объявляет — Real c0 = DdPmV * DdPmV - cosAngleSqr * PmVdPmV;
142 Объявляет — Real t;
144 Если (c2 != (Real)0)
146   Объявляет — Real discr = c1 * c1 - c0 * c2;
147   Если (discr < (Real)0)
151     Записывает в result.intersect значение false
152     Записывает в result.type значение 0
153     Завершает вызов без значения
155   Иначе
155     Если (discr > (Real)0)
160       Объявляет — Real root = std::sqrt(discr);
161       Объявляет — Real invC2 = ((Real)1) / c2;
162       Объявляет — int numParameters = 0;
164       Записывает в t значение (-c1 - root) * invC2
165       Если (DdU * t + DdPmV >= (Real)0)
167         Записывает в result.parameter[numParameters++] значение t
170       Записывает в t значение (-c1 + root) * invC2
171       Если (DdU * t + DdPmV >= (Real)0)
173         Записывает в result.parameter[numParameters++] значение t
176       Если (numParameters == 2)
180         Записывает в result.intersect значение true
181         Записывает в result.type значение 2
182         Если (result.parameter[0] > result.parameter[1])
184           Вызывает std::swap(result.parameter[0], result.parameter[1])
187       Иначе
187         Если (numParameters == 1)
192           Записывает в result.intersect значение true
193           Если (DdU > (Real)0)
195             Записывает в result.type значение 3
196             Записывает в result.parameter[1] значение std::numeric_limits<Real>::max()
198           Иначе
200             Записывает в result.type значение 4
201             Записывает в result.parameter[1] значение result.parameter[0]
202             Записывает в result.parameter[0] значение -std::numeric_limits<Real>::max()
206         Иначе
211           Записывает в result.intersect значение false
212           Записывает в result.type значение 0
213           Завершает вызов без значения
216     Иначе
221       Записывает в t значение -c1 / c2
222       Если (DdU * t + DdPmV >= (Real)0)
224         Записывает в result.intersect значение true
225         Записывает в result.type значение 1
226         Записывает в result.parameter[0] значение t
227         Записывает в result.parameter[1] значение t
229       Иначе
231         Записывает в result.intersect значение false
232         Записывает в result.type значение 0
233         Завершает вызов без значения
237 Иначе
237   Если (c1 != (Real)0)
240     Записывает в t значение -((Real)0.5)*c0 / c1
241     Если (DdU * t + DdPmV >= (Real)0)
245       Записывает в result.intersect значение true
246       Если (DdU > (Real)0)
248         Записывает в result.type значение 3
249         Записывает в result.parameter[0] значение t
250         Записывает в result.parameter[1] значение std::numeric_limits<Real>::max()
252       Иначе
254         Записывает в result.type значение 4
255         Записывает в result.parameter[0] значение -std::numeric_limits<Real>::max()
256         Записывает в result.parameter[1] значение t
259     Иначе
263       Записывает в result.intersect значение false
264       Записывает в result.type значение 0
265       Завершает вызов без значения
268   Иначе
268     Если (c0 != (Real)0)
271       Записывает в result.intersect значение false
272       Записывает в result.type значение 0
273       Завершает вызов без значения
275     Иначе
278       Записывает в result.intersect значение true
279       Записывает в result.type значение 5
280       Записывает в result.parameter[0] значение -std::numeric_limits<Real>::max()
281       Записывает в result.parameter[1] значение +std::numeric_limits<Real>::max()
284 Если (cone.maxHeight < std::numeric_limits<Real>::max())
286   Если (DdU != (Real)0)
289     Объявляет — Real invDdU = ((Real)1) / DdU;
290     Объявляет — std::array<Real, 2> hInterval;
291     Если (DdU >(Real)0)
293       Записывает в hInterval[0] значение -DdPmV * invDdU
294       Записывает в hInterval[1] значение (cone.maxHeight - DdPmV) * invDdU
296     Иначе
298       Записывает в hInterval[0] значение (cone.maxHeight - DdPmV) * invDdU
299       Записывает в hInterval[1] значение -DdPmV * invDdU
302     Объявляет — FIIntervalInterval<Real> iiQuery;
303     Объявляет — auto iiResult = iiQuery(result.parameter, hInterval);
304     Записывает в result.intersect значение (iiResult.numIntersections > 0)
305     Записывает в result.type значение iiResult.numIntersections
306     Записывает в result.parameter значение iiResult.overlap
308   Иначе
308     Если (result.intersect)
310       Если (DdPmV > cone.maxHeight)
312         Записывает в result.intersect значение false
313         Записывает в result.type значение 0
```

<a id="sym-643536"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cylinder3.h, строка 32 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643538)

<a id="sym-643537"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cylinder3.h, строка 36 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Cylinder3<Real> const & cylinder,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643539)

<a id="sym-643538"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cylinder3.h, строка 44 · function

```
FIQuery<Real,Line3<Real>,Cylinder3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Cylinder3<Real> const & cylinder)
```

AST · строки 44–54

```
47 Объявляет — Result result;
48 Вызывает DoQuery(line.origin, line.direction, cylinder, result)
49 Цикл — for (int i = 0; i < result.numIntersections; ++i)
51   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
53 Возвращает result
```

<a id="sym-643539"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Cylinder3.h, строка 57 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Cylinder3<Real> const & cylinder,Result & result)
```

AST · строки 57–261

```
63 Записывает в result.intersect значение false
64 Записывает в result.numIntersections значение 0
72 Объявляет — Vector3<Real> basis[3];
73 Записывает в basis[0] значение cylinder.axis.direction
74 Вызывает ComputeOrthogonalComplement(1, basis)
75 Объявляет — Real halfHeight = ((Real)0.5) * cylinder.height;
76 Объявляет — Real rSqr = cylinder.radius * cylinder.radius;
79 Объявляет — Vector3<Real> diff = lineOrigin - cylinder.axis.origin;
80 Объявляет — Vector3<Real> P{ Dot(basis[1], diff), Dot(basis[2], diff), Dot(basis[0], diff) };
85 Объявляет — Real dz = Dot(basis[0], lineDirection);
86 Если (std::abs(dz) == (Real)1)
90   Объявляет — Real radialSqrDist = rSqr - P[0] * P[0] - P[1] * P[1];
91   Если (radialSqrDist >= (Real)0)
94     Записывает в result.intersect значение true
95     Записывает в result.numIntersections значение 2
96     Если (dz > (Real)0)
98       Записывает в result.parameter[0] значение -P[2] - halfHeight
99       Записывает в result.parameter[1] значение -P[2] + halfHeight
101     Иначе
103       Записывает в result.parameter[0] значение P[2] - halfHeight
104       Записывает в result.parameter[1] значение P[2] + halfHeight
108   Завершает вызов без значения
113 Объявляет — Vector3<Real> D{ Dot(basis[1], lineDirection), Dot(basis[2], lineDirection), dz };
116 Объявляет — Real a0, a1, a2, discr, root, inv, tValue;
118 Если (D[2] == (Real)0)
121   Если (std::abs(P[2]) <= halfHeight)
128     Записывает в a0 значение P[0] * P[0] + P[1] * P[1] - rSqr
129     Записывает в a1 значение P[0] * D[0] + P[1] * D[1]
130     Записывает в a2 значение D[0] * D[0] + D[1] * D[1]
131     Записывает в discr значение a1 * a1 - a0 * a2
132     Если (discr > (Real)0)
135       Записывает в result.intersect значение true
136       Записывает в result.numIntersections значение 2
137       Записывает в root значение std::sqrt(discr)
138       Записывает в inv значение ((Real)1) / a2
139       Записывает в result.parameter[0] значение (-a1 - root) * inv
140       Записывает в result.parameter[1] значение (-a1 + root) * inv
142     Иначе
142       Если (discr == (Real)0)
145         Записывает в result.intersect значение true
146         Записывает в result.numIntersections значение 1
147         Записывает в result.parameter[0] значение -a1 / a2
149         Записывает в result.parameter[1] значение result.parameter[0]
154   Завершает вызов без значения
158 Записывает в inv значение ((Real)1) / D[2]
160 Объявляет — Real t0 = (-halfHeight - P[2]) * inv;
161 Объявляет — Real xTmp = P[0] + t0 * D[0];
162 Объявляет — Real yTmp = P[1] + t0 * D[1];
163 Если (xTmp * xTmp + yTmp * yTmp <= rSqr)
166   Записывает в result.parameter[result.numIntersections++] значение t0
169 Объявляет — Real t1 = (+halfHeight - P[2]) * inv;
170 Записывает в xTmp значение P[0] + t1 * D[0]
171 Записывает в yTmp значение P[1] + t1 * D[1]
172 Если (xTmp * xTmp + yTmp * yTmp <= rSqr)
175   Записывает в result.parameter[result.numIntersections++] значение t1
178 Если (result.numIntersections < 2)
181   Записывает в a0 значение P[0] * P[0] + P[1] * P[1] - rSqr
182   Записывает в a1 значение P[0] * D[0] + P[1] * D[1]
183   Записывает в a2 значение D[0] * D[0] + D[1] * D[1]
184   Записывает в discr значение a1 * a1 - a0 * a2
185   Если (discr >(Real)0)
187     Записывает в root значение std::sqrt(discr)
188     Записывает в inv значение ((Real)1) / a2
189     Записывает в tValue значение (-a1 - root) * inv
190     Если (t0 <= t1)
192       Если (t0 <= tValue && tValue <= t1)
194         Записывает в result.parameter[result.numIntersections++] значение tValue
197     Иначе
199       Если (t1 <= tValue && tValue <= t0)
201         Записывает в result.parameter[result.numIntersections++] значение tValue
205     Если (result.numIntersections < 2)
207       Записывает в tValue значение (-a1 + root) * inv
208       Если (t0 <= t1)
210         Если (t0 <= tValue && tValue <= t1)
212           Записывает в result.parameter[result.numIntersections++] значение tValue
215       Иначе
217         Если (t1 <= tValue && tValue <= t0)
219           Записывает в result.parameter[result.numIntersections++] значение tValue
225   Иначе
225     Если (discr == (Real)0)
227       Записывает в tValue значение -a1 / a2
228       Если (t0 <= t1)
230         Если (t0 <= tValue && tValue <= t1)
232           Записывает в result.parameter[result.numIntersections++] значение tValue
235       Иначе
237         Если (t1 <= tValue && tValue <= t0)
239           Записывает в result.parameter[result.numIntersections++] значение tValue
247 Если (result.numIntersections == 2)
249   Записывает в result.intersect значение true
250   Если (result.parameter[0] > result.parameter[1])
252     Вызывает std::swap(result.parameter[0], result.parameter[1])
255 Иначе
255   Если (result.numIntersections == 1)
257     Записывает в result.intersect значение true
259     Записывает в result.parameter[1] значение result.parameter[0]
```

<a id="sym-643540"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Ellipsoid3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643543)

<a id="sym-643541"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Ellipsoid3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643544)

<a id="sym-643542"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Ellipsoid3.h, строка 50 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Ellipsoid3<Real> const & ellipsoid,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643545)

<a id="sym-643543"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Ellipsoid3.h, строка 58 · function

```
TIQuery<Real,Line3<Real>,Ellipsoid3<Real>>::Result gte::TIQuery::operator ()(Line3<Real> const & line,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 58–81

```
65 Объявляет — Result result;
67 Объявляет — Matrix3x3<Real> M;
68 Вызывает ellipsoid.GetM(M)
70 Объявляет — Vector3<Real> diff = line.origin - ellipsoid.center;
71 Объявляет — Vector3<Real> matDir = M*line.direction;
72 Объявляет — Vector3<Real> matDiff = M*diff;
73 Объявляет — Real a2 = Dot(line.direction, matDir);
74 Объявляет — Real a1 = Dot(line.direction, matDiff);
75 Объявляет — Real a0 = Dot(diff, matDiff) - (Real)1;
78 Объявляет — Real discr = a1*a1 - a0*a2;
79 Записывает в result.intersect значение (discr >= (Real)0)
80 Возвращает result
```

<a id="sym-643544"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Ellipsoid3.h, строка 85 · function

```
FIQuery<Real,Line3<Real>,Ellipsoid3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 85–95

```
88 Объявляет — Result result;
89 Вызывает DoQuery(line.origin, line.direction, ellipsoid, result)
90 Цикл — for (int i = 0; i < result.numIntersections; ++i)
92   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
94 Возвращает result
```

<a id="sym-643545"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Ellipsoid3.h, строка 98 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Ellipsoid3<Real> const & ellipsoid,Result & result)
```

AST · строки 98–138

```
106 Объявляет — Matrix3x3<Real> M;
107 Вызывает ellipsoid.GetM(M)
109 Объявляет — Vector3<Real> diff = lineOrigin - ellipsoid.center;
110 Объявляет — Vector3<Real> matDir = M*lineDirection;
111 Объявляет — Vector3<Real> matDiff = M*diff;
112 Объявляет — Real a2 = Dot(lineDirection, matDir);
113 Объявляет — Real a1 = Dot(lineDirection, matDiff);
114 Объявляет — Real a0 = Dot(diff, matDiff) - (Real)1;
117 Объявляет — Real discr = a1*a1 - a0*a2;
118 Если (discr > (Real)0)
120   Записывает в result.intersect значение true
121   Записывает в result.numIntersections значение 2
122   Объявляет — Real root = std::sqrt(discr);
123   Объявляет — Real inv = ((Real)1) / a2;
124   Записывает в result.parameter[0] значение (-a1 - root)*inv
125   Записывает в result.parameter[1] значение (-a1 + root)*inv
127 Иначе
127   Если (discr < (Real)0)
129     Записывает в result.intersect значение false
130     Записывает в result.numIntersections значение 0
132   Иначе
134     Записывает в result.intersect значение true
135     Записывает в result.numIntersections значение 1
136     Записывает в result.parameter[0] значение -a1 / a2
```

<a id="sym-643546"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3OrientedBox3.h, строка 34 · function

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,OrientedBox3<Real> const & box)
```

AST · строки 34–54

```
37 Объявляет — Vector3<Real> diff = line.origin - box.center;
38 Объявляет — Vector3<Real> lineOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
44 Объявляет — Vector3<Real> lineDirection { Dot(line.direction, box.axis[0]), Dot(line.direction, box.axis[1]), Dot(line.direction, box.axis[2]) };
51 Объявляет — Result result;
52 Вызывает this->DoQuery(lineOrigin, lineDirection, box.extent, result)
53 Возвращает result
```

<a id="sym-643547"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3OrientedBox3.h, строка 70 · function

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,OrientedBox3<Real> const & box)
```

AST · строки 70–95

```
73 Объявляет — Vector3<Real> diff = line.origin - box.center;
74 Объявляет — Vector3<Real> lineOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
80 Объявляет — Vector3<Real> lineDirection { Dot(line.direction, box.axis[0]), Dot(line.direction, box.axis[1]), Dot(line.direction, box.axis[2]) };
87 Объявляет — Result result;
88 Вызывает this->DoQuery(lineOrigin, lineDirection, box.extent, result)
89 Цикл — for (int i = 0; i < result.numPoints; ++i)
91   Записывает в result.point[i] значение line.origin + result.lineParameter[i] * line.direction
94 Возвращает result
```

<a id="sym-643548"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Plane3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0644.md#sym-643551)

<a id="sym-643549"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Plane3.h, строка 49 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0644.md#sym-643552)

<a id="sym-643550"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Plane3.h, строка 52 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Plane3<Real> const & plane,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643553)

<a id="sym-643551"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Plane3.h, строка 60 · function

```
TIQuery<Real,Line3<Real>,Plane3<Real>>::Result gte::TIQuery::operator ()(Line3<Real> const & line,Plane3<Real> const & plane)
```

AST · строки 60–79

```
63 Объявляет — Result result;
65 Объявляет — Real DdN = Dot(line.direction, plane.normal);
66 Если (DdN != (Real)0)
69   Записывает в result.intersect значение true
71 Иначе
74   Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
75   Записывает в result.intersect значение (vpQuery(line.origin, plane).distance == (Real)0)
78 Возвращает result
```

<a id="sym-643552"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Plane3.h, строка 83 · function

```
FIQuery<Real,Line3<Real>,Plane3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Plane3<Real> const & plane)
```

AST · строки 83–93

```
86 Объявляет — Result result;
87 Вызывает DoQuery(line.origin, line.direction, plane, result)
88 Если (result.intersect)
90   Записывает в result.point значение line.origin + result.parameter * line.direction
92 Возвращает result
```

<a id="sym-643553"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Plane3.h, строка 96 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Plane3<Real> const & plane,Result & result)
```

AST · строки 96–130

```
100 Объявляет — Real DdN = Dot(lineDirection, plane.normal);
101 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
102 Объявляет — auto vpResult = vpQuery(lineOrigin, plane);
104 Если (DdN != (Real)0)
107   Записывает в result.intersect значение true
108   Записывает в result.numIntersections значение 1
109   Записывает в result.parameter значение -vpResult.signedDistance / DdN
111 Иначе
115   Если (vpResult.distance == (Real)0)
119     Записывает в result.intersect значение true
120     Записывает в result.numIntersections значение std::numeric_limits<int>::max()
121     Записывает в result.parameter значение (Real)0
123   Иначе
126     Записывает в result.intersect значение false
127     Записывает в result.numIntersections значение 0
```

<a id="sym-643554"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Sphere3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643557)

<a id="sym-643555"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Sphere3.h, строка 43 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643558)

<a id="sym-643556"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Sphere3.h, строка 46 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Sphere3<Real> const & sphere,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643559)

<a id="sym-643557"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Sphere3.h, строка 54 · function

```
TIQuery<Real,Line3<Real>,Sphere3<Real>>::Result gte::TIQuery::operator ()(Line3<Real> const & line,Sphere3<Real> const & sphere)
```

AST · строки 54–71

```
61 Объявляет — Result result;
63 Объявляет — Vector3<Real> diff = line.origin - sphere.center;
64 Объявляет — Real a0 = Dot(diff, diff) - sphere.radius * sphere.radius;
65 Объявляет — Real a1 = Dot(line.direction, diff);
68 Объявляет — Real discr = a1*a1 - a0;
69 Записывает в result.intersect значение (discr >= (Real)0)
70 Возвращает result
```

<a id="sym-643558"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Sphere3.h, строка 75 · function

```
FIQuery<Real,Line3<Real>,Sphere3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Sphere3<Real> const & sphere)
```

AST · строки 75–85

```
78 Объявляет — Result result;
79 Вызывает DoQuery(line.origin, line.direction, sphere, result)
80 Цикл — for (int i = 0; i < result.numIntersections; ++i)
82   Записывает в result.point[i] значение line.origin + result.parameter[i] * line.direction
84 Возвращает result
```

<a id="sym-643559"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Sphere3.h, строка 88 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & lineOrigin,Vector3<Real> const & lineDirection,Sphere3<Real> const & sphere,Result & result)
```

AST · строки 88–121

```
96 Объявляет — Vector3<Real> diff = lineOrigin - sphere.center;
97 Объявляет — Real a0 = Dot(diff, diff) - sphere.radius * sphere.radius;
98 Объявляет — Real a1 = Dot(lineDirection, diff);
101 Объявляет — Real discr = a1*a1 - a0;
102 Если (discr > (Real)0)
104   Записывает в result.intersect значение true
105   Записывает в result.numIntersections значение 2
106   Объявляет — Real root = std::sqrt(discr);
107   Записывает в result.parameter[0] значение -a1 - root
108   Записывает в result.parameter[1] значение -a1 + root
110 Иначе
110   Если (discr < (Real)0)
112     Записывает в result.intersect значение false
113     Записывает в result.numIntersections значение 0
115   Иначе
117     Записывает в result.intersect значение true
118     Записывает в result.numIntersections значение 1
119     Записывает в result.parameter[0] значение -a1
```

<a id="sym-643560"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Triangle3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Line3<Real> const & line,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643563)

<a id="sym-643561"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Triangle3.h, строка 38 · prototype

```
gte::FIQuery::Result::Result()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643533) · [вариант 2](symbols-0644.md#sym-643564) · [вариант 3](symbols-0644.md#sym-643693) · [вариант 4](symbols-0644.md#sym-643769)

<a id="sym-643562"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Triangle3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Line3<Real> const & line,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643565)

<a id="sym-643563"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Triangle3.h, строка 53 · function

```
TIQuery<Real,Line3<Real>,Triangle3<Real>>::Result gte::TIQuery::operator ()(Line3<Real> const & line,Triangle3<Real> const & triangle)
```

AST · строки 53–108

```
56 Объявляет — Result result;
59 Объявляет — Vector3<Real> diff = line.origin - triangle.v[0];
60 Объявляет — Vector3<Real> edge1 = triangle.v[1] - triangle.v[0];
61 Объявляет — Vector3<Real> edge2 = triangle.v[2] - triangle.v[0];
62 Объявляет — Vector3<Real> normal = Cross(edge1, edge2);
69 Объявляет — Real DdN = Dot(line.direction, normal);
70 Объявляет — Real sign;
71 Если (DdN > (Real)0)
73   Записывает в sign значение (Real)1
75 Иначе
75   Если (DdN < (Real)0)
77     Записывает в sign значение (Real)-1
78     Записывает в DdN значение -DdN
80   Иначе
84     Записывает в result.intersect значение false
85     Возвращает result
88 Объявляет — Real DdQxE2 = sign*DotCross(line.direction, diff, edge2);
89 Если (DdQxE2 >= (Real)0)
91   Объявляет — Real DdE1xQ = sign*DotCross(line.direction, edge1, diff);
92   Если (DdE1xQ >= (Real)0)
94     Если (DdQxE2 + DdE1xQ <= DdN)
97       Записывает в result.intersect значение true
98       Возвращает result
106 Записывает в result.intersect значение false
107 Возвращает result
```

<a id="sym-643564"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Triangle3.h, строка 111 · function

```
gte::FIQuery::Result::Result()
```

Границы Ctags · строки 111–118

```
115 Записывает в triangleBary[0] значение (Real)0
116 Записывает в triangleBary[1] значение (Real)0
117 Записывает в triangleBary[2] значение (Real)0
```

<a id="sym-643565"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrLine3Triangle3.h, строка 122 · function

```
FIQuery<Real,Line3<Real>,Triangle3<Real>>::Result gte::FIQuery::operator ()(Line3<Real> const & line,Triangle3<Real> const & triangle)
```

AST · строки 122–187

```
125 Объявляет — Result result;
128 Объявляет — Vector3<Real> diff = line.origin - triangle.v[0];
129 Объявляет — Vector3<Real> edge1 = triangle.v[1] - triangle.v[0];
130 Объявляет — Vector3<Real> edge2 = triangle.v[2] - triangle.v[0];
131 Объявляет — Vector3<Real> normal = Cross(edge1, edge2);
138 Объявляет — Real DdN = Dot(line.direction, normal);
139 Объявляет — Real sign;
140 Если (DdN > (Real)0)
142   Записывает в sign значение (Real)1
144 Иначе
144   Если (DdN < (Real)0)
146     Записывает в sign значение (Real)-1
147     Записывает в DdN значение -DdN
149   Иначе
153     Записывает в result.intersect значение false
154     Возвращает result
157 Объявляет — Real DdQxE2 = sign*DotCross(line.direction, diff, edge2);
158 Если (DdQxE2 >= (Real)0)
160   Объявляет — Real DdE1xQ = sign*DotCross(line.direction, edge1, diff);
161   Если (DdE1xQ >= (Real)0)
163     Если (DdQxE2 + DdE1xQ <= DdN)
166       Объявляет — Real QdN = -sign*Dot(diff, normal);
167       Объявляет — Real inv = ((Real)1) / DdN;
169       Записывает в result.intersect значение true
170       Записывает в result.parameter значение QdN*inv
171       Записывает в result.triangleBary[1] значение DdQxE2*inv
172       Записывает в result.triangleBary[2] значение DdE1xQ*inv
173       Записывает в result.triangleBary[0] значение (Real)1 - result.triangleBary[1] - result.triangleBary[2]
175       Записывает в result.point значение line.origin + result.parameter * line.direction
177       Возвращает result
185 Записывает в result.intersect значение false
186 Возвращает result
```

<a id="sym-643566"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2Circle2.h, строка 32 · function

```
Result gte::TIQuery::operator ()(OrientedBox2<Real> const & box,Circle2<Real> const & circle)
```

AST · строки 32–39

```
34 Объявляет — DCPQuery<Real, Vector2<Real>, OrientedBox2<Real>> pbQuery;
35 Объявляет — auto pbResult = pbQuery(circle.center, box);
36 Объявляет — Result result;
37 Записывает в result.intersect значение (pbResult.sqrDistance <= circle.radius * circle.radius)
38 Возвращает result
```

<a id="sym-643567"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2Circle2.h, строка 50 · function

```
FIQuery<Real,AlignedBox2<Real>,Circle2<Real>>::Result gte::FIQuery::operator ()(OrientedBox2<Real> const & box,Vector2<Real> const & boxVelocity,Circle2<Real> const & circle,Vector2<Real> const & circleVelocity)
```

AST · строки 50–94

```
56 Объявляет — Real const zero(0), one(1), minusOne(-1);
57 Объявляет — Vector2<Real> cdiff = circle.center - box.center;
58 Объявляет — Vector2<Real> vdiff = circleVelocity - boxVelocity;
59 Объявляет — Vector2<Real> C, V;
60 Цикл — for (int i = 0; i < 2; ++i)
62   Записывает в C[i] значение Dot(cdiff, box.axis[i])
63   Записывает в V[i] значение Dot(vdiff, box.axis[i])
68 Объявляет — Real sign[2];
69 Цикл — for (int i = 0; i < 2; ++i)
71   Если (C[i] >= zero)
73     Записывает в sign[i] значение one
75   Иначе
77     Записывает в C[i] значение -C[i]
78     Записывает в V[i] значение -V[i]
79     Записывает в sign[i] значение minusOne
83 Объявляет — typename FIQuery<Real, AlignedBox2<Real>, Circle2<Real>>::Result result = { 0, zero, { zero, zero } };
84 Вызывает this->DoQuery(box.extent, C, circle.radius, V, result)
86 Если (result.intersectionType != 0)
89   Записывает в result.contactPoint значение box.center + (sign[0] * result.contactPoint[0]) * box.axis[0] + (sign[1] * result.contactPoint[1]) * box.axis[1]
93 Возвращает result
```

<a id="sym-643568"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2Cone2.h, строка 48 · prototype

```
Result gte::TIQuery::operator ()(OrientedBox<2,Real> const & box,Cone<2,Real> & cone)
```

[Разбор связанной реализации](symbols-0644.md#sym-643569)

<a id="sym-643569"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2Cone2.h, строка 54 · function

```
TIQuery<Real,OrientedBox<2,Real>,Cone<2,Real>>::Result gte::TIQuery::operator ()(OrientedBox<2,Real> const & box,Cone<2,Real> & cone)
```

AST · строки 54–110

```
57 Объявляет — Result result;
59 Объявляет — TIQuery<Real, Ray<2, Real>, OrientedBox<2, Real>> rbQuery;
60 Объявляет — auto rbResult = rbQuery(cone.ray, box);
61 Если (rbResult.intersect)
64   Записывает в result.intersect значение true
65   Возвращает result
77 Объявляет — Vector<2, Real> diff = box.center - cone.ray.origin;
78 Объявляет — Real a0 = Dot(cone.ray.direction, box.axis[0]);
79 Объявляет — Real a1 = Dot(cone.ray.direction, box.axis[1]);
80 Объявляет — Real a2 = Dot(cone.ray.direction, diff);
81 Объявляет — Real b0 = Dot(box.axis[0], diff);
82 Объявляет — Real b1 = Dot(box.axis[1], diff);
83 Объявляет — Real b2 = Dot(diff, diff);
84 Объявляет — Real csSqr = cone.cosAngle * cone.cosAngle;
86 Цикл — for (int i1 = 0; i1 < 2; ++i1)
88   Объявляет — Real sign1 = i1 * (Real)2 - (Real)1;
89   Объявляет — Real y = sign1 * box.extent[1];
90   Цикл — for (int i0 = 0; i0 < 2; ++i0)
92     Объявляет — Real sign0 = i0 * (Real)2 - (Real)1;
93     Объявляет — Real x = sign0 * box.extent[0];
94     Объявляет — Real fNumerator = a0 * x + a1 * y + a2;
95     Если (fNumerator >(Real)0)
97       Объявляет — Real dSqr = x*x + y*y + (b0*x + b1*y)*(Real)2 + b2;
98       Объявляет — Real nSqr = fNumerator*fNumerator;
99       Если (nSqr > dSqr * csSqr)
101         Записывает в result.intersect значение true
102         Возвращает result
108 Записывает в result.intersect значение false
109 Возвращает result
```

<a id="sym-643570"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2OrientedBox2.h, строка 38 · prototype

```
Result gte::TIQuery::operator ()(OrientedBox2<Real> const & box0,OrientedBox2<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643573)

<a id="sym-643571"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2OrientedBox2.h, строка 54 · prototype

```
Result gte::FIQuery::operator ()(OrientedBox2<Real> const & box0,OrientedBox2<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643574)

<a id="sym-643572"></a>

## gte::FIQuery::Outside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2OrientedBox2.h, строка 63 · prototype

```
bool gte::FIQuery::Outside(Vector2<Real> const & origin,Vector2<Real> const & normal,std::vector<Vector2<Real>> & polygon)
```

[Разбор связанной реализации](symbols-0644.md#sym-643575)

Комментарий исходника

```
The line normals are inner pointing.  The function returns true
when the incoming polygon is outside the line, in which case the
boxes do not intersect.  If the function returns false, the outgoing
polygon is the incoming polygon intersected with the closed halfspace
defined by the line.
```

<a id="sym-643573"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2OrientedBox2.h, строка 70 · function

```
TIQuery<Real,OrientedBox2<Real>,OrientedBox2<Real>>::Result gte::TIQuery::operator ()(OrientedBox2<Real> const & box0,OrientedBox2<Real> const & box1)
```

AST · строки 70–128

```
73 Объявляет — Result result;
76 Объявляет — Vector2<Real> const* A0 = &box0.axis[0];
77 Объявляет — Vector2<Real> const* A1 = &box1.axis[0];
78 Объявляет — Vector2<Real> const& E0 = box0.extent;
79 Объявляет — Vector2<Real> const& E1 = box1.extent;
82 Объявляет — Vector2<Real> D = box1.center - box0.center;
84 Объявляет — Real absA0dA1[2][2], rSum;
87 Записывает в absA0dA1[0][0] значение std::abs(Dot(A0[0], A1[0]))
88 Записывает в absA0dA1[0][1] значение std::abs(Dot(A0[0], A1[1]))
89 Записывает в rSum значение E0[0] + E1[0] * absA0dA1[0][0] + E1[1] * absA0dA1[0][1]
90 Если (std::abs(Dot(A0[0], D)) > rSum)
92   Записывает в result.intersect значение false
93   Записывает в result.separating значение 0
94   Возвращает result
98 Записывает в absA0dA1[1][0] значение std::abs(Dot(A0[1], A1[0]))
99 Записывает в absA0dA1[1][1] значение std::abs(Dot(A0[1], A1[1]))
100 Записывает в rSum значение E0[1] + E1[0] * absA0dA1[1][0] + E1[1] * absA0dA1[1][1]
101 Если (std::abs(Dot(A0[1], D)) > rSum)
103   Записывает в result.intersect значение false
104   Записывает в result.separating значение 1
105   Возвращает result
109 Записывает в rSum значение E1[0] + E0[0] * absA0dA1[0][0] + E0[1] * absA0dA1[1][0]
110 Если (std::abs(Dot(A1[0], D)) > rSum)
112   Записывает в result.intersect значение false
113   Записывает в result.separating значение 2
114   Возвращает result
118 Записывает в rSum значение E1[1] + E0[0] * absA0dA1[0][1] + E0[1] * absA0dA1[1][1]
119 Если (std::abs(Dot(A1[1], D)) > rSum)
121   Записывает в result.intersect значение false
122   Записывает в result.separating значение 3
123   Возвращает result
126 Записывает в result.intersect значение true
127 Возвращает result
```

<a id="sym-643574"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2OrientedBox2.h, строка 132 · function

```
FIQuery<Real,OrientedBox2<Real>,OrientedBox2<Real>>::Result gte::FIQuery::operator ()(OrientedBox2<Real> const & box0,OrientedBox2<Real> const & box1)
```

AST · строки 132–168

```
135 Объявляет — Result result;
136 Записывает в result.intersect значение true
140 Объявляет — std::array<Vector2<Real>, 4> vertex;
141 Вызывает box0.GetVertices(vertex)
142 Вызывает result.polygon.push_back(vertex[0])
143 Вызывает result.polygon.push_back(vertex[1])
144 Вызывает result.polygon.push_back(vertex[3])
145 Вызывает result.polygon.push_back(vertex[2])
150 Вызывает box1.GetVertices(vertex)
151 Объявляет — std::array<Vector2<Real>, 4> normal = { box1.axis[1], -box1.axis[0], box1.axis[0], -box1.axis[1] };
156 Цикл — for (int i = 0; i < 4; ++i)
158   Если (Outside(vertex[i], normal[i], result.polygon))
161     Записывает в result.intersect значение false
162     Вызывает result.polygon.clear()
163     Выходит из ближайшего цикла или switch — break;
167 Возвращает result
```

<a id="sym-643575"></a>

## gte::FIQuery::Outside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2OrientedBox2.h, строка 171 · function

```
bool gte::FIQuery::Outside(Vector2<Real> const & origin,Vector2<Real> const & normal,std::vector<Vector2<Real>> & polygon)
```

AST · строки 171–292

```
177 Объявляет — int const numVertices = static_cast<int>(polygon.size());
178 Объявляет — std::vector<Real> distance(numVertices);
179 Объявляет — int positive = 0, negative = 0, positiveIndex = -1;
180 Цикл — for (int i = 0; i < numVertices; ++i)
182   Записывает в distance[i] значение Dot(normal, polygon[i] - origin)
183   Если (distance[i] > (Real)0)
185     Операция — ++positive
186     Если (positiveIndex == -1)
188       Записывает в positiveIndex значение i
191   Иначе
191     Если (distance[i] < (Real)0)
193       Операция — ++negative
197 Если (positive == 0)
200   Возвращает true
203 Если (negative == 0)
207   Возвращает false
211 Объявляет — std::vector<Vector2<Real>> clipPolygon;
212 Объявляет — Vector2<Real> vertex;
213 Объявляет — int curr, prev;
214 Объявляет — Real t;
216 Если (positiveIndex > 0)
219   Записывает в curr значение positiveIndex
220   Записывает в prev значение curr - 1
221   Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
222   Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
223   Вызывает clipPolygon.push_back(vertex)
226   Цикл с условием — while (curr < numVertices && distance[curr] > (Real)0)
228     Вызывает clipPolygon.push_back(polygon[curr++])
232   Если (curr < numVertices)
234     Записывает в prev значение curr - 1
236   Иначе
238     Записывает в curr значение 0
239     Записывает в prev значение numVertices - 1
241   Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
242   Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
243   Вызывает clipPolygon.push_back(vertex)
245 Иначе
248   Записывает в curr значение 0
249   Цикл с условием — while (curr < numVertices && distance[curr] > (Real)0)
251     Вызывает clipPolygon.push_back(polygon[curr++])
255   Записывает в prev значение curr - 1
256   Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
257   Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
258   Вызывает clipPolygon.push_back(vertex)
261   Цикл с условием — while (curr < numVertices && distance[curr] <= (Real)0)
263     Операция — curr++
267   Если (curr < numVertices)
269     Записывает в prev значение curr - 1
270     Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
271     Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
272     Вызывает clipPolygon.push_back(vertex)
275     Цикл с условием — while (curr < numVertices && distance[curr] > (Real)0)
277       Вызывает clipPolygon.push_back(polygon[curr++])
280   Иначе
282     Записывает в curr значение 0
283     Записывает в prev значение numVertices - 1
284     Записывает в t значение distance[curr] / (distance[curr] - distance[prev])
285     Записывает в vertex значение polygon[curr] + t * (polygon[prev] - polygon[curr])
286     Вызывает clipPolygon.push_back(vertex)
290 Записывает в polygon значение clipPolygon
291 Возвращает false
```

<a id="sym-643576"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2Sector2.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(OrientedBox2<Real> const & box,Sector2<Real> const & sector)
```

[Разбор связанной реализации](symbols-0644.md#sym-643577)

<a id="sym-643577"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox2Sector2.h, строка 35 · function

```
TIQuery<Real,OrientedBox2<Real>,Sector2<Real>>::Result gte::TIQuery::operator ()(OrientedBox2<Real> const & box,Sector2<Real> const & sector)
```

AST · строки 35–134

```
38 Объявляет — Result result;
41 Объявляет — Vector2<Real> CmV = box.center - sector.vertex;
42 Объявляет — Vector2<Real> P{ Dot(box.axis[0], CmV), Dot(box.axis[1], CmV) };
43 Если (std::abs(P[0]) <= box.extent[0] && std::abs(P[1]) <= box.extent[1])
46   Записывает в result.intersect значение true
47   Возвращает result
51 Объявляет — Vector2<Real> U0 { +sector.cosAngle * sector.direction[0] + sector.sinAngle * sector.direction[1], -sector.sinAngle * sector.direction[0] + sector.cosAngle * sector.direction[1] };
56 Объявляет — Vector2<Real> N0 = Perp(U0);
57 Объявляет — Real prjcen0 = Dot(N0, CmV);
58 Объявляет — Real radius0 = box.extent[0] * std::abs(Dot(N0, box.axis[0])) + box.extent[1] * std::abs(Dot(N0, box.axis[1]));
60 Если (prjcen0 > radius0)
62   Записывает в result.intersect значение false
63   Возвращает result
68 Объявляет — Vector2<Real> U1 { +sector.cosAngle * sector.direction[0] - sector.sinAngle * sector.direction[1], +sector.sinAngle * sector.direction[0] + sector.cosAngle * sector.direction[1] };
73 Объявляет — Vector2<Real> N1 = -Perp(U1);
74 Объявляет — Real prjcen1 = Dot(N1, CmV);
75 Объявляет — Real radius1 = box.extent[0] * std::abs(Dot(N1, box.axis[0])) + box.extent[1] * std::abs(Dot(N1, box.axis[1]));
77 Если (prjcen1 > radius1)
79   Записывает в result.intersect значение false
80   Возвращает result
84 Объявляет — Vector2<Real> e0U0 = box.extent[0] * box.axis[0];
85 Объявляет — Vector2<Real> e1U1 = box.extent[1] * box.axis[1];
86 Объявляет — std::vector<Vector2<Real>> polygon;
87 Вызывает polygon.reserve(8)
88 Вызывает polygon.push_back(box.center - e0U0 - e1U1)
89 Вызывает polygon.push_back(box.center + e0U0 - e1U1)
90 Вызывает polygon.push_back(box.center + e0U0 + e1U1)
91 Вызывает polygon.push_back(box.center - e0U0 + e1U1)
93 Объявляет — FIQuery<Real, Halfspace<2, Real>, std::vector<Vector2<Real>>> hpQuery;
94 Объявляет — typename FIQuery<Real, Halfspace<2, Real>, std::vector<Vector2<Real>>>::Result hpResult;
95 Объявляет — Halfspace<2, Real> halfspace;
98 Если (prjcen0 >= -radius0)
100   Записывает в halfspace.normal значение -N0
101   Записывает в halfspace.constant значение Dot(halfspace.normal, sector.vertex)
102   Записывает в hpResult значение hpQuery(halfspace, polygon)
103   Записывает в polygon значение std::move(hpResult.polygon)
107 Если (prjcen1 >= -radius1)
109   Записывает в halfspace.normal значение -N1
110   Записывает в halfspace.constant значение Dot(halfspace.normal, sector.vertex)
111   Записывает в hpResult значение hpQuery(halfspace, polygon)
112   Записывает в polygon значение std::move(hpResult.polygon)
115 Объявляет — DCPQuery<Real, Vector2<Real>, Segment2<Real>> psQuery;
116 Объявляет — typename DCPQuery<Real, Vector2<Real>, Segment2<Real>>::Result psResult;
117 Объявляет — int const numVertices = static_cast<int>(polygon.size());
118 Если (numVertices >= 2)
120   Цикл — for (int i0 = numVertices - 1, i1 = 0; i1 < numVertices; i0 = i1++)
122     Объявляет — Segment2<Real> segment(polygon[i0], polygon[i1]);
123     Записывает в psResult значение psQuery(sector.vertex, segment)
124     Если (psResult.distance <= sector.radius)
126       Записывает в result.intersect значение true
127       Возвращает result
132 Записывает в result.intersect значение false
133 Возвращает result
```

<a id="sym-643578"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Cone3.h, строка 45 · function

```
Result gte::TIQuery::operator ()(OrientedBox<3,Real> const & box,Cone<3,Real> const & cone)
```

AST · строки 45–73

```
50 Объявляет — Vector<3, Real> diff = box.center - cone.ray.origin;
51 Объявляет — Vector<3, Real> xfrmBoxCenter { Dot(box.axis[0], diff), Dot(box.axis[1], diff), Dot(box.axis[2], diff) };
57 Объявляет — AlignedBox<3, Real> xfrmBox;
58 Записывает в xfrmBox.min значение xfrmBoxCenter - box.extent
59 Записывает в xfrmBox.max значение xfrmBoxCenter + box.extent
61 Объявляет — Cone<3, Real> xfrmCone = cone;
62 Цикл — for (int i = 0; i < 3; ++i)
64   Записывает в xfrmCone.ray.origin[i] значение (Real)0
65   Записывает в xfrmCone.ray.direction[i] значение Dot(box.axis[i], cone.ray.direction)
69 Объявляет — auto bcResult = TIQuery<Real, AlignedBox<3, Real>, Cone<3, Real>>::operator()(xfrmBox, xfrmCone);
70 Объявляет — Result result;
71 Записывает в result.intersect значение bcResult.intersect
72 Возвращает result
```

<a id="sym-643579"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Cylinder3.h, строка 27 · prototype

```
Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643580)

<a id="sym-643580"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Cylinder3.h, строка 33 · function

```
TIQuery<Real,OrientedBox3<Real>,Cylinder3<Real>>::Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box,Cylinder3<Real> const & cylinder)
```

AST · строки 33–53

```
37 Объявляет — AlignedBox3<Real> aabb(-box.extent, box.extent);
38 Объявляет — Vector3<Real> diff = cylinder.axis.origin - box.center;
39 Объявляет — Cylinder3<Real> transformedCylinder;
40 Записывает в transformedCylinder.radius значение cylinder.radius
41 Записывает в transformedCylinder.height значение cylinder.height
42 Цикл — for (int i = 0; i < 3; ++i)
44   Записывает в transformedCylinder.axis.origin[i] значение Dot(box.axis[i], diff)
45   Записывает в transformedCylinder.axis.direction[i] значение Dot(box.axis[i], cylinder.axis.direction)
48 Объявляет — TIQuery<Real, AlignedBox3<Real>, Cylinder3<Real>> aabbCylinderQuery;
49 Объявляет — auto aabbCylinderResult = aabbCylinderQuery(aabb, transformedCylinder);
50 Объявляет — Result result;
51 Записывает в result.intersect значение aabbCylinderResult.intersect
52 Возвращает result
```

<a id="sym-643581"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Frustum3.h, строка 31 · prototype

```
Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box,Frustum3<Real> const & frustum)
```

[Разбор связанной реализации](symbols-0644.md#sym-643582)

<a id="sym-643582"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Frustum3.h, строка 38 · function

```
TIQuery<Real,OrientedBox3<Real>,Frustum3<Real>>::Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box,Frustum3<Real> const & frustum)
```

AST · строки 38–370

```
41 Объявляет — Result result;
44 Объявляет — Vector3<Real> const* axis = &box.axis[0];
45 Объявляет — Vector3<Real> const& extent = box.extent;
47 Объявляет — Vector3<Real> diff = box.center - frustum.origin;
49 Объявляет — Real A[3];
50 Объявляет — Real B[3];
51 Объявляет — Real C[3];
52 Объявляет — Real D[3];
53 Объявляет — Real NA[3];
54 Объявляет — Real NB[3];
55 Объявляет — Real NC[3];
56 Объявляет — Real ND[3];
57 Объявляет — Real RC[3];
58 Объявляет — Real RD[3];
59 Объявляет — Real UC[3];
60 Объявляет — Real UD[3];
61 Объявляет — Real NApRC[3];
62 Объявляет — Real NAmRC[3];
63 Объявляет — Real NBpUC[3];
64 Объявляет — Real NBmUC[3];
65 Объявляет — Real RBpUA[3];
66 Объявляет — Real RBmUA[3];
67 Объявляет — Real DdD, radius, p, fmin, fmax, MTwoUF, MTwoRF, tmp;
68 Объявляет — int i, j;
71 Записывает в D[2] значение Dot(diff, frustum.dVector)
72 Цикл — for (i = 0; i < 3; ++i)
74   Записывает в C[i] значение Dot(axis[i], frustum.dVector)
76 Записывает в radius значение extent[0] * std::abs(C[0]) + extent[1] * std::abs(C[1]) + extent[2] * std::abs(C[2])
80 Если (D[2] + radius < frustum.dMin || D[2] - radius > frustum.dMax)
83   Записывает в result.intersect значение false
84   Возвращает result
88 Цикл — for (i = 0; i < 3; ++i)
90   Записывает в A[i] значение Dot(axis[i], frustum.rVector)
91   Записывает в RC[i] значение frustum.rBound*C[i]
92   Записывает в NA[i] значение frustum.dMin*A[i]
93   Записывает в NAmRC[i] значение NA[i] - RC[i]
95 Записывает в D[0] значение Dot(diff, frustum.rVector)
96 Записывает в radius значение extent[0] * std::abs(NAmRC[0]) + extent[1] * std::abs(NAmRC[1]) + extent[2] * std::abs(NAmRC[2])
100 Записывает в ND[0] значение frustum.dMin*D[0]
101 Записывает в RD[2] значение frustum.rBound*D[2]
102 Записывает в DdD значение ND[0] - RD[2]
103 Записывает в MTwoRF значение frustum.GetMTwoRF()
104 Если (DdD + radius < MTwoRF || DdD > radius)
106   Записывает в result.intersect значение false
107   Возвращает result
111 Цикл — for (i = 0; i < 3; ++i)
113   Записывает в NApRC[i] значение NA[i] + RC[i]
115 Записывает в radius значение extent[0] * std::abs(NApRC[0]) + extent[1] * std::abs(NApRC[1]) + extent[2] * std::abs(NApRC[2])
119 Записывает в DdD значение -(ND[0] + RD[2])
120 Если (DdD + radius < MTwoRF || DdD > radius)
122   Записывает в result.intersect значение false
123   Возвращает result
127 Цикл — for (i = 0; i < 3; ++i)
129   Записывает в B[i] значение Dot(axis[i], frustum.uVector)
130   Записывает в UC[i] значение frustum.uBound*C[i]
131   Записывает в NB[i] значение frustum.dMin*B[i]
132   Записывает в NBmUC[i] значение NB[i] - UC[i]
134 Записывает в D[1] значение Dot(diff, frustum.uVector)
135 Записывает в radius значение extent[0] * std::abs(NBmUC[0]) + extent[1] * std::abs(NBmUC[1]) + extent[2] * std::abs(NBmUC[2])
139 Записывает в ND[1] значение frustum.dMin*D[1]
140 Записывает в UD[2] значение frustum.uBound*D[2]
141 Записывает в DdD значение ND[1] - UD[2]
142 Записывает в MTwoUF значение frustum.GetMTwoUF()
143 Если (DdD + radius < MTwoUF || DdD > radius)
145   Записывает в result.intersect значение false
146   Возвращает result
150 Цикл — for (i = 0; i < 3; ++i)
152   Записывает в NBpUC[i] значение NB[i] + UC[i]
154 Записывает в radius значение extent[0] * std::abs(NBpUC[0]) + extent[1] * std::abs(NBpUC[1]) + extent[2] * std::abs(NBpUC[2])
158 Записывает в DdD значение -(ND[1] + UD[2])
159 Если (DdD + radius < MTwoUF || DdD > radius)
161   Записывает в result.intersect значение false
162   Возвращает result
166 Цикл — for (i = 0; i < 3; ++i)
168   Записывает в p значение frustum.rBound*std::abs(A[i]) + frustum.uBound*std::abs(B[i])
170   Записывает в NC[i] значение frustum.dMin*C[i]
171   Записывает в fmin значение NC[i] - p
172   Если (fmin < (Real)0)
174     Обновляет fmin операцией *= с frustum.GetDRatio()
176   Записывает в fmax значение NC[i] + p
177   Если (fmax >(Real)0)
179     Обновляет fmax операцией *= с frustum.GetDRatio()
181   Записывает в DdD значение A[i] * D[0] + B[i] * D[1] + C[i] * D[2]
182   Если (DdD + extent[i] < fmin || DdD - extent[i] > fmax)
184     Записывает в result.intersect значение false
185     Возвращает result
190 Цикл — for (i = 0; i < 3; ++i)
192   Записывает в p значение frustum.uBound*std::abs(C[i])
193   Записывает в fmin значение -NB[i] - p
194   Если (fmin < (Real)0)
196     Обновляет fmin операцией *= с frustum.GetDRatio()
198   Записывает в fmax значение -NB[i] + p
199   Если (fmax >(Real)0)
201     Обновляет fmax операцией *= с frustum.GetDRatio()
203   Записывает в DdD значение C[i] * D[1] - B[i] * D[2]
204   Записывает в radius значение extent[0] * std::abs(B[i] * C[0] - B[0] * C[i]) + extent[1] * std::abs(B[i] * C[1] - B[1] * C[i]) + extent[2] * std::abs(B[i] * C[2] - B[2] * C[i])
208   Если (DdD + radius < fmin || DdD - radius > fmax)
210     Записывает в result.intersect значение false
211     Возвращает result
216 Цикл — for (i = 0; i < 3; ++i)
218   Записывает в p значение frustum.rBound*std::abs(C[i])
219   Записывает в fmin значение NA[i] - p
220   Если (fmin < (Real)0)
222     Обновляет fmin операцией *= с frustum.GetDRatio()
224   Записывает в fmax значение NA[i] + p
225   Если (fmax >(Real)0)
227     Обновляет fmax операцией *= с frustum.GetDRatio()
229   Записывает в DdD значение -C[i] * D[0] + A[i] * D[2]
230   Записывает в radius значение extent[0] * std::abs(A[i] * C[0] - A[0] * C[i]) + extent[1] * std::abs(A[i] * C[1] - A[1] * C[i]) + extent[2] * std::abs(A[i] * C[2] - A[2] * C[i])
234   Если (DdD + radius < fmin || DdD - radius > fmax)
236     Записывает в result.intersect значение false
237     Возвращает result
242 Цикл — for (i = 0; i < 3; ++i)
244   Объявляет — Real fRB = frustum.rBound*B[i];
245   Объявляет — Real fUA = frustum.uBound*A[i];
246   Записывает в RBpUA[i] значение fRB + fUA
247   Записывает в RBmUA[i] значение fRB - fUA
249 Цикл — for (i = 0; i < 3; ++i)
251   Записывает в p значение frustum.rBound*std::abs(NBmUC[i]) + frustum.uBound*std::abs(NAmRC[i])
253   Записывает в tmp значение -frustum.dMin*RBmUA[i]
254   Записывает в fmin значение tmp - p
255   Если (fmin < (Real)0)
257     Обновляет fmin операцией *= с frustum.GetDRatio()
259   Записывает в fmax значение tmp + p
260   Если (fmax >(Real)0)
262     Обновляет fmax операцией *= с frustum.GetDRatio()
264   Записывает в DdD значение D[0] * NBmUC[i] - D[1] * NAmRC[i] - D[2] * RBmUA[i]
265   Записывает в radius значение (Real)0
266   Цикл — for (j = 0; j < 3; j++)
268     Обновляет radius операцией += с extent[j] * std::abs(A[j] * NBmUC[i] - B[j] * NAmRC[i] - C[j] * RBmUA[i])
271   Если (DdD + radius < fmin || DdD - radius > fmax)
273     Записывает в result.intersect значение false
274     Возвращает result
279 Цикл — for (i = 0; i < 3; ++i)
281   Записывает в p значение frustum.rBound*std::abs(NBpUC[i]) + frustum.uBound*std::abs(NAmRC[i])
283   Записывает в tmp значение -frustum.dMin*RBpUA[i]
284   Записывает в fmin значение tmp - p
285   Если (fmin < (Real)0)
287     Обновляет fmin операцией *= с frustum.GetDRatio()
289   Записывает в fmax значение tmp + p
290   Если (fmax >(Real)0)
292     Обновляет fmax операцией *= с frustum.GetDRatio()
294   Записывает в DdD значение D[0] * NBpUC[i] - D[1] * NAmRC[i] - D[2] * RBpUA[i]
295   Записывает в radius значение (Real)0
296   Цикл — for (j = 0; j < 3; ++j)
298     Обновляет radius операцией += с extent[j] * std::abs(A[j] * NBpUC[i] - B[j] * NAmRC[i] - C[j] * RBpUA[i])
301   Если (DdD + radius < fmin || DdD - radius > fmax)
303     Записывает в result.intersect значение false
304     Возвращает result
309 Цикл — for (i = 0; i < 3; ++i)
311   Записывает в p значение frustum.rBound*std::abs(NBmUC[i]) + frustum.uBound*std::abs(NApRC[i])
313   Записывает в tmp значение frustum.dMin*RBpUA[i]
314   Записывает в fmin значение tmp - p
315   Если (fmin < (Real)0)
317     Обновляет fmin операцией *= с frustum.GetDRatio()
319   Записывает в fmax значение tmp + p
320   Если (fmax >(Real)0)
322     Обновляет fmax операцией *= с frustum.GetDRatio()
324   Записывает в DdD значение D[0] * NBmUC[i] - D[1] * NApRC[i] + D[2] * RBpUA[i]
325   Записывает в radius значение (Real)0
326   Цикл — for (j = 0; j < 3; ++j)
328     Обновляет radius операцией += с extent[j] * std::abs(A[j] * NBmUC[i] - B[j] * NApRC[i] + C[j] * RBpUA[i])
331   Если (DdD + radius < fmin || DdD - radius > fmax)
333     Записывает в result.intersect значение false
334     Возвращает result
339 Цикл — for (i = 0; i < 3; ++i)
341   Записывает в p значение frustum.rBound*std::abs(NBpUC[i]) + frustum.uBound*std::abs(NApRC[i])
343   Записывает в tmp значение frustum.dMin*RBmUA[i]
344   Записывает в fmin значение tmp - p
345   Если (fmin < (Real)0)
347     Обновляет fmin операцией *= с frustum.GetDRatio()
349   Записывает в fmax значение tmp + p
350   Если (fmax >(Real)0)
352     Обновляет fmax операцией *= с frustum.GetDRatio()
354   Записывает в DdD значение D[0] * NBpUC[i] - D[1] * NApRC[i] + D[2] * RBmUA[i]
355   Записывает в radius значение (Real)0
356   Цикл — for (j = 0; j < 3; ++j)
358     Обновляет radius операцией += с extent[j] * std::abs(A[j] * NBpUC[i] - B[j] * NApRC[i] + C[j] * RBmUA[i])
361   Если (DdD + radius < fmin || DdD - radius > fmax)
363     Записывает в result.intersect значение false
364     Возвращает result
368 Записывает в result.intersect значение true
369 Возвращает result
```

<a id="sym-643583"></a>

## gte::TIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3OrientedBox3.h, строка 52 · prototype

```
gte::TIQuery::Result::Result(Real inEpsilon=(Real)0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643355) · [вариант 2](symbols-0644.md#sym-643585)

Комментарий исходника

```
The 'epsilon' value must be nonnegative.
```

<a id="sym-643584"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3OrientedBox3.h, строка 59 · prototype

```
Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643586)

<a id="sym-643585"></a>

## gte::TIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3OrientedBox3.h, строка 66 · function

```
gte::TIQuery::Result::Result(Real inEpsilon)
```

AST · строки 66–76

```
68 Если (inEpsilon >= (Real)0)
70   Записывает в epsilon значение inEpsilon
72 Иначе
74   Записывает в epsilon значение (Real)0
```

<a id="sym-643586"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3OrientedBox3.h, строка 80 · function

```
TIQuery<Real,OrientedBox3<Real>,OrientedBox3<Real>>::Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

AST · строки 80–333

```
83 Объявляет — Result result;
86 Объявляет — Vector3<Real> const& C0 = box0.center;
87 Объявляет — Vector3<Real> const* A0 = &box0.axis[0];
88 Объявляет — Vector3<Real> const& E0 = box0.extent;
89 Объявляет — Vector3<Real> const& C1 = box1.center;
90 Объявляет — Vector3<Real> const* A1 = &box1.axis[0];
91 Объявляет — Vector3<Real> const& E1 = box1.extent;
93 Объявляет — const Real cutoff = (Real)1 - result.epsilon;
94 Объявляет — bool existsParallelPair = false;
97 Объявляет — Vector3<Real> D = C1 - C0;
99 Объявляет — Real dot01[3][3];
100 Объявляет — Real absDot01[3][3];
101 Объявляет — Real dotDA0[3];
102 Объявляет — Real r0, r1, r;
103 Объявляет — Real r01;
106 Цикл — for (int i = 0; i < 3; ++i)
108   Записывает в dot01[0][i] значение Dot(A0[0], A1[i])
109   Записывает в absDot01[0][i] значение std::abs(dot01[0][i])
110   Если (absDot01[0][i] > cutoff)
112     Записывает в existsParallelPair значение true
115 Записывает в dotDA0[0] значение Dot(D, A0[0])
116 Записывает в r значение std::abs(dotDA0[0])
117 Записывает в r1 значение E1[0] * absDot01[0][0] + E1[1] * absDot01[0][1] + E1[2] * absDot01[0][2]
118 Записывает в r01 значение E0[0] + r1
119 Если (r > r01)
121   Записывает в result.intersect значение false
122   Записывает в result.separating[0] значение 0
123   Записывает в result.separating[1] значение -1
124   Возвращает result
128 Цикл — for (int i = 0; i < 3; ++i)
130   Записывает в dot01[1][i] значение Dot(A0[1], A1[i])
131   Записывает в absDot01[1][i] значение std::abs(dot01[1][i])
132   Если (absDot01[1][i] > cutoff)
134     Записывает в existsParallelPair значение true
137 Записывает в dotDA0[1] значение Dot(D, A0[1])
138 Записывает в r значение std::abs(dotDA0[1])
139 Записывает в r1 значение E1[0] * absDot01[1][0] + E1[1] * absDot01[1][1] + E1[2] * absDot01[1][2]
140 Записывает в r01 значение E0[1] + r1
141 Если (r > r01)
143   Записывает в result.intersect значение false
144   Записывает в result.separating[0] значение 1
145   Записывает в result.separating[1] значение -1
146   Возвращает result
150 Цикл — for (int i = 0; i < 3; ++i)
152   Записывает в dot01[2][i] значение Dot(A0[2], A1[i])
153   Записывает в absDot01[2][i] значение std::abs(dot01[2][i])
154   Если (absDot01[2][i] > cutoff)
156     Записывает в existsParallelPair значение true
159 Записывает в dotDA0[2] значение Dot(D, A0[2])
160 Записывает в r значение std::abs(dotDA0[2])
161 Записывает в r1 значение E1[0] * absDot01[2][0] + E1[1] * absDot01[2][1] + E1[2] * absDot01[2][2]
162 Записывает в r01 значение E0[2] + r1
163 Если (r > r01)
165   Записывает в result.intersect значение false
166   Записывает в result.separating[0] значение 2
167   Записывает в result.separating[1] значение -1
168   Возвращает result
172 Записывает в r значение std::abs(Dot(D, A1[0]))
173 Записывает в r0 значение E0[0] * absDot01[0][0] + E0[1] * absDot01[1][0] + E0[2] * absDot01[2][0]
174 Записывает в r01 значение r0 + E1[0]
175 Если (r > r01)
177   Записывает в result.intersect значение false
178   Записывает в result.separating[0] значение -1
179   Записывает в result.separating[1] значение 0
180   Возвращает result
184 Записывает в r значение std::abs(Dot(D, A1[1]))
185 Записывает в r0 значение E0[0] * absDot01[0][1] + E0[1] * absDot01[1][1] + E0[2] * absDot01[2][1]
186 Записывает в r01 значение r0 + E1[1]
187 Если (r > r01)
189   Записывает в result.intersect значение false
190   Записывает в result.separating[0] значение -1
191   Записывает в result.separating[1] значение 1
192   Возвращает result
196 Записывает в r значение std::abs(Dot(D, A1[2]))
197 Записывает в r0 значение E0[0] * absDot01[0][2] + E0[1] * absDot01[1][2] + E0[2] * absDot01[2][2]
198 Записывает в r01 значение r0 + E1[2]
199 Если (r > r01)
201   Записывает в result.intersect значение false
202   Записывает в result.separating[0] значение -1
203   Записывает в result.separating[1] значение 2
204   Возвращает result
209 Если (existsParallelPair)
211   Возвращает true
215 Записывает в r значение std::abs(dotDA0[2] * dot01[1][0] - dotDA0[1] * dot01[2][0])
216 Записывает в r0 значение E0[1] * absDot01[2][0] + E0[2] * absDot01[1][0]
217 Записывает в r1 значение E1[1] * absDot01[0][2] + E1[2] * absDot01[0][1]
218 Записывает в r01 значение r0 + r1
219 Если (r > r01)
221   Записывает в result.intersect значение false
222   Записывает в result.separating[0] значение 0
223   Записывает в result.separating[1] значение 0
224   Возвращает result
228 Записывает в r значение std::abs(dotDA0[2] * dot01[1][1] - dotDA0[1] * dot01[2][1])
229 Записывает в r0 значение E0[1] * absDot01[2][1] + E0[2] * absDot01[1][1]
230 Записывает в r1 значение E1[0] * absDot01[0][2] + E1[2] * absDot01[0][0]
231 Записывает в r01 значение r0 + r1
232 Если (r > r01)
234   Записывает в result.intersect значение false
235   Записывает в result.separating[0] значение 0
236   Записывает в result.separating[1] значение 1
237   Возвращает result
241 Записывает в r значение std::abs(dotDA0[2] * dot01[1][2] - dotDA0[1] * dot01[2][2])
242 Записывает в r0 значение E0[1] * absDot01[2][2] + E0[2] * absDot01[1][2]
243 Записывает в r1 значение E1[0] * absDot01[0][1] + E1[1] * absDot01[0][0]
244 Записывает в r01 значение r0 + r1
245 Если (r > r01)
247   Записывает в result.intersect значение false
248   Записывает в result.separating[0] значение 0
249   Записывает в result.separating[1] значение 2
250   Возвращает result
254 Записывает в r значение std::abs(dotDA0[0] * dot01[2][0] - dotDA0[2] * dot01[0][0])
255 Записывает в r0 значение E0[0] * absDot01[2][0] + E0[2] * absDot01[0][0]
256 Записывает в r1 значение E1[1] * absDot01[1][2] + E1[2] * absDot01[1][1]
257 Записывает в r01 значение r0 + r1
258 Если (r > r01)
260   Записывает в result.intersect значение false
261   Записывает в result.separating[0] значение 1
262   Записывает в result.separating[1] значение 0
263   Возвращает result
267 Записывает в r значение std::abs(dotDA0[0] * dot01[2][1] - dotDA0[2] * dot01[0][1])
268 Записывает в r0 значение E0[0] * absDot01[2][1] + E0[2] * absDot01[0][1]
269 Записывает в r1 значение E1[0] * absDot01[1][2] + E1[2] * absDot01[1][0]
270 Записывает в r01 значение r0 + r1
271 Если (r > r01)
273   Записывает в result.intersect значение false
274   Записывает в result.separating[0] значение 1
275   Записывает в result.separating[1] значение 1
276   Возвращает result
280 Записывает в r значение std::abs(dotDA0[0] * dot01[2][2] - dotDA0[2] * dot01[0][2])
281 Записывает в r0 значение E0[0] * absDot01[2][2] + E0[2] * absDot01[0][2]
282 Записывает в r1 значение E1[0] * absDot01[1][1] + E1[1] * absDot01[1][0]
283 Записывает в r01 значение r0 + r1
284 Если (r > r01)
286   Записывает в result.intersect значение false
287   Записывает в result.separating[0] значение 1
288   Записывает в result.separating[1] значение 2
289   Возвращает result
293 Записывает в r значение std::abs(dotDA0[1] * dot01[0][0] - dotDA0[0] * dot01[1][0])
294 Записывает в r0 значение E0[0] * absDot01[1][0] + E0[1] * absDot01[0][0]
295 Записывает в r1 значение E1[1] * absDot01[2][2] + E1[2] * absDot01[2][1]
296 Записывает в r01 значение r0 + r1
297 Если (r > r01)
299   Записывает в result.intersect значение false
300   Записывает в result.separating[0] значение 2
301   Записывает в result.separating[1] значение 0
302   Возвращает result
306 Записывает в r значение std::abs(dotDA0[1] * dot01[0][1] - dotDA0[0] * dot01[1][1])
307 Записывает в r0 значение E0[0] * absDot01[1][1] + E0[1] * absDot01[0][1]
308 Записывает в r1 значение E1[0] * absDot01[2][2] + E1[2] * absDot01[2][0]
309 Записывает в r01 значение r0 + r1
310 Если (r > r01)
312   Записывает в result.intersect значение false
313   Записывает в result.separating[0] значение 2
314   Записывает в result.separating[1] значение 1
315   Возвращает result
319 Записывает в r значение std::abs(dotDA0[1] * dot01[0][2] - dotDA0[0] * dot01[1][2])
320 Записывает в r0 значение E0[0] * absDot01[1][2] + E0[1] * absDot01[0][2]
321 Записывает в r1 значение E1[0] * absDot01[2][1] + E1[1] * absDot01[2][0]
322 Записывает в r01 значение r0 + r1
323 Если (r > r01)
325   Записывает в result.intersect значение false
326   Записывает в result.separating[0] значение 2
327   Записывает в result.separating[1] значение 2
328   Возвращает result
331 Записывает в result.intersect значение true
332 Возвращает result
```

<a id="sym-643587"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Sphere3.h, строка 31 · function

```
Result gte::TIQuery::operator ()(OrientedBox3<Real> const & box,Sphere3<Real> const & sphere)
```

AST · строки 31–38

```
33 Объявляет — DCPQuery<Real, Vector3<Real>, OrientedBox3<Real>> pbQuery;
34 Объявляет — auto pbResult = pbQuery(sphere.center, box);
35 Объявляет — Result result;
36 Записывает в result.intersect значение (pbResult.sqrDistance <= sphere.radius * sphere.radius)
37 Возвращает result
```

<a id="sym-643588"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrOrientedBox3Sphere3.h, строка 56 · function

```
Result gte::FIQuery::operator ()(OrientedBox3<Real> const & box,Vector3<Real> const & boxVelocity,Sphere3<Real> const & sphere,Vector3<Real> const & sphereVelocity)
```

AST · строки 56–92

```
59 Объявляет — Result result;
60 Записывает в result.intersectionType значение 0
61 Записывает в result.contactTime значение (Real)0
62 Записывает в result.contactPoint значение { (Real)0, (Real)0, (Real)0 }
67 Объявляет — Vector3<Real> temp = sphere.center - box.center;
68 Объявляет — Vector3<Real> C { Dot(temp, box.axis[0]), Dot(temp, box.axis[1]), Dot(temp, box.axis[2]) };
75 Записывает в temp значение sphereVelocity - boxVelocity
76 Объявляет — Vector3<Real> V { Dot(temp, box.axis[0]), Dot(temp, box.axis[1]), Dot(temp, box.axis[2]) };
83 Вызывает this->DoQuery(box.extent, C, sphere.radius, V, result)
86 Если (result.intersectionType != 0)
88   Объявляет — auto& P = result.contactPoint;
89   Записывает в P значение box.center + P[0] * box.axis[0] + P[1] * box.axis[1] + P[2] * box.axis[2]
91 Возвращает result
```

<a id="sym-643589"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Capsule3.h, строка 26 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643590)

<a id="sym-643590"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Capsule3.h, строка 33 · function

```
TIQuery<Real,Plane3<Real>,Capsule3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Capsule3<Real> const & capsule)
```

AST · строки 33–55

```
36 Объявляет — Result result;
38 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
39 Объявляет — Real sdistance0 = vpQuery(capsule.segment.p[0], plane).signedDistance;
40 Объявляет — Real sdistance1 = vpQuery(capsule.segment.p[1], plane).signedDistance;
41 Если (sdistance0 * sdistance1 <= (Real)0)
45   Записывает в result.intersect значение true
46   Возвращает result
51 Записывает в result.intersect значение std::abs(sdistance0) <= capsule.radius || std::abs(sdistance1) <= capsule.radius
54 Возвращает result
```

<a id="sym-643591"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Circle3.h, строка 25 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Circle3<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643593)

<a id="sym-643592"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Circle3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Circle3<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643594)

<a id="sym-643593"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Circle3.h, строка 52 · function

```
TIQuery<Real,Plane3<Real>,Circle3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Circle3<Real> const & circle)
```

AST · строки 52–91

```
55 Объявляет — Result result;
58 Объявляет — Plane3<Real> cPlane(circle.normal, circle.center);
61 Объявляет — FIQuery<Real, Plane3<Real>, Plane3<Real>> ppQuery;
62 Объявляет — auto ppResult = ppQuery(plane, cPlane);
63 Если (!ppResult.intersect)
66   Записывает в result.intersect значение false
67   Возвращает result
70 Если (!ppResult.isLine)
73   Записывает в result.intersect значение true
74   Возвращает result
82 Объявляет — Vector3<Real> diff = ppResult.line.origin - circle.center;
83 Объявляет — Real a2 = Dot(ppResult.line.direction, ppResult.line.direction);
84 Объявляет — Real a1 = Dot(diff, ppResult.line.direction);
85 Объявляет — Real a0 = Dot(diff, diff) - circle.radius*circle.radius;
88 Объявляет — Real discr = a1*a1 - a0*a2;
89 Записывает в result.intersect значение (discr >= (Real)0)
90 Возвращает result
```

<a id="sym-643594"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Circle3.h, строка 97 · function

```
FIQuery<Real,Plane3<Real>,Circle3<Real>>::Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Circle3<Real> const & circle)
```

AST · строки 97–163

```
100 Объявляет — Result result;
103 Объявляет — Plane3<Real> cPlane(circle.normal, circle.center);
106 Объявляет — FIQuery<Real, Plane3<Real>, Plane3<Real>> ppQuery;
107 Объявляет — auto ppResult = ppQuery(plane, cPlane);
108 Если (!ppResult.intersect)
111   Записывает в result.intersect значение false
112   Возвращает result
115 Если (!ppResult.isLine)
118   Записывает в result.intersect значение true
119   Записывает в result.isPoints значение false
120   Записывает в result.circle значение circle
121   Возвращает result
129 Объявляет — Vector3<Real> diff = ppResult.line.origin - circle.center;
130 Объявляет — Real a2 = Dot(ppResult.line.direction, ppResult.line.direction);
131 Объявляет — Real a1 = Dot(diff, ppResult.line.direction);
132 Объявляет — Real a0 = Dot(diff, diff) - circle.radius*circle.radius;
134 Объявляет — Real discr = a1*a1 - a0*a2;
135 Если (discr < (Real)0)
138   Записывает в result.intersect значение false
139   Возвращает result
142 Записывает в result.isPoints значение true
144 Объявляет — Real inv = ((Real)1) / a2;
145 Если (discr == (Real)0)
148   Записывает в result.numIntersections значение 1
149   Записывает в result.point[0] значение ppResult.line.origin - (a1*inv)*ppResult.line.direction
151   Возвращает result
156 Объявляет — Real root = std::sqrt(discr);
157 Записывает в result.numIntersections значение 2
158 Записывает в result.point[0] значение ppResult.line.origin - ((a1 + root)*inv)*ppResult.line.direction
160 Записывает в result.point[1] значение ppResult.line.origin - ((a1 - root)*inv)*ppResult.line.direction
162 Возвращает result
```

<a id="sym-643595"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Cylinder3.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643597)

Комментарий исходника

```
The cylinder must have finite height.
```

<a id="sym-643596"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Cylinder3.h, строка 57 · prototype

```
Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643598)

Комментарий исходника

```
The cylinder must have infinite height.
```

<a id="sym-643597"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Cylinder3.h, строка 64 · function

```
TIQuery<Real,Plane3<Real>,Cylinder3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Cylinder3<Real> const & cylinder)
```

AST · строки 64–85

```
67 Вызывает LogAssert(cylinder.height != std::numeric_limits<Real>::max(), "Cylinder height must be finite for TIQuery.")
70 Объявляет — Result result;
76 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
77 Объявляет — Real distance = vpQuery(cylinder.axis.origin, plane).distance;
78 Объявляет — Real absNdW = std::abs(Dot(plane.normal, cylinder.axis.direction));
79 Объявляет — Real root = std::sqrt(std::max((Real)1 - absNdW*absNdW, (Real)0));
80 Объявляет — Real term = cylinder.radius*root + ((Real)0.5)*cylinder.height*absNdW;
83 Записывает в result.intersect значение (distance <= term)
84 Возвращает result
```

<a id="sym-643598"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Cylinder3.h, строка 89 · function

```
FIQuery<Real,Plane3<Real>,Cylinder3<Real>>::Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Cylinder3<Real> const & cylinder)
```

AST · строки 89–162

```
92 Вызывает LogAssert(cylinder.height == std::numeric_limits<Real>::max(), "Cylinder height must be infinite for FIQuery.")
95 Объявляет — Result result;
97 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
98 Объявляет — Real sdistance = vpQuery(cylinder.axis.origin, plane).signedDistance;
99 Объявляет — Vector3<Real> center = cylinder.axis.origin - sdistance*plane.normal;
100 Объявляет — Real cosTheta = Dot(cylinder.axis.direction, plane.normal);
101 Объявляет — Real absCosTheta = std::abs(cosTheta);
103 Если (absCosTheta > (Real)0)
106   Записывает в result.intersect значение true
107   Если (absCosTheta < (Real)1)
109     Записывает в result.type значение 4
110     Записывает в result.ellipse.normal значение plane.normal
111     Записывает в result.ellipse.center значение cylinder.axis.origin - (sdistance / cosTheta)*cylinder.axis.direction
113     Записывает в result.ellipse.axis[0] значение cylinder.axis.direction - cosTheta*plane.normal
115     Вызывает Normalize(result.ellipse.axis[0])
116     Записывает в result.ellipse.axis[1] значение UnitCross(plane.normal, result.ellipse.axis[0])
118     Записывает в result.ellipse.extent[0] значение cylinder.radius / absCosTheta
119     Записывает в result.ellipse.extent[1] значение cylinder.radius
121   Иначе
123     Записывает в result.type значение 3
124     Записывает в result.circle.normal значение plane.normal
125     Записывает в result.circle.center значение center
126     Записывает в result.circle.radius значение cylinder.radius
129 Иначе
132   Объявляет — Real distance = std::abs(sdistance);
133   Если (distance < cylinder.radius)
135     Записывает в result.intersect значение true
136     Записывает в result.type значение 2
138     Объявляет — Vector3<Real> offset = Cross(cylinder.axis.direction, plane.normal);
140     Объявляет — Real extent = std::sqrt(cylinder.radius*cylinder.radius - sdistance*sdistance);
142     Записывает в result.line[0].origin значение center - extent*offset
143     Записывает в result.line[0].direction значение cylinder.axis.direction
144     Записывает в result.line[1].origin значение center + extent*offset
145     Записывает в result.line[1].direction значение cylinder.axis.direction
147   Иначе
147     Если (distance == cylinder.radius)
149       Записывает в result.intersect значение true
150       Записывает в result.type значение 1
151       Записывает в result.line[0].origin значение center
152       Записывает в result.line[0].direction значение cylinder.axis.direction
154     Иначе
156       Записывает в result.intersect значение false
157       Записывает в result.type значение 0
161 Возвращает result
```

<a id="sym-643599"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Ellipsoid3.h, строка 27 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643600)

<a id="sym-643600"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Ellipsoid3.h, строка 34 · function

```
TIQuery<Real,Plane3<Real>,Ellipsoid3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 34–46

```
37 Объявляет — Result result;
38 Объявляет — Matrix3x3<Real> MInverse;
39 Вызывает ellipsoid.GetMInverse(MInverse)
40 Объявляет — Real discr = Dot(plane.normal, MInverse * plane.normal);
41 Объявляет — Real root = std::sqrt(std::max(discr, (Real)0));
42 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
43 Объявляет — Real distance = vpQuery(ellipsoid.center, plane).distance;
44 Записывает в result.intersect значение (distance <= root)
45 Возвращает result
```

<a id="sym-643601"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3OrientedBox3.h, строка 27 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643602)

<a id="sym-643602"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3OrientedBox3.h, строка 34 · function

```
TIQuery<Real,Plane3<Real>,OrientedBox3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,OrientedBox3<Real> const & box)
```

AST · строки 34–48

```
37 Объявляет — Result result;
39 Объявляет — Real radius = std::abs(box.extent[0] * Dot(plane.normal, box.axis[0])) + std::abs(box.extent[1] * Dot(plane.normal, box.axis[1])) + std::abs(box.extent[2] * Dot(plane.normal, box.axis[2]));
44 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> ppQuery;
45 Объявляет — auto ppResult = ppQuery(box.center, plane);
46 Записывает в result.intersect значение (ppResult.distance <= radius)
47 Возвращает result
```

<a id="sym-643603"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Plane3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane0,Plane3<Real> const & plane1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643605)

<a id="sym-643604"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Plane3.h, строка 47 · prototype

```
Result gte::FIQuery::operator ()(Plane3<Real> const & plane0,Plane3<Real> const & plane1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643606)

<a id="sym-643605"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Plane3.h, строка 53 · function

```
TIQuery<Real,Plane3<Real>,Plane3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane0,Plane3<Real> const & plane1)
```

AST · строки 53–89

```
66 Объявляет — Result result;
67 Объявляет — Real dot = Dot(plane0.normal, plane1.normal);
68 Если (std::abs(dot) < (Real)1)
70   Записывает в result.intersect значение true
71   Возвращает result
75 Объявляет — Real cDiff;
76 Если (dot >= (Real)0)
79   Записывает в cDiff значение plane0.constant - plane1.constant
81 Иначе
84   Записывает в cDiff значение plane0.constant + plane1.constant
87 Записывает в result.intersect значение (std::abs(cDiff) == (Real)0)
88 Возвращает result
```

<a id="sym-643606"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Plane3.h, строка 95 · function

```
FIQuery<Real,Plane3<Real>,Plane3<Real>>::Result gte::FIQuery::operator ()(Plane3<Real> const & plane0,Plane3<Real> const & plane1)
```

AST · строки 95–152

```
112 Объявляет — Result result;
114 Объявляет — Real dot = Dot(plane0.normal, plane1.normal);
115 Если (std::abs(dot) >= (Real)1)
118   Объявляет — Real cDiff;
119   Если (dot >= (Real)0)
122     Записывает в cDiff значение plane0.constant - plane1.constant
124   Иначе
127     Записывает в cDiff значение plane0.constant + plane1.constant
130   Если (std::abs(cDiff) == (Real)0)
133     Записывает в result.intersect значение true
134     Записывает в result.isLine значение false
135     Записывает в result.plane значение plane0
136     Возвращает result
140   Записывает в result.intersect значение false
141   Возвращает result
144 Объявляет — Real invDet = ((Real)1) / ((Real)1 - dot*dot);
145 Объявляет — Real c0 = (plane0.constant - dot*plane1.constant)*invDet;
146 Объявляет — Real c1 = (plane1.constant - dot*plane0.constant)*invDet;
147 Записывает в result.intersect значение true
148 Записывает в result.isLine значение true
149 Записывает в result.line.origin значение c0*plane0.normal + c1*plane1.normal
150 Записывает в result.line.direction значение UnitCross(plane0.normal, plane1.normal)
151 Возвращает result
```

<a id="sym-643607"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Sphere3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643609)

<a id="sym-643608"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Sphere3.h, строка 47 · prototype

```
Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643610)

<a id="sym-643609"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Sphere3.h, строка 53 · function

```
TIQuery<Real,Plane3<Real>,Sphere3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Sphere3<Real> const & sphere)
```

AST · строки 53–61

```
56 Объявляет — Result result;
57 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> ppQuery;
58 Объявляет — auto ppResult = ppQuery(sphere.center, plane);
59 Записывает в result.intersect значение (ppResult.distance <= sphere.radius)
60 Возвращает result
```

<a id="sym-643610"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Sphere3.h, строка 66 · function

```
FIQuery<Real,Plane3<Real>,Sphere3<Real>>::Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Sphere3<Real> const & sphere)
```

AST · строки 66–96

```
69 Объявляет — Result result;
70 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> ppQuery;
71 Объявляет — auto ppResult = ppQuery(sphere.center, plane);
72 Если (ppResult.distance < sphere.radius)
74   Записывает в result.intersect значение true
75   Записывает в result.isCircle значение true
76   Записывает в result.circle.center значение sphere.center - ppResult.signedDistance * plane.normal
77   Записывает в result.circle.normal значение plane.normal
78   Объявляет — Real sum = sphere.radius + ppResult.distance;
79   Объявляет — Real dif = sphere.radius - ppResult.distance;
80   Объявляет — Real arg = sum * dif;
81   Записывает в result.circle.radius значение std::sqrt(arg)
82   Возвращает result
84 Иначе
84   Если (ppResult.distance == sphere.radius)
86     Записывает в result.intersect значение true
87     Записывает в result.isCircle значение false
88     Записывает в result.point значение sphere.center - ppResult.signedDistance * plane.normal
89     Возвращает result
91   Иначе
93     Записывает в result.intersect значение false
94     Возвращает result
```

<a id="sym-643611"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Triangle3.h, строка 36 · prototype

```
Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643613)

<a id="sym-643612"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Triangle3.h, строка 58 · prototype

```
Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643614)

<a id="sym-643613"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Triangle3.h, строка 65 · function

```
TIQuery<Real,Plane3<Real>,Triangle3<Real>>::Result gte::TIQuery::operator ()(Plane3<Real> const & plane,Triangle3<Real> const & triangle)
```

AST · строки 65–156

```
68 Объявляет — Result result;
87 Объявляет — Real s[3];
88 Объявляет — int numPositive = 0, numNegative = 0, numZero = 0;
89 Цикл — for (int i = 0; i < 3; ++i)
91   Записывает в s[i] значение Dot(plane.normal, triangle.v[i]) - plane.constant
92   Если (s[i] >(Real)0)
94     Операция — ++numPositive
96   Иначе
96     Если (s[i] < (Real)0)
98       Операция — ++numNegative
100     Иначе
102       Операция — ++numZero
106 Если (numZero == 0 && numPositive > 0 && numNegative > 0)
108   Записывает в result.intersect значение true
109   Записывает в result.numIntersections значение 2
110   Записывает в result.isInterior значение true
111   Возвращает result
114 Если (numZero == 1)
116   Записывает в result.intersect значение true
117   Цикл — for (int i = 0; i < 3; ++i)
119     Если (s[i] == (Real)0)
121       Если (numPositive == 2 || numNegative == 2)
123         Записывает в result.numIntersections значение 1
125       Иначе
127         Записывает в result.numIntersections значение 2
128         Записывает в result.isInterior значение true
130       Выходит из ближайшего цикла или switch — break;
133   Возвращает result
136 Если (numZero == 2)
138   Записывает в result.intersect значение true
139   Записывает в result.numIntersections значение 2
140   Записывает в result.isInterior значение false
141   Возвращает result
144 Если (numZero == 3)
146   Записывает в result.intersect значение true
147   Записывает в result.numIntersections значение 3
149 Иначе
151   Записывает в result.intersect значение false
152   Записывает в result.numIntersections значение 0
155 Возвращает result
```

<a id="sym-643614"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrPlane3Triangle3.h, строка 162 · function

```
FIQuery<Real,Plane3<Real>,Triangle3<Real>>::Result gte::FIQuery::operator ()(Plane3<Real> const & plane,Triangle3<Real> const & triangle)
```

AST · строки 162–286

```
165 Объявляет — Result result;
184 Объявляет — Real s[3];
185 Объявляет — int numPositive = 0, numNegative = 0, numZero = 0;
186 Цикл — for (int i = 0; i < 3; ++i)
188   Записывает в s[i] значение Dot(plane.normal, triangle.v[i]) - plane.constant
189   Если (s[i] >(Real)0)
191     Операция — ++numPositive
193   Иначе
193     Если (s[i] < (Real)0)
195       Операция — ++numNegative
197     Иначе
199       Операция — ++numZero
203 Если (numZero == 0 && numPositive > 0 && numNegative > 0)
205   Записывает в result.intersect значение true
206   Записывает в result.numIntersections значение 2
207   Записывает в result.isInterior значение true
208   Объявляет — Real sign = (Real)3 - numPositive * (Real)2;
209   Цикл — for (int i0 = 0; i0 < 3; ++i0)
211     Если (sign * s[i0] >(Real)0)
213       Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
214       Объявляет — Real t1 = s[i1] / (s[i1] - s[i0]);
215       Объявляет — Real t2 = s[i2] / (s[i2] - s[i0]);
216       Записывает в result.point[0] значение triangle.v[i1] + t1 * (triangle.v[i0] - triangle.v[i1])
218       Записывает в result.point[1] значение triangle.v[i2] + t2 * (triangle.v[i0] - triangle.v[i2])
220       Выходит из ближайшего цикла или switch — break;
223   Возвращает result
226 Если (numZero == 1)
228   Записывает в result.intersect значение true
229   Цикл — for (int i0 = 0; i0 < 3; ++i0)
231     Если (s[i0] == (Real)0)
233       Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
234       Записывает в result.point[0] значение triangle.v[i0]
235       Если (numPositive == 2 || numNegative == 2)
237         Записывает в result.numIntersections значение 1
239       Иначе
241         Записывает в result.numIntersections значение 2
242         Записывает в result.isInterior значение true
243         Объявляет — Real t = s[i1] / (s[i1] - s[i2]);
244         Записывает в result.point[1] значение triangle.v[i1] + t * (triangle.v[i2] - triangle.v[i1])
247       Выходит из ближайшего цикла или switch — break;
250   Возвращает result
253 Если (numZero == 2)
255   Записывает в result.intersect значение true
256   Записывает в result.numIntersections значение 2
257   Записывает в result.isInterior значение false
258   Цикл — for (int i0 = 0; i0 < 3; ++i0)
260     Если (s[i0] != (Real)0)
262       Объявляет — int i1 = (i0 + 1) % 3, i2 = (i0 + 2) % 3;
263       Записывает в result.point[0] значение triangle.v[i1]
264       Записывает в result.point[1] значение triangle.v[i2]
265       Выходит из ближайшего цикла или switch — break;
268   Возвращает result
271 Если (numZero == 3)
273   Записывает в result.intersect значение true
274   Записывает в result.numIntersections значение 3
275   Записывает в result.point[0] значение triangle.v[0]
276   Записывает в result.point[1] значение triangle.v[1]
277   Записывает в result.point[2] значение triangle.v[2]
279 Иначе
281   Записывает в result.intersect значение false
282   Записывает в result.numIntersections значение 0
285 Возвращает result
```

<a id="sym-643615"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 37 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray,AlignedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643619)

<a id="sym-643616"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 40 · prototype

```
void gte::TIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Vector2<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643620)

<a id="sym-643617"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 58 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray,AlignedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643621)

<a id="sym-643618"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 61 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Vector2<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643622)

<a id="sym-643619"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 69 · function

```
TIQuery<Real,Ray2<Real>,AlignedBox2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray,AlignedBox2<Real> const & box)
```

AST · строки 69–83

```
74 Объявляет — Vector2<Real> boxCenter, boxExtent;
75 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
78 Объявляет — Vector2<Real> rayOrigin = ray.origin - boxCenter;
80 Объявляет — Result result;
81 Вызывает DoQuery(rayOrigin, ray.direction, boxExtent, result)
82 Возвращает result
```

<a id="sym-643620"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 86 · function

```
void gte::TIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Vector2<Real> const & boxExtent,Result & result)
```

AST · строки 86–102

```
90 Цикл — for (int i = 0; i < 2; ++i)
92   Если (std::abs(rayOrigin[i]) > boxExtent[i] && rayOrigin[i] * rayDirection[i] >= (Real)0)
95     Записывает в result.intersect значение false
96     Завершает вызов без значения
100 Вызывает TIQuery<Real, Line2<Real>, AlignedBox2<Real>>::DoQuery(rayOrigin, rayDirection, boxExtent, result)
```

<a id="sym-643621"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 106 · function

```
FIQuery<Real,Ray2<Real>,AlignedBox2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray,AlignedBox2<Real> const & box)
```

AST · строки 106–124

```
111 Объявляет — Vector2<Real> boxCenter, boxExtent;
112 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
115 Объявляет — Vector2<Real> rayOrigin = ray.origin - boxCenter;
117 Объявляет — Result result;
118 Вызывает DoQuery(rayOrigin, ray.direction, boxExtent, result)
119 Цикл — for (int i = 0; i < result.numIntersections; ++i)
121   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
123 Возвращает result
```

<a id="sym-643622"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2AlignedBox2.h, строка 127 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Vector2<Real> const & boxExtent,Result & result)
```

AST · строки 127–147

```
131 Вызывает FIQuery<Real, Line2<Real>, AlignedBox2<Real>>::DoQuery(rayOrigin, rayDirection, boxExtent, result)
134 Если (result.intersect)
139   Объявляет — std::array<Real, 2> rayInterval = { (Real)0, std::numeric_limits<Real>::max() };
141   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
142   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
143   Записывает в result.intersect значение iiResult.intersect
144   Записывает в result.numIntersections значение iiResult.numIntersections
145   Записывает в result.parameter значение iiResult.overlap
```

<a id="sym-643623"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Arc2.h, строка 27 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643625)

<a id="sym-643624"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Arc2.h, строка 42 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643626)

<a id="sym-643625"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Arc2.h, строка 48 · function

```
TIQuery<Real,Ray2<Real>,Arc2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Arc2<Real> const & arc)
```

AST · строки 48–56

```
51 Объявляет — Result result;
52 Объявляет — FIQuery<Real, Ray2<Real>, Arc2<Real>> raQuery;
53 Объявляет — auto raResult = raQuery(ray, arc);
54 Записывает в result.intersect значение raResult.intersect
55 Возвращает result
```

<a id="sym-643626"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Arc2.h, строка 60 · function

```
FIQuery<Real,Ray2<Real>,Arc2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Arc2<Real> const & arc)
```

AST · строки 60–91

```
63 Объявляет — Result result;
65 Объявляет — FIQuery<Real, Ray2<Real>, Circle2<Real>> rcQuery;
66 Объявляет — Circle2<Real> circle(arc.center, arc.radius);
67 Объявляет — auto rcResult = rcQuery(ray, circle);
68 Если (rcResult.intersect)
71   Записывает в result.numIntersections значение 0
72   Цикл — for (int i = 0; i < rcResult.numIntersections; ++i)
74     Если (arc.Contains(rcResult.point[i]))
76       Записывает в result.intersect значение true
77       Записывает в result.parameter[result.numIntersections] значение rcResult.parameter[i]
79       Записывает в result.point[result.numIntersections++] значение rcResult.point[i]
84 Иначе
86   Записывает в result.intersect значение false
87   Записывает в result.numIntersections значение 0
90 Возвращает result
```

<a id="sym-643627"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Circle2.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Circle2<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643630)

<a id="sym-643628"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Circle2.h, строка 44 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Circle2<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643631)

<a id="sym-643629"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Circle2.h, строка 47 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Circle2<Real> const & circle,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643632)

<a id="sym-643630"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Circle2.h, строка 55 · function

```
TIQuery<Real,Ray2<Real>,Circle2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Circle2<Real> const & circle)
```

AST · строки 55–62

```
58 Объявляет — Result result;
59 Объявляет — FIQuery<Real, Ray2<Real>, Circle2<Real>> rcQuery;
60 Записывает в result.intersect значение rcQuery(ray, circle).intersect
61 Возвращает result
```

<a id="sym-643631"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Circle2.h, строка 66 · function

```
FIQuery<Real,Ray2<Real>,Circle2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Circle2<Real> const & circle)
```

AST · строки 66–76

```
69 Объявляет — Result result;
70 Вызывает DoQuery(ray.origin, ray.direction, circle, result)
71 Цикл — for (int i = 0; i < result.numIntersections; ++i)
73   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
75 Возвращает result
```

<a id="sym-643632"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Circle2.h, строка 79 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Circle2<Real> const & circle,Result & result)
```

AST · строки 79–98

```
83 Вызывает FIQuery<Real, Line2<Real>, Circle2<Real>>::DoQuery(rayOrigin, rayDirection, circle, result)
86 Если (result.intersect)
91   Объявляет — std::array<Real, 2> rayInterval = {{ (Real)0, std::numeric_limits<Real>::max() }};
92   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
93   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
94   Записывает в result.intersect значение iiResult.intersect
95   Записывает в result.numIntersections значение iiResult.numIntersections
96   Записывает в result.parameter значение iiResult.overlap
```

<a id="sym-643633"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2OrientedBox2.h, строка 35 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643635)

<a id="sym-643634"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2OrientedBox2.h, строка 51 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643636)

<a id="sym-643635"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2OrientedBox2.h, строка 57 · function

```
TIQuery<Real,Ray2<Real>,OrientedBox2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray,OrientedBox2<Real> const & box)
```

AST · строки 57–76

```
61 Объявляет — Vector2<Real> diff = ray.origin - box.center;
62 Объявляет — Vector2<Real> rayOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
67 Объявляет — Vector2<Real> rayDirection = Vector2<Real> { Dot(ray.direction, box.axis[0]), Dot(ray.direction, box.axis[1]) };
73 Объявляет — Result result;
74 Вызывает this->DoQuery(rayOrigin, rayDirection, box.extent, result)
75 Возвращает result
```

<a id="sym-643636"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2OrientedBox2.h, строка 80 · function

```
FIQuery<Real,Ray2<Real>,OrientedBox2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray,OrientedBox2<Real> const & box)
```

AST · строки 80–103

```
84 Объявляет — Vector2<Real> diff = ray.origin - box.center;
85 Объявляет — Vector2<Real> rayOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
90 Объявляет — Vector2<Real> rayDirection = Vector2<Real> { Dot(ray.direction, box.axis[0]), Dot(ray.direction, box.axis[1]) };
96 Объявляет — Result result;
97 Вызывает this->DoQuery(rayOrigin, rayDirection, box.extent, result)
98 Цикл — for (int i = 0; i < result.numIntersections; ++i)
100   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
102 Возвращает result
```

<a id="sym-643637"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Ray2.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray0,Ray2<Real> const & ray1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643639)

<a id="sym-643638"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Ray2.h, строка 71 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray0,Ray2<Real> const & ray1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643640)

<a id="sym-643639"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Ray2.h, строка 77 · function

```
TIQuery<Real,Ray2<Real>,Ray2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray0,Ray2<Real> const & ray1)
```

AST · строки 77–140

```
80 Объявляет — Result result;
81 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
82 Объявляет — Line2<Real> line0(ray0.origin, ray0.direction);
83 Объявляет — Line2<Real> line1(ray1.origin, ray1.direction);
84 Объявляет — auto llResult = llQuery(line0, line1);
85 Если (llResult.numIntersections == 1)
88   Если (llResult.line0Parameter[0] >= (Real)0 && llResult.line1Parameter[0] >= (Real)0)
91     Записывает в result.intersect значение true
92     Записывает в result.numIntersections значение 1
94   Иначе
96     Записывает в result.intersect значение false
97     Записывает в result.numIntersections значение 0
100 Иначе
100   Если (llResult.numIntersections == std::numeric_limits<int>::max())
102     Если (Dot(ray0.direction, ray1.direction) > (Real)0)
106       Записывает в result.intersect значение true
107       Записывает в result.numIntersections значение std::numeric_limits<int>::max()
109     Иначе
114       Объявляет — Vector2<Real> diff = ray1.origin - ray0.origin;
115       Объявляет — Real t = Dot(ray0.direction, diff);
116       Если (t > (Real)0)
118         Записывает в result.intersect значение true
119         Записывает в result.numIntersections значение 2
121       Иначе
121         Если (t < (Real)0)
123           Записывает в result.intersect значение false
124           Записывает в result.numIntersections значение 0
126         Иначе
128           Записывает в result.intersect значение true
129           Записывает в result.numIntersections значение 1
133   Иначе
135     Записывает в result.intersect значение false
136     Записывает в result.numIntersections значение 0
139 Возвращает result
```

<a id="sym-643640"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Ray2.h, строка 144 · function

```
FIQuery<Real,Ray2<Real>,Ray2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray0,Ray2<Real> const & ray1)
```

AST · строки 144–229

```
147 Объявляет — Result result;
148 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
149 Объявляет — Line2<Real> line0(ray0.origin, ray0.direction);
150 Объявляет — Line2<Real> line1(ray1.origin, ray1.direction);
151 Объявляет — auto llResult = llQuery(line0, line1);
152 Если (llResult.numIntersections == 1)
155   Если (llResult.line0Parameter[0] >= (Real)0 && llResult.line1Parameter[0] >= (Real)0)
158     Записывает в result.intersect значение true
159     Записывает в result.numIntersections значение 1
160     Записывает в result.ray0Parameter[0] значение llResult.line0Parameter[0]
161     Записывает в result.ray1Parameter[0] значение llResult.line1Parameter[0]
162     Записывает в result.point[0] значение llResult.point
164   Иначе
166     Записывает в result.intersect значение false
167     Записывает в result.numIntersections значение 0
170 Иначе
170   Если (llResult.numIntersections == std::numeric_limits<int>::max())
173     Объявляет — Real maxReal = std::numeric_limits<Real>::max();
174     Объявляет — Vector2<Real> diff = ray1.origin - ray0.origin;
175     Объявляет — Real t = Dot(ray0.direction, diff);
176     Если (Dot(ray0.direction, ray1.direction) > (Real)0)
180       Записывает в result.intersect значение true
181       Записывает в result.numIntersections значение std::numeric_limits<int>::max()
182       Если (t >= (Real)0)
184         Записывает в result.ray0Parameter[0] значение t
185         Записывает в result.ray0Parameter[1] значение maxReal
186         Записывает в result.ray1Parameter[0] значение (Real)0
187         Записывает в result.ray1Parameter[1] значение maxReal
188         Записывает в result.point[0] значение ray1.origin
190       Иначе
192         Записывает в result.ray0Parameter[0] значение (Real)0
193         Записывает в result.ray0Parameter[1] значение maxReal
194         Записывает в result.ray1Parameter[0] значение -t
195         Записывает в result.ray1Parameter[1] значение maxReal
196         Записывает в result.point[0] значение ray0.origin
199     Иначе
204       Если (t >= (Real)0)
206         Записывает в result.intersect значение true
207         Записывает в result.numIntersections значение 2
208         Записывает в result.ray0Parameter[0] значение (Real)0
209         Записывает в result.ray0Parameter[1] значение t
210         Записывает в result.ray1Parameter[0] значение (Real)0
211         Записывает в result.ray1Parameter[1] значение t
212         Записывает в result.point[0] значение ray0.origin
213         Записывает в result.point[1] значение ray1.origin
215       Иначе
217         Записывает в result.intersect значение false
218         Записывает в result.numIntersections значение 0
222   Иначе
224     Записывает в result.intersect значение false
225     Записывает в result.numIntersections значение 0
228 Возвращает result
```

<a id="sym-643641"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Segment2.h, строка 32 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Segment2<Real> const & segment)
```

[Разбор связанной реализации](symbols-0644.md#sym-643643)

<a id="sym-643642"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Segment2.h, строка 61 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Segment2<Real> const & segment)
```

[Разбор связанной реализации](symbols-0644.md#sym-643644)

<a id="sym-643643"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Segment2.h, строка 67 · function

```
TIQuery<Real,Ray2<Real>,Segment2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Segment2<Real> const & segment)
```

AST · строки 67–123

```
70 Объявляет — Result result;
71 Объявляет — Vector2<Real> segOrigin, segDirection;
72 Объявляет — Real segExtent;
73 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
75 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
76 Объявляет — Line2<Real> line0(ray.origin, ray.direction);
77 Объявляет — Line2<Real> line1(segOrigin, segDirection);
78 Объявляет — auto llResult = llQuery(line0, line1);
79 Если (llResult.numIntersections == 1)
82   Если (llResult.line0Parameter[0] >= (Real)0 && std::abs(llResult.line1Parameter[0]) <= segExtent)
85     Записывает в result.intersect значение true
86     Записывает в result.numIntersections значение 1
88   Иначе
90     Записывает в result.intersect значение false
91     Записывает в result.numIntersections значение 0
94 Иначе
94   Если (llResult.numIntersections == std::numeric_limits<int>::max())
98     Объявляет — Vector2<Real> diff = segOrigin - ray.origin;
99     Объявляет — Real t = Dot(ray.direction, diff) + segExtent;
100     Если (t > (Real)0)
102       Записывает в result.intersect значение true
103       Записывает в result.numIntersections значение 2
105     Иначе
105       Если (t < (Real)0)
107         Записывает в result.intersect значение false
108         Записывает в result.numIntersections значение 0
110       Иначе
112         Записывает в result.intersect значение true
113         Записывает в result.numIntersections значение 1
116   Иначе
118     Записывает в result.intersect значение false
119     Записывает в result.numIntersections значение 0
122 Возвращает result
```

<a id="sym-643644"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Segment2.h, строка 127 · function

```
FIQuery<Real,Ray2<Real>,Segment2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Segment2<Real> const & segment)
```

AST · строки 127–199

```
130 Объявляет — Result result;
131 Объявляет — Vector2<Real> segOrigin, segDirection;
132 Объявляет — Real segExtent;
133 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
135 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
136 Объявляет — Line2<Real> line0(ray.origin, ray.direction);
137 Объявляет — Line2<Real> line1(segOrigin, segDirection);
138 Объявляет — auto llResult = llQuery(line0, line1);
139 Если (llResult.numIntersections == 1)
142   Если (llResult.line0Parameter[0] >= (Real)0 && std::abs(llResult.line1Parameter[0]) <= segExtent)
145     Записывает в result.intersect значение true
146     Записывает в result.numIntersections значение 1
147     Записывает в result.rayParameter[0] значение llResult.line0Parameter[0]
148     Записывает в result.segmentParameter[0] значение llResult.line1Parameter[0]
149     Записывает в result.point[0] значение llResult.point
151   Иначе
153     Записывает в result.intersect значение false
154     Записывает в result.numIntersections значение 0
157 Иначе
157   Если (llResult.numIntersections == std::numeric_limits<int>::max())
160     Объявляет — Vector2<Real> diff = segOrigin - ray.origin;
161     Объявляет — Real t = Dot(ray.direction, diff);
164     Объявляет — std::array<Real, 2> interval0 = { (Real)0, std::numeric_limits<Real>::max() };
170     Объявляет — std::array<Real, 2> interval1 = {{ t - segExtent, t + segExtent }};
173     Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
174     Объявляет — auto iiResult = iiQuery(interval0, interval1);
175     Если (iiResult.intersect)
177       Записывает в result.intersect значение true
178       Записывает в result.numIntersections значение iiResult.numIntersections
179       Цикл — for (int i = 0; i < iiResult.numIntersections; ++i)
181         Записывает в result.rayParameter[i] значение iiResult.overlap[i]
182         Записывает в result.segmentParameter[i] значение iiResult.overlap[i] - t
183         Записывает в result.point[i] значение ray.origin + result.rayParameter[i] * ray.direction
187     Иначе
189       Записывает в result.intersect значение false
190       Записывает в result.numIntersections значение 0
193   Иначе
195     Записывает в result.intersect значение false
196     Записывает в result.numIntersections значение 0
198 Возвращает result
```

<a id="sym-643645"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Triangle2.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Triangle2<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643648)

<a id="sym-643646"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Triangle2.h, строка 44 · prototype

```
Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Triangle2<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643649)

<a id="sym-643647"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Triangle2.h, строка 47 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Triangle2<Real> const & triangle,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643650)

<a id="sym-643648"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Triangle2.h, строка 55 · function

```
TIQuery<Real,Ray2<Real>,Triangle2<Real>>::Result gte::TIQuery::operator ()(Ray2<Real> const & ray,Triangle2<Real> const & triangle)
```

AST · строки 55–62

```
58 Объявляет — Result result;
59 Объявляет — FIQuery<Real, Ray2<Real>, Triangle2<Real>> rtQuery;
60 Записывает в result.intersect значение rtQuery(ray, triangle).intersect
61 Возвращает result
```

<a id="sym-643649"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Triangle2.h, строка 66 · function

```
FIQuery<Real,Ray2<Real>,Triangle2<Real>>::Result gte::FIQuery::operator ()(Ray2<Real> const & ray,Triangle2<Real> const & triangle)
```

AST · строки 66–76

```
69 Объявляет — Result result;
70 Вызывает DoQuery(ray.origin, ray.direction, triangle, result)
71 Цикл — for (int i = 0; i < result.numIntersections; ++i)
73   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
75 Возвращает result
```

<a id="sym-643650"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay2Triangle2.h, строка 79 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & rayOrigin,Vector2<Real> const & rayDirection,Triangle2<Real> const & triangle,Result & result)
```

AST · строки 79–96

```
83 Вызывает FIQuery<Real, Line2<Real>, Triangle2<Real>>::DoQuery(rayOrigin, rayDirection, triangle, result)
86 Если (result.intersect)
91   Объявляет — std::array<Real, 2> rayInterval = { (Real)0, std::numeric_limits<Real>::max() };
93   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
94   Записывает в result.parameter значение iiQuery(result.parameter, rayInterval).overlap
```

<a id="sym-643651"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3AlignedBox3.h, строка 34 · function

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,AlignedBox3<Real> const & box)
```

AST · строки 34–47

```
38 Объявляет — Vector3<Real> boxCenter, boxExtent;
39 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
42 Объявляет — Vector3<Real> rayOrigin = ray.origin - boxCenter;
44 Объявляет — Result result;
45 Вызывает DoQuery(rayOrigin, ray.direction, boxExtent, result)
46 Возвращает result
```

<a id="sym-643652"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3AlignedBox3.h, строка 50 · function

```
void gte::TIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 50–63

```
53 Цикл — for (int i = 0; i < 3; ++i)
55   Если (std::abs(rayOrigin[i]) > boxExtent[i] && rayOrigin[i] * rayDirection[i] >= (Real)0)
57     Записывает в result.intersect значение false
58     Завершает вызов без значения
62 Вызывает TIQuery<Real, Line3<Real>, AlignedBox3<Real>>::DoQuery(rayOrigin, rayDirection, boxExtent, result)
```

<a id="sym-643653"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3AlignedBox3.h, строка 79 · function

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,AlignedBox3<Real> const & box)
```

AST · строки 79–96

```
83 Объявляет — Vector3<Real> boxCenter, boxExtent;
84 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
87 Объявляет — Vector3<Real> rayOrigin = ray.origin - boxCenter;
89 Объявляет — Result result;
90 Вызывает DoQuery(rayOrigin, ray.direction, boxExtent, result)
91 Цикл — for (int i = 0; i < result.numPoints; ++i)
93   Записывает в result.point[i] значение ray.origin + result.lineParameter[i] * ray.direction
95 Возвращает result
```

<a id="sym-643654"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3AlignedBox3.h, строка 99 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 99–121

```
102 Вызывает FIQuery<Real, Line3<Real>, AlignedBox3<Real>>::DoQuery(rayOrigin, rayDirection, boxExtent, result)
103 Если (result.intersect)
108   Если (result.lineParameter[1] >= (Real)0)
110     Если (result.lineParameter[0] < (Real)0)
112       Записывает в result.lineParameter[0] значение (Real)0
115   Иначе
117     Записывает в result.intersect значение false
118     Записывает в result.numPoints значение 0
```

<a id="sym-643655"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Capsule3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643658)

<a id="sym-643656"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Capsule3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643659)

<a id="sym-643657"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Capsule3.h, строка 49 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Capsule3<Real> const & capsule,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643660)

<a id="sym-643658"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Capsule3.h, строка 57 · function

```
TIQuery<Real,Ray3<Real>,Capsule3<Real>>::Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Capsule3<Real> const & capsule)
```

AST · строки 57–65

```
60 Объявляет — Result result;
61 Объявляет — DCPQuery<Real, Ray3<Real>, Segment3<Real>> rsQuery;
62 Объявляет — auto rsResult = rsQuery(ray, capsule.segment);
63 Записывает в result.intersect значение (rsResult.distance <= capsule.radius)
64 Возвращает result
```

<a id="sym-643659"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Capsule3.h, строка 69 · function

```
FIQuery<Real,Ray3<Real>,Capsule3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Capsule3<Real> const & capsule)
```

AST · строки 69–79

```
72 Объявляет — Result result;
73 Вызывает DoQuery(ray.origin, ray.direction, capsule, result)
74 Цикл — for (int i = 0; i < result.numIntersections; ++i)
76   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
78 Возвращает result
```

<a id="sym-643660"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Capsule3.h, строка 82 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Capsule3<Real> const & capsule,Result & result)
```

AST · строки 82–109

```
86 Вызывает FIQuery<Real, Line3<Real>, Capsule3<Real>>::DoQuery(rayOrigin, rayDirection, capsule, result)
89 Если (result.intersect)
94   Объявляет — std::array<Real, 2> rayInterval = { (Real)0, std::numeric_limits<Real>::max() };
96   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
97   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
98   Если (iiResult.intersect)
100     Записывает в result.numIntersections значение iiResult.numIntersections
101     Записывает в result.parameter значение iiResult.overlap
103   Иначе
105     Записывает в result.intersect значение false
106     Записывает в result.numIntersections значение 0
```

<a id="sym-643661"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cone3.h, строка 31 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Cone3<Real> const & cone)
```

[Разбор связанной реализации](symbols-0644.md#sym-643663)

<a id="sym-643662"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cone3.h, строка 34 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Cone3<Real> const & cone,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643664)

<a id="sym-643663"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cone3.h, строка 42 · function

```
FIQuery<Real,Ray3<Real>,Cone3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Cone3<Real> const & cone)
```

AST · строки 42–65

```
45 Объявляет — Result result;
46 Вызывает DoQuery(ray.origin, ray.direction, cone, result)
47 Выбор ветви — switch (result.type)
49   Ветка 1
50     Записывает в result.point[0] значение ray.origin + result.parameter[0] * ray.direction
51     Записывает в result.point[1] значение result.point[0]
52     Выходит из ближайшего цикла или switch — break;
53   Ветка 2
54     Записывает в result.point[0] значение ray.origin + result.parameter[0] * ray.direction
55     Записывает в result.point[1] значение ray.origin + result.parameter[1] * ray.direction
56     Выходит из ближайшего цикла или switch — break;
57   Ветка 3
58     Записывает в result.point[0] значение ray.origin + result.parameter[0] * ray.direction
59     Записывает в result.point[1] значение ray.direction
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Выходит из ближайшего цикла или switch — break;
64 Возвращает result
```

<a id="sym-643664"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cone3.h, строка 68 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Cone3<Real> const & cone,Result & result)
```

AST · строки 68–102

```
72 Вызывает FIQuery<Real, Line3<Real>, Cone3<Real>>::DoQuery(rayOrigin, rayDirection, cone, result)
75 Если (result.intersect)
80   Объявляет — std::array<Real, 2> rayInterval = {{ (Real)0, std::numeric_limits<Real>::max() }};
82   Объявляет — FIIntervalInterval<Real> iiQuery;
83   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
84   Если (iiResult.intersect)
86     Записывает в result.parameter значение iiResult.overlap
87     Если (result.parameter[1] < std::numeric_limits<Real>::max())
89       Записывает в result.type значение iiResult.numIntersections
91     Иначе
93       Записывает в result.type значение 3
96   Иначе
98     Записывает в result.intersect значение false
99     Записывает в result.type значение 0
```

<a id="sym-643665"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cylinder3.h, строка 32 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643667)

<a id="sym-643666"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cylinder3.h, строка 35 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Cylinder3<Real> const & cylinder,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643668)

<a id="sym-643667"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cylinder3.h, строка 43 · function

```
FIQuery<Real,Ray3<Real>,Cylinder3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Cylinder3<Real> const & cylinder)
```

AST · строки 43–53

```
46 Объявляет — Result result;
47 Вызывает DoQuery(ray.origin, ray.direction, cylinder, result)
48 Цикл — for (int i = 0; i < result.numIntersections; ++i)
50   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
52 Возвращает result
```

<a id="sym-643668"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Cylinder3.h, строка 56 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Cylinder3<Real> const & cylinder,Result & result)
```

AST · строки 56–83

```
60 Вызывает FIQuery<Real, Line3<Real>, Cylinder3<Real>>::DoQuery(rayOrigin, rayDirection, cylinder, result)
63 Если (result.intersect)
68   Объявляет — std::array<Real, 2> rayInterval = { (Real)0, std::numeric_limits<Real>::max() };
70   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
71   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
72   Если (iiResult.intersect)
74     Записывает в result.numIntersections значение iiResult.numIntersections
75     Записывает в result.parameter значение iiResult.overlap
77   Иначе
79     Записывает в result.intersect значение false
80     Записывает в result.numIntersections значение 0
```

<a id="sym-643669"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Ellipsoid3.h, строка 29 · prototype

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643672)

<a id="sym-643670"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Ellipsoid3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643673)

<a id="sym-643671"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Ellipsoid3.h, строка 50 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Ellipsoid3<Real> const & ellipsoid,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643674)

<a id="sym-643672"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Ellipsoid3.h, строка 58 · function

```
TIQuery<Real,Ray3<Real>,Ellipsoid3<Real>>::Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 58–101

```
65 Объявляет — Result result;
67 Объявляет — Matrix3x3<Real> M;
68 Вызывает ellipsoid.GetM(M)
70 Объявляет — Vector3<Real> diff = ray.origin - ellipsoid.center;
71 Объявляет — Vector3<Real> matDir = M*ray.direction;
72 Объявляет — Vector3<Real> matDiff = M*diff;
73 Объявляет — Real a2 = Dot(ray.direction, matDir);
74 Объявляет — Real a1 = Dot(ray.direction, matDiff);
75 Объявляет — Real a0 = Dot(diff, matDiff) - (Real)1;
77 Объявляет — Real discr = a1*a1 - a0*a2;
78 Если (discr >= (Real)0)
81   Если (a0 <= (Real)0)
83     Записывает в result.intersect значение true
85   Иначе
91     Записывает в result.intersect значение (a1 < (Real)0)
94 Иначе
97   Записывает в result.intersect значение false
100 Возвращает result
```

<a id="sym-643673"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Ellipsoid3.h, строка 105 · function

```
FIQuery<Real,Ray3<Real>,Ellipsoid3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 105–115

```
108 Объявляет — Result result;
109 Вызывает DoQuery(ray.origin, ray.direction, ellipsoid, result)
110 Цикл — for (int i = 0; i < result.numIntersections; ++i)
112   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
114 Возвращает result
```

<a id="sym-643674"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Ellipsoid3.h, строка 118 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Ellipsoid3<Real> const & ellipsoid,Result & result)
```

AST · строки 118–145

```
122 Вызывает FIQuery<Real, Line3<Real>, Ellipsoid3<Real>>::DoQuery(rayOrigin, rayDirection, ellipsoid, result)
125 Если (result.intersect)
130   Объявляет — std::array<Real, 2> rayInterval = { (Real)0, std::numeric_limits<Real>::max() };
132   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
133   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
134   Если (iiResult.intersect)
136     Записывает в result.numIntersections значение iiResult.numIntersections
137     Записывает в result.parameter значение iiResult.overlap
139   Иначе
141     Записывает в result.intersect значение false
142     Записывает в result.numIntersections значение 0
```

<a id="sym-643675"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3OrientedBox3.h, строка 34 · function

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,OrientedBox3<Real> const & box)
```

AST · строки 34–54

```
37 Объявляет — Vector3<Real> diff = ray.origin - box.center;
38 Объявляет — Vector3<Real> rayOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
44 Объявляет — Vector3<Real> rayDirection = Vector3<Real> { Dot(ray.direction, box.axis[0]), Dot(ray.direction, box.axis[1]), Dot(ray.direction, box.axis[2]) };
51 Объявляет — Result result;
52 Вызывает this->DoQuery(rayOrigin, rayDirection, box.extent, result)
53 Возвращает result
```

<a id="sym-643676"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3OrientedBox3.h, строка 70 · function

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,OrientedBox3<Real> const & box)
```

AST · строки 70–94

```
73 Объявляет — Vector3<Real> diff = ray.origin - box.center;
74 Объявляет — Vector3<Real> rayOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
80 Объявляет — Vector3<Real> rayDirection = Vector3<Real> { Dot(ray.direction, box.axis[0]), Dot(ray.direction, box.axis[1]), Dot(ray.direction, box.axis[2]) };
87 Объявляет — Result result;
88 Вызывает this->DoQuery(rayOrigin, rayDirection, box.extent, result)
89 Цикл — for (int i = 0; i < result.numPoints; ++i)
91   Записывает в result.point[i] значение ray.origin + result.lineParameter[i] * ray.direction
93 Возвращает result
```

<a id="sym-643677"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Plane3.h, строка 25 · prototype

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0644.md#sym-643680)

<a id="sym-643678"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Plane3.h, строка 41 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0644.md#sym-643681)

<a id="sym-643679"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Plane3.h, строка 44 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Plane3<Real> const & plane,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643682)

<a id="sym-643680"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Plane3.h, строка 52 · function

```
TIQuery<Real,Ray3<Real>,Plane3<Real>>::Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Plane3<Real> const & plane)
```

AST · строки 52–81

```
55 Объявляет — Result result;
58 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
59 Объявляет — auto vpResult = vpQuery(ray.origin, plane);
61 Объявляет — Real DdN = Dot(ray.direction, plane.normal);
62 Если (DdN > (Real)0)
66   Записывает в result.intersect значение (vpResult.signedDistance <= (Real)0)
68 Иначе
68   Если (DdN < (Real)0)
72     Записывает в result.intersect значение (vpResult.signedDistance >= (Real)0)
74   Иначе
77     Записывает в result.intersect значение (vpResult.distance == (Real)0)
80 Возвращает result
```

<a id="sym-643681"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Plane3.h, строка 85 · function

```
FIQuery<Real,Ray3<Real>,Plane3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Plane3<Real> const & plane)
```

AST · строки 85–95

```
88 Объявляет — Result result;
89 Вызывает DoQuery(ray.origin, ray.direction, plane, result)
90 Если (result.intersect)
92   Записывает в result.point значение ray.origin + result.parameter * ray.direction
94 Возвращает result
```

<a id="sym-643682"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Plane3.h, строка 98 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Plane3<Real> const & plane,Result & result)
```

AST · строки 98–114

```
102 Вызывает FIQuery<Real, Line3<Real>, Plane3<Real>>::DoQuery(rayOrigin, rayDirection, plane, result)
104 Если (result.intersect)
108   Если (result.parameter < (Real)0)
110     Записывает в result.intersect значение false
111     Записывает в result.numIntersections значение 0
```

<a id="sym-643683"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Sphere3.h, строка 26 · prototype

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643686)

<a id="sym-643684"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Sphere3.h, строка 42 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643687)

<a id="sym-643685"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Sphere3.h, строка 45 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Sphere3<Real> const & sphere,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643688)

<a id="sym-643686"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Sphere3.h, строка 53 · function

```
TIQuery<Real,Ray3<Real>,Sphere3<Real>>::Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Sphere3<Real> const & sphere)
```

AST · строки 53–83

```
60 Объявляет — Result result;
62 Объявляет — Vector3<Real> diff = ray.origin - sphere.center;
63 Объявляет — Real a0 = Dot(diff, diff) - sphere.radius * sphere.radius;
64 Если (a0 <= (Real)0)
67   Записывает в result.intersect значение true
68   Возвращает result
72 Объявляет — Real a1 = Dot(ray.direction, diff);
73 Если (a1 >= (Real)0)
75   Записывает в result.intersect значение false
76   Возвращает result
80 Объявляет — Real discr = a1*a1 - a0;
81 Записывает в result.intersect значение (discr >= (Real)0)
82 Возвращает result
```

<a id="sym-643687"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Sphere3.h, строка 87 · function

```
FIQuery<Real,Ray3<Real>,Sphere3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Sphere3<Real> const & sphere)
```

AST · строки 87–97

```
90 Объявляет — Result result;
91 Вызывает DoQuery(ray.origin, ray.direction, sphere, result)
92 Цикл — for (int i = 0; i < result.numIntersections; ++i)
94   Записывает в result.point[i] значение ray.origin + result.parameter[i] * ray.direction
96 Возвращает result
```

<a id="sym-643688"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Sphere3.h, строка 100 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & rayOrigin,Vector3<Real> const & rayDirection,Sphere3<Real> const & sphere,Result & result)
```

AST · строки 100–127

```
104 Вызывает FIQuery<Real, Line3<Real>, Sphere3<Real>>::DoQuery(rayOrigin, rayDirection, sphere, result)
107 Если (result.intersect)
112   Объявляет — std::array<Real, 2> rayInterval = { (Real)0, std::numeric_limits<Real>::max() };
114   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
115   Объявляет — auto iiResult = iiQuery(result.parameter, rayInterval);
116   Если (iiResult.intersect)
118     Записывает в result.numIntersections значение iiResult.numIntersections
119     Записывает в result.parameter значение iiResult.overlap
121   Иначе
123     Записывает в result.intersect значение false
124     Записывает в result.numIntersections значение 0
```

<a id="sym-643689"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Triangle3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643692)

<a id="sym-643690"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Triangle3.h, строка 37 · prototype

```
gte::FIQuery::Result::Result()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643533) · [вариант 2](symbols-0644.md#sym-643564) · [вариант 3](symbols-0644.md#sym-643693) · [вариант 4](symbols-0644.md#sym-643769)

<a id="sym-643691"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Triangle3.h, строка 45 · prototype

```
Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643694)

<a id="sym-643692"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Triangle3.h, строка 51 · function

```
TIQuery<Real,Ray3<Real>,Triangle3<Real>>::Result gte::TIQuery::operator ()(Ray3<Real> const & ray,Triangle3<Real> const & triangle)
```

AST · строки 51–112

```
54 Объявляет — Result result;
57 Объявляет — Vector3<Real> diff = ray.origin - triangle.v[0];
58 Объявляет — Vector3<Real> edge1 = triangle.v[1] - triangle.v[0];
59 Объявляет — Vector3<Real> edge2 = triangle.v[2] - triangle.v[0];
60 Объявляет — Vector3<Real> normal = Cross(edge1, edge2);
67 Объявляет — Real DdN = Dot(ray.direction, normal);
68 Объявляет — Real sign;
69 Если (DdN > (Real)0)
71   Записывает в sign значение (Real)1
73 Иначе
73   Если (DdN < (Real)0)
75     Записывает в sign значение (Real)-1
76     Записывает в DdN значение -DdN
78   Иначе
82     Записывает в result.intersect значение false
83     Возвращает result
86 Объявляет — Real DdQxE2 = sign*DotCross(ray.direction, diff, edge2);
87 Если (DdQxE2 >= (Real)0)
89   Объявляет — Real DdE1xQ = sign*DotCross(ray.direction, edge1, diff);
90   Если (DdE1xQ >= (Real)0)
92     Если (DdQxE2 + DdE1xQ <= DdN)
95       Объявляет — Real QdN = -sign*Dot(diff, normal);
96       Если (QdN >= (Real)0)
99         Записывает в result.intersect значение true
100         Возвращает result
110 Записывает в result.intersect значение false
111 Возвращает result
```

<a id="sym-643693"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Triangle3.h, строка 115 · function

```
gte::FIQuery::Result::Result()
```

Границы Ctags · строки 115–122

```
119 Записывает в triangleBary[0] значение (Real)0
120 Записывает в triangleBary[1] значение (Real)0
121 Записывает в triangleBary[2] значение (Real)0
```

<a id="sym-643694"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrRay3Triangle3.h, строка 126 · function

```
FIQuery<Real,Ray3<Real>,Triangle3<Real>>::Result gte::FIQuery::operator ()(Ray3<Real> const & ray,Triangle3<Real> const & triangle)
```

AST · строки 126–195

```
129 Объявляет — Result result;
132 Объявляет — Vector3<Real> diff = ray.origin - triangle.v[0];
133 Объявляет — Vector3<Real> edge1 = triangle.v[1] - triangle.v[0];
134 Объявляет — Vector3<Real> edge2 = triangle.v[2] - triangle.v[0];
135 Объявляет — Vector3<Real> normal = Cross(edge1, edge2);
142 Объявляет — Real DdN = Dot(ray.direction, normal);
143 Объявляет — Real sign;
144 Если (DdN > (Real)0)
146   Записывает в sign значение (Real)1
148 Иначе
148   Если (DdN < (Real)0)
150     Записывает в sign значение (Real)-1
151     Записывает в DdN значение -DdN
153   Иначе
157     Записывает в result.intersect значение false
158     Возвращает result
161 Объявляет — Real DdQxE2 = sign*DotCross(ray.direction, diff, edge2);
162 Если (DdQxE2 >= (Real)0)
164   Объявляет — Real DdE1xQ = sign*DotCross(ray.direction, edge1, diff);
165   Если (DdE1xQ >= (Real)0)
167     Если (DdQxE2 + DdE1xQ <= DdN)
170       Объявляет — Real QdN = -sign*Dot(diff, normal);
171       Если (QdN >= (Real)0)
174         Записывает в result.intersect значение true
175         Объявляет — Real inv = ((Real)1) / DdN;
176         Записывает в result.parameter значение QdN*inv
177         Записывает в result.triangleBary[1] значение DdQxE2*inv
178         Записывает в result.triangleBary[2] значение DdE1xQ*inv
179         Записывает в result.triangleBary[0] значение (Real)1 - result.triangleBary[1] - result.triangleBary[2]
181         Записывает в result.point значение ray.origin + result.parameter * ray.direction
183         Возвращает result
193 Записывает в result.intersect значение false
194 Возвращает result
```

<a id="sym-643695"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 38 · prototype

```
Result gte::TIQuery::operator ()(Segment2<Real> const & segment,AlignedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643699)

<a id="sym-643696"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 42 · prototype

```
void gte::TIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Vector2<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643700)

<a id="sym-643697"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 64 · prototype

```
Result gte::FIQuery::operator ()(Segment2<Real> const & segment,AlignedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643701)

<a id="sym-643698"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 68 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Vector2<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643702)

<a id="sym-643699"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 76 · function

```
TIQuery<Real,Segment2<Real>,AlignedBox2<Real>>::Result gte::TIQuery::operator ()(Segment2<Real> const & segment,AlignedBox2<Real> const & box)
```

AST · строки 76–96

```
81 Объявляет — Vector2<Real> boxCenter, boxExtent;
82 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
86 Объявляет — Vector2<Real> transformedP0 = segment.p[0] - boxCenter;
87 Объявляет — Vector2<Real> transformedP1 = segment.p[1] - boxCenter;
88 Объявляет — Segment2<Real> transformedSegment(transformedP0, transformedP1);
89 Объявляет — Vector2<Real> segOrigin, segDirection;
90 Объявляет — Real segExtent;
91 Вызывает transformedSegment.GetCenteredForm(segOrigin, segDirection, segExtent)
93 Объявляет — Result result;
94 Вызывает DoQuery(segOrigin, segDirection, segExtent, boxExtent, result)
95 Возвращает result
```

<a id="sym-643700"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 99 · function

```
void gte::TIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Vector2<Real> const & boxExtent,Result & result)
```

AST · строки 99–116

```
103 Цикл — for (int i = 0; i < 2; ++i)
105   Объявляет — Real lhs = std::abs(segOrigin[i]);
106   Объявляет — Real rhs = boxExtent[i] + segExtent * std::abs(segDirection[i]);
107   Если (lhs > rhs)
109     Записывает в result.intersect значение false
110     Завершает вызов без значения
114 Вызывает TIQuery<Real, Line2<Real>, AlignedBox2<Real>>::DoQuery(segOrigin, segDirection, boxExtent, result)
```

<a id="sym-643701"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 120 · function

```
FIQuery<Real,Segment2<Real>,AlignedBox2<Real>>::Result gte::FIQuery::operator ()(Segment2<Real> const & segment,AlignedBox2<Real> const & box)
```

AST · строки 120–150

```
125 Объявляет — Vector2<Real> boxCenter, boxExtent;
126 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
130 Объявляет — Vector2<Real> transformedP0 = segment.p[0] - boxCenter;
131 Объявляет — Vector2<Real> transformedP1 = segment.p[1] - boxCenter;
132 Объявляет — Segment2<Real> transformedSegment(transformedP0, transformedP1);
133 Объявляет — Vector2<Real> segOrigin, segDirection;
134 Объявляет — Real segExtent;
135 Вызывает transformedSegment.GetCenteredForm(segOrigin, segDirection, segExtent)
137 Объявляет — Result result;
138 Вызывает DoQuery(segOrigin, segDirection, segExtent, boxExtent, result)
139 Цикл — for (int i = 0; i < result.numIntersections; ++i)
143   Записывает в result.point[i] значение boxCenter + (segOrigin + result.parameter[i] * segDirection)
144   Записывает в result.cdeParameter[i] значение result.parameter[i]
147   Записывает в result.parameter[i] значение (result.parameter[i] / segExtent + (Real)1) * (Real)0.5
149 Возвращает result
```

<a id="sym-643702"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2AlignedBox2.h, строка 153 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Vector2<Real> const & boxExtent,Result & result)
```

AST · строки 153–172

```
157 Вызывает FIQuery<Real, Line2<Real>, AlignedBox2<Real>>::DoQuery(segOrigin, segDirection, boxExtent, result)
160 Если (result.intersect)
165   Объявляет — std::array<Real, 2> segInterval = {{ -segExtent, segExtent }};
166   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
167   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
168   Записывает в result.intersect значение iiResult.intersect
169   Записывает в result.numIntersections значение iiResult.numIntersections
170   Записывает в result.parameter значение iiResult.overlap
```

<a id="sym-643703"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Arc2.h, строка 27 · prototype

```
Result gte::TIQuery::operator ()(Segment2<Real> const & segment,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643705)

<a id="sym-643704"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Arc2.h, строка 42 · prototype

```
Result gte::FIQuery::operator ()(Segment2<Real> const & segment,Arc2<Real> const & arc)
```

[Разбор связанной реализации](symbols-0644.md#sym-643706)

<a id="sym-643705"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Arc2.h, строка 48 · function

```
TIQuery<Real,Segment2<Real>,Arc2<Real>>::Result gte::TIQuery::operator ()(Segment2<Real> const & segment,Arc2<Real> const & arc)
```

AST · строки 48–56

```
51 Объявляет — Result result;
52 Объявляет — FIQuery<Real, Segment2<Real>, Arc2<Real>> saQuery;
53 Объявляет — auto saResult = saQuery(segment, arc);
54 Записывает в result.intersect значение saResult.intersect
55 Возвращает result
```

<a id="sym-643706"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Arc2.h, строка 60 · function

```
FIQuery<Real,Segment2<Real>,Arc2<Real>>::Result gte::FIQuery::operator ()(Segment2<Real> const & segment,Arc2<Real> const & arc)
```

AST · строки 60–87

```
63 Объявляет — Result result;
64 Записывает в result.intersect значение false
65 Записывает в result.numIntersections значение 0
67 Объявляет — FIQuery<Real, Segment2<Real>, Circle2<Real>> scQuery;
68 Объявляет — Circle2<Real> circle(arc.center, arc.radius);
69 Объявляет — auto scResult = scQuery(segment, circle);
70 Если (scResult.intersect)
73   Цикл — for (int i = 0; i < scResult.numIntersections; ++i)
75     Если (arc.Contains(scResult.point[i]))
77       Записывает в result.intersect значение true
78       Записывает в result.parameter[result.numIntersections] значение scResult.parameter[i]
80       Записывает в result.point[result.numIntersections++] значение scResult.point[i]
86 Возвращает result
```

<a id="sym-643707"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Circle2.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Segment2<Real> const & segment,Circle2<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643710)

<a id="sym-643708"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Circle2.h, строка 45 · prototype

```
Result gte::FIQuery::operator ()(Segment2<Real> const & segment,Circle2<Real> const & circle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643711)

<a id="sym-643709"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Circle2.h, строка 49 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & segyOrigin,Vector2<Real> const & segyDirection,Real segExtent,Circle2<Real> const & circle,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643712)

<a id="sym-643710"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Circle2.h, строка 57 · function

```
TIQuery<Real,Segment2<Real>,Circle2<Real>>::Result gte::TIQuery::operator ()(Segment2<Real> const & segment,Circle2<Real> const & circle)
```

AST · строки 57–64

```
60 Объявляет — Result result;
61 Объявляет — FIQuery<Real, Segment2<Real>, Circle2<Real>> scQuery;
62 Записывает в result.intersect значение scQuery(segment, circle).intersect
63 Возвращает result
```

<a id="sym-643711"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Circle2.h, строка 68 · function

```
FIQuery<Real,Segment2<Real>,Circle2<Real>>::Result gte::FIQuery::operator ()(Segment2<Real> const & segment,Circle2<Real> const & circle)
```

AST · строки 68–82

```
71 Объявляет — Vector2<Real> segOrigin, segDirection;
72 Объявляет — Real segExtent;
73 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
75 Объявляет — Result result;
76 Вызывает DoQuery(segOrigin, segDirection, segExtent, circle, result)
77 Цикл — for (int i = 0; i < result.numIntersections; ++i)
79   Записывает в result.point[i] значение segOrigin + result.parameter[i] * segDirection
81 Возвращает result
```

<a id="sym-643712"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Circle2.h, строка 85 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Circle2<Real> const & circle,Result & result)
```

AST · строки 85–104

```
89 Вызывает FIQuery<Real, Line2<Real>, Circle2<Real>>::DoQuery(segOrigin, segDirection, circle, result)
92 Если (result.intersect)
97   Объявляет — std::array<Real, 2> segInterval = {{ -segExtent, segExtent }};
98   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
99   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
100   Записывает в result.intersect значение iiResult.intersect
101   Записывает в result.numIntersections значение iiResult.numIntersections
102   Записывает в result.parameter значение iiResult.overlap
```

<a id="sym-643713"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2OrientedBox2.h, строка 35 · prototype

```
Result gte::TIQuery::operator ()(Segment2<Real> const & segment,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643715)

<a id="sym-643714"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2OrientedBox2.h, строка 56 · prototype

```
Result gte::FIQuery::operator ()(Segment2<Real> const & segment,OrientedBox2<Real> const & box)
```

[Разбор связанной реализации](symbols-0644.md#sym-643716)

<a id="sym-643715"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2OrientedBox2.h, строка 63 · function

```
TIQuery<Real,Segment2<Real>,OrientedBox2<Real>>::Result gte::TIQuery::operator ()(Segment2<Real> const & segment,OrientedBox2<Real> const & box)
```

AST · строки 63–85

```
67 Объявляет — Vector2<Real> tmpOrigin, tmpDirection;
68 Объявляет — Real segExtent;
69 Вызывает segment.GetCenteredForm(tmpOrigin, tmpDirection, segExtent)
70 Объявляет — Vector2<Real> diff = tmpOrigin - box.center;
71 Объявляет — Vector2<Real> segOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
76 Объявляет — Vector2<Real> segDirection { Dot(tmpDirection, box.axis[0]), Dot(tmpDirection, box.axis[1]) };
82 Объявляет — Result result;
83 Вызывает this->DoQuery(segOrigin, segDirection, segExtent, box.extent, result)
84 Возвращает result
```

<a id="sym-643716"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2OrientedBox2.h, строка 89 · function

```
FIQuery<Real,Segment2<Real>,OrientedBox2<Real>>::Result gte::FIQuery::operator ()(Segment2<Real> const & segment,OrientedBox2<Real> const & box)
```

AST · строки 89–121

```
93 Объявляет — Vector2<Real> tmpOrigin, tmpDirection;
94 Объявляет — Real segExtent;
95 Вызывает segment.GetCenteredForm(tmpOrigin, tmpDirection, segExtent)
96 Объявляет — Vector2<Real> diff = tmpOrigin - box.center;
97 Объявляет — Vector2<Real> segOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]) };
102 Объявляет — Vector2<Real> segDirection { Dot(tmpDirection, box.axis[0]), Dot(tmpDirection, box.axis[1]) };
108 Объявляет — Result result;
109 Вызывает this->DoQuery(segOrigin, segDirection, segExtent, box.extent, result)
110 Цикл — for (int i = 0; i < result.numIntersections; ++i)
114   Записывает в result.point[i] значение box.center + (segOrigin + result.parameter[i] * segDirection)
115   Записывает в result.cdeParameter[i] значение result.parameter[i]
118   Записывает в result.parameter[i] значение (result.parameter[i] / segExtent + (Real)1) * (Real)0.5
120 Возвращает result
```

<a id="sym-643717"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Segment2.h, строка 31 · prototype

```
Result gte::TIQuery::operator ()(Segment2<Real> const & segment0,Segment2<Real> const & segment1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643719)

<a id="sym-643718"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Segment2.h, строка 63 · prototype

```
Result gte::FIQuery::operator ()(Segment2<Real> const & segment0,Segment2<Real> const & segment1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643720)

<a id="sym-643719"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Segment2.h, строка 70 · function

```
TIQuery<Real,Segment2<Real>,Segment2<Real>>::Result gte::TIQuery::operator ()(Segment2<Real> const & segment0,Segment2<Real> const & segment1)
```

AST · строки 70–121

```
73 Объявляет — Result result;
74 Объявляет — Vector2<Real> seg0Origin, seg0Direction, seg1Origin, seg1Direction;
75 Объявляет — Real seg0Extent, seg1Extent;
76 Вызывает segment0.GetCenteredForm(seg0Origin, seg0Direction, seg0Extent)
77 Вызывает segment1.GetCenteredForm(seg1Origin, seg1Direction, seg1Extent)
79 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
80 Объявляет — Line2<Real> line0(seg0Origin, seg0Direction);
81 Объявляет — Line2<Real> line1(seg1Origin, seg1Direction);
82 Объявляет — auto llResult = llQuery(line0, line1);
83 Если (llResult.numIntersections == 1)
86   Если (std::abs(llResult.line0Parameter[0]) <= seg0Extent && std::abs(llResult.line1Parameter[0]) <= seg1Extent)
89     Записывает в result.intersect значение true
90     Записывает в result.numIntersections значение 1
92   Иначе
94     Записывает в result.intersect значение false
95     Записывает в result.numIntersections значение 0
98 Иначе
98   Если (llResult.numIntersections == std::numeric_limits<int>::max())
101     Объявляет — Vector2<Real> diff = seg1Origin - seg0Origin;
102     Объявляет — Real t = Dot(seg0Direction, diff);
105     Объявляет — std::array<Real, 2> interval0 = {{ -seg0Extent, seg0Extent }};
106     Объявляет — std::array<Real, 2> interval1 = {{ t - seg1Extent, t + seg1Extent }};
109     Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
110     Объявляет — auto iiResult = iiQuery(interval0, interval1);
111     Записывает в result.intersect значение iiResult.intersect
112     Записывает в result.numIntersections значение iiResult.numIntersections
114   Иначе
116     Записывает в result.intersect значение false
117     Записывает в result.numIntersections значение 0
120 Возвращает result
```

<a id="sym-643720"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Segment2.h, строка 125 · function

```
FIQuery<Real,Segment2<Real>,Segment2<Real>>::Result gte::FIQuery::operator ()(Segment2<Real> const & segment0,Segment2<Real> const & segment1)
```

AST · строки 125–194

```
128 Объявляет — Result result;
129 Объявляет — Vector2<Real> seg0Origin, seg0Direction, seg1Origin, seg1Direction;
130 Объявляет — Real seg0Extent, seg1Extent;
131 Вызывает segment0.GetCenteredForm(seg0Origin, seg0Direction, seg0Extent)
132 Вызывает segment1.GetCenteredForm(seg1Origin, seg1Direction, seg1Extent)
134 Объявляет — FIQuery<Real, Line2<Real>, Line2<Real>> llQuery;
135 Объявляет — Line2<Real> line0(seg0Origin, seg0Direction);
136 Объявляет — Line2<Real> line1(seg1Origin, seg1Direction);
137 Объявляет — auto llResult = llQuery(line0, line1);
138 Если (llResult.numIntersections == 1)
141   Если (std::abs(llResult.line0Parameter[0]) <= seg0Extent && std::abs(llResult.line1Parameter[0]) <= seg1Extent)
144     Записывает в result.intersect значение true
145     Записывает в result.numIntersections значение 1
146     Записывает в result.segment0Parameter[0] значение llResult.line0Parameter[0]
147     Записывает в result.segment1Parameter[0] значение llResult.line1Parameter[0]
148     Записывает в result.point[0] значение llResult.point
150   Иначе
152     Записывает в result.intersect значение false
153     Записывает в result.numIntersections значение 0
156 Иначе
156   Если (llResult.numIntersections == std::numeric_limits<int>::max())
159     Объявляет — Vector2<Real> diff = seg1Origin - seg0Origin;
160     Объявляет — Real t = Dot(seg0Direction, diff);
163     Объявляет — std::array<Real, 2> interval0 = {{ -seg0Extent, seg0Extent }};
164     Объявляет — std::array<Real, 2> interval1 = {{ t - seg1Extent, t + seg1Extent }};
167     Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
168     Объявляет — auto iiResult = iiQuery(interval0, interval1);
169     Если (iiResult.intersect)
171       Записывает в result.intersect значение true
172       Записывает в result.numIntersections значение iiResult.numIntersections
173       Цикл — for (int i = 0; i < iiResult.numIntersections; ++i)
175         Записывает в result.segment0Parameter[i] значение iiResult.overlap[i]
176         Записывает в result.segment1Parameter[i] значение iiResult.overlap[i] - t
177         Записывает в result.point[i] значение seg0Origin + result.segment0Parameter[i] * seg0Direction
181     Иначе
183       Записывает в result.intersect значение false
184       Записывает в result.numIntersections значение 0
187   Иначе
189     Записывает в result.intersect значение false
190     Записывает в result.numIntersections значение 0
193 Возвращает result
```

<a id="sym-643721"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Triangle2.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Segment2<Real> const & segment,Triangle2<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643724)

<a id="sym-643722"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Triangle2.h, строка 45 · prototype

```
Result gte::FIQuery::operator ()(Segment2<Real> const & segment,Triangle2<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643725)

<a id="sym-643723"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Triangle2.h, строка 49 · prototype

```
void gte::FIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Triangle2<Real> const & triangle,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643726)

<a id="sym-643724"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Triangle2.h, строка 57 · function

```
TIQuery<Real,Segment2<Real>,Triangle2<Real>>::Result gte::TIQuery::operator ()(Segment2<Real> const & segment,Triangle2<Real> const & triangle)
```

AST · строки 57–64

```
60 Объявляет — Result result;
61 Объявляет — FIQuery<Real, Segment2<Real>, Triangle2<Real>> stQuery;
62 Записывает в result.intersect значение stQuery(segment, triangle).intersect
63 Возвращает result
```

<a id="sym-643725"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Triangle2.h, строка 68 · function

```
FIQuery<Real,Segment2<Real>,Triangle2<Real>>::Result gte::FIQuery::operator ()(Segment2<Real> const & segment,Triangle2<Real> const & triangle)
```

AST · строки 68–82

```
71 Объявляет — Vector2<Real> segOrigin, segDirection;
72 Объявляет — Real segExtent;
73 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
75 Объявляет — Result result;
76 Вызывает DoQuery(segOrigin, segDirection, segExtent, triangle, result)
77 Цикл — for (int i = 0; i < result.numIntersections; ++i)
79   Записывает в result.point[i] значение segOrigin + result.parameter[i] * segDirection
81 Возвращает result
```

<a id="sym-643726"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment2Triangle2.h, строка 85 · function

```
void gte::FIQuery::DoQuery(Vector2<Real> const & segOrigin,Vector2<Real> const & segDirection,Real segExtent,Triangle2<Real> const & triangle,Result & result)
```

AST · строки 85–101

```
89 Вызывает FIQuery<Real, Line2<Real>, Triangle2<Real>>::DoQuery(segOrigin, segDirection, triangle, result)
92 Если (result.intersect)
97   Объявляет — std::array<Real, 2> segInterval = {{ -segExtent, segExtent }};
98   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
99   Записывает в result.parameter значение iiQuery(result.parameter, segInterval).overlap
```

<a id="sym-643727"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3AlignedBox3.h, строка 35 · function

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,AlignedBox3<Real> const & box)
```

AST · строки 35–54

```
39 Объявляет — Vector3<Real> boxCenter, boxExtent;
40 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
44 Объявляет — Vector3<Real> transformedP0 = segment.p[0] - boxCenter;
45 Объявляет — Vector3<Real> transformedP1 = segment.p[1] - boxCenter;
46 Объявляет — Segment3<Real> transformedSegment(transformedP0, transformedP1);
47 Объявляет — Vector3<Real> segOrigin, segDirection;
48 Объявляет — Real segExtent;
49 Вызывает transformedSegment.GetCenteredForm(segOrigin, segDirection, segExtent)
51 Объявляет — Result result;
52 Вызывает DoQuery(segOrigin, segDirection, segExtent, boxExtent, result)
53 Возвращает result
```

<a id="sym-643728"></a>

## gte::TIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3AlignedBox3.h, строка 57 · function

```
void gte::TIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 57–70

```
60 Цикл — for (int i = 0; i < 3; ++i)
62   Если (std::abs(segOrigin[i]) > boxExtent[i] + segExtent * std::abs(segDirection[i]))
64     Записывает в result.intersect значение false
65     Завершает вызов без значения
69 Вызывает TIQuery<Real, Line3<Real>, AlignedBox3<Real>>::DoQuery(segOrigin, segDirection, boxExtent, result)
```

<a id="sym-643729"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3AlignedBox3.h, строка 86 · function

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,AlignedBox3<Real> const & box)
```

AST · строки 86–113

```
90 Объявляет — Vector3<Real> boxCenter, boxExtent;
91 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
95 Объявляет — Vector3<Real> transformedP0 = segment.p[0] - boxCenter;
96 Объявляет — Vector3<Real> transformedP1 = segment.p[1] - boxCenter;
97 Объявляет — Segment3<Real> transformedSegment(transformedP0, transformedP1);
98 Объявляет — Vector3<Real> segOrigin, segDirection;
99 Объявляет — Real segExtent;
100 Вызывает transformedSegment.GetCenteredForm(segOrigin, segDirection, segExtent)
102 Объявляет — Result result;
103 Вызывает DoQuery(segOrigin, segDirection, segExtent, boxExtent, result)
107 Обновляет segOrigin операцией += с boxCenter
108 Цикл — for (int i = 0; i < result.numPoints; ++i)
110   Записывает в result.point[i] значение segOrigin + result.lineParameter[i] * segDirection
112 Возвращает result
```

<a id="sym-643730"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3AlignedBox3.h, строка 116 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 116–153

```
119 Вызывает FIQuery<Real, Line3<Real>, AlignedBox3<Real>>::DoQuery(segOrigin, segDirection, boxExtent, result)
120 Если (result.intersect)
126   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
128   Объявляет — std::array<Real, 2> interval0 = { result.lineParameter[0], result.lineParameter[1] };
133   Объявляет — std::array<Real, 2> interval1 = { -segExtent, segExtent };
138   Объявляет — auto iiResult = iiQuery(interval0, interval1);
139   Если (iiResult.numIntersections > 0)
141     Записывает в result.numPoints значение iiResult.numIntersections
142     Цикл — for (int i = 0; i < result.numPoints; ++i)
144       Записывает в result.lineParameter[i] значение iiResult.overlap[i]
147   Иначе
149     Записывает в result.intersect значение false
150     Записывает в result.numPoints значение 0
```

<a id="sym-643731"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Capsule3.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643734)

<a id="sym-643732"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Capsule3.h, строка 47 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Capsule3<Real> const & capsule)
```

[Разбор связанной реализации](symbols-0644.md#sym-643735)

<a id="sym-643733"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Capsule3.h, строка 51 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Capsule3<Real> const & capsule,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643736)

<a id="sym-643734"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Capsule3.h, строка 59 · function

```
TIQuery<Real,Segment3<Real>,Capsule3<Real>>::Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Capsule3<Real> const & capsule)
```

AST · строки 59–67

```
62 Объявляет — Result result;
63 Объявляет — DCPQuery<Real, Segment3<Real>, Segment3<Real>> ssQuery;
64 Объявляет — auto ssResult = ssQuery(segment, capsule.segment);
65 Записывает в result.intersect значение (ssResult.distance <= capsule.radius)
66 Возвращает result
```

<a id="sym-643735"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Capsule3.h, строка 71 · function

```
FIQuery<Real,Segment3<Real>,Capsule3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Capsule3<Real> const & capsule)
```

AST · строки 71–85

```
74 Объявляет — Vector3<Real> segOrigin, segDirection;
75 Объявляет — Real segExtent;
76 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
78 Объявляет — Result result;
79 Вызывает DoQuery(segOrigin, segDirection, segExtent, capsule, result)
80 Цикл — for (int i = 0; i < result.numIntersections; ++i)
82   Записывает в result.point[i] значение segOrigin + result.parameter[i] * segDirection
84 Возвращает result
```

<a id="sym-643736"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Capsule3.h, строка 88 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Capsule3<Real> const & capsule,Result & result)
```

AST · строки 88–115

```
92 Вызывает FIQuery<Real, Line3<Real>, Capsule3<Real>>::DoQuery(segOrigin, segDirection, capsule, result)
95 Если (result.intersect)
101   Объявляет — std::array<Real, 2> segInterval = {{ -segExtent, segExtent }};
102   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
103   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
104   Если (iiResult.intersect)
106     Записывает в result.numIntersections значение iiResult.numIntersections
107     Записывает в result.parameter значение iiResult.overlap
109   Иначе
111     Записывает в result.intersect значение false
112     Записывает в result.numIntersections значение 0
```

<a id="sym-643737"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cone3.h, строка 31 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Cone3<Real> const & cone)
```

[Разбор связанной реализации](symbols-0644.md#sym-643739)

<a id="sym-643738"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cone3.h, строка 34 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Cone3<Real> const & cone,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643740)

<a id="sym-643739"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cone3.h, строка 42 · function

```
FIQuery<Real,Segment3<Real>,Cone3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Cone3<Real> const & cone)
```

AST · строки 42–65

```
45 Объявляет — Vector3<Real> segOrigin, segDirection;
46 Объявляет — Real segExtent;
47 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
49 Объявляет — Result result;
50 Вызывает DoQuery(segOrigin, segDirection, segExtent, cone, result)
51 Выбор ветви — switch (result.type)
53   Ветка 1
54     Записывает в result.point[0] значение segOrigin + result.parameter[0] * segDirection
55     Записывает в result.point[1] значение result.point[0]
56     Выходит из ближайшего цикла или switch — break;
57   Ветка 2
58     Записывает в result.point[0] значение segOrigin + result.parameter[0] * segDirection
59     Записывает в result.point[1] значение segOrigin + result.parameter[1] * segDirection
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Выходит из ближайшего цикла или switch — break;
64 Возвращает result
```

<a id="sym-643740"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cone3.h, строка 68 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Cone3<Real> const & cone,Result & result)
```

AST · строки 68–95

```
72 Вызывает FIQuery<Real, Line3<Real>, Cone3<Real>>::DoQuery(segOrigin, segDirection, cone, result)
75 Если (result.intersect)
81   Объявляет — std::array<Real, 2> segInterval = {{ -segExtent, segExtent }};
82   Объявляет — FIIntervalInterval<Real> iiQuery;
83   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
84   Если (iiResult.intersect)
86     Записывает в result.parameter значение iiResult.overlap
87     Записывает в result.type значение iiResult.numIntersections
89   Иначе
91     Записывает в result.intersect значение false
92     Записывает в result.type значение 0
```

<a id="sym-643741"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cylinder3.h, строка 32 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0644.md#sym-643743)

<a id="sym-643742"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cylinder3.h, строка 36 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Cylinder3<Real> const & cylinder,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643744)

<a id="sym-643743"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cylinder3.h, строка 44 · function

```
FIQuery<Real,Segment3<Real>,Cylinder3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Cylinder3<Real> const & cylinder)
```

AST · строки 44–58

```
47 Объявляет — Vector3<Real> segOrigin, segDirection;
48 Объявляет — Real segExtent;
49 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
51 Объявляет — Result result;
52 Вызывает DoQuery(segOrigin, segDirection, segExtent, cylinder, result)
53 Цикл — for (int i = 0; i < result.numIntersections; ++i)
55   Записывает в result.point[i] значение segOrigin + result.parameter[i] * segDirection
57 Возвращает result
```

<a id="sym-643744"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Cylinder3.h, строка 61 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Cylinder3<Real> const & cylinder,Result & result)
```

AST · строки 61–88

```
65 Вызывает FIQuery<Real, Line3<Real>, Cylinder3<Real>>::DoQuery(segOrigin, segDirection, cylinder, result)
68 Если (result.intersect)
74   Объявляет — std::array<Real, 2> segInterval = { -segExtent, segExtent };
75   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
76   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
77   Если (iiResult.intersect)
79     Записывает в result.numIntersections значение iiResult.numIntersections
80     Записывает в result.parameter значение iiResult.overlap
82   Иначе
84     Записывает в result.intersect значение false
85     Записывает в result.numIntersections значение 0
```

<a id="sym-643745"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Ellipsoid3.h, строка 29 · prototype

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643748)

<a id="sym-643746"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Ellipsoid3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Ellipsoid3<Real> const & ellipsoid)
```

[Разбор связанной реализации](symbols-0644.md#sym-643749)

<a id="sym-643747"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Ellipsoid3.h, строка 50 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Ellipsoid3<Real> const & ellipsoid,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643750)

<a id="sym-643748"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Ellipsoid3.h, строка 58 · function

```
TIQuery<Real,Segment3<Real>,Ellipsoid3<Real>>::Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 58–136

```
65 Объявляет — Result result;
67 Объявляет — Vector3<Real> segOrigin, segDirection;
68 Объявляет — Real segExtent;
69 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
71 Объявляет — Matrix3x3<Real> M;
72 Вызывает ellipsoid.GetM(M)
74 Объявляет — Vector3<Real> diff = segOrigin - ellipsoid.center;
75 Объявляет — Vector3<Real> matDir = M*segDirection;
76 Объявляет — Vector3<Real> matDiff = M*diff;
77 Объявляет — Real a2 = Dot(segDirection, matDir);
78 Объявляет — Real a1 = Dot(segDirection, matDiff);
79 Объявляет — Real a0 = Dot(diff, matDiff) - (Real)1;
81 Объявляет — Real discr = a1*a1 - a0*a2;
82 Если (discr >= (Real)0)
85   Если (a0 <= (Real)0)
87     Записывает в result.intersect значение true
89   Иначе
94     Объявляет — Real q, qder;
95     Если (a1 >= (Real)0)
100       Записывает в q значение a0 + segExtent*(((Real)-2)*a1 + a2*segExtent)
101       Если (q <= (Real)0)
103         Записывает в result.intersect значение true
105       Иначе
107         Записывает в qder значение a1 - a2*segExtent
108         Записывает в result.intersect значение (qder < (Real)0)
111     Иначе
116       Записывает в q значение a0 + segExtent*(((Real)2)*a1 + a2*segExtent)
117       Если (q <= (Real)0.0)
119         Записывает в result.intersect значение true
121       Иначе
123         Записывает в qder значение a1 + a2*segExtent
124         Записывает в result.intersect значение (qder < (Real)0)
129 Иначе
132   Записывает в result.intersect значение false
135 Возвращает result
```

<a id="sym-643749"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Ellipsoid3.h, строка 140 · function

```
FIQuery<Real,Segment3<Real>,Ellipsoid3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Ellipsoid3<Real> const & ellipsoid)
```

AST · строки 140–154

```
143 Объявляет — Vector3<Real> segOrigin, segDirection;
144 Объявляет — Real segExtent;
145 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
147 Объявляет — Result result;
148 Вызывает DoQuery(segOrigin, segDirection, segExtent, ellipsoid, result)
149 Цикл — for (int i = 0; i < result.numIntersections; ++i)
151   Записывает в result.point[i] значение segOrigin + result.parameter[i] * segDirection
153 Возвращает result
```

<a id="sym-643750"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Ellipsoid3.h, строка 157 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Ellipsoid3<Real> const & ellipsoid,Result & result)
```

AST · строки 157–184

```
161 Вызывает FIQuery<Real, Line3<Real>, Ellipsoid3<Real>>::DoQuery(segOrigin, segDirection, ellipsoid, result)
164 Если (result.intersect)
170   Объявляет — std::array<Real, 2> segInterval = { -segExtent, segExtent };
171   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
172   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
173   Если (iiResult.intersect)
175     Записывает в result.numIntersections значение iiResult.numIntersections
176     Записывает в result.parameter значение iiResult.overlap
178   Иначе
180     Записывает в result.intersect значение false
181     Записывает в result.numIntersections значение 0
```

<a id="sym-643751"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3OrientedBox3.h, строка 34 · function

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,OrientedBox3<Real> const & box)
```

AST · строки 34–57

```
37 Объявляет — Vector3<Real> tmpOrigin, tmpDirection;
38 Объявляет — Real segExtent;
39 Вызывает segment.GetCenteredForm(tmpOrigin, tmpDirection, segExtent)
40 Объявляет — Vector3<Real> diff = tmpOrigin - box.center;
41 Объявляет — Vector3<Real> segOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
47 Объявляет — Vector3<Real> segDirection { Dot(tmpDirection, box.axis[0]), Dot(tmpDirection, box.axis[1]), Dot(tmpDirection, box.axis[2]) };
54 Объявляет — Result result;
55 Вызывает this->DoQuery(segOrigin, segDirection, segExtent, box.extent, result)
56 Возвращает result
```

<a id="sym-643752"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3OrientedBox3.h, строка 73 · function

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,OrientedBox3<Real> const & box)
```

AST · строки 73–111

```
76 Объявляет — Vector3<Real> tmpOrigin, tmpDirection;
77 Объявляет — Real segExtent;
78 Вызывает segment.GetCenteredForm(tmpOrigin, tmpDirection, segExtent)
79 Объявляет — Vector3<Real> diff = tmpOrigin - box.center;
80 Объявляет — Vector3<Real> segOrigin { Dot(diff, box.axis[0]), Dot(diff, box.axis[1]), Dot(diff, box.axis[2]) };
86 Объявляет — Vector3<Real> segDirection { Dot(tmpDirection, box.axis[0]), Dot(tmpDirection, box.axis[1]), Dot(tmpDirection, box.axis[2]) };
93 Объявляет — Result result;
94 Вызывает this->DoQuery(segOrigin, segDirection, segExtent, box.extent, result)
95 Цикл — for (int i = 0; i < result.numPoints; ++i)
99   Объявляет — Vector3<Real> y = segOrigin + result.lineParameter[i] * segDirection;
103   Записывает в result.point[i] значение box.center
104   Цикл — for (int j = 0; j < 3; ++j)
106     Обновляет result.point[i] операцией += с y[j] * box.axis[j]
110 Возвращает result
```

<a id="sym-643753"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Plane3.h, строка 25 · prototype

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0644.md#sym-643756)

<a id="sym-643754"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Plane3.h, строка 42 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0644.md#sym-643757)

<a id="sym-643755"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Plane3.h, строка 46 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Plane3<Real> const & plane,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643758)

<a id="sym-643756"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Plane3.h, строка 54 · function

```
TIQuery<Real,Segment3<Real>,Plane3<Real>>::Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Plane3<Real> const & plane)
```

AST · строки 54–80

```
57 Объявляет — Result result;
60 Объявляет — DCPQuery<Real, Vector3<Real>, Plane3<Real>> vpQuery;
61 Объявляет — Real sdistance0 = vpQuery(segment.p[0], plane).signedDistance;
62 Если (sdistance0 == (Real)0)
65   Записывает в result.intersect значение true
66   Возвращает result
69 Объявляет — Real sdistance1 = vpQuery(segment.p[1], plane).signedDistance;
70 Если (sdistance1 == (Real)0)
73   Записывает в result.intersect значение true
74   Возвращает result
78 Записывает в result.intersect значение (sdistance0 * sdistance1 < (Real)0)
79 Возвращает result
```

<a id="sym-643757"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Plane3.h, строка 84 · function

```
FIQuery<Real,Segment3<Real>,Plane3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Plane3<Real> const & plane)
```

AST · строки 84–98

```
87 Объявляет — Vector3<Real> segOrigin, segDirection;
88 Объявляет — Real segExtent;
89 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
91 Объявляет — Result result;
92 Вызывает DoQuery(segOrigin, segDirection, segExtent, plane, result)
93 Если (result.intersect)
95   Записывает в result.point значение segOrigin + result.parameter * segDirection
97 Возвращает result
```

<a id="sym-643758"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Plane3.h, строка 101 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Plane3<Real> const & plane,Result & result)
```

AST · строки 101–117

```
105 Вызывает FIQuery<Real, Line3<Real>, Plane3<Real>>::DoQuery(segOrigin, segDirection, plane, result)
107 Если (result.intersect)
111   Если (std::abs(result.parameter) > segExtent)
113     Записывает в result.intersect значение false
114     Записывает в result.numIntersections значение 0
```

<a id="sym-643759"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Sphere3.h, строка 26 · prototype

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643762)

<a id="sym-643760"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Sphere3.h, строка 43 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Sphere3<Real> const & sphere)
```

[Разбор связанной реализации](symbols-0644.md#sym-643763)

<a id="sym-643761"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Sphere3.h, строка 47 · prototype

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Sphere3<Real> const & sphere,Result & result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643764)

<a id="sym-643762"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Sphere3.h, строка 55 · function

```
TIQuery<Real,Segment3<Real>,Sphere3<Real>>::Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Sphere3<Real> const & sphere)
```

AST · строки 55–90

```
62 Объявляет — Result result;
64 Объявляет — Vector3<Real> segOrigin, segDirection;
65 Объявляет — Real segExtent;
66 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
68 Объявляет — Vector3<Real> diff = segOrigin - sphere.center;
69 Объявляет — Real a0 = Dot(diff, diff) - sphere.radius * sphere.radius;
70 Объявляет — Real a1 = Dot(segDirection, diff);
71 Объявляет — Real discr = a1*a1 - a0;
72 Если (discr < (Real)0)
74   Записывает в result.intersect значение false
75   Возвращает result
78 Объявляет — Real tmp0 = segExtent*segExtent + a0;
79 Объявляет — Real tmp1 = ((Real)2)*a1*segExtent;
80 Объявляет — Real qm = tmp0 - tmp1;
81 Объявляет — Real qp = tmp0 + tmp1;
82 Если (qm*qp <= (Real)0)
84   Записывает в result.intersect значение true
85   Возвращает result
88 Записывает в result.intersect значение (qm > (Real)0 && std::abs(a1) < segExtent)
89 Возвращает result
```

<a id="sym-643763"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Sphere3.h, строка 94 · function

```
FIQuery<Real,Segment3<Real>,Sphere3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Sphere3<Real> const & sphere)
```

AST · строки 94–108

```
97 Объявляет — Vector3<Real> segOrigin, segDirection;
98 Объявляет — Real segExtent;
99 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
101 Объявляет — Result result;
102 Вызывает DoQuery(segOrigin, segDirection, segExtent, sphere, result)
103 Цикл — for (int i = 0; i < result.numIntersections; ++i)
105   Записывает в result.point[i] значение segOrigin + result.parameter[i] * segDirection
107 Возвращает result
```

<a id="sym-643764"></a>

## gte::FIQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Sphere3.h, строка 111 · function

```
void gte::FIQuery::DoQuery(Vector3<Real> const & segOrigin,Vector3<Real> const & segDirection,Real segExtent,Sphere3<Real> const & sphere,Result & result)
```

AST · строки 111–138

```
115 Вызывает FIQuery<Real, Line3<Real>, Sphere3<Real>>::DoQuery(segOrigin, segDirection, sphere, result)
118 Если (result.intersect)
124   Объявляет — std::array<Real, 2> segInterval = { -segExtent, segExtent };
125   Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> iiQuery;
126   Объявляет — auto iiResult = iiQuery(result.parameter, segInterval);
127   Если (iiResult.intersect)
129     Записывает в result.numIntersections значение iiResult.numIntersections
130     Записывает в result.parameter значение iiResult.overlap
132   Иначе
134     Записывает в result.intersect значение false
135     Записывает в result.numIntersections значение 0
```

<a id="sym-643765"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Triangle3.h, строка 28 · prototype

```
Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643768)

<a id="sym-643766"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Triangle3.h, строка 38 · prototype

```
gte::FIQuery::Result::Result()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0644.md#sym-643533) · [вариант 2](symbols-0644.md#sym-643564) · [вариант 3](symbols-0644.md#sym-643693) · [вариант 4](symbols-0644.md#sym-643769)

<a id="sym-643767"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Triangle3.h, строка 46 · prototype

```
Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0644.md#sym-643770)

<a id="sym-643768"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Triangle3.h, строка 53 · function

```
TIQuery<Real,Segment3<Real>,Triangle3<Real>>::Result gte::TIQuery::operator ()(Segment3<Real> const & segment,Triangle3<Real> const & triangle)
```

AST · строки 53–119

```
56 Объявляет — Result result;
58 Объявляет — Vector3<Real> segOrigin, segDirection;
59 Объявляет — Real segExtent;
60 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
63 Объявляет — Vector3<Real> diff = segOrigin - triangle.v[0];
64 Объявляет — Vector3<Real> edge1 = triangle.v[1] - triangle.v[0];
65 Объявляет — Vector3<Real> edge2 = triangle.v[2] - triangle.v[0];
66 Объявляет — Vector3<Real> normal = Cross(edge1, edge2);
73 Объявляет — Real DdN = Dot(segDirection, normal);
74 Объявляет — Real sign;
75 Если (DdN > (Real)0)
77   Записывает в sign значение (Real)1
79 Иначе
79   Если (DdN < (Real)0)
81     Записывает в sign значение (Real)-1
82     Записывает в DdN значение -DdN
84   Иначе
88     Записывает в result.intersect значение false
89     Возвращает result
92 Объявляет — Real DdQxE2 = sign*DotCross(segDirection, diff, edge2);
93 Если (DdQxE2 >= (Real)0)
95   Объявляет — Real DdE1xQ = sign*DotCross(segDirection, edge1, diff);
96   Если (DdE1xQ >= (Real)0)
98     Если (DdQxE2 + DdE1xQ <= DdN)
101       Объявляет — Real QdN = -sign*Dot(diff, normal);
102       Объявляет — Real extDdN = segExtent*DdN;
103       Если (-extDdN <= QdN && QdN <= extDdN)
106         Записывает в result.intersect значение true
107         Возвращает result
117 Записывает в result.intersect значение false
118 Возвращает result
```

<a id="sym-643769"></a>

## gte::FIQuery::Result::Result

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Triangle3.h, строка 122 · function

```
gte::FIQuery::Result::Result()
```

Границы Ctags · строки 122–129

```
126 Записывает в triangleBary[0] значение (Real)0
127 Записывает в triangleBary[1] значение (Real)0
128 Записывает в triangleBary[2] значение (Real)0
```

<a id="sym-643770"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSegment3Triangle3.h, строка 133 · function

```
FIQuery<Real,Segment3<Real>,Triangle3<Real>>::Result gte::FIQuery::operator ()(Segment3<Real> const & segment,Triangle3<Real> const & triangle)
```

AST · строки 133–207

```
136 Объявляет — Result result;
138 Объявляет — Vector3<Real> segOrigin, segDirection;
139 Объявляет — Real segExtent;
140 Вызывает segment.GetCenteredForm(segOrigin, segDirection, segExtent)
143 Объявляет — Vector3<Real> diff = segOrigin - triangle.v[0];
144 Объявляет — Vector3<Real> edge1 = triangle.v[1] - triangle.v[0];
145 Объявляет — Vector3<Real> edge2 = triangle.v[2] - triangle.v[0];
146 Объявляет — Vector3<Real> normal = Cross(edge1, edge2);
153 Объявляет — Real DdN = Dot(segDirection, normal);
154 Объявляет — Real sign;
155 Если (DdN > (Real)0)
157   Записывает в sign значение (Real)1
159 Иначе
159   Если (DdN < (Real)0)
161     Записывает в sign значение (Real)-1
162     Записывает в DdN значение -DdN
164   Иначе
168     Записывает в result.intersect значение false
169     Возвращает result
172 Объявляет — Real DdQxE2 = sign*DotCross(segDirection, diff, edge2);
173 Если (DdQxE2 >= (Real)0)
175   Объявляет — Real DdE1xQ = sign*DotCross(segDirection, edge1, diff);
176   Если (DdE1xQ >= (Real)0)
178     Если (DdQxE2 + DdE1xQ <= DdN)
181       Объявляет — Real QdN = -sign*Dot(diff, normal);
182       Объявляет — Real extDdN = segExtent*DdN;
183       Если (-extDdN <= QdN && QdN <= extDdN)
186         Записывает в result.intersect значение true
187         Объявляет — Real inv = ((Real)1) / DdN;
188         Записывает в result.parameter значение QdN*inv
189         Записывает в result.triangleBary[1] значение DdQxE2*inv
190         Записывает в result.triangleBary[2] значение DdE1xQ*inv
191         Записывает в result.triangleBary[0] значение (Real)1 - result.triangleBary[1] - result.triangleBary[2]
193         Записывает в result.point значение segOrigin + result.parameter * segDirection
195         Возвращает result
205 Записывает в result.intersect значение false
206 Возвращает result
```

<a id="sym-643771"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Cone3.h, строка 33 · function

```
Result gte::TIQuery::operator ()(Sphere3<Real> const & sphere,Cone3<Real> const & cone)
```

AST · строки 33–59

```
35 Объявляет — Result result;
36 Если (cone.minHeight > (Real)0)
38   Если (cone.maxHeight < std::numeric_limits<Real>::max())
40     Записывает в result.intersect значение DoQueryConeFrustum(sphere, cone)
42   Иначе
44     Записывает в result.intersect значение DoQueryInfiniteTruncatedCone(sphere, cone)
47 Иначе
49   Если (cone.maxHeight < std::numeric_limits<Real>::max())
51     Записывает в result.intersect значение DoQueryFiniteCone(sphere, cone)
53   Иначе
55     Записывает в result.intersect значение DoQueryInfiniteCone(sphere, cone)
58 Возвращает result
```

<a id="sym-643772"></a>

## gte::TIQuery::DoQueryInfiniteCone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Cone3.h, строка 62 · function

```
bool gte::TIQuery::DoQueryInfiniteCone(Sphere3<Real> const & sphere,Cone3<Real> const & cone)
```

AST · строки 62–91

```
64 Объявляет — Vector3<Real> U = cone.ray.origin - (sphere.radius * cone.invSinAngle) * cone.ray.direction;
65 Объявляет — Vector3<Real> CmU = sphere.center - U;
66 Объявляет — Real AdCmU = Dot(cone.ray.direction, CmU);
67 Если (AdCmU > (Real)0)
69   Объявляет — Real sqrLengthCmU = Dot(CmU, CmU);
70   Если (AdCmU * AdCmU >= sqrLengthCmU * cone.cosAngleSqr)
72     Объявляет — Vector3<Real> CmV = sphere.center - cone.ray.origin;
73     Объявляет — Real AdCmV = Dot(cone.ray.direction, CmV);
74     Если (AdCmV < -sphere.radius)
76       Возвращает false
79     Объявляет — Real rSinAngle = sphere.radius * cone.sinAngle;
80     Если (AdCmV >= -rSinAngle)
82       Возвращает true
85     Объявляет — Real sqrLengthCmV = Dot(CmV, CmV);
86     Возвращает sqrLengthCmV <= sphere.radius * sphere.radius
90 Возвращает false
```

<a id="sym-643773"></a>

## gte::TIQuery::DoQueryInfiniteTruncatedCone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Cone3.h, строка 93 · function

```
bool gte::TIQuery::DoQueryInfiniteTruncatedCone(Sphere3<Real> const & sphere,Cone3<Real> const & cone)
```

AST · строки 93–132

```
95 Объявляет — Vector3<Real> U = cone.ray.origin - (sphere.radius * cone.invSinAngle) * cone.ray.direction;
96 Объявляет — Vector3<Real> CmU = sphere.center - U;
97 Объявляет — Real AdCmU = Dot(cone.ray.direction, CmU);
98 Если (AdCmU > (Real)0)
100   Объявляет — Real sqrLengthCmU = Dot(CmU, CmU);
101   Если (AdCmU * AdCmU >= sqrLengthCmU * cone.cosAngleSqr)
103     Объявляет — Vector3<Real> CmV = sphere.center - cone.ray.origin;
104     Объявляет — Real AdCmV = Dot(cone.ray.direction, CmV);
105     Если (AdCmV < cone.minHeight - sphere.radius)
107       Возвращает false
110     Объявляет — Real rSinAngle = sphere.radius * cone.sinAngle;
111     Если (AdCmV >= -rSinAngle)
113       Возвращает true
116     Объявляет — Vector3<Real> D = CmV - cone.minHeight * cone.ray.direction;
117     Объявляет — Real lengthAxD = Length(Cross(cone.ray.direction, D));
118     Объявляет — Real hminTanAngle = cone.minHeight * cone.tanAngle;
119     Если (lengthAxD <= hminTanAngle)
121       Возвращает true
124     Объявляет — Real AdD = AdCmV - cone.minHeight;
125     Объявляет — Real diff = lengthAxD - hminTanAngle;
126     Объявляет — Real sqrLengthCmK = AdD * AdD + diff * diff;
127     Возвращает sqrLengthCmK <= sphere.radius * sphere.radius
131 Возвращает false
```

<a id="sym-643774"></a>

## gte::TIQuery::DoQueryFiniteCone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Cone3.h, строка 134 · function

```
bool gte::TIQuery::DoQueryFiniteCone(Sphere3<Real> const & sphere,Cone3<Real> const & cone)
```

AST · строки 134–188

```
136 Объявляет — Vector3<Real> U = cone.ray.origin - (sphere.radius * cone.invSinAngle) * cone.ray.direction;
137 Объявляет — Vector3<Real> CmU = sphere.center - U;
138 Объявляет — Real AdCmU = Dot(cone.ray.direction, CmU);
139 Если (AdCmU > (Real)0)
141   Объявляет — Real sqrLengthCmU = Dot(CmU, CmU);
142   Если (AdCmU * AdCmU >= sqrLengthCmU * cone.cosAngleSqr)
144     Объявляет — Vector3<Real> CmV = sphere.center - cone.ray.origin;
145     Объявляет — Real AdCmV = Dot(cone.ray.direction, CmV);
146     Если (AdCmV < -sphere.radius)
148       Возвращает false
151     Если (AdCmV > cone.maxHeight + sphere.radius)
153       Возвращает false
156     Объявляет — Real rSinAngle = sphere.radius * cone.sinAngle;
157     Если (AdCmV >= -rSinAngle)
159       Если (AdCmV <= cone.maxHeight - rSinAngle)
161         Возвращает true
163       Иначе
165         Объявляет — Vector3<Real> barD = CmV - cone.maxHeight * cone.ray.direction;
166         Объявляет — Real lengthAxBarD = Length(Cross(cone.ray.direction, barD));
167         Объявляет — Real hmaxTanAngle = cone.maxHeight * cone.tanAngle;
168         Если (lengthAxBarD <= hmaxTanAngle)
170           Возвращает true
173         Объявляет — Real AdBarD = AdCmV - cone.maxHeight;
174         Объявляет — Real diff = lengthAxBarD - hmaxTanAngle;
175         Объявляет — Real sqrLengthCmBarK = AdBarD * AdBarD + diff * diff;
176         Возвращает sqrLengthCmBarK <= sphere.radius * sphere.radius
179     Иначе
181       Объявляет — Real sqrLengthCmV = Dot(CmV, CmV);
182       Возвращает sqrLengthCmV <= sphere.radius * sphere.radius
187 Возвращает false
```

<a id="sym-643775"></a>

## gte::TIQuery::DoQueryConeFrustum

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Cone3.h, строка 190 · function

```
bool gte::TIQuery::DoQueryConeFrustum(Sphere3<Real> const & sphere,Cone3<Real> const & cone)
```

AST · строки 190–254

```
192 Объявляет — Vector3<Real> U = cone.ray.origin - (sphere.radius * cone.invSinAngle) * cone.ray.direction;
193 Объявляет — Vector3<Real> CmU = sphere.center - U;
194 Объявляет — Real AdCmU = Dot(cone.ray.direction, CmU);
195 Если (AdCmU > (Real)0)
197   Объявляет — Real sqrLengthCmU = Dot(CmU, CmU);
198   Если (AdCmU * AdCmU >= sqrLengthCmU * cone.cosAngleSqr)
200     Объявляет — Vector3<Real> CmV = sphere.center - cone.ray.origin;
201     Объявляет — Real AdCmV = Dot(cone.ray.direction, CmV);
202     Если (AdCmV < cone.minHeight - sphere.radius)
204       Возвращает false
207     Если (AdCmV > cone.maxHeight + sphere.radius)
209       Возвращает false
212     Объявляет — Real rSinAngle = sphere.radius * cone.sinAngle;
213     Если (AdCmV >= cone.minHeight - rSinAngle)
215       Если (AdCmV <= cone.maxHeight - rSinAngle)
217         Возвращает true
219       Иначе
221         Объявляет — Vector3<Real> barD = CmV - cone.maxHeight * cone.ray.direction;
222         Объявляет — Real lengthAxBarD = Length(Cross(cone.ray.direction, barD));
223         Объявляет — Real hmaxTanAngle = cone.maxHeight * cone.tanAngle;
224         Если (lengthAxBarD <= hmaxTanAngle)
226           Возвращает true
229         Объявляет — Real AdBarD = AdCmV - cone.maxHeight;
230         Объявляет — Real diff = lengthAxBarD - hmaxTanAngle;
231         Объявляет — Real sqrLengthCmBarK = AdBarD * AdBarD + diff * diff;
232         Возвращает sqrLengthCmBarK <= sphere.radius * sphere.radius
235     Иначе
237       Объявляет — Vector3<Real> D = CmV - cone.minHeight * cone.ray.direction;
238       Объявляет — Real lengthAxD = Length(Cross(cone.ray.direction, D));
239       Объявляет — Real hminTanAngle = cone.minHeight * cone.tanAngle;
240       Если (lengthAxD <= hminTanAngle)
242         Возвращает true
245       Объявляет — Real AdD = AdCmV - cone.minHeight;
246       Объявляет — Real diff = lengthAxD - hminTanAngle;
247       Объявляет — Real sqrLengthCmK = AdD * AdD + diff * diff;
248       Возвращает sqrLengthCmK <= sphere.radius * sphere.radius
253 Возвращает false
```

<a id="sym-643776"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Cone3.h, строка 273 · function

```
Result gte::FIQuery::operator ()(Sphere3<Real> const & sphere,Cone3<Real> const & cone)
```

AST · строки 273–339

```
275 Объявляет — Result result;
278 Объявляет — Vector3<Real> diff = sphere.center - cone.ray.origin;
279 Объявляет — Real rSqr = sphere.radius * sphere.radius;
280 Объявляет — Real lenSqr = Dot(diff, diff);
281 Если (lenSqr <= rSqr)
285   Записывает в result.intersect значение true
286   Записывает в result.point значение cone.ray.origin
287   Возвращает result
291 Объявляет — Real dot = Dot(diff, cone.ray.direction);
292 Объявляет — Real dotSqr = dot * dot;
293 Если (dotSqr >= lenSqr * cone.cosAngleSqr && dot > (Real)0)
297   Записывает в result.intersect значение true
298   Записывает в result.point значение sphere.center
299   Возвращает result
319 Объявляет — Real uLen = std::sqrt(std::max(lenSqr - dotSqr, (Real)0));
320 Объявляет — Real test = cone.cosAngle * dot + cone.sinAngle * uLen;
321 Объявляет — Real discr = test * test - lenSqr + rSqr;
323 Если (discr >= (Real)0 && test >= (Real)0)
327   Записывает в result.intersect значение true
328   Объявляет — Real t = test - std::sqrt(std::max(discr, (Real)0));
329   Объявляет — Vector3<Real> B = diff - dot * cone.ray.direction;
330   Объявляет — Real tmp = cone.sinAngle / uLen;
331   Записывает в result.point значение t * (cone.cosAngle * cone.ray.direction + tmp * B)
333 Иначе
335   Записывает в result.intersect значение false
338 Возвращает result
```

<a id="sym-643777"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Frustum3.h, строка 26 · prototype

```
Result gte::TIQuery::operator ()(Sphere3<Real> const & sphere,Frustum3<Real> const & frustum)
```

[Разбор связанной реализации](symbols-0644.md#sym-643778)

<a id="sym-643778"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Frustum3.h, строка 33 · function

```
TIQuery<Real,Sphere3<Real>,Frustum3<Real>>::Result gte::TIQuery::operator ()(Sphere3<Real> const & sphere,Frustum3<Real> const & frustum)
```

AST · строки 33–41

```
36 Объявляет — Result result;
37 Объявляет — DCPQuery<Real, Vector3<Real>, Frustum3<Real>> vfQuery;
38 Объявляет — Real distance = vfQuery(sphere.center, frustum).distance;
39 Записывает в result.intersect значение (distance <= sphere.radius)
40 Возвращает result
```

<a id="sym-643779"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Sphere3.h, строка 29 · prototype

```
Result gte::TIQuery::operator ()(Sphere3<Real> const & sphere0,Sphere3<Real> const & sphere1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643781)

<a id="sym-643780"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Sphere3.h, строка 54 · prototype

```
Result gte::FIQuery::operator ()(Sphere3<Real> const & sphere0,Sphere3<Real> const & sphere1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643782)

<a id="sym-643781"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Sphere3.h, строка 61 · function

```
TIQuery<Real,Sphere3<Real>,Sphere3<Real>>::Result gte::TIQuery::operator ()(Sphere3<Real> const & sphere0,Sphere3<Real> const & sphere1)
```

AST · строки 61–69

```
64 Объявляет — Result result;
65 Объявляет — Vector3<Real> diff = sphere1.center - sphere0.center;
66 Объявляет — Real rSum = sphere0.radius + sphere1.radius;
67 Записывает в result.intersect значение (Dot(diff, diff) <= rSum*rSum)
68 Возвращает result
```

<a id="sym-643782"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Sphere3.h, строка 73 · function

```
FIQuery<Real,Sphere3<Real>,Sphere3<Real>>::Result gte::FIQuery::operator ()(Sphere3<Real> const & sphere0,Sphere3<Real> const & sphere1)
```

AST · строки 73–149

```
76 Объявляет — Result result;
79 Объявляет — Vector3<Real> C1mC0 = sphere1.center - sphere0.center;
80 Объявляет — Real sqrLen = Dot(C1mC0, C1mC0);
81 Объявляет — Real r0 = sphere0.radius, r1 = sphere1.radius;
82 Объявляет — Real rSum = r0 + r1;
83 Объявляет — Real rSumSqr = rSum * rSum;
85 Если (sqrLen > rSumSqr)
88   Записывает в result.intersect значение false
89   Записывает в result.type значение 0
90   Возвращает result
93 Если (sqrLen == rSumSqr)
96   Вызывает Normalize(C1mC0)
97   Записывает в result.intersect значение true
98   Записывает в result.type значение 1
99   Записывает в result.point значение sphere0.center + r0 * C1mC0
100   Возвращает result
103 Объявляет — Real rDif = r0 - r1;
104 Объявляет — Real rDifSqr = rDif*rDif;
105 Если (sqrLen < rDifSqr)
109   Записывает в result.intersect значение true
110   Записывает в result.type значение (rDif <= (Real)0 ? 3 : 5)
111   Записывает в result.point значение ((Real)0.5)*(sphere0.center + sphere1.center)
112   Возвращает result
114 Если (sqrLen == rDifSqr)
118   Вызывает Normalize(C1mC0)
119   Записывает в result.intersect значение true
120   Если (rDif <= (Real)0)
122     Записывает в result.type значение 4
123     Записывает в result.point значение sphere1.center + r1 * C1mC0
125   Иначе
127     Записывает в result.type значение 6
128     Записывает в result.point значение sphere0.center + r0 * C1mC0
130   Возвращает result
135 Объявляет — Real t = ((Real)0.5) * ((Real)1 + rDif * rSum / sqrLen);
138 Записывает в result.circle.center значение sphere0.center + t * C1mC0
139 Записывает в result.circle.radius значение std::sqrt(std::max(r0*r0 - t*t*sqrLen, (Real)0))
142 Вызывает Normalize(C1mC0)
143 Записывает в result.circle.normal значение C1mC0
146 Записывает в result.intersect значение true
147 Записывает в result.type значение 2
148 Возвращает result
```

<a id="sym-643783"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Triangle3.h, строка 50 · function

```
std::enable_if<!is_arbitrary_precision<Dummy>::value,Result>::type gte::FIQuery::operator ()(Sphere3<Real> const & sphere,Vector3<Real> const & sphereVelocity,Triangle3<Real> const & triangle,Vector3<Real> const & triangleVelocity)
```

AST · строки 50–279

```
53 Объявляет — Result result = { 0, (Real)0, { (Real)0, (Real)0, (Real)0 } };
56 Объявляет — DCPQuery<Real, Vector3<Real>, Triangle3<Real>> ptQuery;
57 Объявляет — auto ptResult = ptQuery(sphere.center, triangle);
58 Объявляет — Real rsqr = sphere.radius * sphere.radius;
59 Если (ptResult.sqrDistance <= rsqr)
61   Записывает в result.intersectionType значение (ptResult.sqrDistance < rsqr ? -1 : +1)
62   Записывает в result.contactTime значение (Real)0
63   Записывает в result.contactPoint значение ptResult.closest
64   Возвращает result
69 Объявляет — Vector3<Real> V = sphereVelocity - triangleVelocity;
70 Объявляет — Real sqrLenV = Dot(V, V);
71 Если (sqrLenV == (Real)0)
77   Возвращает result
90 Объявляет — Vector3<Real> E[3] = { triangle.v[1] - triangle.v[0], triangle.v[2] - triangle.v[1], triangle.v[0] - triangle.v[2] };
96 Объявляет — Real sqrLenE[3] = { Dot(E[0], E[0]), Dot(E[1], E[1]), Dot(E[2], E[2]) };
97 Объявляет — Vector3<Real> U = UnitCross(E[0], E[1]);
98 Объявляет — Vector3<Real> ExU[3] = { Cross(E[0], U), Cross(E[1], U), Cross(E[2], U) };
107 Объявляет — Vector3<Real> Delta[3] = { sphere.center - triangle.v[0], sphere.center - triangle.v[1], sphere.center - triangle.v[2] };
116 Объявляет — Real dotUDelta0 = Dot(U, Delta[0]);
117 Если (dotUDelta0 >= sphere.radius)
123   Объявляет — Real dotUV = Dot(U, V);
124   Если (dotUV >= (Real)0)
129     Возвращает result
132   Объявляет — Real tbar = (sphere.radius - dotUDelta0) / dotUV;
133   Объявляет — bool foundContact = true;
134   Цикл — for (int i = 0; i < 3; ++i)
136     Объявляет — Real phi = Dot(ExU[i], Delta[i]);
137     Объявляет — Real psi = Dot(ExU[i], V);
138     Если (phi + psi * tbar > (Real)0)
140       Записывает в foundContact значение false
141       Выходит из ближайшего цикла или switch — break;
144   Если (foundContact)
146     Записывает в result.intersectionType значение 1
147     Записывает в result.contactTime значение tbar
148     Записывает в result.contactPoint значение sphere.center + tbar * sphereVelocity
149     Возвращает result
152 Иначе
152   Если (dotUDelta0 <= -sphere.radius)
158     Объявляет — Real dotUV = Dot(U, V);
159     Если (dotUV <= (Real)0)
164       Возвращает result
167     Объявляет — Real tbar = (-sphere.radius - dotUDelta0) / dotUV;
168     Объявляет — bool foundContact = true;
169     Цикл — for (int i = 0; i < 3; ++i)
171       Объявляет — Real phi = Dot(ExU[i], Delta[i]);
172       Объявляет — Real psi = Dot(ExU[i], V);
173       Если (phi + psi * tbar > (Real)0)
175         Записывает в foundContact значение false
176         Выходит из ближайшего цикла или switch — break;
179     Если (foundContact)
181       Записывает в result.intersectionType значение 1
182       Записывает в result.contactTime значение tbar
183       Записывает в result.contactPoint значение sphere.center + tbar * sphereVelocity
184       Возвращает result
200 Объявляет — Real del[3], delp[3], nu[3];
201 Цикл — for (int im1 = 2, i = 0; i < 3; im1 = i++)
203   Записывает в del[i] значение Dot(E[i], Delta[i])
204   Записывает в delp[im1] значение Dot(E[im1], Delta[i])
205   Записывает в nu[i] значение Dot(E[i], V)
208 Цикл — for (int i = 2, ip1 = 0; ip1 < 3; i = ip1++)
210   Объявляет — Vector3<Real> hatV = V - E[i] * nu[i] / sqrLenE[i];
211   Объявляет — Real sqrLenHatV = Dot(hatV, hatV);
212   Если (sqrLenHatV > (Real)0)
214     Объявляет — Vector3<Real> hatDelta = Delta[i] - E[i] * del[i] / sqrLenE[i];
215     Объявляет — Real alpha = -Dot(hatV, hatDelta);
216     Если (alpha >= (Real)0)
218       Объявляет — Real sqrLenHatDelta = Dot(hatDelta, hatDelta);
219       Объявляет — Real beta = alpha * alpha - sqrLenHatV * (sqrLenHatDelta - rsqr);
220       Если (beta >= (Real)0)
222         Объявляет — Real tbar = (alpha - std::sqrt(beta)) / sqrLenHatV;
224         Объявляет — Real mu = Dot(ExU[i], Delta[i]);
225         Объявляет — Real omega = Dot(ExU[i], hatV);
226         Если (mu + omega * tbar >= (Real)0)
228           Если (del[i] + nu[i] * tbar >= (Real)0)
230             Если (delp[i] + nu[i] * tbar <= (Real)0)
234               Записывает в result.intersectionType значение 1
235               Записывает в result.contactTime значение tbar
236               Записывает в result.contactPoint значение sphere.center + tbar * sphereVelocity
237               Возвращает result
249 Цикл — for (int im1 = 2, i = 0; i < 3; im1 = i++)
251   Объявляет — Real alpha = -Dot(V, Delta[i]);
252   Если (alpha >= (Real)0)
254     Объявляет — Real sqrLenDelta = Dot(Delta[i], Delta[i]);
255     Объявляет — Real beta = alpha * alpha - sqrLenV * (sqrLenDelta - rsqr);
256     Если (beta >= (Real)0)
258       Объявляет — Real tbar = (alpha - std::sqrt(beta)) / sqrLenV;
259       Если (delp[im1] + nu[im1] * tbar >= (Real)0)
261         Если (del[i] + nu[i] * tbar <= (Real)0)
265           Записывает в result.intersectionType значение 1
266           Записывает в result.contactTime значение tbar
267           Записывает в result.contactPoint значение sphere.center + tbar * sphereVelocity
268           Возвращает result
278 Возвращает result
```

<a id="sym-643784"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrSphere3Triangle3.h, строка 320 · function

```
std::enable_if<is_arbitrary_precision<Dummy>::value,ExactResult>::type gte::FIQuery::operator ()(Sphere3<Real> const & sphere,Vector3<Real> const & sphereVelocity,Triangle3<Real> const & triangle,Vector3<Real> const & triangleVelocity)
```

AST · строки 320–589

```
325 Объявляет — ExactResult result;
328 Объявляет — DCPQuery<Real, Vector3<Real>, Triangle3<Real>> ptQuery;
329 Объявляет — auto ptResult = ptQuery(sphere.center, triangle);
330 Объявляет — Real rsqr = sphere.radius * sphere.radius;
331 Если (ptResult.sqrDistance <= rsqr)
336   Записывает в result.intersectionType значение (ptResult.sqrDistance < rsqr ? -1 : +1)
337   Цикл — for (int j = 0; j < 3; ++j)
339     Записывает в result.contactPoint[j].x значение ptResult.closest[j]
341   Возвращает result
346 Объявляет — Vector3<Real> V = sphereVelocity - triangleVelocity;
347 Объявляет — Real sqrLenV = Dot(V, V);
348 Если (sqrLenV == (Real)0)
354   Возвращает result
367 Объявляет — Vector3<Real> E[3] = { triangle.v[1] - triangle.v[0], triangle.v[2] - triangle.v[1], triangle.v[0] - triangle.v[2] };
373 Объявляет — Real sqrLenE[3] = { Dot(E[0], E[0]), Dot(E[1], E[1]), Dot(E[2], E[2]) };
377 Объявляет — Vector3<Real> U = Cross(E[0], E[1]);
378 Объявляет — Real sqrLenU = Dot(U, U);
379 Объявляет — Vector3<Real> ExU[3] = { Cross(E[0], U), Cross(E[1], U), Cross(E[2], U) };
388 Объявляет — Vector3<Real> Delta[3] = { sphere.center - triangle.v[0], sphere.center - triangle.v[1], sphere.center - triangle.v[2] };
397 Объявляет — QuadraticField<Real> ufield(sqrLenU);
398 Объявляет — QFElement element(Dot(U, Delta[0]), -sphere.radius);
399 Если (ufield.GreaterThanOrEqualZero(element))
405   Объявляет — Real dotUV = Dot(U, V);
406   Если (dotUV >= (Real)0)
411     Возвращает result
414   Объявляет — bool foundContact = true;
415   Цикл — for (int i = 0; i < 3; ++i)
417     Объявляет — Real phi = Dot(ExU[i], Delta[i]);
418     Объявляет — Real psi = Dot(ExU[i], V);
419     Объявляет — QFElement arg(psi * element.x - phi * dotUV, psi * element.y);
420     Если (ufield.GreaterThanZero(arg))
422       Записывает в foundContact значение false
423       Выходит из ближайшего цикла или switch — break;
426   Если (foundContact)
428     Записывает в result.intersectionType значение 1
429     Записывает в result.field значение ufield
430     Записывает в result.contactTime.x значение -element.x / dotUV
431     Записывает в result.contactTime.y значение -element.y / dotUV
432     Цикл — for (int j = 0; j < 3; ++j)
434       Записывает в result.contactPoint[j].x значение sphere.center[j] + result.contactTime.x * sphereVelocity[j]
435       Записывает в result.contactPoint[j].y значение result.contactTime.y * sphereVelocity[j]
437     Возвращает result
440 Иначе
442   Записывает в element.y значение -element.y
443   Если (ufield.LessThanOrEqualZero(element))
449     Объявляет — Real dotUV = Dot(U, V);
450     Если (dotUV <= (Real)0)
455       Возвращает result
458     Объявляет — bool foundContact = true;
459     Цикл — for (int i = 0; i < 3; ++i)
461       Объявляет — Real phi = Dot(ExU[i], Delta[i]);
462       Объявляет — Real psi = Dot(ExU[i], V);
463       Объявляет — QFElement arg(phi * dotUV - psi * element.x, -psi * element.y);
464       Если (ufield.GreaterThanZero(arg))
466         Записывает в foundContact значение false
467         Выходит из ближайшего цикла или switch — break;
470     Если (foundContact)
472       Записывает в result.intersectionType значение 1
473       Записывает в result.field значение ufield
474       Записывает в result.contactTime.x значение -element.x / dotUV
475       Записывает в result.contactTime.y значение -element.y / dotUV
476       Цикл — for (int j = 0; j < 3; ++j)
478         Записывает в result.contactPoint[j].x значение sphere.center[j] + result.contactTime.x * sphereVelocity[j]
479         Записывает в result.contactPoint[j].y значение result.contactTime.y * sphereVelocity[j]
481       Возвращает result
498 Объявляет — Real del[3], delp[3], nu[3];
499 Цикл — for (int im1 = 2, i = 0; i < 3; im1 = i++)
501   Записывает в del[i] значение Dot(E[i], Delta[i])
502   Записывает в delp[im1] значение Dot(E[im1], Delta[i])
503   Записывает в nu[i] значение Dot(E[i], V)
506 Цикл — for (int i = 2, ip1 = 0; ip1 < 3; i = ip1++)
508   Объявляет — Vector3<Real> hatV = V - E[i] * nu[i] / sqrLenE[i];
509   Объявляет — Real sqrLenHatV = Dot(hatV, hatV);
510   Если (sqrLenHatV > (Real)0)
512     Объявляет — Vector3<Real> hatDelta = Delta[i] - E[i] * del[i] / sqrLenE[i];
513     Объявляет — Real alpha = -Dot(hatV, hatDelta);
514     Если (alpha >= (Real)0)
516       Объявляет — Real sqrLenHatDelta = Dot(hatDelta, hatDelta);
517       Объявляет — Real beta = alpha * alpha - sqrLenHatV * (sqrLenHatDelta - rsqr);
518       Если (beta >= (Real)0)
520         Объявляет — QuadraticField<Real> bfield(beta);
521         Объявляет — Real mu = Dot(ExU[i], Delta[i]);
522         Объявляет — Real omega = Dot(ExU[i], hatV);
523         Объявляет — QFElement arg0(mu * sqrLenHatV + omega * alpha, -omega);
524         Если (bfield.GreaterThanOrEqualZero(arg0))
526           Объявляет — QFElement arg1(del[i] * sqrLenHatV + nu[i] * alpha, -nu[i]);
527           Если (bfield.GreaterThanOrEqualZero(arg1))
529             Объявляет — QFElement arg2(delp[i] * sqrLenHatV + nu[i] * alpha, -nu[i]);
530             Если (bfield.LessThanOrEqualZero(arg2))
532               Записывает в result.intersectionType значение 1
533               Записывает в result.field значение bfield
534               Записывает в result.contactTime.x значение alpha / sqrLenHatV
535               Записывает в result.contactTime.y значение (Real)-1 / sqrLenHatV
536               Цикл — for (int j = 0; j < 3; ++j)
538                 Записывает в result.contactPoint[j].x значение sphere.center[j] + result.contactTime.x * sphereVelocity[j]
539                 Записывает в result.contactPoint[j].y значение result.contactTime.y * sphereVelocity[j]
541               Возвращает result
553 Цикл — for (int im1 = 2, i = 0; i < 3; im1 = i++)
555   Объявляет — Real alpha = -Dot(V, Delta[i]);
556   Если (alpha >= (Real)0)
558     Объявляет — Real sqrLenDelta = Dot(Delta[i], Delta[i]);
559     Объявляет — Real beta = alpha * alpha - sqrLenV * (sqrLenDelta - rsqr);
560     Если (beta >= (Real)0)
562       Объявляет — QuadraticField<Real> bfield(beta);
563       Объявляет — QFElement arg0(delp[im1] * sqrLenV + nu[im1] * alpha, -nu[im1]);
564       Если (bfield.GreaterThanOrEqualZero(arg0))
566         Объявляет — QFElement arg1(del[i] * sqrLenV + nu[i] * alpha, -nu[i]);
567         Если (bfield.LessThanOrEqualZero(arg1))
569           Записывает в result.intersectionType значение 1
570           Записывает в result.field значение bfield
571           Записывает в result.contactTime.x значение alpha / sqrLenV
572           Записывает в result.contactTime.y значение (Real)-1 / sqrLenV
573           Цикл — for (int j = 0; j < 3; ++j)
575             Записывает в result.contactPoint[j].x значение sphere.center[j] + result.contactTime.x * sphereVelocity[j]
576             Записывает в result.contactPoint[j].y значение result.contactTime.y * sphereVelocity[j]
578           Возвращает result
588 Возвращает result
```

<a id="sym-643785"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrTriangle3OrientedBox3.h, строка 33 · function

```
Result gte::TIQuery::operator ()(Triangle3<Real> const & triangle,OrientedBox3<Real> const & box)
```

AST · строки 33–87

```
35 Объявляет — Result result;
37 Объявляет — Real min0, max0, min1, max1;
38 Объявляет — Vector3<Real> D, edge[3];
41 Записывает в edge[0] значение triangle.v[1] - triangle.v[0]
42 Записывает в edge[1] значение triangle.v[2] - triangle.v[0]
43 Записывает в D значение Cross(edge[0], edge[1])
44 Записывает в min0 значение Dot(D, triangle.v[0])
45 Записывает в max0 значение min0
46 Вызывает GetProjection(D, box, min1, max1)
47 Если (max1 < min0 || max0 < min1)
49   Записывает в result.intersect значение false
50   Возвращает result
54 Цикл — for (int i = 0; i < 3; ++i)
56   Записывает в D значение box.axis[i]
57   Вызывает GetProjection(D, triangle, min0, max0)
58   Объявляет — Real DdC = Dot(D, box.center);
59   Записывает в min1 значение DdC - box.extent[i]
60   Записывает в max1 значение DdC + box.extent[i]
61   Если (max1 < min0 || max0 < min1)
63     Записывает в result.intersect значение false
64     Возвращает result
69 Записывает в edge[2] значение edge[1] - edge[0]
70 Цикл — for (int i0 = 0; i0 < 3; ++i0)
72   Цикл — for (int i1 = 0; i1 < 3; ++i1)
74     Записывает в D значение Cross(edge[i0], box.axis[i1])
75     Вызывает GetProjection(D, triangle, min0, max0)
76     Вызывает GetProjection(D, box, min1, max1)
77     Если (max1 < min0 || max0 < min1)
79       Записывает в result.intersect значение false
80       Возвращает result
85 Записывает в result.intersect значение true
86 Возвращает result
```

<a id="sym-643786"></a>

## gte::TIQuery::GetProjection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrTriangle3OrientedBox3.h, строка 90 · function

```
void gte::TIQuery::GetProjection(Vector3<Real> const & axis,Triangle3<Real> const & triangle,Real & imin,Real & imax)
```

AST · строки 90–119

```
92 Объявляет — Real dot[3] = { Dot(axis, triangle.v[0]), Dot(axis, triangle.v[1]), Dot(axis, triangle.v[2]) };
99 Записывает в imin значение dot[0]
100 Записывает в imax значение imin
102 Если (dot[1] < imin)
104   Записывает в imin значение dot[1]
106 Иначе
106   Если (dot[1] > imax)
108     Записывает в imax значение dot[1]
111 Если (dot[2] < imin)
113   Записывает в imin значение dot[2]
115 Иначе
115   Если (dot[2] > imax)
117     Записывает в imax значение dot[2]
```

<a id="sym-643787"></a>

## gte::TIQuery::GetProjection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrTriangle3OrientedBox3.h, строка 121 · function

```
void gte::TIQuery::GetProjection(Vector3<Real> const & axis,OrientedBox3<Real> const & box,Real & imin,Real & imax)
```

AST · строки 121–131

```
123 Объявляет — Real origin = Dot(axis, box.center);
124 Объявляет — Real maximumExtent = std::abs(box.extent[0] * Dot(axis, box.axis[0])) + std::abs(box.extent[1] * Dot(axis, box.axis[1])) + std::abs(box.extent[2] * Dot(axis, box.axis[2]));
129 Записывает в imin значение origin - maximumExtent
130 Записывает в imax значение origin + maximumExtent
```

<a id="sym-643788"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntrTriangle3OrientedBox3.h, строка 144 · function

```
Result gte::FIQuery::operator ()(Triangle3<Real> const & triangle,OrientedBox3<Real> const & box)
```

AST · строки 144–205

```
146 Объявляет — Result result;
151 Вызывает result.insidePolygon.resize(3)
152 Цикл — for (int i = 0; i < 3; ++i)
154   Записывает в result.insidePolygon[i] значение triangle.v[i]
157 Операция — typedef FIQuery<Real, std::vector<Vector<3, Real>>, Hyperplane<3, Real>> PPQuery;
159 Объявляет — Plane3<Real> plane;
160 Объявляет — PPQuery ppQuery;
161 Объявляет — typename PPQuery::Result ppResult;
162 Цикл — for (int dir = -1; dir <= 1; dir += 2)
164   Цикл — for (int side = 0; side < 3; ++side)
167     Записывает в plane.normal значение ((Real)dir) * box.axis[side]
168     Записывает в plane.constant значение Dot(plane.normal, box.center) - box.extent[side]
170     Записывает в ppResult значение ppQuery(result.insidePolygon, plane)
171     Выбор ветви — switch (ppResult.configuration)
173       Ветка PPQuery::Configuration::SPLIT
174         Записывает в result.insidePolygon значение ppResult.positivePolygon
175         Вызывает result.outsidePolygons.push_back(ppResult.negativePolygon)
176         Выходит из ближайшего цикла или switch — break;
177       Ветка PPQuery::Configuration::POSITIVE_SIDE_VERTEX
178       Ветка PPQuery::Configuration::POSITIVE_SIDE_EDGE
179       Ветка PPQuery::Configuration::POSITIVE_SIDE_STRICT
183         Записывает в result.insidePolygon значение ppResult.positivePolygon
184         Выходит из ближайшего цикла или switch — break;
185       Ветка PPQuery::Configuration::NEGATIVE_SIDE_VERTEX
186       Ветка PPQuery::Configuration::NEGATIVE_SIDE_EDGE
187       Ветка PPQuery::Configuration::NEGATIVE_SIDE_STRICT
188         Вызывает result.insidePolygon.clear()
189         Вызывает result.outsidePolygons.push_back(ppResult.negativePolygon)
190         Возвращает result
191       Ветка PPQuery::Configuration::CONTAINED
194         Записывает в result.insidePolygon значение ppResult.intersection
195         Выходит из ближайшего цикла или switch — break;
196       Ветка default
197         Вызывает result.insidePolygon.clear()
198         Вызывает result.outsidePolygons.clear()
199         Выходит из ближайшего цикла или switch — break;
204 Возвращает result
```

<a id="sym-643789"></a>

## gte::InvSqrtEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 27 · prototype

```
Real gte::InvSqrtEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0644.md#sym-643801)

Комментарий исходника

```
The input constraint is x in [1,2].  For example,
float x; // in [1,2]
float result = InvSqrtEstimate<float>::Degree<3>(x);
```

<a id="sym-643790"></a>

## gte::InvSqrtEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 35 · prototype

```
Real gte::InvSqrtEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0644.md#sym-643802)

Комментарий исходника

```
The input constraint is x > 0.  Range reduction is used to generate a
value y in [1,2], call Evaluate(y), and combine the output with the
proper exponent to obtain the approximation.  For example,
float x;  // x > 0
float result = InvSqrtEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-643791"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 41 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<1>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643803)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-643792"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 42 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<2>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643804)

<a id="sym-643793"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 43 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<3>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643805)

<a id="sym-643794"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 44 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<4>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643806)

<a id="sym-643795"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 45 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<5>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643807)

<a id="sym-643796"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 46 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<6>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643808)

<a id="sym-643797"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 47 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<7>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643809)

<a id="sym-643798"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 48 · prototype

```
Real gte::InvSqrtEstimate::Evaluate(degree<8>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643810)

<a id="sym-643799"></a>

## gte::InvSqrtEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 51 · prototype

```
void gte::InvSqrtEstimate::Reduce(Real x,Real & adj,Real & y,int & p)
```

[Разбор связанной реализации](symbols-0644.md#sym-643811)

Комментарий исходника

```
Support for range reduction.
```

<a id="sym-643800"></a>

## gte::InvSqrtEstimate::Combine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 52 · prototype

```
Real gte::InvSqrtEstimate::Combine(Real adj,Real y,int p)
```

[Разбор связанной реализации](symbols-0644.md#sym-643812)

<a id="sym-643801"></a>

## gte::InvSqrtEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 58 · function

```
Real gte::InvSqrtEstimate::Degree(Real x)
```

AST · строки 58–62

```
60 Объявляет — Real t = x - (Real)1;
61 Возвращает Evaluate(degree<D>(), t)
```

<a id="sym-643802"></a>

## gte::InvSqrtEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 66 · function

```
Real gte::InvSqrtEstimate::DegreeRR(Real x)
```

AST · строки 66–74

```
68 Объявляет — Real adj, y;
69 Объявляет — int p;
70 Вызывает Reduce(x, adj, y, p)
71 Объявляет — Real poly = Degree<D>(y);
72 Объявляет — Real result = Combine(adj, poly, p);
73 Возвращает result
```

<a id="sym-643803"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 77 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<1>,Real t)
```

AST · строки 77–83

```
79 Объявляет — Real poly;
80 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG1_C1
81 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG1_C0 + poly * t
82 Возвращает poly
```

<a id="sym-643804"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 86 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<2>,Real t)
```

AST · строки 86–93

```
88 Объявляет — Real poly;
89 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG2_C2
90 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG2_C1 + poly * t
91 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG2_C0 + poly * t
92 Возвращает poly
```

<a id="sym-643805"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 96 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<3>,Real t)
```

AST · строки 96–104

```
98 Объявляет — Real poly;
99 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG3_C3
100 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG3_C2 + poly * t
101 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG3_C1 + poly * t
102 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG3_C0 + poly * t
103 Возвращает poly
```

<a id="sym-643806"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 107 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<4>,Real t)
```

AST · строки 107–116

```
109 Объявляет — Real poly;
110 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG4_C4
111 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG4_C3 + poly * t
112 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG4_C2 + poly * t
113 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG4_C1 + poly * t
114 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG4_C0 + poly * t
115 Возвращает poly
```

<a id="sym-643807"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 119 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<5>,Real t)
```

AST · строки 119–129

```
121 Объявляет — Real poly;
122 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG5_C5
123 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG5_C4 + poly * t
124 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG5_C3 + poly * t
125 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG5_C2 + poly * t
126 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG5_C1 + poly * t
127 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG5_C0 + poly * t
128 Возвращает poly
```

<a id="sym-643808"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 132 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<6>,Real t)
```

AST · строки 132–143

```
134 Объявляет — Real poly;
135 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C6
136 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C5 + poly * t
137 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C4 + poly * t
138 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C3 + poly * t
139 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C2 + poly * t
140 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C1 + poly * t
141 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG6_C0 + poly * t
142 Возвращает poly
```

<a id="sym-643809"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 146 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<7>,Real t)
```

AST · строки 146–158

```
148 Объявляет — Real poly;
149 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C7
150 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C6 + poly * t
151 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C5 + poly * t
152 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C4 + poly * t
153 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C3 + poly * t
154 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C2 + poly * t
155 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C1 + poly * t
156 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG7_C0 + poly * t
157 Возвращает poly
```

<a id="sym-643810"></a>

## gte::InvSqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 161 · function

```
Real gte::InvSqrtEstimate::Evaluate(degree<8>,Real t)
```

AST · строки 161–174

```
163 Объявляет — Real poly;
164 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C8
165 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C7 + poly * t
166 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C6 + poly * t
167 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C5 + poly * t
168 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C4 + poly * t
169 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C3 + poly * t
170 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C2 + poly * t
171 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C1 + poly * t
172 Записывает в poly значение (Real)GTE_C_INVSQRT_DEG8_C0 + poly * t
173 Возвращает poly
```

<a id="sym-643811"></a>

## gte::InvSqrtEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 177 · function

```
void gte::InvSqrtEstimate::Reduce(Real x,Real & adj,Real & y,int & p)
```

AST · строки 177–184

```
179 Записывает в y значение std::frexp(x, &p)
180 Записывает в y значение ((Real)2)*y
181 Операция — --p
182 Записывает в adj значение (1 & p)*(Real)GTE_C_INV_SQRT_2 + (1 & ~p)*(Real)1
183 Записывает в p значение -(p >> 1)
```

<a id="sym-643812"></a>

## gte::InvSqrtEstimate::Combine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteInvSqrtEstimate.h, строка 187 · function

```
Real gte::InvSqrtEstimate::Combine(Real adj,Real y,int p)
```

AST · строки 187–190

```
189 Возвращает adj * std::ldexp(y, p)
```

<a id="sym-643813"></a>

## gte::IsPlanarGraph::IsPlanarGraph

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 39 · prototype

```
gte::IsPlanarGraph::IsPlanarGraph()
```

[Разбор связанной реализации](symbols-0644.md#sym-643826)

<a id="sym-643814"></a>

## gte::IsPlanarGraph::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 60 · prototype

```
int gte::IsPlanarGraph::operator ()(std::vector<std::array<Real,2>> const & positions,std::vector<std::array<int,2>> const & edges)
```

[Разбор связанной реализации](symbols-0644.md#sym-643827)

<a id="sym-643815"></a>

## gte::IsPlanarGraph::OrderedEdge::OrderedEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 67 · prototype

```
gte::IsPlanarGraph::OrderedEdge::OrderedEdge(int v0=-1,int v1=-1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643837)

<a id="sym-643816"></a>

## gte::IsPlanarGraph::OrderedEdge::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 68 · prototype

```
bool gte::IsPlanarGraph::OrderedEdge::operator <(OrderedEdge const & edge) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643838)

<a id="sym-643817"></a>

## gte::IsPlanarGraph::GetDuplicatedPositions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 72 · prototype

```
std::vector<std::vector<int>> const & gte::IsPlanarGraph::GetDuplicatedPositions() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643828)

<a id="sym-643818"></a>

## gte::IsPlanarGraph::GetDuplicatedEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 73 · prototype

```
std::vector<std::vector<int>> const & gte::IsPlanarGraph::GetDuplicatedEdges() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643829)

<a id="sym-643819"></a>

## gte::IsPlanarGraph::GetDegenerateEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 74 · prototype

```
std::vector<int> const & gte::IsPlanarGraph::GetDegenerateEdges() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643830)

<a id="sym-643820"></a>

## gte::IsPlanarGraph::GetEdgesWithInvalidVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 75 · prototype

```
std::vector<int> const & gte::IsPlanarGraph::GetEdgesWithInvalidVertices() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643831)

<a id="sym-643821"></a>

## gte::IsPlanarGraph::GetInvalidIntersections

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 76 · prototype

```
std::vector<OrderedEdge> const & gte::IsPlanarGraph::GetInvalidIntersections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-643822"></a>

## gte::IsPlanarGraph::Endpoint::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 87 · prototype

```
bool gte::IsPlanarGraph::Endpoint::operator <(Endpoint const & endpoint) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643836)

Комментарий исходника

```
Comparison operator for sorting.
```

<a id="sym-643823"></a>

## gte::IsPlanarGraph::IsValidTopology

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 90 · prototype

```
int gte::IsPlanarGraph::IsValidTopology(std::vector<std::array<Real,2>> const & positions,std::vector<std::array<int,2>> const & edges)
```

[Разбор связанной реализации](symbols-0644.md#sym-643833)

<a id="sym-643824"></a>

## gte::IsPlanarGraph::ComputeOverlappingRectangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 93 · prototype

```
void gte::IsPlanarGraph::ComputeOverlappingRectangles(std::vector<std::array<Real,2>> const & positions,std::vector<std::array<int,2>> const & edges,std::set<OrderedEdge> & overlappingRectangles) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643834)

<a id="sym-643825"></a>

## gte::IsPlanarGraph::InvalidSegmentIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 97 · prototype

```
bool gte::IsPlanarGraph::InvalidSegmentIntersection(std::array<Real,2> const & p0,std::array<Real,2> const & p1,std::array<Real,2> const & q0,std::array<Real,2> const & q1) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643835)

<a id="sym-643826"></a>

## gte::IsPlanarGraph::IsPlanarGraph

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 111 · function

```
gte::IsPlanarGraph::IsPlanarGraph()
```

AST · строки 111–116

```
112 Инициализирует — : mZero(0), mOne(1)
115 Пустое тело функции.
```

<a id="sym-643827"></a>

## gte::IsPlanarGraph::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 119 · function

```
int gte::IsPlanarGraph::operator ()(std::vector<std::array<Real,2>> const & positions,std::vector<std::array<int,2>> const & edges)
```

AST · строки 119–160

```
123 Вызывает mDuplicatedPositions.clear()
124 Вызывает mDuplicatedEdges.clear()
125 Вызывает mDegenerateEdges.clear()
126 Вызывает mEdgesWithInvalidVertices.clear()
127 Вызывает mInvalidIntersections.clear()
129 Объявляет — int flags = IsValidTopology(positions, edges);
130 Если (flags == IPG_INVALID_INPUT_SIZES)
132   Возвращает flags
135 Объявляет — std::set<OrderedEdge> overlappingRectangles;
136 Вызывает ComputeOverlappingRectangles(positions, edges, overlappingRectangles)
137 Перебор — for (auto key : overlappingRectangles)
142   Объявляет — std::array<int, 2> e0 = edges[key.V[0]];
143   Объявляет — std::array<int, 2> e1 = edges[key.V[1]];
144   Объявляет — std::array<Real, 2> const& p0 = positions[e0[0]];
145   Объявляет — std::array<Real, 2> const& p1 = positions[e0[1]];
146   Объявляет — std::array<Real, 2> const& q0 = positions[e1[0]];
147   Объявляет — std::array<Real, 2> const& q1 = positions[e1[1]];
148   Если (InvalidSegmentIntersection(p0, p1, q0, q1))
150     Вызывает mInvalidIntersections.push_back(key)
154 Если (mInvalidIntersections.size() > 0)
156   Обновляет flags операцией |= с IPG_INVALID_INTERSECTIONS
159 Возвращает flags
```

<a id="sym-643828"></a>

## gte::IsPlanarGraph::GetDuplicatedPositions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 164 · function

```
std::vector<std::vector<int>> const & gte::IsPlanarGraph::GetDuplicatedPositions() const
```

AST · строки 164–167

```
166 Возвращает mDuplicatedPositions
```

<a id="sym-643829"></a>

## gte::IsPlanarGraph::GetDuplicatedEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 171 · function

```
std::vector<std::vector<int>> const & gte::IsPlanarGraph::GetDuplicatedEdges() const
```

AST · строки 171–174

```
173 Возвращает mDuplicatedEdges
```

<a id="sym-643830"></a>

## gte::IsPlanarGraph::GetDegenerateEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 178 · function

```
std::vector<int> const & gte::IsPlanarGraph::GetDegenerateEdges() const
```

AST · строки 178–181

```
180 Возвращает mDegenerateEdges
```

<a id="sym-643831"></a>

## gte::IsPlanarGraph::GetEdgesWithInvalidVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 185 · function

```
std::vector<int> const & gte::IsPlanarGraph::GetEdgesWithInvalidVertices() const
```

AST · строки 185–188

```
187 Возвращает mEdgesWithInvalidVertices
```

<a id="sym-643832"></a>

## gte::IsPlanarGraph::GetInvalidIntersections

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 192 · function

```
std::vector<typename IsPlanarGraph<Real>::OrderedEdge> const & gte::IsPlanarGraph::GetInvalidIntersections() const
```

AST · строки 192–195

```
194 Возвращает mInvalidIntersections
```

<a id="sym-643833"></a>

## gte::IsPlanarGraph::IsValidTopology

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 198 · function

```
int gte::IsPlanarGraph::IsValidTopology(std::vector<std::array<Real,2>> const & positions,std::vector<std::array<int,2>> const & edges)
```

AST · строки 198–296

```
201 Объявляет — int const numPositions = static_cast<int>(positions.size());
202 Объявляет — int const numEdges = static_cast<int>(edges.size());
203 Если (numPositions < 2 || numEdges == 0)
206   Возвращает IPG_INVALID_INPUT_SIZES
210 Объявляет — int flags = IPG_IS_PLANAR_GRAPH;
211 Объявляет — std::map<std::array<Real, 2>, std::vector<int>> uniquePositions;
212 Цикл — for (int i = 0; i < numPositions; ++i)
214   Объявляет — std::array<Real, 2> p = positions[i];
215   Объявляет — auto iter = uniquePositions.find(p);
216   Если (iter == uniquePositions.end())
218     Объявляет — std::vector<int> indices;
219     Вызывает indices.push_back(i)
220     Вызывает uniquePositions.insert(std::make_pair(p, indices))
222   Иначе
224     Вызывает iter->second.push_back(i)
227 Если (uniquePositions.size() < positions.size())
230   Перебор — for (auto const& element : uniquePositions)
232     Если (element.second.size() > 1)
234       Вызывает mDuplicatedPositions.push_back(element.second)
237   Обновляет flags операцией |= с IPG_DUPLICATED_POSITIONS
241 Объявляет — std::map<OrderedEdge, std::vector<int>> uniqueEdges;
242 Цикл — for (int i = 0; i < numEdges; ++i)
244   Объявляет — OrderedEdge key(edges[i][0], edges[i][1]);
245   Объявляет — auto iter = uniqueEdges.find(key);
246   Если (iter == uniqueEdges.end())
248     Объявляет — std::vector<int> indices;
249     Вызывает indices.push_back(i)
250     Вызывает uniqueEdges.insert(std::make_pair(key, indices))
252   Иначе
254     Вызывает iter->second.push_back(i)
257 Если (uniqueEdges.size() < edges.size())
262   Перебор — for (auto const& element : uniqueEdges)
264     Если (element.second.size() > 1)
266       Вызывает mDuplicatedEdges.push_back(element.second)
269   Обновляет flags операцией |= с IPG_DUPLICATED_EDGES
276 Цикл — for (int i = 0; i < numEdges; ++i)
278   Объявляет — std::array<int, 2> e = edges[i];
279   Если (e[0] == e[1])
283     Вызывает mDegenerateEdges.push_back(i)
284     Обновляет flags операцией |= с IPG_DEGENERATE_EDGES
287   Если (e[0] < 0 || e[0] >= numPositions || e[1] < 0 || e[1] >= numPositions)
290     Вызывает mEdgesWithInvalidVertices.push_back(i)
291     Обновляет flags операцией |= с IPG_EDGES_WITH_INVALID_VERTICES
295 Возвращает flags
```

<a id="sym-643834"></a>

## gte::IsPlanarGraph::ComputeOverlappingRectangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 299 · function

```
void gte::IsPlanarGraph::ComputeOverlappingRectangles(std::vector<std::array<Real,2>> const & positions,std::vector<std::array<int,2>> const & edges,std::set<OrderedEdge> & overlappingRectangles) const
```

AST · строки 299–393

```
303 Объявляет — int const numEdges = static_cast<int>(edges.size());
304 Объявляет — std::vector<std::array<Real, 2>> emin(numEdges);
305 Объявляет — std::vector<std::array<Real, 2>> emax(numEdges);
306 Цикл — for (int i = 0; i < numEdges; ++i)
308   Объявляет — std::array<int, 2> e = edges[i];
309   Объявляет — std::array<Real, 2> const& p0 = positions[e[0]];
310   Объявляет — std::array<Real, 2> const& p1 = positions[e[1]];
312   Цикл — for (int j = 0; j < 2; ++j)
314     Если (p0[j] < p1[j])
316       Записывает в emin[i][j] значение p0[j]
317       Записывает в emax[i][j] значение p1[j]
319     Иначе
321       Записывает в emin[i][j] значение p1[j]
322       Записывает в emax[i][j] значение p0[j]
328 Объявляет — int const numEndpoints = 2 * numEdges;
329 Объявляет — std::vector<Endpoint> xEndpoints(numEndpoints);
330 Объявляет — std::vector<Endpoint> yEndpoints(numEndpoints);
331 Цикл — for (int i = 0, j = 0; i < numEdges; ++i)
333   Записывает в xEndpoints[j].type значение 0
334   Записывает в xEndpoints[j].value значение emin[i][0]
335   Записывает в xEndpoints[j].index значение i
336   Записывает в yEndpoints[j].type значение 0
337   Записывает в yEndpoints[j].value значение emin[i][1]
338   Записывает в yEndpoints[j].index значение i
339   Операция — ++j
341   Записывает в xEndpoints[j].type значение 1
342   Записывает в xEndpoints[j].value значение emax[i][0]
343   Записывает в xEndpoints[j].index значение i
344   Записывает в yEndpoints[j].type значение 1
345   Записывает в yEndpoints[j].value значение emax[i][1]
346   Записывает в yEndpoints[j].index значение i
347   Операция — ++j
351 Вызывает std::sort(xEndpoints.begin(), xEndpoints.end())
352 Вызывает std::sort(yEndpoints.begin(), yEndpoints.end())
356 Объявляет — std::set<int> active;
357 Цикл — for (int i = 0; i < numEndpoints; ++i)
359   Объявляет — Endpoint const& endpoint = xEndpoints[i];
360   Объявляет — int index = endpoint.index;
361   Если (endpoint.type == 0)
366     Перебор — for (auto activeIndex : active)
370       Объявляет — std::array<Real, 2> const& r0min = emin[activeIndex];
371       Объявляет — std::array<Real, 2> const& r0max = emax[activeIndex];
372       Объявляет — std::array<Real, 2> const& r1min = emin[index];
373       Объявляет — std::array<Real, 2> const& r1max = emax[index];
374       Если (r0max[1] >= r1min[1] && r0min[1] <= r1max[1])
376         Если (activeIndex < index)
378           Вызывает overlappingRectangles.insert(OrderedEdge(activeIndex, index))
380         Иначе
382           Вызывает overlappingRectangles.insert(OrderedEdge(index, activeIndex))
386     Вызывает active.insert(index)
388   Иначе
390     Вызывает active.erase(index)
```

<a id="sym-643835"></a>

## gte::IsPlanarGraph::InvalidSegmentIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 396 · function

```
bool gte::IsPlanarGraph::InvalidSegmentIntersection(std::array<Real,2> const & p0,std::array<Real,2> const & p1,std::array<Real,2> const & q0,std::array<Real,2> const & q1) const
```

AST · строки 396–486

```
411 Объявляет — std::array<Real, 2> p1mp0, q1mq0, q0mp0;
412 Цикл — for (int j = 0; j < 2; ++j)
414   Записывает в p1mp0[j] значение p1[j] - p0[j]
415   Записывает в q1mq0[j] значение q1[j] - q0[j]
416   Записывает в q0mp0[j] значение q0[j] - p0[j]
419 Объявляет — Real denom = p1mp0[0] * q1mq0[1] - p1mp0[1] * q1mq0[0];
420 Объявляет — Real numer0 = q0mp0[0] * q1mq0[1] - q0mp0[1] * q1mq0[0];
421 Объявляет — Real numer1 = q0mp0[0] * p1mp0[1] - q0mp0[1] * p1mp0[0];
423 Если (denom != mZero)
426   Если (denom > mZero)
428     Если (mZero <= numer0 && numer0 <= denom && mZero <= numer1 && numer1 <= denom)
431       Возвращает (numer0 != mZero && numer0 != denom) || (numer1 != mZero && numer1 != denom)
433     Иначе
435       Возвращает false
438   Иначе
440     Если (mZero >= numer0 && numer0 >= denom && mZero >= numer1 && numer1 >= denom)
443       Возвращает (numer0 != mZero && numer0 != denom) || (numer1 != mZero && numer1 != denom)
445     Иначе
447       Возвращает false
451 Иначе
454   Если (numer0 != mZero || numer1 != mZero)
457     Возвращает false
459   Иначе
464     Объявляет — std::array<Real, 2> q1mp0;
465     Цикл — for (int j = 0; j < 2; ++j)
467       Записывает в q1mp0[j] значение q1[j] - p0[j]
469     Объявляет — Real sqrLenP1mP0 = p1mp0[0] * p1mp0[0] + p1mp0[1] * p1mp0[1];
470     Объявляет — Real value0 = q0mp0[0] * p1mp0[0] + q0mp0[1] * p1mp0[1];
471     Объявляет — Real value1 = q1mp0[0] * p1mp0[0] + q1mp0[1] * p1mp0[1];
472     Если ((value0 >= sqrLenP1mP0 && value1 >= sqrLenP1mP0) || (value0 <= mZero && value1 <= mZero))
477       Возвращает false
479     Иначе
482       Возвращает true
```

<a id="sym-643836"></a>

## gte::IsPlanarGraph::Endpoint::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 489 · function

```
bool gte::IsPlanarGraph::Endpoint::operator <(Endpoint const & endpoint) const
```

Границы Ctags · строки 489–500

```
491 Если (value < endpoint.value)
493   Возвращает true
495 Если (value > endpoint.value)
497   Возвращает false
499 Возвращает type < endpoint.type
```

<a id="sym-643837"></a>

## gte::IsPlanarGraph::OrderedEdge::OrderedEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 503 · function

```
gte::IsPlanarGraph::OrderedEdge::OrderedEdge(int v0,int v1)
```

Границы Ctags · строки 503–517

```
505 Если (v0 < v1)
508   Записывает в V[0] значение v0
509   Записывает в V[1] значение v1
511 Иначе
514   Записывает в V[0] значение v1
515   Записывает в V[1] значение v0
```

<a id="sym-643838"></a>

## gte::IsPlanarGraph::OrderedEdge::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIsPlanarGraph.h, строка 520 · function

```
bool gte::IsPlanarGraph::OrderedEdge::operator <(OrderedEdge const & edge) const
```

Результат определяет оператор < для левого операнда V и правого операнда edge.V.

Границы Ctags · строки 520–524

```
523 Возвращает V < edge.V
```

<a id="sym-643839"></a>

## gte::LCPSolverShared::LCPSolverShared

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 43 · prototype

```
gte::LCPSolverShared::LCPSolverShared(int n)
```

[Разбор связанной реализации](symbols-0644.md#sym-643855)

Комментарий исходника

```
Abstract base class construction.  A virtual destructor is not provided
because there are no required side effects when destroying objects from
the derived classes.  The member mMaxIterations is set by this call to
the default value of n*n.
```

<a id="sym-643840"></a>

## gte::LCPSolverShared::SetMaxIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 53 · prototype

```
void gte::LCPSolverShared::SetMaxIterations(int maxIterations)
```

[Разбор связанной реализации](symbols-0644.md#sym-643856)

Комментарий исходника

```
Theoretically, when there is a solution the algorithm must converge
in a finite number of iterations.  The number of iterations depends
on the problem at hand, but we need to guard against an infinite loop
by limiting the number.  The implementation uses a maximum number of
n*n (chosen arbitrarily).  You can set the number yourself, perhaps
when a call to Solve fails--increase the number of iterations and call
Solve again.
```

<a id="sym-643841"></a>

## gte::LCPSolverShared::GetMaxIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 54 · prototype

```
int gte::LCPSolverShared::GetMaxIterations() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643857)

<a id="sym-643842"></a>

## gte::LCPSolverShared::GetNumIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 57 · prototype

```
int gte::LCPSolverShared::GetNumIterations() const
```

[Разбор связанной реализации](symbols-0644.md#sym-643858)

Комментарий исходника

```
Access the actual number of iterations used in a call to Solve.
```

<a id="sym-643843"></a>

## gte::LCPSolverShared::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 97 · prototype

```
bool gte::LCPSolverShared::Solve(Real const * q,Real const * M,Real * w,Real * z,Result * result)
```

[Разбор связанной реализации](symbols-0644.md#sym-643859)

Комментарий исходника

```
The derived classes ensure that the pointers point to the correct
of elements for each array.  The matrix M must be stored in row-major
order.
```

<a id="sym-643844"></a>

## gte::LCPSolverShared::Augmented

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 100 · prototype

```
Real const & gte::LCPSolverShared::Augmented(int row,int col) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643860)

Комментарий исходника

```
Access mAugmented as a 2-dimensional array.
```

<a id="sym-643845"></a>

## gte::LCPSolverShared::Augmented

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 101 · prototype

```
Real & gte::LCPSolverShared::Augmented(int row,int col)
```

[Разбор связанной реализации](symbols-0644.md#sym-643861)

<a id="sym-643846"></a>

## gte::LCPSolverShared::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 105 · prototype

```
void gte::LCPSolverShared::MakeZero(Real * poly)
```

[Разбор связанной реализации](symbols-0644.md#sym-643862)

Комментарий исходника

```
Support for polynomials with n+1 coefficients and degree no larger
than n.
```

<a id="sym-643847"></a>

## gte::LCPSolverShared::Copy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 106 · prototype

```
void gte::LCPSolverShared::Copy(Real const * poly0,Real * poly1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643863)

<a id="sym-643848"></a>

## gte::LCPSolverShared::LessThan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 107 · prototype

```
bool gte::LCPSolverShared::LessThan(Real const * poly0,Real const * poly1)
```

[Разбор связанной реализации](symbols-0644.md#sym-643864)

<a id="sym-643849"></a>

## gte::LCPSolverShared::LessThanZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 108 · prototype

```
bool gte::LCPSolverShared::LessThanZero(Real const * poly)
```

[Разбор связанной реализации](symbols-0644.md#sym-643865)

<a id="sym-643850"></a>

## gte::LCPSolverShared::Multiply

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 109 · prototype

```
void gte::LCPSolverShared::Multiply(Real const * poly,Real scalar,Real * product)
```

[Разбор связанной реализации](symbols-0644.md#sym-643866)

<a id="sym-643851"></a>

## gte::LCPSolver::LCPSolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 138 · prototype

```
gte::LCPSolver::LCPSolver()
```

[Разбор связанной реализации](symbols-0644.md#sym-643867)

Комментарий исходника

```
Construction.  The member mMaxIterations is set by this call to the
default value of n*n.
```

<a id="sym-643852"></a>

## gte::LCPSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 142 · prototype

```
bool gte::LCPSolver::Solve(std::array<Real,n> const & q,std::array<std::array<Real,n>,n> const & M,std::array<Real,n> & w,std::array<Real,n> & z,typename LCPSolverShared<Real>::Result * result=nullptr)
```

[Разбор связанной реализации](symbols-0644.md#sym-643868)

Комментарий исходника

```
If you want to know specifically why 'true' or 'false' was returned,
pass the address of a Result variable as the last parameter.
```

<a id="sym-643853"></a>

## gte::LCPSolver::LCPSolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 163 · prototype

```
gte::LCPSolver::LCPSolver(int n)
```

[Разбор связанной реализации](symbols-0644.md#sym-643869)

Комментарий исходника

```
Construction.  The member mMaxIterations is set by this call to the
default value of n*n.
```

<a id="sym-643854"></a>

## gte::LCPSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 169 · prototype

```
bool gte::LCPSolver::Solve(std::vector<Real> const & q,std::vector<Real> const & M,std::vector<Real> & w,std::vector<Real> & z,typename LCPSolverShared<Real>::Result * result=nullptr)
```

[Разбор связанной реализации](symbols-0644.md#sym-643870)

Комментарий исходника

```
The input q must have n elements and the input M must be an n-by-n
matrix stored in row-major order.  The outputs w and z have n elements.
If you want to know specifically why 'true' or 'false' was returned,
pass the address of a Result variable as the last parameter.
```

<a id="sym-643855"></a>

## gte::LCPSolverShared::LCPSolverShared

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 185 · function

```
gte::LCPSolverShared::LCPSolverShared(int n)
```

AST · строки 185–207

```
186 Инициализирует — : mNumIterations(0), mVarBasic(nullptr), mVarNonbasic(nullptr), mNumCols(0), mAugmented(nullptr), mQMin(nullptr), mMinRatio(nullptr), mRatio(nullptr), mPoly(nullptr)
197 Если (n > 0)
199   Записывает в mDimension значение n
200   Записывает в mMaxIterations значение n * n
202 Иначе
204   Записывает в mDimension значение 0
205   Записывает в mMaxIterations значение 0
```

<a id="sym-643856"></a>

## gte::LCPSolverShared::SetMaxIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 210 · function

```
void gte::LCPSolverShared::SetMaxIterations(int maxIterations)
```

AST · строки 210–213

```
212 Записывает в mMaxIterations значение (maxIterations > 0 ? maxIterations : mDimension * mDimension)
```

<a id="sym-643857"></a>

## gte::LCPSolverShared::GetMaxIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 216 · function

```
int gte::LCPSolverShared::GetMaxIterations() const
```

AST · строки 216–219

```
218 Возвращает mMaxIterations
```

<a id="sym-643858"></a>

## gte::LCPSolverShared::GetNumIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 222 · function

```
int gte::LCPSolverShared::GetNumIterations() const
```

AST · строки 222–225

```
224 Возвращает mNumIterations
```

<a id="sym-643859"></a>

## gte::LCPSolverShared::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 228 · function

```
bool gte::LCPSolverShared::Solve(Real const * q,Real const * M,Real * w,Real * z,Result * result)
```

AST · строки 228–455

```
234 Цикл — for (int r = 0; r < mDimension; ++r)
236   Записывает в mPoly[r] значение &Augmented(r, mDimension + 1)
237   Вызывает MakeZero(mPoly[r])
238   Записывает в mPoly[r][0] значение q[r]
239   Записывает в mPoly[r][r + 1] значение (Real)1
243 Вызывает Copy(mPoly[0], mQMin)
244 Объявляет — int basic = 0;
245 Цикл — for (int r = 1; r < mDimension; ++r)
247   Если (LessThan(mPoly[r], mQMin))
249     Вызывает Copy(mPoly[r], mQMin)
250     Записывает в basic значение r
254 Если (!LessThanZero(mQMin))
256   Цикл — for (int r = 0; r < mDimension; ++r)
258     Записывает в w[r] значение q[r]
259     Записывает в z[r] значение (Real)0
262   Если (result)
264     Записывает в *result значение HAS_TRIVIAL_SOLUTION
266   Возвращает true
270 Цикл — for (int r = 0; r < mDimension; ++r)
272   Цикл — for (int c = 0; c < mDimension; ++c)
274     Записывает в Augmented(r, c) значение M[c + mDimension * r]
276   Записывает в Augmented(r, mDimension) значение (Real)1
281 Цикл — for (int i = 0; i <= mDimension; ++i)
283   Записывает в mVarBasic[i].name значение 'w'
284   Записывает в mVarBasic[i].index значение i
285   Записывает в mVarBasic[i].complementary значение i
286   Записывает в mVarBasic[i].tuple значение w
287   Записывает в mVarNonbasic[i].name значение 'z'
288   Записывает в mVarNonbasic[i].index значение i
289   Записывает в mVarNonbasic[i].complementary значение i
290   Записывает в mVarNonbasic[i].tuple значение z
297 Объявляет — int driving = mDimension;
298 Цикл — for (int r = 0; r < mDimension; ++r)
300   Если (r != basic)
302     Цикл — for (int c = 0; c < mNumCols; ++c)
304       Если (c != mDimension)
306         Обновляет Augmented(r, c) операцией -= с Augmented(basic, c)
312 Цикл — for (int c = 0; c < mNumCols; ++c)
314   Если (c != mDimension)
316     Записывает в Augmented(basic, c) значение -Augmented(basic, c)
320 Записывает в mNumIterations значение 0
321 Цикл — for (int i = 0; i < mMaxIterations; ++i, ++mNumIterations)
326   Объявляет — int nextDriving = mVarBasic[basic].complementary;
327   Записывает в mVarNonbasic[nextDriving].complementary значение driving
328   Вызывает std::swap(mVarBasic[basic], mVarNonbasic[driving])
329   Если (mVarNonbasic[driving].index == mDimension)
332     Цикл — for (int r = 0; r < mDimension; ++r)
334       Записывает в mVarBasic[r].tuple[mVarBasic[r].index] значение mPoly[r][0]
336     Цикл — for (int c = 0; c <= mDimension; ++c)
338       Объявляет — int index = mVarNonbasic[c].index;
339       Если (index < mDimension)
341         Записывает в mVarNonbasic[c].tuple[index] значение (Real)0
344     Если (result)
346       Записывает в *result значение HAS_NONTRIVIAL_SOLUTION
348     Возвращает true
353   Записывает в driving значение nextDriving
354   Записывает в basic значение -1
355   Цикл — for (int r = 0; r < mDimension; ++r)
357     Если (Augmented(r, driving) < (Real)0)
359       Объявляет — Real factor = (Real)-1 / Augmented(r, driving);
360       Вызывает Multiply(mPoly[r], factor, mRatio)
361       Если (basic == -1 || LessThan(mRatio, mMinRatio))
363         Вызывает Copy(mRatio, mMinRatio)
364         Записывает в basic значение r
369   Если (basic == -1)
374     Цикл — for (int r = 0; r < mDimension; ++r)
376       Записывает в w[r] значение (Real)0
377       Записывает в z[r] значение (Real)0
380     Если (result)
382       Записывает в *result значение NO_SOLUTION
384     Возвращает false
389   Объявляет — Real invDenom = (Real)1 / Augmented(basic, driving);
390   Цикл — for (int r = 0; r < mDimension; ++r)
392     Если (r != basic && Augmented(r, driving) != (Real)0)
394       Объявляет — Real multiplier = Augmented(r, driving) * invDenom;
395       Цикл — for (int c = 0; c < mNumCols; ++c)
397         Если (c != driving)
399           Обновляет Augmented(r, c) операцией -= с Augmented(basic, c) * multiplier
401         Иначе
403           Записывает в Augmented(r, driving) значение multiplier
409   Цикл — for (int c = 0; c < mNumCols; ++c)
411     Если (c != driving)
413       Записывает в Augmented(basic, c) значение -Augmented(basic, c) * invDenom
415     Иначе
417       Записывает в Augmented(basic, driving) значение invDenom
446 Ветка препроцессора — #if defined(GTE_REPORT_FAILED_TO_CONVERGE)
447   Вызывает LogInformation("The algorithm failed to converge.")
450 Если (result)
452   Записывает в *result значение FAILED_TO_CONVERGE
454 Возвращает false
```

<a id="sym-643860"></a>

## gte::LCPSolverShared::Augmented

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 458 · function

```
Real const & gte::LCPSolverShared::Augmented(int row,int col) const
```

Границы Ctags · строки 458–461

```
460 Возвращает mAugmented[col + mNumCols * row]
```

<a id="sym-643861"></a>

## gte::LCPSolverShared::Augmented

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 464 · function

```
Real & gte::LCPSolverShared::Augmented(int row,int col)
```

Границы Ctags · строки 464–467

```
466 Возвращает mAugmented[col + mNumCols * row]
```

<a id="sym-643862"></a>

## gte::LCPSolverShared::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 471 · function

```
void gte::LCPSolverShared::MakeZero(Real * poly)
```

AST · строки 471–477

```
473 Цикл — for (int i = 0; i <= mDimension; ++i)
475   Записывает в poly[i] значение (Real)0
```

<a id="sym-643863"></a>

## gte::LCPSolverShared::Copy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 480 · function

```
void gte::LCPSolverShared::Copy(Real const * poly0,Real * poly1)
```

AST · строки 480–486

```
482 Цикл — for (int i = 0; i <= mDimension; ++i)
484   Записывает в poly1[i] значение poly0[i]
```

<a id="sym-643864"></a>

## gte::LCPSolverShared::LessThan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 489 · function

```
bool gte::LCPSolverShared::LessThan(Real const * poly0,Real const * poly1)
```

AST · строки 489–505

```
491 Цикл — for (int i = 0; i <= mDimension; ++i)
493   Если (poly0[i] < poly1[i])
495     Возвращает true
498   Если (poly0[i] > poly1[i])
500     Возвращает false
504 Возвращает false
```

<a id="sym-643865"></a>

## gte::LCPSolverShared::LessThanZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 508 · function

```
bool gte::LCPSolverShared::LessThanZero(Real const * poly)
```

AST · строки 508–524

```
510 Цикл — for (int i = 0; i <= mDimension; ++i)
512   Если (poly[i] < (Real)0)
514     Возвращает true
517   Если (poly[i] > (Real)0)
519     Возвращает false
523 Возвращает false
```

<a id="sym-643866"></a>

## gte::LCPSolverShared::Multiply

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 527 · function

```
void gte::LCPSolverShared::Multiply(Real const * poly,Real scalar,Real * product)
```

AST · строки 527–533

```
529 Цикл — for (int i = 0; i <= mDimension; ++i)
531   Записывает в product[i] значение poly[i] * scalar
```

<a id="sym-643867"></a>

## gte::LCPSolver::LCPSolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 537 · function

```
gte::LCPSolver::LCPSolver()
```

AST · строки 537–549

```
538 Инициализирует — : LCPSolverShared<Real>(n)
541 Записывает в this->mVarBasic значение mArrayVarBasic.data()
542 Записывает в this->mVarNonbasic значение mArrayVarNonbasic.data()
543 Записывает в this->mNumCols значение 2 * (n + 1)
544 Записывает в this->mAugmented значение mArrayAugmented.data()
545 Записывает в this->mQMin значение mArrayQMin.data()
546 Записывает в this->mMinRatio значение mArrayMinRatio.data()
547 Записывает в this->mRatio значение mArrayRatio.data()
548 Записывает в this->mPoly значение mArrayPoly.data()
```

<a id="sym-643868"></a>

## gte::LCPSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 552 · function

```
bool gte::LCPSolver::Solve(std::array<Real,n> const & q,std::array<std::array<Real,n>,n> const & M,std::array<Real,n> & w,std::array<Real,n> & z,typename LCPSolverShared<Real>::Result * result)
```

AST · строки 552–558

```
557 Возвращает LCPSolverShared<Real>::Solve(q.data(), M.front().data(), w.data(), z.data(), result)
```

<a id="sym-643869"></a>

## gte::LCPSolver::LCPSolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 562 · function

```
gte::LCPSolver::LCPSolver(int n)
```

AST · строки 562–585

```
563 Инициализирует — : LCPSolverShared<Real>(n)
566 Если (n > 0)
568   Вызывает mVectorVarBasic.resize(n + 1)
569   Вызывает mVectorVarNonbasic.resize(n + 1)
570   Вызывает mVectorAugmented.resize(2 * (n + 1) * n)
571   Вызывает mVectorQMin.resize(n + 1)
572   Вызывает mVectorMinRatio.resize(n + 1)
573   Вызывает mVectorRatio.resize(n + 1)
574   Вызывает mVectorPoly.resize(n)
576   Записывает в this->mVarBasic значение mVectorVarBasic.data()
577   Записывает в this->mVarNonbasic значение mVectorVarNonbasic.data()
578   Записывает в this->mNumCols значение 2 * (n + 1)
579   Записывает в this->mAugmented значение mVectorAugmented.data()
580   Записывает в this->mQMin значение mVectorQMin.data()
581   Записывает в this->mMinRatio значение mVectorMinRatio.data()
582   Записывает в this->mRatio значение mVectorRatio.data()
583   Записывает в this->mPoly значение mVectorPoly.data()
```

<a id="sym-643870"></a>

## gte::LCPSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLCPSolver.h, строка 588 · function

```
bool gte::LCPSolver::Solve(std::vector<Real> const & q,std::vector<Real> const & M,std::vector<Real> & w,std::vector<Real> & z,typename LCPSolverShared<Real>::Result * result)
```

AST · строки 588–614

```
593 Если (this->mDimension > static_cast<int>(q.size()) || this->mDimension * this->mDimension > static_cast<int>(M.size()))
596   Если (result)
598     Записывает в *result значение this->INVALID_INPUT
600   Возвращает false
603 Если (this->mDimension > static_cast<int>(w.size()))
605   Вызывает w.resize(this->mDimension)
608 Если (this->mDimension > static_cast<int>(z.size()))
610   Вызывает z.resize(this->mDimension)
613 Возвращает LCPSolverShared<Real>::Solve(q.data(), M.data(), w.data(), z.data(), result)
```

<a id="sym-643871"></a>

## gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 49 · function

```
gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer(int numPDimensions,int numFDimensions,FFunction const & inFFunction,JFunction const & inJFunction)
```

AST · строки 49–64

```
51 Инициализирует — : mNumPDimensions(numPDimensions), mNumFDimensions(numFDimensions), mFFunction(inFFunction), mJFunction(inJFunction), mF(mNumFDimensions), mJ(mNumFDimensions, mNumPDimensions), mJTJ(mNumPDimensions, mNumPDimensions), mNegJTF(mNumPDimensions), mDecomposer(mNumPDimensions), mUseJFunction(true)
63 Вызывает LogAssert(mNumPDimensions > 0 && mNumFDimensions > 0, "Invalid dimensions.")
```

<a id="sym-643872"></a>

## gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 67 · function

```
gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer(int numPDimensions,int numFDimensions,FFunction const & inFFunction,JPlusFunction const & inJPlusFunction)
```

AST · строки 67–82

```
69 Инициализирует — : mNumPDimensions(numPDimensions), mNumFDimensions(numFDimensions), mFFunction(inFFunction), mJPlusFunction(inJPlusFunction), mF(mNumFDimensions), mJ(mNumFDimensions, mNumPDimensions), mJTJ(mNumPDimensions, mNumPDimensions), mNegJTF(mNumPDimensions), mDecomposer(mNumPDimensions), mUseJFunction(false)
81 Вызывает LogAssert(mNumPDimensions > 0 && mNumFDimensions > 0, "Invalid dimensions.")
```

<a id="sym-643873"></a>

## gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 85 · prototype

```
gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer(LevenbergMarquardtMinimizer const &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643874"></a>

## gte::LevenbergMarquardtMinimizer::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 86 · prototype

```
LevenbergMarquardtMinimizer & gte::LevenbergMarquardtMinimizer::operator =(LevenbergMarquardtMinimizer const &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643875"></a>

## gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 87 · prototype

```
gte::LevenbergMarquardtMinimizer::LevenbergMarquardtMinimizer(LevenbergMarquardtMinimizer &&)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-643876"></a>

## gte::LevenbergMarquardtMinimizer::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 88 · prototype

```
LevenbergMarquardtMinimizer & gte::LevenbergMarquardtMinimizer::operator =(LevenbergMarquardtMinimizer &&)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-643877"></a>

## gte::LevenbergMarquardtMinimizer::GetNumPDimensions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 90 · function

```
int gte::LevenbergMarquardtMinimizer::GetNumPDimensions() const
```

AST · строки 90–90

```
90 Возвращает mNumPDimensions
```

<a id="sym-643878"></a>

## gte::LevenbergMarquardtMinimizer::GetNumFDimensions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 91 · function

```
int gte::LevenbergMarquardtMinimizer::GetNumFDimensions() const
```

AST · строки 91–91

```
91 Возвращает mNumFDimensions
```

<a id="sym-643879"></a>

## gte::LevenbergMarquardtMinimizer::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 110 · function

```
Result gte::LevenbergMarquardtMinimizer::operator ()(DVector const & p0,size_t maxIterations,Real updateLengthTolerance,Real errorDifferenceTolerance,Real lambdaFactor,Real lambdaAdjust,size_t maxAdjustments)
```

AST · строки 110–200

```
114 Объявляет — Result result;
115 Записывает в result.minLocation значение p0
116 Записывает в result.minError значение std::numeric_limits<Real>::max()
117 Записывает в result.minErrorDifference значение std::numeric_limits<Real>::max()
118 Записывает в result.minUpdateLength значение (Real)0
119 Записывает в result.numIterations значение 0
120 Записывает в result.numAdjustments значение 0
121 Записывает в result.converged значение false
125 Если (lambdaFactor <= (Real)0 || lambdaAdjust <= (Real)0)
127   Записывает в maxAdjustments значение 1
128   Записывает в lambdaFactor значение (Real)0
129   Записывает в lambdaAdjust значение (Real)1
133 Записывает в updateLengthTolerance значение std::max(updateLengthTolerance, (Real)0)
134 Записывает в errorDifferenceTolerance значение std::max(errorDifferenceTolerance, (Real)0)
137 Вызывает mFFunction(p0, mF)
138 Записывает в result.minError значение Dot(mF, mF)
141 Объявляет — auto pCurrent = p0;
142 Цикл — for (result.numIterations = 1; result.numIterations <= maxIterations; ++result.numIterations)
144   Объявляет — std::pair<bool, bool> status;
145   Объявляет — DVector pNext;
146   Цикл — for (result.numAdjustments = 0; result.numAdjustments < maxAdjustments; ++result.numAdjustments)
148     Записывает в status значение DoIteration(pCurrent, lambdaFactor, updateLengthTolerance, errorDifferenceTolerance, pNext, result)
150     Если (status.first)
156       Возвращает result
159     Если (status.second)
163       Выходит из ближайшего цикла или switch — break;
166     Обновляет lambdaFactor операцией *= с lambdaAdjust
169   Если (result.numAdjustments < maxAdjustments)
175     Обновляет lambdaFactor операцией /= с lambdaAdjust
177   Иначе
184     Записывает в status значение DoIteration(pCurrent, lambdaFactor, updateLengthTolerance, errorDifferenceTolerance, pNext, result)
186     Если (status.first)
192       Возвращает result
196   Записывает в pCurrent значение pNext
199 Возвращает result
```

<a id="sym-643880"></a>

## gte::LevenbergMarquardtMinimizer::ComputeLinearSystemInputs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 203 · function

```
void gte::LevenbergMarquardtMinimizer::ComputeLinearSystemInputs(DVector const & pCurrent,Real lambda)
```

AST · строки 203–227

```
205 Если (mUseJFunction)
207   Вызывает mJFunction(pCurrent, mJ)
208   Записывает в mJTJ значение MultiplyATB(mJ, mJ)
209   Записывает в mNegJTF значение -(mF * mJ)
211 Иначе
213   Вызывает mJPlusFunction(pCurrent, mJTJ, mNegJTF)
216 Объявляет — Real diagonalSum(0);
217 Цикл — for (int i = 0; i < mNumPDimensions; ++i)
219   Обновляет diagonalSum операцией += с mJTJ(i, i)
222 Объявляет — Real diagonalAdjust = lambda * diagonalSum / static_cast<Real>(mNumPDimensions);
223 Цикл — for (int i = 0; i < mNumPDimensions; ++i)
225   Обновляет mJTJ(i, i) операцией += с diagonalAdjust
```

<a id="sym-643881"></a>

## gte::LevenbergMarquardtMinimizer::DoIteration

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLevenbergMarquardtMinimizer.h, строка 235 · function

```
std::pair<bool,bool> gte::LevenbergMarquardtMinimizer::DoIteration(DVector const & pCurrent,Real lambdaFactor,Real updateLengthTolerance,Real errorDifferenceTolerance,DVector & pNext,Result & result)
```

AST · строки 235–275

```
239 Вызывает ComputeLinearSystemInputs(pCurrent, lambdaFactor)
240 Если (!mDecomposer.Factor(mJTJ))
246   Возвращает std::make_pair(true, false)
248 Вызывает mDecomposer.SolveLower(mJTJ, mNegJTF)
249 Вызывает mDecomposer.SolveUpper(mJTJ, mNegJTF)
251 Записывает в pNext значение pCurrent + mNegJTF
252 Вызывает mFFunction(pNext, mF)
253 Объявляет — Real error = Dot(mF, mF);
254 Если (error < result.minError)
256   Записывает в result.minErrorDifference значение result.minError - error
257   Записывает в result.minUpdateLength значение Length(mNegJTF)
258   Записывает в result.minLocation значение pNext
259   Записывает в result.minError значение error
260   Если (result.minErrorDifference <= errorDifferenceTolerance || result.minUpdateLength <= updateLengthTolerance)
263     Записывает в result.converged значение true
264     Возвращает std::make_pair(true, true)
266   Иначе
268     Возвращает std::make_pair(false, true)
271 Иначе
273   Возвращает std::make_pair(false, false)
```

<a id="sym-643882"></a>

## gte::Line::Line

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 25 · prototype

```
gte::Line::Line()
```

[Разбор связанной реализации](symbols-0644.md#sym-643890)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the origin
to (0,...,0) and the line direction to (1,0,...,0).
```

<a id="sym-643883"></a>

## gte::Line::Line

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 26 · prototype

```
gte::Line::Line(Vector<N,Real> const & inOrigin,Vector<N,Real> const & inDirection)
```

[Разбор связанной реализации](symbols-0644.md#sym-643891)

<a id="sym-643884"></a>

## gte::Line::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 33 · prototype

```
bool gte::Line::operator ==(Line const & line) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643892)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-643885"></a>

## gte::Line::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 34 · prototype

```
bool gte::Line::operator !=(Line const & line) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643893)

<a id="sym-643886"></a>

## gte::Line::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 35 · prototype

```
bool gte::Line::operator <(Line const & line) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643894)

<a id="sym-643887"></a>

## gte::Line::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 36 · prototype

```
bool gte::Line::operator <=(Line const & line) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643895)

<a id="sym-643888"></a>

## gte::Line::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 37 · prototype

```
bool gte::Line::operator >(Line const & line) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643896)

<a id="sym-643889"></a>

## gte::Line::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 38 · prototype

```
bool gte::Line::operator >=(Line const & line) const
```

[Разбор связанной реализации](symbols-0644.md#sym-643897)

<a id="sym-643890"></a>

## gte::Line::Line

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 50 · function

```
gte::Line::Line()
```

AST · строки 50–54

```
52 Вызывает origin.MakeZero()
53 Вызывает direction.MakeUnit(0)
```

<a id="sym-643891"></a>

## gte::Line::Line

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 57 · function

```
gte::Line::Line(Vector<N,Real> const & inOrigin,Vector<N,Real> const & inDirection)
```

AST · строки 57–63

```
59 Инициализирует — : origin(inOrigin), direction(inDirection)
62 Пустое тело функции.
```

<a id="sym-643892"></a>

## gte::Line::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 66 · function

```
bool gte::Line::operator ==(Line const & line) const
```

AST · строки 66–69

```
68 Возвращает origin == line.origin && direction == line.direction
```

<a id="sym-643893"></a>

## gte::Line::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 72 · function

```
bool gte::Line::operator !=(Line const & line) const
```

AST · строки 72–75

```
74 Возвращает !operator==(line)
```

<a id="sym-643894"></a>

## gte::Line::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 78 · function

```
bool gte::Line::operator <(Line const & line) const
```

AST · строки 78–91

```
80 Если (origin < line.origin)
82   Возвращает true
85 Если (origin > line.origin)
87   Возвращает false
90 Возвращает direction < line.direction
```

<a id="sym-643895"></a>

## gte::Line::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 94 · function

```
bool gte::Line::operator <=(Line const & line) const
```

AST · строки 94–97

```
96 Возвращает operator<(line) || operator==(line)
```

<a id="sym-643896"></a>

## gte::Line::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 100 · function

```
bool gte::Line::operator >(Line const & line) const
```

AST · строки 100–103

```
102 Возвращает !operator<=(line)
```

<a id="sym-643897"></a>

## gte::Line::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLine.h, строка 106 · function

```
bool gte::Line::operator >=(Line const & line) const
```

AST · строки 106–109

```
108 Возвращает !operator<(line)
```

<a id="sym-643898"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 38 · prototype

```
bool gte::LinearSystem::Solve(Matrix2x2<Real> const & A,Vector2<Real> const & B,Vector2<Real> & X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643913)

Комментарий исходника

```
Solve 2x2, 3x3, and 4x4 systems by inverting the matrix directly.  This
avoids the overhead of Gaussian elimination in small dimensions.
```

<a id="sym-643899"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 41 · prototype

```
bool gte::LinearSystem::Solve(Matrix3x3<Real> const & A,Vector3<Real> const & B,Vector3<Real> & X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643914)

<a id="sym-643900"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 44 · prototype

```
bool gte::LinearSystem::Solve(Matrix4x4<Real> const & A,Vector4<Real> const & B,Vector4<Real> & X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643915)

<a id="sym-643901"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 48 · prototype

```
bool gte::LinearSystem::Solve(int N,Real const * A,Real const * B,Real * X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643916)

Комментарий исходника

```
Solve A*X = B, where B is Nx1 and the solution X is Nx1.
```

<a id="sym-643902"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 51 · prototype

```
bool gte::LinearSystem::Solve(int N,int M,Real const * A,Real const * B,Real * X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643917)

Комментарий исходника

```
Solve A*X = B, where B is NxM and the solution X is NxM.
```

<a id="sym-643903"></a>

## gte::LinearSystem::SolveTridiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 57 · prototype

```
bool gte::LinearSystem::SolveTridiagonal(int N,Real const * subdiagonal,Real const * diagonal,Real const * superdiagonal,Real const * B,Real * X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643918)

Комментарий исходника

```
Solve A*X = B, where A is tridiagonal.  The function expects the
subdiagonal, diagonal, and superdiagonal of A.  The diagonal input
must have N elements.  The subdiagonal and superdiagonal inputs must
have N-1 elements.
```

<a id="sym-643904"></a>

## gte::LinearSystem::SolveConstantTridiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 65 · prototype

```
bool gte::LinearSystem::SolveConstantTridiagonal(int N,Real subdiagonal,Real diagonal,Real superdiagonal,Real const * B,Real * X)
```

[Разбор связанной реализации](symbols-0644.md#sym-643919)

Комментарий исходника

```
Solve A*X = B, where A is tridiagonal.  The function expects the
subdiagonal, diagonal, and superdiagonal of A.  Moreover, the
subdiagonal elements are a constant, the diagonal elements are a
constant, and the superdiagonal elements are a constant.
```

<a id="sym-643905"></a>

## gte::LinearSystem::SolveSymmetricCG

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 72 · prototype

```
unsigned int gte::LinearSystem::SolveSymmetricCG(int N,Real const * A,Real const * B,Real * X,unsigned int maxIterations,Real tolerance)
```

[Разбор связанной реализации](symbols-0644.md#sym-643920)

Комментарий исходника

```
Solve A*X = B using the conjugate gradient method, where A is
symmetric.  You must specify the maximum number of iterations and a
tolerance for terminating the iterations.  Reasonable choices for
tolerance are 1e-06f for 'float' or 1e-08 for 'double'.
```

<a id="sym-643906"></a>

## gte::LinearSystem::SolveSymmetricCG

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 85 · prototype

```
unsigned int gte::LinearSystem::SolveSymmetricCG(int N,SparseMatrix const & A,Real const * B,Real * X,unsigned int maxIterations,Real tolerance)
```

[Разбор связанной реализации](symbols-0644.md#sym-643921)

<a id="sym-643907"></a>

## gte::LinearSystem::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 90 · prototype

```
Real gte::LinearSystem::Dot(int N,Real const * U,Real const * V)
```

[Разбор связанной реализации](symbols-0644.md#sym-643922)

Комментарий исходника

```
Support for the conjugate gradient method.
```

<a id="sym-643908"></a>

## gte::LinearSystem::Mul

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 91 · prototype

```
void gte::LinearSystem::Mul(int N,Real const * A,Real const * X,Real * P)
```

[Разбор связанной реализации](symbols-0644.md#sym-643923)

<a id="sym-643909"></a>

## gte::LinearSystem::Mul

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 92 · prototype

```
void gte::LinearSystem::Mul(int N,SparseMatrix const & A,Real const * X,Real * P)
```

[Разбор связанной реализации](symbols-0644.md#sym-643924)

<a id="sym-643910"></a>

## gte::LinearSystem::UpdateX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 93 · prototype

```
void gte::LinearSystem::UpdateX(int N,Real * X,Real alpha,Real const * P)
```

[Разбор связанной реализации](symbols-0644.md#sym-643925)

<a id="sym-643911"></a>

## gte::LinearSystem::UpdateR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 94 · prototype

```
void gte::LinearSystem::UpdateR(int N,Real * R,Real alpha,Real const * W)
```

[Разбор связанной реализации](symbols-0644.md#sym-643926)

<a id="sym-643912"></a>

## gte::LinearSystem::UpdateP

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 95 · prototype

```
void gte::LinearSystem::UpdateP(int N,Real * P,Real beta,Real const * R)
```

[Разбор связанной реализации](symbols-0644.md#sym-643927)

<a id="sym-643913"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 100 · function

```
bool gte::LinearSystem::Solve(Matrix2x2<Real> const & A,Vector2<Real> const & B,Vector2<Real> & X)
```

AST · строки 100–114

```
103 Объявляет — bool invertible;
104 Объявляет — Matrix2x2<Real> invA = Inverse(A, &invertible);
105 Если (invertible)
107   Записывает в X значение invA * B
109 Иначе
111   Записывает в X значение Vector2<Real>::Zero()
113 Возвращает invertible
```

<a id="sym-643914"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 117 · function

```
bool gte::LinearSystem::Solve(Matrix3x3<Real> const & A,Vector3<Real> const & B,Vector3<Real> & X)
```

AST · строки 117–131

```
120 Объявляет — bool invertible;
121 Объявляет — Matrix3x3<Real> invA = Inverse(A, &invertible);
122 Если (invertible)
124   Записывает в X значение invA * B
126 Иначе
128   Записывает в X значение Vector3<Real>::Zero()
130 Возвращает invertible
```

<a id="sym-643915"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 134 · function

```
bool gte::LinearSystem::Solve(Matrix4x4<Real> const & A,Vector4<Real> const & B,Vector4<Real> & X)
```

AST · строки 134–148

```
137 Объявляет — bool invertible;
138 Объявляет — Matrix4x4<Real> invA = Inverse(A, &invertible);
139 Если (invertible)
141   Записывает в X значение invA * B
143 Иначе
145   Записывает в X значение Vector4<Real>::Zero()
147 Возвращает invertible
```

<a id="sym-643916"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 151 · function

```
bool gte::LinearSystem::Solve(int N,Real const * A,Real const * B,Real * X)
```

AST · строки 151–156

```
153 Объявляет — Real determinant;
154 Возвращает GaussianElimination<Real>()(N, A, nullptr, determinant, B, X, nullptr, 0, nullptr)
```

<a id="sym-643917"></a>

## gte::LinearSystem::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 159 · function

```
bool gte::LinearSystem::Solve(int N,int M,Real const * A,Real const * B,Real * X)
```

AST · строки 159–165

```
162 Объявляет — Real determinant;
163 Возвращает GaussianElimination<Real>()(N, A, nullptr, determinant, nullptr, nullptr, B, M, X)
```

<a id="sym-643918"></a>

## gte::LinearSystem::SolveTridiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 168 · function

```
bool gte::LinearSystem::SolveTridiagonal(int N,Real const * subdiagonal,Real const * diagonal,Real const * superdiagonal,Real const * B,Real * X)
```

AST · строки 168–200

```
172 Если (diagonal[0] == (Real)0)
174   Возвращает false
177 Объявляет — std::vector<Real> tmp(N - 1);
178 Объявляет — Real expr = diagonal[0];
179 Объявляет — Real invExpr = ((Real)1) / expr;
180 Записывает в X[0] значение B[0] * invExpr
182 Объявляет — int i0, i1;
183 Цикл — for (i0 = 0, i1 = 1; i1 < N; ++i0, ++i1)
185   Записывает в tmp[i0] значение superdiagonal[i0] * invExpr
186   Записывает в expr значение diagonal[i1] - subdiagonal[i0] * tmp[i0]
187   Если (expr == (Real)0)
189     Возвращает false
191   Записывает в invExpr значение ((Real)1) / expr
192   Записывает в X[i1] значение (B[i1] - subdiagonal[i0] * X[i0]) * invExpr
195 Цикл — for (i0 = N - 1, i1 = N - 2; i1 >= 0; --i0, --i1)
197   Обновляет X[i1] операцией -= с tmp[i1] * X[i0]
199 Возвращает true
```

<a id="sym-643919"></a>

## gte::LinearSystem::SolveConstantTridiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 203 · function

```
bool gte::LinearSystem::SolveConstantTridiagonal(int N,Real subdiagonal,Real diagonal,Real superdiagonal,Real const * B,Real * X)
```

AST · строки 203–234

```
206 Если (diagonal == (Real)0)
208   Возвращает false
211 Объявляет — std::vector<Real> tmp(N - 1);
212 Объявляет — Real expr = diagonal;
213 Объявляет — Real invExpr = ((Real)1) / expr;
214 Записывает в X[0] значение B[0] * invExpr
216 Объявляет — int i0, i1;
217 Цикл — for (i0 = 0, i1 = 1; i1 < N; ++i0, ++i1)
219   Записывает в tmp[i0] значение superdiagonal * invExpr
220   Записывает в expr значение diagonal - subdiagonal * tmp[i0]
221   Если (expr == (Real)0)
223     Возвращает false
225   Записывает в invExpr значение ((Real)1) / expr
226   Записывает в X[i1] значение (B[i1] - subdiagonal * X[i0]) * invExpr
229 Цикл — for (i0 = N - 1, i1 = N - 2; i1 >= 0; --i0, --i1)
231   Обновляет X[i1] операцией -= с tmp[i1] * X[i0]
233 Возвращает true
```

<a id="sym-643920"></a>

## gte::LinearSystem::SolveSymmetricCG

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 237 · function

```
unsigned int gte::LinearSystem::SolveSymmetricCG(int N,Real const * A,Real const * B,Real * X,unsigned int maxIterations,Real tolerance)
```

AST · строки 237–278

```
241 Объявляет — std::vector<Real> tmpR(N), tmpP(N), tmpW(N);
242 Объявляет — Real* R = &tmpR[0];
243 Объявляет — Real* P = &tmpP[0];
244 Объявляет — Real* W = &tmpW[0];
245 Объявляет — size_t numBytes = N * sizeof(Real);
246 Вызывает memset(X, 0, numBytes)
247 Вызывает Memcpy(R, B, numBytes)
248 Объявляет — Real rho0 = Dot(N, R, R);
249 Вызывает Memcpy(P, R, numBytes)
250 Вызывает Mul(N, A, P, W)
251 Объявляет — Real alpha = rho0 / Dot(N, P, W);
252 Вызывает UpdateX(N, X, alpha, P)
253 Вызывает UpdateR(N, R, alpha, W)
254 Объявляет — Real rho1 = Dot(N, R, R);
257 Объявляет — unsigned int iteration;
258 Цикл — for (iteration = 1; iteration <= maxIterations; ++iteration)
260   Объявляет — Real root0 = std::sqrt(rho1);
261   Объявляет — Real norm = Dot(N, B, B);
262   Объявляет — Real root1 = std::sqrt(norm);
263   Если (root0 <= tolerance*root1)
265     Выходит из ближайшего цикла или switch — break;
268   Объявляет — Real beta = rho1 / rho0;
269   Вызывает UpdateP(N, P, beta, R)
270   Вызывает Mul(N, A, P, W)
271   Записывает в alpha значение rho1 / Dot(N, P, W)
272   Вызывает UpdateX(N, X, alpha, P)
273   Вызывает UpdateR(N, R, alpha, W)
274   Записывает в rho0 значение rho1
275   Записывает в rho1 значение Dot(N, R, R)
277 Возвращает iteration
```

<a id="sym-643921"></a>

## gte::LinearSystem::SolveSymmetricCG

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 281 · function

```
unsigned int gte::LinearSystem::SolveSymmetricCG(int N,SparseMatrix const & A,Real const * B,Real * X,unsigned int maxIterations,Real tolerance)
```

AST · строки 281–323

```
286 Объявляет — std::vector<Real> tmpR(N), tmpP(N), tmpW(N);
287 Объявляет — Real* R = &tmpR[0];
288 Объявляет — Real* P = &tmpP[0];
289 Объявляет — Real* W = &tmpW[0];
290 Объявляет — size_t numBytes = N * sizeof(Real);
291 Вызывает memset(X, 0, numBytes)
292 Вызывает Memcpy(R, B, numBytes)
293 Объявляет — Real rho0 = Dot(N, R, R);
294 Вызывает Memcpy(P, R, numBytes)
295 Вызывает Mul(N, A, P, W)
296 Объявляет — Real alpha = rho0 / Dot(N, P, W);
297 Вызывает UpdateX(N, X, alpha, P)
298 Вызывает UpdateR(N, R, alpha, W)
299 Объявляет — Real rho1 = Dot(N, R, R);
302 Объявляет — unsigned int iteration;
303 Цикл — for (iteration = 1; iteration <= maxIterations; ++iteration)
305   Объявляет — Real root0 = std::sqrt(rho1);
306   Объявляет — Real norm = Dot(N, B, B);
307   Объявляет — Real root1 = std::sqrt(norm);
308   Если (root0 <= tolerance*root1)
310     Выходит из ближайшего цикла или switch — break;
313   Объявляет — Real beta = rho1 / rho0;
314   Вызывает UpdateP(N, P, beta, R)
315   Вызывает Mul(N, A, P, W)
316   Записывает в alpha значение rho1 / Dot(N, P, W)
317   Вызывает UpdateX(N, X, alpha, P)
318   Вызывает UpdateR(N, R, alpha, W)
319   Записывает в rho0 значение rho1
320   Записывает в rho1 значение Dot(N, R, R)
322 Возвращает iteration
```

<a id="sym-643922"></a>

## gte::LinearSystem::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 326 · function

```
Real gte::LinearSystem::Dot(int N,Real const * U,Real const * V)
```

AST · строки 326–334

```
328 Объявляет — Real dot = (Real)0;
329 Цикл — for (int i = 0; i < N; ++i)
331   Обновляет dot операцией += с U[i] * V[i]
333 Возвращает dot
```

<a id="sym-643923"></a>

## gte::LinearSystem::Mul

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 337 · function

```
void gte::LinearSystem::Mul(int N,Real const * A,Real const * X,Real * P)
```

AST · строки 337–353

```
339 Ветка препроцессора — #if defined(GTE_USE_ROW_MAJOR)
340   Объявляет — LexicoArray2<true, Real> matA(N, N, const_cast<Real*>(A));
341   Ветка препроцессора — #else
342     Объявляет — LexicoArray2<false, Real> matA(N, N, const_cast<Real*>(A));
345 Вызывает memset(P, 0, N * sizeof(Real))
346 Цикл — for (int row = 0; row < N; ++row)
348   Цикл — for (int col = 0; col < N; ++col)
350     Обновляет P[row] операцией += с matA(row, col) * X[col]
```

<a id="sym-643924"></a>

## gte::LinearSystem::Mul

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 356 · function

```
void gte::LinearSystem::Mul(int N,SparseMatrix const & A,Real const * X,Real * P)
```

AST · строки 356–371

```
359 Вызывает memset(P, 0, N * sizeof(Real))
360 Перебор — for (auto const& element : A)
362   Объявляет — int i = element.first[0];
363   Объявляет — int j = element.first[1];
364   Объявляет — Real value = element.second;
365   Обновляет P[i] операцией += с value * X[j]
366   Если (i != j)
368     Обновляет P[j] операцией += с value * X[i]
```

<a id="sym-643925"></a>

## gte::LinearSystem::UpdateX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 374 · function

```
void gte::LinearSystem::UpdateX(int N,Real * X,Real alpha,Real const * P)
```

AST · строки 374–380

```
376 Цикл — for (int i = 0; i < N; ++i)
378   Обновляет X[i] операцией += с alpha*P[i]
```

<a id="sym-643926"></a>

## gte::LinearSystem::UpdateR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 383 · function

```
void gte::LinearSystem::UpdateR(int N,Real * R,Real alpha,Real const * W)
```

AST · строки 383–389

```
385 Цикл — for (int i = 0; i < N; ++i)
387   Обновляет R[i] операцией -= с alpha*W[i]
```

<a id="sym-643927"></a>

## gte::LinearSystem::UpdateP

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLinearSystem.h, строка 392 · function

```
void gte::LinearSystem::UpdateP(int N,Real * P,Real beta,Real const * R)
```

AST · строки 392–398

```
394 Цикл — for (int i = 0; i < N; ++i)
396   Записывает в P[i] значение R[i] + beta*P[i]
```

<a id="sym-643928"></a>

## gte::Log2Estimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 27 · prototype

```
Real gte::Log2Estimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0644.md#sym-643938)

Комментарий исходника

```
The input constraint is x in [1,2].  For example,
float x; // in [1,2]
float result = Log2Estimate<float>::Degree<3>(x);
```

<a id="sym-643929"></a>

## gte::Log2Estimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 35 · prototype

```
Real gte::Log2Estimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0644.md#sym-643939)

Комментарий исходника

```
The input constraint is x > 0.  Range reduction is used to generate a
value y in (0,1], call Degree(y), and add the exponent for the power
of two in the binary scientific representation of x.  For example,
float x;  // x > 0
float result = Log2Estimate<float>::DegreeRR<3>(x);
```

<a id="sym-643930"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 41 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<1>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643940)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-643931"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 42 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<2>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643941)

<a id="sym-643932"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 43 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<3>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643942)

<a id="sym-643933"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 44 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<4>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643943)

<a id="sym-643934"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 45 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<5>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643944)

<a id="sym-643935"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 46 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<6>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643945)

<a id="sym-643936"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 47 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<7>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643946)

<a id="sym-643937"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 48 · prototype

```
Real gte::Log2Estimate::Evaluate(degree<8>,Real t)
```

[Разбор связанной реализации](symbols-0644.md#sym-643947)

<a id="sym-643938"></a>

## gte::Log2Estimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 54 · function

```
Real gte::Log2Estimate::Degree(Real x)
```

AST · строки 54–58

```
56 Объявляет — Real t = x - (Real)1;
57 Возвращает Evaluate(degree<D>(), t)
```

<a id="sym-643939"></a>

## gte::Log2Estimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 62 · function

```
Real gte::Log2Estimate::DegreeRR(Real x)
```

AST · строки 62–71

```
64 Объявляет — int p;
65 Объявляет — Real y = std::frexp(x, &p);
66 Записывает в y значение ((Real)2)*y
67 Операция — --p
68 Объявляет — Real poly = Degree<D>(y);
69 Объявляет — Real result = poly + (Real)p;
70 Возвращает result
```

<a id="sym-643940"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 74 · function

```
Real gte::Log2Estimate::Evaluate(degree<1>,Real t)
```

AST · строки 74–80

```
76 Объявляет — Real poly;
77 Записывает в poly значение (Real)GTE_C_LOG2_DEG1_C1
78 Записывает в poly значение poly * t
79 Возвращает poly
```

<a id="sym-643941"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 83 · function

```
Real gte::Log2Estimate::Evaluate(degree<2>,Real t)
```

AST · строки 83–90

```
85 Объявляет — Real poly;
86 Записывает в poly значение (Real)GTE_C_LOG2_DEG2_C2
87 Записывает в poly значение (Real)GTE_C_LOG2_DEG2_C1 + poly * t
88 Записывает в poly значение poly * t
89 Возвращает poly
```

<a id="sym-643942"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 93 · function

```
Real gte::Log2Estimate::Evaluate(degree<3>,Real t)
```

AST · строки 93–101

```
95 Объявляет — Real poly;
96 Записывает в poly значение (Real)GTE_C_LOG2_DEG3_C3
97 Записывает в poly значение (Real)GTE_C_LOG2_DEG3_C2 + poly * t
98 Записывает в poly значение (Real)GTE_C_LOG2_DEG3_C1 + poly * t
99 Записывает в poly значение poly * t
100 Возвращает poly
```

<a id="sym-643943"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 104 · function

```
Real gte::Log2Estimate::Evaluate(degree<4>,Real t)
```

AST · строки 104–113

```
106 Объявляет — Real poly;
107 Записывает в poly значение (Real)GTE_C_LOG2_DEG4_C4
108 Записывает в poly значение (Real)GTE_C_LOG2_DEG4_C3 + poly * t
109 Записывает в poly значение (Real)GTE_C_LOG2_DEG4_C2 + poly * t
110 Записывает в poly значение (Real)GTE_C_LOG2_DEG4_C1 + poly * t
111 Записывает в poly значение poly * t
112 Возвращает poly
```

<a id="sym-643944"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 116 · function

```
Real gte::Log2Estimate::Evaluate(degree<5>,Real t)
```

AST · строки 116–126

```
118 Объявляет — Real poly;
119 Записывает в poly значение (Real)GTE_C_LOG2_DEG5_C5
120 Записывает в poly значение (Real)GTE_C_LOG2_DEG5_C4 + poly * t
121 Записывает в poly значение (Real)GTE_C_LOG2_DEG5_C3 + poly * t
122 Записывает в poly значение (Real)GTE_C_LOG2_DEG5_C2 + poly * t
123 Записывает в poly значение (Real)GTE_C_LOG2_DEG5_C1 + poly * t
124 Записывает в poly значение poly * t
125 Возвращает poly
```

<a id="sym-643945"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 129 · function

```
Real gte::Log2Estimate::Evaluate(degree<6>,Real t)
```

AST · строки 129–140

```
131 Объявляет — Real poly;
132 Записывает в poly значение (Real)GTE_C_LOG2_DEG6_C6
133 Записывает в poly значение (Real)GTE_C_LOG2_DEG6_C5 + poly * t
134 Записывает в poly значение (Real)GTE_C_LOG2_DEG6_C4 + poly * t
135 Записывает в poly значение (Real)GTE_C_LOG2_DEG6_C3 + poly * t
136 Записывает в poly значение (Real)GTE_C_LOG2_DEG6_C2 + poly * t
137 Записывает в poly значение (Real)GTE_C_LOG2_DEG6_C1 + poly * t
138 Записывает в poly значение poly * t
139 Возвращает poly
```

<a id="sym-643946"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 143 · function

```
Real gte::Log2Estimate::Evaluate(degree<7>,Real t)
```

AST · строки 143–155

```
145 Объявляет — Real poly;
146 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C7
147 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C6 + poly * t
148 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C5 + poly * t
149 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C4 + poly * t
150 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C3 + poly * t
151 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C2 + poly * t
152 Записывает в poly значение (Real)GTE_C_LOG2_DEG7_C1 + poly * t
153 Записывает в poly значение poly * t
154 Возвращает poly
```

<a id="sym-643947"></a>

## gte::Log2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLog2Estimate.h, строка 158 · function

```
Real gte::Log2Estimate::Evaluate(degree<8>,Real t)
```

AST · строки 158–171

```
160 Объявляет — Real poly;
161 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C8
162 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C7 + poly * t
163 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C6 + poly * t
164 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C5 + poly * t
165 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C4 + poly * t
166 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C3 + poly * t
167 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C2 + poly * t
168 Записывает в poly значение (Real)GTE_C_LOG2_DEG8_C1 + poly * t
169 Записывает в poly значение poly * t
170 Возвращает poly
```

<a id="sym-643948"></a>

## gte::LogEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLogEstimate.h, строка 28 · prototype

```
Real gte::LogEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0644.md#sym-643950)

Комментарий исходника

```
The input constraint is x in [1,2].  For example,
float x; // in [1,2]
float result = LogEstimate<float>::Degree<3>(x);
```

<a id="sym-643949"></a>

## gte::LogEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLogEstimate.h, строка 36 · prototype

```
Real gte::LogEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0644.md#sym-643951)

Комментарий исходника

```
The input constraint is x > 0.  Range reduction is used to generate a
value y in (0,1], call Degree(y), and add the exponent for the power
of two in the binary scientific representation of x.  For example,
float x;  // x > 0
float result = LogEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-643950"></a>

## gte::LogEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLogEstimate.h, строка 42 · function

```
Real gte::LogEstimate::Degree(Real x)
```

AST · строки 42–45

```
44 Возвращает Log2Estimate<Real>::Degree<D>(x) * (Real)GTE_C_INV_LN_2
```

<a id="sym-643951"></a>

## gte::LogEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteLogEstimate.h, строка 49 · function

```
Real gte::LogEstimate::DegreeRR(Real x)
```

AST · строки 49–52

```
51 Возвращает Log2Estimate<Real>::DegreeRR<D>(x) * (Real)GTE_C_INV_LN_2
```

<a id="sym-643952"></a>

## gte::atandivpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 510 · function

```
float gte::atandivpi(float x)
```

AST · строки 510–513

```
512 Возвращает std::atan(x) * (float)GTE_C_INV_PI
```

<a id="sym-643953"></a>

## gte::atan2divpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 515 · function

```
float gte::atan2divpi(float y,float x)
```

AST · строки 515–518

```
517 Возвращает std::atan2(y, x) * (float)GTE_C_INV_PI
```

<a id="sym-643954"></a>

## gte::clamp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 520 · function

```
float gte::clamp(float x,float xmin,float xmax)
```

AST · строки 520–523

```
522 Возвращает (x <= xmin ? xmin : (x >= xmax ? xmax : x))
```

<a id="sym-643955"></a>

## gte::cospi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 525 · function

```
float gte::cospi(float x)
```

AST · строки 525–528

```
527 Возвращает std::cos(x * (float)GTE_C_PI)
```

<a id="sym-643956"></a>

## gte::exp10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 530 · function

```
float gte::exp10(float x)
```

AST · строки 530–533

```
532 Возвращает std::exp(x * (float)GTE_C_LN_10)
```

<a id="sym-643957"></a>

## gte::invsqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 535 · function

```
float gte::invsqrt(float x)
```

AST · строки 535–538

```
537 Возвращает 1.0f / std::sqrt(x)
```

<a id="sym-643958"></a>

## gte::isign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 540 · function

```
int gte::isign(float x)
```

AST · строки 540–543

```
542 Возвращает (x > 0.0f ? 1 : (x < 0.0f ? -1 : 0))
```

<a id="sym-643959"></a>

## gte::saturate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 545 · function

```
float gte::saturate(float x)
```

AST · строки 545–548

```
547 Возвращает (x <= 0.0f ? 0.0f : (x >= 1.0f ? 1.0f : x))
```

<a id="sym-643960"></a>

## gte::sign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 550 · function

```
float gte::sign(float x)
```

AST · строки 550–553

```
552 Возвращает (x > 0.0f ? 1.0f : (x < 0.0f ? -1.0f : 0.0f))
```

<a id="sym-643961"></a>

## gte::sinpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 555 · function

```
float gte::sinpi(float x)
```

AST · строки 555–558

```
557 Возвращает std::sin(x * (float)GTE_C_PI)
```

<a id="sym-643962"></a>

## gte::sqr

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 560 · function

```
float gte::sqr(float x)
```

AST · строки 560–563

```
562 Возвращает x * x
```

<a id="sym-643963"></a>

## gte::atandivpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 566 · function

```
double gte::atandivpi(double x)
```

AST · строки 566–569

```
568 Возвращает std::atan(x) * GTE_C_INV_PI
```

<a id="sym-643964"></a>

## gte::atan2divpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 571 · function

```
double gte::atan2divpi(double y,double x)
```

AST · строки 571–574

```
573 Возвращает std::atan2(y, x) * GTE_C_INV_PI
```

<a id="sym-643965"></a>

## gte::clamp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 576 · function

```
double gte::clamp(double x,double xmin,double xmax)
```

AST · строки 576–579

```
578 Возвращает (x <= xmin ? xmin : (x >= xmax ? xmax : x))
```

<a id="sym-643966"></a>

## gte::cospi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 581 · function

```
double gte::cospi(double x)
```

Возвращает результат std::cos с аргументами x * GTE_C_PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает std::cos(x * GTE_C_PI)
```

<a id="sym-643967"></a>

## gte::exp10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 586 · function

```
double gte::exp10(double x)
```

Возвращает результат std::exp с аргументами x * GTE_C_LN_10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает std::exp(x * GTE_C_LN_10)
```

<a id="sym-643968"></a>

## gte::invsqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 591 · function

```
double gte::invsqrt(double x)
```

AST · строки 591–594

```
593 Возвращает 1.0 / std::sqrt(x)
```

<a id="sym-643969"></a>

## gte::sign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 596 · function

```
double gte::sign(double x)
```

AST · строки 596–599

```
598 Возвращает (x > 0.0 ? 1.0 : (x < 0.0 ? -1.0 : 0.0f))
```

<a id="sym-643970"></a>

## gte::isign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 601 · function

```
int gte::isign(double x)
```

AST · строки 601–604

```
603 Возвращает (x > 0.0 ? 1 : (x < 0.0 ? -1 : 0))
```

<a id="sym-643971"></a>

## gte::saturate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 606 · function

```
double gte::saturate(double x)
```

AST · строки 606–609

```
608 Возвращает (x <= 0.0 ? 0.0 : (x >= 1.0 ? 1.0 : x))
```

<a id="sym-643972"></a>

## gte::sinpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 611 · function

```
double gte::sinpi(double x)
```

Возвращает результат std::sin с аргументами x * GTE_C_PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает std::sin(x * GTE_C_PI)
```

<a id="sym-643973"></a>

## gte::sqr

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMath.h, строка 616 · function

```
double gte::sqr(double x)
```

AST · строки 616–619

```
618 Возвращает x * x
```

<a id="sym-643974"></a>

## gte::Matrix::Matrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 21 · prototype

```
gte::Matrix::Matrix()
```

[Разбор связанной реализации](symbols-0645.md#sym-644032)

Комментарий исходника

```
The table is initialized to zero.
```

<a id="sym-643975"></a>

## gte::Matrix::Matrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 26 · prototype

```
gte::Matrix::Matrix(std::array<Real,NumRows * NumCols> const & values)
```

[Разбор связанной реализации](symbols-0645.md#sym-644033)

Комментарий исходника

```
The table is fully initialized by the inputs.  The 'values' must be
specified in row-major order, regardless of the active storage scheme
(GTE_USE_ROW_MAJOR or GTE_USE_COL_MAJOR).
```

<a id="sym-643976"></a>

## gte::Matrix::Matrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 38 · prototype

```
gte::Matrix::Matrix(std::initializer_list<Real> values)
```

[Разбор связанной реализации](symbols-0645.md#sym-644034)

Комментарий исходника

```
At most NumRows*NumCols are copied from the initializer list, setting
any remaining elements to zero.  The 'values' must be specified in
row-major order, regardless of the active storage scheme
(GTE_USE_ROW_MAJOR or GTE_USE_COL_MAJOR).  Create the zero matrix using
the syntax
Matrix<NumRows,NumCols,Real> zero{(Real)0};
WARNING: The C++ 11 specification states that
Matrix<NumRows,NumCols,Real> zero{};
will lead to a call of the default constructor, not the initializer
constructor!
```

<a id="sym-643977"></a>

## gte::Matrix::Matrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 44 · prototype

```
gte::Matrix::Matrix(int r,int c)
```

[Разбор связанной реализации](symbols-0645.md#sym-644035)

Комментарий исходника

```
For 0 <= r < NumRows and 0 <= c < NumCols, element (r,c) is 1 and all
others are 0.  If either of r or c is invalid, the zero matrix is
created.  This is a convenience for creating the standard Euclidean
basis matrices; see also MakeUnit(int,int) and Unit(int,int).
```

<a id="sym-643978"></a>

## gte::Matrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 54 · prototype

```
Real const & gte::Matrix::operator ()(int r,int c) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644036)

Комментарий исходника

```
Member access for which the storage representation is transparent.  The
matrix entry in row r and column c is A(r,c).  The first operator()
returns a const reference rather than a Real value.  This supports
writing via standard file operations that require a const pointer to
data.
```

<a id="sym-643979"></a>

## gte::Matrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 55 · prototype

```
Real & gte::Matrix::operator ()(int r,int c)
```

[Разбор связанной реализации](symbols-0645.md#sym-644037)

<a id="sym-643980"></a>

## gte::Matrix::SetRow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 58 · prototype

```
void gte::Matrix::SetRow(int r,Vector<NumCols,Real> const & vec)
```

[Разбор связанной реализации](symbols-0645.md#sym-644038)

Комментарий исходника

```
Member access by rows or by columns.
```

<a id="sym-643981"></a>

## gte::Matrix::SetCol

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 59 · prototype

```
void gte::Matrix::SetCol(int c,Vector<NumRows,Real> const & vec)
```

[Разбор связанной реализации](symbols-0645.md#sym-644039)

<a id="sym-643982"></a>

## gte::Matrix::GetRow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 60 · prototype

```
Vector<NumCols,Real> gte::Matrix::GetRow(int r) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644040)

<a id="sym-643983"></a>

## gte::Matrix::GetCol

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 61 · prototype

```
Vector<NumRows,Real> gte::Matrix::GetCol(int c) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644041)

<a id="sym-643984"></a>

## gte::Matrix::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 68 · prototype

```
Real const & gte::Matrix::operator [](int i) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644042)

Комментарий исходника

```
Member access by 1-dimensional index.  NOTE: These accessors are
useful for the manipulation of matrix entries when it does not
matter whether storage is row-major or column-major.  Do not use
constructs such as M[c+NumCols*r] or M[r+NumRows*c] that expose the
storage convention.
```

<a id="sym-643985"></a>

## gte::Matrix::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 69 · prototype

```
Real & gte::Matrix::operator [](int i)
```

[Разбор связанной реализации](symbols-0645.md#sym-644043)

<a id="sym-643986"></a>

## gte::Matrix::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 72 · prototype

```
bool gte::Matrix::operator ==(Matrix const & mat) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644044)

Комментарий исходника

```
Comparisons for sorted containers and geometric ordering.
```

<a id="sym-643987"></a>

## gte::Matrix::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 73 · prototype

```
bool gte::Matrix::operator !=(Matrix const & mat) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644045)

<a id="sym-643988"></a>

## gte::Matrix::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 74 · prototype

```
bool gte::Matrix::operator <(Matrix const & mat) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644046)

<a id="sym-643989"></a>

## gte::Matrix::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 75 · prototype

```
bool gte::Matrix::operator <=(Matrix const & mat) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644047)

<a id="sym-643990"></a>

## gte::Matrix::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 76 · prototype

```
bool gte::Matrix::operator >(Matrix const & mat) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644048)

<a id="sym-643991"></a>

## gte::Matrix::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 77 · prototype

```
bool gte::Matrix::operator >=(Matrix const & mat) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644049)

<a id="sym-643992"></a>

## gte::Matrix::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 80 · prototype

```
void gte::Matrix::MakeZero()
```

[Разбор связанной реализации](symbols-0645.md#sym-644050)

Комментарий исходника

```
Special matrices.
```

<a id="sym-643993"></a>

## gte::Matrix::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 81 · prototype

```
void gte::Matrix::MakeUnit(int r,int c)
```

[Разбор связанной реализации](symbols-0645.md#sym-644051)

<a id="sym-643994"></a>

## gte::Matrix::MakeIdentity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 82 · prototype

```
void gte::Matrix::MakeIdentity()
```

[Разбор связанной реализации](symbols-0645.md#sym-644052)

<a id="sym-643995"></a>

## gte::Matrix::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 83 · prototype

```
Matrix gte::Matrix::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-643996"></a>

## gte::Matrix::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 84 · prototype

```
Matrix gte::Matrix::Unit(int r,int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-643997"></a>

## gte::Matrix::Identity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 85 · prototype

```
Matrix gte::Matrix::Identity()
```

Реализация для этой записи пока не установлена.

<a id="sym-643998"></a>

## gte::Matrix::Table::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 92 · prototype

```
Real const & gte::Matrix::Table::operator ()(int r,int c) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644086)

Комментарий исходника

```
Storage-order-independent element access as 2D array.
```

<a id="sym-643999"></a>

## gte::Matrix::Table::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 93 · prototype

```
Real & gte::Matrix::Table::operator ()(int r,int c)
```

[Разбор связанной реализации](symbols-0645.md#sym-644087)

<a id="sym-644000"></a>

## gte::Matrix::Table::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteMatrix.h, строка 97 · prototype

```
Real const & gte::Matrix::Table::operator [](int i) const
```

[Разбор связанной реализации](symbols-0645.md#sym-644088)

Комментарий исходника

```
Element access as 1D array.  Use this internally only when
the 2D storage order is not relevant.
```

