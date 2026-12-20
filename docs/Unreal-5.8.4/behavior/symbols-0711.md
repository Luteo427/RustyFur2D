# Записи 710001–711000

[По модулям](README.md) · [Предыдущий том](symbols-0710.md) · [Следующий том](symbols-0712.md)

<a id="sym-710001"></a>

## cv::RNG::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 391 · function

```
unsigned cv::RNG::operator ()()
```

Возвращает результат next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает next()
```

<a id="sym-710002"></a>

## cv::RNG::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 393 · function

```
int cv::RNG::uniform(int a,int b)
```

AST · строки 393–393

```
393 Возвращает a == b ? a : (int)(next() % (b - a) + a)
```

<a id="sym-710003"></a>

## cv::RNG::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 394 · function

```
float cv::RNG::uniform(float a,float b)
```

AST · строки 394–394

```
394 Возвращает ((float)*this)*(b - a) + a
```

<a id="sym-710004"></a>

## cv::RNG::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 395 · function

```
double cv::RNG::uniform(double a,double b)
```

AST · строки 395–395

```
395 Возвращает ((double)*this)*(b - a) + a
```

<a id="sym-710005"></a>

## cv::RNG::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 397 · function

```
bool cv::RNG::operator ==(const RNG & other) const
```

Результат определяет оператор == для левого операнда state и правого операнда other.state.

AST · строки 397–397

```
397 Возвращает state == other.state
```

<a id="sym-710006"></a>

## cv::RNG::next

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 399 · function

```
unsigned cv::RNG::next()
```

AST · строки 399–403

```
401 Записывает в state значение (uint64)(unsigned)state* /*CV_RNG_COEFF*/ 4164903690U + (unsigned)(state >> 32)
402 Возвращает (unsigned)state
```

<a id="sym-710007"></a>

## cv::randu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 406 · function

```
_Tp cv::randu()
```

AST · строки 406–409

```
408 Возвращает (_Tp)theRNG()
```

<a id="sym-710008"></a>

## cv::format

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 430 · prototype

```
CV_EXPORTS String cv::format(const char * fmt,...)
```

Комментарий исходника

```
@brief Returns a text string formatted using the printf-like expression.

The function acts like sprintf but forms and returns an STL string. It can be used to form an error
message in the Exception constructor.
@param fmt printf-compatible formatting specifiers.

*Note**:
|Type|Specifier|
|-|-|
|`const char*`|`%s`|
|`char`|`%c`|
|`float` / `double`|`%f`,`%g`|
|`int`, `long`, `long long`|`%d`, `%ld`, ``%lld`|
|`unsigned`, `unsigned long`, `unsigned long long`|`%u`, `%lu`, `%llu`|
|`uint64` -> `uintmax_t`, `int64` -> `intmax_t`|`%ju`, `%jd`|
|`size_t`|`%zu`|
```

<a id="sym-710009"></a>

## cv::format

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 435 · function

```
Ptr<Formatted> cv::format(InputArray mtx,Formatter::FormatType fmt)
```

AST · строки 435–438

```
437 Возвращает Formatter::get(fmt)->format(mtx.getMat())
```

<a id="sym-710010"></a>

## cv::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 441 · function

```
int cv::print(Ptr<Formatted> fmtd,FILE * stream=stdout)
```

AST · строки 441–449

```
443 Объявляет — int written = 0;
444 Вызывает fmtd->reset()
445 Цикл — for(const char* str = fmtd->next(); str; str = fmtd->next())
446   Обновляет written операцией += с fputs(str, stream)
448 Возвращает written
```

<a id="sym-710011"></a>

## cv::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 452 · function

```
int cv::print(const Mat & mtx,FILE * stream=stdout)
```

AST · строки 452–455

```
454 Возвращает print(Formatter::get()->format(mtx), stream)
```

<a id="sym-710012"></a>

## cv::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 458 · function

```
int cv::print(const UMat & mtx,FILE * stream=stdout)
```

AST · строки 458–461

```
460 Возвращает print(Formatter::get()->format(mtx.getMat(ACCESS_READ)), stream)
```

<a id="sym-710013"></a>

## cv::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 464 · function

```
int cv::print(const std::vector<Point_<_Tp>> & vec,FILE * stream=stdout)
```

AST · строки 464–467

```
466 Возвращает print(Formatter::get()->format(Mat(vec)), stream)
```

<a id="sym-710014"></a>

## cv::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 470 · function

```
int cv::print(const std::vector<Point3_<_Tp>> & vec,FILE * stream=stdout)
```

AST · строки 470–473

```
472 Возвращает print(Formatter::get()->format(Mat(vec)), stream)
```

<a id="sym-710015"></a>

## cv::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 476 · function

```
int cv::print(const Matx<_Tp,m,n> & matx,FILE * stream=stdout)
```

AST · строки 476–479

```
478 Возвращает print(Formatter::get()->format(cv::Mat(matx)), stream)
```

<a id="sym-710016"></a>

## cv::partition

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/operations.hpp, строка 503 · function

```
int cv::partition(const std::vector<_Tp> & _vec,std::vector<int> & labels,_EqPredicate predicate=_EqPredicate ())
```

AST · строки 503–590

```
506 Объявляет — int i, j, N = (int)_vec.size();
507 Объявляет — const _Tp* vec = &_vec[0];
509 Объявляет — const int PARENT=0;
510 Объявляет — const int RANK=1;
512 Объявляет — std::vector<int> _nodes(N*2);
513 Записывает в int (*nodes)[2] значение (int(*)[2])&_nodes[0]
516 Цикл — for(i = 0; i < N; i++)
518   Записывает в nodes[i][PARENT] значение -1
519   Записывает в nodes[i][RANK] значение 0
523 Цикл — for( i = 0; i < N; i++ )
525   Объявляет — int root = i;
528   Цикл с условием — while( nodes[root][PARENT] >= 0 )
529     Записывает в root значение nodes[root][PARENT]
531   Цикл — for( j = 0; j < N; j++ )
533     Если ( i == j || !predicate(vec[i], vec[j]))
534       Переходит к следующей итерации — continue;
535     Объявляет — int root2 = j;
537     Цикл с условием — while( nodes[root2][PARENT] >= 0 )
538       Записывает в root2 значение nodes[root2][PARENT]
540     Если ( root2 != root )
543       Объявляет — int rank = nodes[root][RANK], rank2 = nodes[root2][RANK];
544       Если ( rank > rank2 )
545         Записывает в nodes[root2][PARENT] значение root
546       Иначе
548         Записывает в nodes[root][PARENT] значение root2
549         Обновляет nodes[root2][RANK] операцией += с rank == rank2
550         Записывает в root значение root2
552       Вызывает CV_Assert( nodes[root][PARENT] < 0 )
554       Объявляет — int k = j, parent;
557       Цикл с условием — while( (parent = nodes[k][PARENT]) >= 0 )
559         Записывает в nodes[k][PARENT] значение root
560         Записывает в k значение parent
564       Записывает в k значение i
565       Цикл с условием — while( (parent = nodes[k][PARENT]) >= 0 )
567         Записывает в nodes[k][PARENT] значение root
568         Записывает в k значение parent
575 Вызывает labels.resize(N)
576 Объявляет — int nclasses = 0;
578 Цикл — for( i = 0; i < N; i++ )
580   Объявляет — int root = i;
581   Цикл с условием — while( nodes[root][PARENT] >= 0 )
582     Записывает в root значение nodes[root][PARENT]
584   Если ( nodes[root][RANK] >= 0 )
585     Записывает в nodes[root][RANK] значение ~nclasses++
586   Записывает в labels[i] значение ~nodes[root][RANK]
589 Возвращает nclasses
```

<a id="sym-710017"></a>

## cv::MinProblemSolver::Function::~Function

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 66 · function

```
cv::MinProblemSolver::Function::~Function()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-710018"></a>

## cv::MinProblemSolver::Function::getDims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 67 · prototype

```
int cv::MinProblemSolver::Function::getDims() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710019"></a>

## cv::MinProblemSolver::Function::getGradientEps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 68 · prototype

```
double cv::MinProblemSolver::Function::getGradientEps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-710020"></a>

## cv::MinProblemSolver::Function::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 69 · prototype

```
double cv::MinProblemSolver::Function::calc(const double * x) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710021"></a>

## cv::MinProblemSolver::Function::getGradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 70 · prototype

```
void cv::MinProblemSolver::Function::getGradient(const double * x,double * grad)
```

Реализация для этой записи пока не установлена.

<a id="sym-710022"></a>

## cv::MinProblemSolver::getFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 81 · prototype

```
Ptr<Function> cv::MinProblemSolver::getFunction() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710023"></a>

## cv::MinProblemSolver::setFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 89 · prototype

```
void cv::MinProblemSolver::setFunction(const Ptr<Function> & f)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710024"></a>

## cv::MinProblemSolver::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 95 · prototype

```
TermCriteria cv::MinProblemSolver::getTermCriteria() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710025"></a>

## cv::MinProblemSolver::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 108 · prototype

```
void cv::MinProblemSolver::setTermCriteria(const TermCriteria & termcrit)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710026"></a>

## cv::MinProblemSolver::minimize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 122 · prototype

```
double cv::MinProblemSolver::minimize(InputOutputArray x)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710027"></a>

## cv::DownhillSolver::getInitStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 164 · prototype

```
void cv::DownhillSolver::getInitStep(OutputArray step) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710028"></a>

## cv::DownhillSolver::setInitStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 180 · prototype

```
void cv::DownhillSolver::setInitStep(InputArray step)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710029"></a>

## cv::DownhillSolver::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 198 · prototype

```
Ptr<DownhillSolver> cv::DownhillSolver::create(const Ptr<MinProblemSolver::Function> & f=Ptr<MinProblemSolver::Function> (),InputArray initStep=Mat_<double> (1,1,0.0),TermCriteria termcrit=TermCriteria (TermCriteria::MAX_ITER+TermCriteria::EPS,5000,0.000001))
```

Комментарий исходника

```
@brief This function returns the reference to the ready-to-use DownhillSolver object.

All the parameters are optional, so this procedure can be called even without parameters at
all. In this case, the default values will be used. As default value for terminal criteria are
the only sensible ones, MinProblemSolver::setFunction() and DownhillSolver::setInitStep()
should be called upon the obtained object, if the respective parameters were not given to
create(). Otherwise, the two ways (give parameters to createDownhillSolver() or miss them out
and call the MinProblemSolver::setFunction() and DownhillSolver::setInitStep()) are absolutely
equivalent (and will drop the same errors in the same way, should invalid input be detected).
@param f Pointer to the function that will be minimized, similarly to the one you submit via
MinProblemSolver::setFunction.
@param initStep Initial step, that will be used to construct the initial simplex, similarly to the one
you submit via MinProblemSolver::setInitStep.
@param termcrit Terminal criteria to the algorithm, similarly to the one you submit via
MinProblemSolver::setTermCriteria.
```

<a id="sym-710030"></a>

## cv::ConjGradSolver::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 252 · prototype

```
Ptr<ConjGradSolver> cv::ConjGradSolver::create(const Ptr<MinProblemSolver::Function> & f=Ptr<ConjGradSolver::Function> (),TermCriteria termcrit=TermCriteria (TermCriteria::MAX_ITER+TermCriteria::EPS,5000,0.000001))
```

Комментарий исходника

```
@brief This function returns the reference to the ready-to-use ConjGradSolver object.

All the parameters are optional, so this procedure can be called even without parameters at
all. In this case, the default values will be used. As default value for terminal criteria are
the only sensible ones, MinProblemSolver::setFunction() should be called upon the obtained
object, if the function was not given to create(). Otherwise, the two ways (submit it to
create() or miss it out and call the MinProblemSolver::setFunction()) are absolutely equivalent
(and will drop the same errors in the same way, should invalid input be detected).
@param f Pointer to the function that will be minimized, similarly to the one you submit via
MinProblemSolver::setFunction.
@param termcrit Terminal criteria to the algorithm, similarly to the one you submit via
MinProblemSolver::setTermCriteria.
```

<a id="sym-710031"></a>

## cv::solveLP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/optim.hpp, строка 296 · prototype

```
CV_EXPORTS_W int cv::solveLP(InputArray Func,InputArray Constr,OutputArray z)
```

Комментарий исходника

```
@brief Solve given (non-integer) linear programming problem using the Simplex Algorithm (Simplex Method).

What we mean here by "linear programming problem" (or LP problem, for short) can be formulated as:

\f[\mbox{Maximize } c\cdot x\\
\mbox{Subject to:}\\
Ax\leq b\\
x\geq 0\f]

Where \f$c\f$ is fixed `1`-by-`n` row-vector, \f$A\f$ is fixed `m`-by-`n` matrix, \f$b\f$ is fixed `m`-by-`1`
column vector and \f$x\f$ is an arbitrary `n`-by-`1` column vector, which satisfies the constraints.

Simplex algorithm is one of many algorithms that are designed to handle this sort of problems
efficiently. Although it is not optimal in theoretical sense (there exist algorithms that can solve
any problem written as above in polynomial time, while simplex method degenerates to exponential
time for some special cases), it is well-studied, easy to implement and is shown to work well for
real-life purposes.

The particular implementation is taken almost verbatim from **Introduction to Algorithms, third
edition** by T. H. Cormen, C. E. Leiserson, R. L. Rivest and Clifford Stein. In particular, the
Bland's rule <http://en.wikipedia.org/wiki/Bland%27s_rule> is used to prevent cycling.

@param Func This row-vector corresponds to \f$c\f$ in the LP problem formulation (see above). It should
contain 32- or 64-bit floating point numbers. As a convenience, column-vector may be also submitted,
in the latter case it is understood to correspond to \f$c^T\f$.
@param Constr `m`-by-`n+1` matrix, whose rightmost column corresponds to \f$b\f$ in formulation above
and the remaining to \f$A\f$. It should contain 32- or 64-bit floating point numbers.
@param z The solution will be returned here as a column-vector - it corresponds to \f$c\f$ in the
formulation above. It will contain 64-bit floating point numbers.
@return One of cv::SolveLPResult
```

<a id="sym-710032"></a>

## cv::haveOpenVX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ovx.hpp, строка 19 · prototype

```
CV_EXPORTS_W bool cv::haveOpenVX()
```

Комментарий исходника

```
Check if use of OpenVX is possible
```

<a id="sym-710033"></a>

## cv::useOpenVX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ovx.hpp, строка 22 · prototype

```
CV_EXPORTS_W bool cv::useOpenVX()
```

Комментарий исходника

```
Check if use of OpenVX is enabled
```

<a id="sym-710034"></a>

## cv::setUseOpenVX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ovx.hpp, строка 25 · prototype

```
CV_EXPORTS_W void cv::setUseOpenVX(bool flag)
```

Комментарий исходника

```
Enable/disable use of OpenVX
```

<a id="sym-710035"></a>

## cv::parallel::openmp::ParallelForBackend::ParallelForBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 29 · function

```
cv::parallel::openmp::ParallelForBackend::ParallelForBackend()
```

AST · строки 29–33

```
31 Записывает в numThreads значение 0
32 Записывает в numThreadsMax значение omp_get_max_threads()
```

<a id="sym-710036"></a>

## cv::parallel::openmp::ParallelForBackend::~ParallelForBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 35 · function

```
cv::parallel::openmp::ParallelForBackend::~ParallelForBackend()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-710037"></a>

## cv::parallel::openmp::ParallelForBackend::parallel_for

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 37 · function

```
void cv::parallel::openmp::ParallelForBackend::parallel_for(int tasks,FN_parallel_for_body_cb_t body_callback,void * callback_data)
```

AST · строки 37–42

```
39 Операция — #pragma omp parallel for schedule(dynamic) num_threads(numThreads > 0 ? numThreads : numThreadsMax)
40 Цикл — for (int i = 0; i < tasks; ++i)
41   Вызывает body_callback(i, i + 1, callback_data)
```

<a id="sym-710038"></a>

## cv::parallel::openmp::ParallelForBackend::getThreadNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 44 · function

```
int cv::parallel::openmp::ParallelForBackend::getThreadNum() const
```

Возвращает результат omp_get_thread_num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает omp_get_thread_num()
```

<a id="sym-710039"></a>

## cv::parallel::openmp::ParallelForBackend::getNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 49 · function

```
int cv::parallel::openmp::ParallelForBackend::getNumThreads() const
```

AST · строки 49–54

```
51 Возвращает numThreads > 0 ? numThreads : numThreadsMax
```

<a id="sym-710040"></a>

## cv::parallel::openmp::ParallelForBackend::setNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 56 · function

```
int cv::parallel::openmp::ParallelForBackend::setNumThreads(int nThreads)
```

AST · строки 56–62

```
58 Объявляет — int oldNumThreads = numThreads;
59 Записывает в numThreads значение nThreads
61 Возвращает oldNumThreads
```

<a id="sym-710041"></a>

## cv::parallel::openmp::ParallelForBackend::getName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.openmp.hpp, строка 64 · function

```
const char * cv::parallel::openmp::ParallelForBackend::getName() const
```

AST · строки 64–67

```
66 Возвращает "openmp"
```

<a id="sym-710042"></a>

## cv::parallel::tbb::getArena

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 28 · function

```
tbb::task_arena & cv::parallel::tbb::getArena()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static tbb::task_arena tbbArena(tbb::task_arena::automatic);
31 Возвращает tbbArena
```

<a id="sym-710043"></a>

## cv::parallel::tbb::getScheduler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 34 · function

```
tbb::task_scheduler_init & cv::parallel::tbb::getScheduler()
```

Границы Ctags · строки 34–38

```
36 Объявляет — static tbb::task_scheduler_init tbbScheduler(tbb::task_scheduler_init::deferred);
37 Возвращает tbbScheduler
```

<a id="sym-710044"></a>

## cv::parallel::tbb::ParallelForBackend::ParallelForBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 52 · function

```
cv::parallel::tbb::ParallelForBackend::ParallelForBackend()
```

AST · строки 52–61

```
54 Вызывает CV_LOG_INFO(NULL, "Initializing TBB parallel backend: TBB_INTERFACE_VERSION=" << TBB_INTERFACE_VERSION)
55 Записывает в numThreads значение 0
56 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 8000
57   Операция — (void)getArena()
58   Ветка препроцессора — #else
59     Операция — (void)getScheduler()
```

<a id="sym-710045"></a>

## cv::parallel::tbb::ParallelForBackend::~ParallelForBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 63 · function

```
cv::parallel::tbb::ParallelForBackend::~ParallelForBackend()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-710046"></a>

## cv::parallel::tbb::ParallelForBackend::CallbackProxy::CallbackProxy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 71 · function

```
cv::parallel::tbb::ParallelForBackend::CallbackProxy::CallbackProxy(int tasks_,FN_parallel_for_body_cb_t & callback_,void * callback_data_)
```

AST · строки 71–75

```
72 Инициализирует — : callback(callback_), callback_data(callback_data_), tasks(tasks_)
73 Пустое тело функции.
```

<a id="sym-710047"></a>

## cv::parallel::tbb::ParallelForBackend::CallbackProxy::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 77 · function

```
void cv::parallel::tbb::ParallelForBackend::CallbackProxy::operator ()(const tbb::blocked_range<int> & range) const
```

AST · строки 77–80

```
79 Вызывает this->callback(range.begin(), range.end(), callback_data)
```

<a id="sym-710048"></a>

## cv::parallel::tbb::ParallelForBackend::CallbackProxy::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 82 · function

```
void cv::parallel::tbb::ParallelForBackend::CallbackProxy::operator ()() const
```

AST · строки 82–85

```
84 Вызывает tbb::parallel_for(tbb::blocked_range<int>(0, tasks), *this)
```

<a id="sym-710049"></a>

## cv::parallel::tbb::ParallelForBackend::parallel_for

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 88 · function

```
void cv::parallel::tbb::ParallelForBackend::parallel_for(int tasks,FN_parallel_for_body_cb_t body_callback,void * callback_data)
```

AST · строки 88–96

```
90 Объявляет — CallbackProxy task(tasks, body_callback, callback_data);
91 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 8000
92   Вызывает getArena().execute(task)
93   Ветка препроцессора — #else
94     Вызывает task()
```

<a id="sym-710050"></a>

## cv::parallel::tbb::ParallelForBackend::getThreadNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 98 · function

```
int cv::parallel::tbb::ParallelForBackend::getThreadNum() const
```

AST · строки 98–107

```
100 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 9100
101   Возвращает tbb::this_task_arena::current_thread_index()
102   Ветка препроцессора — #elif TBB_INTERFACE_VERSION >= 8000
103     Возвращает tbb::task_arena::current_thread_index()
104     Ветка препроцессора — #else
105       Возвращает 0
```

<a id="sym-710051"></a>

## cv::parallel::tbb::ParallelForBackend::getNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 109 · function

```
int cv::parallel::tbb::ParallelForBackend::getNumThreads() const
```

AST · строки 109–122

```
111 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 9100
112   Возвращает getArena().max_concurrency()
113   Ветка препроцессора — #elif TBB_INTERFACE_VERSION >= 8000
114     Возвращает numThreads > 0 ? numThreads : tbb::task_scheduler_init::default_num_threads()
117     Ветка препроцессора — #else
118       Возвращает getScheduler().is_active() ? numThreads : tbb::task_scheduler_init::default_num_threads()
```

<a id="sym-710052"></a>

## cv::parallel::tbb::ParallelForBackend::setNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 124 · function

```
int cv::parallel::tbb::ParallelForBackend::setNumThreads(int nThreads)
```

AST · строки 124–143

```
126 Объявляет — int oldNumThreads = numThreads;
127 Записывает в numThreads значение nThreads
129 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 8000
130   Объявляет — auto& tbbArena = getArena();
131   Если (tbbArena.is_active())
132     Вызывает tbbArena.terminate()
133   Если (numThreads > 0)
134     Вызывает tbbArena.initialize(numThreads)
135   Ветка препроцессора — #else
136     Объявляет — auto& tbbScheduler = getScheduler();
137     Если (tbbScheduler.is_active())
138       Вызывает tbbScheduler.terminate()
139     Если (numThreads > 0)
140       Вызывает tbbScheduler.initialize(numThreads)
142 Возвращает oldNumThreads
```

<a id="sym-710053"></a>

## cv::parallel::tbb::ParallelForBackend::getName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/backend/parallel_for.tbb.hpp, строка 145 · function

```
const char * cv::parallel::tbb::ParallelForBackend::getName() const
```

AST · строки 145–148

```
147 Возвращает "tbb"
```

<a id="sym-710054"></a>

## cv::parallel::ParallelForAPI::~ParallelForAPI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 59 · prototype

```
cv::parallel::ParallelForAPI::~ParallelForAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-710055"></a>

## cv::parallel::ParallelForAPI::parallel_for

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 63 · prototype

```
void cv::parallel::ParallelForAPI::parallel_for(int tasks,FN_parallel_for_body_cb_t body_callback,void * callback_data)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710056"></a>

## cv::parallel::ParallelForAPI::getThreadNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 65 · prototype

```
int cv::parallel::ParallelForAPI::getThreadNum() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710057"></a>

## cv::parallel::ParallelForAPI::getNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 67 · prototype

```
int cv::parallel::ParallelForAPI::getNumThreads() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710058"></a>

## cv::parallel::ParallelForAPI::setNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 69 · prototype

```
int cv::parallel::ParallelForAPI::setNumThreads(int nThreads)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710059"></a>

## cv::parallel::ParallelForAPI::getName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 71 · prototype

```
const char * cv::parallel::ParallelForAPI::getName() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710060"></a>

## cv::parallel::setParallelForBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 80 · prototype

```
CV_EXPORTS void cv::parallel::setParallelForBackend(const std::shared_ptr<ParallelForAPI> & api,bool propagateNumThreads=true)
```

Комментарий исходника

```
@brief Replace OpenCV parallel_for backend

Application can replace OpenCV `parallel_for()` backend with own implementation.

@note This call is not thread-safe. Consider calling this function from the `main()` before any other OpenCV processing functions (and without any other created threads).
```

<a id="sym-710061"></a>

## cv::parallel::setParallelForBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/parallel/parallel_backend.hpp, строка 86 · prototype

```
CV_EXPORTS_W bool cv::parallel::setParallelForBackend(const std::string & backendName,bool propagateNumThreads=true)
```

Комментарий исходника

```
@brief Change OpenCV parallel_for backend

@note This call is not thread-safe. Consider calling this function from the `main()` before any other OpenCV processing functions (and without any other created threads).
```

<a id="sym-710062"></a>

## cv::FileStorage::FileStorage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 336 · prototype

```
CV_WRAP cv::FileStorage::FileStorage()
```

Комментарий исходника

```
@brief The constructors.

The full constructor opens the file. Alternatively you can use the default constructor and then
call FileStorage::open.
```

<a id="sym-710063"></a>

## cv::FileStorage::FileStorage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 341 · prototype

```
CV_WRAP cv::FileStorage::FileStorage(const String & filename,int flags,const String & encoding=String ())
```

Комментарий исходника

```
@overload
@copydoc open()
```

<a id="sym-710064"></a>

## cv::FileStorage::~FileStorage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 344 · prototype

```
cv::FileStorage::~FileStorage()
```

Комментарий исходника

```
! the destructor. calls release()
```

<a id="sym-710065"></a>

## cv::FileStorage::open

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 361 · prototype

```
CV_WRAP bool cv::FileStorage::open(const String & filename,int flags,const String & encoding=String ())
```

Комментарий исходника

```
@brief Opens a file.

See description of parameters in FileStorage::FileStorage. The method calls FileStorage::release
before opening the file.
@param filename Name of the file to open or the text string to read the data from.
Extension of the file (.xml, .yml/.yaml or .json) determines its format (XML, YAML or JSON
respectively). Also you can append .gz to work with compressed files, for example myHugeMatrix.xml.gz. If both
FileStorage::WRITE and FileStorage::MEMORY flags are specified, source is used just to specify
the output file format (e.g. mydata.xml, .yml etc.). A file name can also contain parameters.
You can use this format, "*?base64" (e.g. "file.json?base64" (case sensitive)), as an alternative to
FileStorage::BASE64 flag.
@param flags Mode of operation. One of FileStorage::Mode
@param encoding Encoding of the file. Note that UTF-16 XML encoding is not supported currently and
you should use 8-bit encoding instead of it.
```

<a id="sym-710066"></a>

## cv::FileStorage::isOpened

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 368 · prototype

```
CV_WRAP bool cv::FileStorage::isOpened() const
```

Комментарий исходника

```
@brief Checks whether the file is opened.

@returns true if the object is associated with the current file and false otherwise. It is a
good practice to call this method after you tried to open a file.
```

<a id="sym-710067"></a>

## cv::FileStorage::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 374 · prototype

```
CV_WRAP void cv::FileStorage::release()
```

Комментарий исходника

```
@brief Closes the file and releases all the memory buffers.

Call this method after all I/O operations with the storage are finished.
```

<a id="sym-710068"></a>

## cv::FileStorage::releaseAndGetString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 381 · prototype

```
CV_WRAP String cv::FileStorage::releaseAndGetString()
```

Комментарий исходника

```
@brief Closes the file and releases all the memory buffers.

Call this method after all I/O operations with the storage are finished. If the storage was
opened for writing data and FileStorage::WRITE was specified
```

<a id="sym-710069"></a>

## cv::FileStorage::getFirstTopLevelNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 386 · prototype

```
CV_WRAP FileNode cv::FileStorage::getFirstTopLevelNode() const
```

Комментарий исходника

```
@brief Returns the first element of the top-level mapping.
@returns The first element of the top-level mapping.
```

<a id="sym-710070"></a>

## cv::FileStorage::root

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 393 · prototype

```
CV_WRAP FileNode cv::FileStorage::root(int streamidx=0) const
```

Комментарий исходника

```
@brief Returns the top-level mapping
@param streamidx Zero-based index of the stream. In most cases there is only one stream in the file.
However, YAML supports multiple streams and so there can be several.
@returns The top-level mapping.
```

<a id="sym-710071"></a>

## cv::FileStorage::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 399 · prototype

```
FileNode cv::FileStorage::operator [](const String & nodename) const
```

Комментарий исходника

```
@brief Returns the specified element of the top-level mapping.
@param nodename Name of the file node.
@returns Node with the given name.
```

<a id="sym-710072"></a>

## cv::FileStorage::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 402 · prototype

```
cv::FileStorage::CV_WRAP_AS(getNode)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
```

<a id="sym-710073"></a>

## cv::FileStorage::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 409 · prototype

```
CV_WRAP void cv::FileStorage::write(const String & name,int val)
```

Комментарий исходника

```
@brief Simplified writing API to use with bindings.
@param name Name of the written object. When writing to sequences (a.k.a. "arrays"), pass an empty string.
@param val Value of the written object.
```

<a id="sym-710074"></a>

## cv::FileStorage::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 411 · prototype

```
CV_WRAP void cv::FileStorage::write(const String & name,double val)
```

Комментарий исходника

```
@overload
```

<a id="sym-710075"></a>

## cv::FileStorage::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 413 · prototype

```
CV_WRAP void cv::FileStorage::write(const String & name,const String & val)
```

Комментарий исходника

```
@overload
```

<a id="sym-710076"></a>

## cv::FileStorage::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 415 · prototype

```
CV_WRAP void cv::FileStorage::write(const String & name,const Mat & val)
```

Комментарий исходника

```
@overload
```

<a id="sym-710077"></a>

## cv::FileStorage::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 417 · prototype

```
CV_WRAP void cv::FileStorage::write(const String & name,const std::vector<String> & val)
```

Комментарий исходника

```
@overload
```

<a id="sym-710078"></a>

## cv::FileStorage::writeRaw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 427 · prototype

```
void cv::FileStorage::writeRaw(const String & fmt,const void * vec,size_t len)
```

Комментарий исходника

```
@brief Writes multiple numbers.

Writes one or more numbers of the specified format to the currently written structure. Usually it is
more convenient to use operator `<<` instead of this method.
@param fmt Specification of each array element, see @ref format_spec "format specification"
@param vec Pointer to the written array.
@param len Number of the uchar elements to write.
```

<a id="sym-710079"></a>

## cv::FileStorage::writeComment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 437 · prototype

```
CV_WRAP void cv::FileStorage::writeComment(const String & comment,bool append=false)
```

Комментарий исходника

```
@brief Writes a comment.

The function writes a comment into file storage. The comments are skipped when the storage is read.
@param comment The written comment, single-line or multi-line
@param append If true, the function tries to put the comment at the end of current line.
Else if the comment is multi-line, or if it does not fit at the end of the current
line, the comment starts a new line.
```

<a id="sym-710080"></a>

## cv::FileStorage::startWriteStruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 445 · prototype

```
CV_WRAP void cv::FileStorage::startWriteStruct(const String & name,int flags,const String & typeName=String ())
```

Комментарий исходника

```
@brief Starts to write a nested structure (sequence or a mapping).
@param name name of the structure. When writing to sequences (a.k.a. "arrays"), pass an empty string.
@param flags type of the structure (FileNode::MAP or FileNode::SEQ (both with optional FileNode::FLOW)).
@param typeName optional name of the type you store. The effect of setting this depends on the storage format.
I.e. if the format has a specification for storing type information, this parameter is used.
```

<a id="sym-710081"></a>

## cv::FileStorage::endWriteStruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 449 · prototype

```
CV_WRAP void cv::FileStorage::endWriteStruct()
```

Комментарий исходника

```
@brief Finishes writing nested structure (should pair startWriteStruct())
```

<a id="sym-710082"></a>

## cv::FileStorage::getDefaultObjectName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 455 · prototype

```
String cv::FileStorage::getDefaultObjectName(const String & filename)
```

Комментарий исходника

```
@brief Returns the normalized object name for the specified name of a file.
@param filename Name of a file
@returns The normalized object name.
```

<a id="sym-710083"></a>

## cv::FileStorage::getFormat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 460 · prototype

```
CV_WRAP int cv::FileStorage::getFormat() const
```

Комментарий исходника

```
@brief Returns the current format.
@returns The current format, see FileStorage::Mode
```

<a id="sym-710084"></a>

## cv::FileNode::FileNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 508 · prototype

```
CV_WRAP cv::FileNode::FileNode()
```

Комментарий исходника

```
@brief The constructors.

These constructors are used to create a default file node, construct it from obsolete structures or
from the another file node.
```

<a id="sym-710085"></a>

## cv::FileNode::FileNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 517 · prototype

```
cv::FileNode::FileNode(const FileStorage * fs,size_t blockIdx,size_t ofs)
```

Комментарий исходника

```
@overload
@param fs Pointer to the file storage structure.
@param blockIdx Index of the memory block where the file node is stored
@param ofs Offset in bytes from the beginning of the serialized storage

@deprecated
```

<a id="sym-710086"></a>

## cv::FileNode::FileNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 522 · prototype

```
cv::FileNode::FileNode(const FileNode & node)
```

Комментарий исходника

```
@overload
@param node File node to be used as initialization for the created file node.
```

<a id="sym-710087"></a>

## cv::FileNode::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 524 · prototype

```
FileNode & cv::FileNode::operator =(const FileNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-710088"></a>

## cv::FileNode::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 530 · prototype

```
FileNode cv::FileNode::operator [](const String & nodename) const
```

Комментарий исходника

```
@brief Returns element of a mapping node or a sequence node.
@param nodename Name of an element in the mapping node.
@returns Returns the element with the given identifier.
```

<a id="sym-710089"></a>

## cv::FileNode::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 535 · prototype

```
cv::FileNode::CV_WRAP_AS(getNode)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
@param nodename Name of an element in the mapping node.
```

<a id="sym-710090"></a>

## cv::FileNode::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 540 · prototype

```
cv::FileNode::CV_WRAP_AS(at)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
@param i Index of an element in the sequence node.
```

<a id="sym-710091"></a>

## cv::FileNode::keys

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 545 · prototype

```
CV_WRAP std::vector<String> cv::FileNode::keys() const
```

Комментарий исходника

```
@brief Returns keys of a mapping node.
@returns Keys of a mapping node.
```

<a id="sym-710092"></a>

## cv::FileNode::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 550 · prototype

```
CV_WRAP int cv::FileNode::type() const
```

Комментарий исходника

```
@brief Returns type of the node.
@returns Type of the node. See FileNode::Type
```

<a id="sym-710093"></a>

## cv::FileNode::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 553 · prototype

```
CV_WRAP bool cv::FileNode::empty() const
```

Комментарий исходника

```
! returns true if the node is empty
```

<a id="sym-710094"></a>

## cv::FileNode::isNone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 555 · prototype

```
CV_WRAP bool cv::FileNode::isNone() const
```

Комментарий исходника

```
! returns true if the node is a "none" object
```

<a id="sym-710095"></a>

## cv::FileNode::isSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 557 · prototype

```
CV_WRAP bool cv::FileNode::isSeq() const
```

Комментарий исходника

```
! returns true if the node is a sequence
```

<a id="sym-710096"></a>

## cv::FileNode::isMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 559 · prototype

```
CV_WRAP bool cv::FileNode::isMap() const
```

Комментарий исходника

```
! returns true if the node is a mapping
```

<a id="sym-710097"></a>

## cv::FileNode::isInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 561 · prototype

```
CV_WRAP bool cv::FileNode::isInt() const
```

Комментарий исходника

```
! returns true if the node is an integer
```

<a id="sym-710098"></a>

## cv::FileNode::isReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 563 · prototype

```
CV_WRAP bool cv::FileNode::isReal() const
```

Комментарий исходника

```
! returns true if the node is a floating-point number
```

<a id="sym-710099"></a>

## cv::FileNode::isString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 565 · prototype

```
CV_WRAP bool cv::FileNode::isString() const
```

Комментарий исходника

```
! returns true if the node is a text string
```

<a id="sym-710100"></a>

## cv::FileNode::isNamed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 567 · prototype

```
CV_WRAP bool cv::FileNode::isNamed() const
```

Комментарий исходника

```
! returns true if the node has a name
```

<a id="sym-710101"></a>

## cv::FileNode::name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 569 · prototype

```
CV_WRAP std::string cv::FileNode::name() const
```

Комментарий исходника

```
! returns the node name or an empty string if the node is nameless
```

<a id="sym-710102"></a>

## cv::FileNode::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 571 · prototype

```
CV_WRAP size_t cv::FileNode::size() const
```

Комментарий исходника

```
! returns the number of elements in the node, if it is a sequence or mapping, or 1 otherwise.
```

<a id="sym-710103"></a>

## cv::FileNode::rawSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 573 · prototype

```
CV_WRAP size_t cv::FileNode::rawSize() const
```

Комментарий исходника

```
! returns raw size of the FileNode in bytes
```

<a id="sym-710104"></a>

## cv::FileNode::operator int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 575 · prototype

```
cv::FileNode::operator int() const
```

Комментарий исходника

```
! returns the node content as an integer. If the node stores floating-point number, it is rounded.
```

<a id="sym-710105"></a>

## cv::FileNode::operator float

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 577 · prototype

```
cv::FileNode::operator float() const
```

Комментарий исходника

```
! returns the node content as float
```

<a id="sym-710106"></a>

## cv::FileNode::operator double

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 579 · prototype

```
cv::FileNode::operator double() const
```

Комментарий исходника

```
! returns the node content as double
```

<a id="sym-710107"></a>

## cv::FileNode::operator std::string

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 581 · function

```
cv::FileNode::operator std::string() const
```

Возвращает результат this->string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 581–581

```
581 Возвращает this->string()
```

<a id="sym-710108"></a>

## cv::FileNode::isMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 583 · prototype

```
bool cv::FileNode::isMap(int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-710109"></a>

## cv::FileNode::isSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 584 · prototype

```
bool cv::FileNode::isSeq(int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-710110"></a>

## cv::FileNode::isCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 585 · prototype

```
bool cv::FileNode::isCollection(int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-710111"></a>

## cv::FileNode::isEmptyCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 586 · prototype

```
bool cv::FileNode::isEmptyCollection(int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-710112"></a>

## cv::FileNode::isFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 587 · prototype

```
bool cv::FileNode::isFlow(int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-710113"></a>

## cv::FileNode::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 589 · prototype

```
uchar * cv::FileNode::ptr()
```

Реализация для этой записи пока не установлена.

<a id="sym-710114"></a>

## cv::FileNode::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 590 · prototype

```
const uchar * cv::FileNode::ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-710115"></a>

## cv::FileNode::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 593 · prototype

```
FileNodeIterator cv::FileNode::begin() const
```

Комментарий исходника

```
! returns iterator pointing to the first node element
```

<a id="sym-710116"></a>

## cv::FileNode::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 595 · prototype

```
FileNodeIterator cv::FileNode::end() const
```

Комментарий исходника

```
! returns iterator pointing to the element following the last node element
```

<a id="sym-710117"></a>

## cv::FileNode::readRaw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 605 · prototype

```
void cv::FileNode::readRaw(const String & fmt,void * vec,size_t len) const
```

Комментарий исходника

```
@brief Reads node elements to the buffer with the specified format.

Usually it is more convenient to use operator `>>` instead of this method.
@param fmt Specification of each array element. See @ref format_spec "format specification"
@param vec Pointer to the destination array.
@param len Number of bytes to read (buffer size limit). If it is greater than number of
remaining elements then all of them will be read.
```

<a id="sym-710118"></a>

## cv::FileNode::setValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 610 · prototype

```
void cv::FileNode::setValue(int type,const void * value,int len=-1)
```

Комментарий исходника

```
Internal method used when reading FileStorage.
Sets the type (int, real or string) and value of the previously created node.
```

<a id="sym-710119"></a>

## cv::FileNode::real

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 613 · prototype

```
CV_WRAP double cv::FileNode::real() const
```

Комментарий исходника

```
! Simplified reading API to use with bindings.
```

<a id="sym-710120"></a>

## cv::FileNode::string

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 615 · prototype

```
CV_WRAP std::string cv::FileNode::string() const
```

Комментарий исходника

```
! Simplified reading API to use with bindings.
```

<a id="sym-710121"></a>

## cv::FileNode::mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 617 · prototype

```
CV_WRAP Mat cv::FileNode::mat() const
```

Комментарий исходника

```
! Simplified reading API to use with bindings.
```

<a id="sym-710122"></a>

## cv::FileNode::FileNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 620 · prototype

```
cv::FileNode::FileNode(FileStorage::Impl * fs,size_t blockIdx,size_t ofs)
```

Комментарий исходника

```
protected:
```

<a id="sym-710123"></a>

## cv::FileNodeIterator::FileNodeIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 641 · prototype

```
cv::FileNodeIterator::FileNodeIterator()
```

Комментарий исходника

```
@brief The constructors.

These constructors are used to create a default iterator, set it to specific element in a file node
or construct it from another iterator.
```

<a id="sym-710124"></a>

## cv::FileNodeIterator::FileNodeIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 651 · prototype

```
cv::FileNodeIterator::FileNodeIterator(const FileNode & node,bool seekEnd)
```

Комментарий исходника

```
@overload
@param node File node - the collection to iterate over;
it can be a scalar (equivalent to 1-element collection) or "none" (equivalent to empty collection).
@param seekEnd - true if iterator needs to be set after the last element of the node;
that is:
node.begin() => FileNodeIterator(node, false)
node.end() => FileNodeIterator(node, true)
```

<a id="sym-710125"></a>

## cv::FileNodeIterator::FileNodeIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 656 · prototype

```
cv::FileNodeIterator::FileNodeIterator(const FileNodeIterator & it)
```

Комментарий исходника

```
@overload
@param it Iterator to be used as initialization for the created iterator.
```

<a id="sym-710126"></a>

## cv::FileNodeIterator::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 658 · prototype

```
FileNodeIterator & cv::FileNodeIterator::operator =(const FileNodeIterator & it)
```

Реализация для этой записи пока не установлена.

<a id="sym-710127"></a>

## cv::FileNodeIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 661 · prototype

```
FileNode cv::FileNodeIterator::operator *() const
```

Комментарий исходника

```
! returns the currently observed element
```

<a id="sym-710128"></a>

## cv::FileNodeIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 664 · prototype

```
FileNodeIterator & cv::FileNodeIterator::operator ++()
```

Комментарий исходника

```
! moves iterator to the next node
```

<a id="sym-710129"></a>

## cv::FileNodeIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 666 · prototype

```
FileNodeIterator cv::FileNodeIterator::operator ++(int)
```

Комментарий исходника

```
! moves iterator to the next node
```

<a id="sym-710130"></a>

## cv::FileNodeIterator::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 668 · prototype

```
FileNodeIterator & cv::FileNodeIterator::operator +=(int ofs)
```

Комментарий исходника

```
! moves iterator forward by the specified offset (possibly negative)
```

<a id="sym-710131"></a>

## cv::FileNodeIterator::readRaw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 678 · prototype

```
FileNodeIterator & cv::FileNodeIterator::readRaw(const String & fmt,void * vec,size_t len=(size_t)INT_MAX)
```

Комментарий исходника

```
@brief Reads node elements to the buffer with the specified format.

Usually it is more convenient to use operator `>>` instead of this method.
@param fmt Specification of each array element. See @ref format_spec "format specification"
@param vec Pointer to the destination array.
@param len Number of bytes to read (buffer size limit). If it is greater than number of
remaining elements then all of them will be read.
```

<a id="sym-710132"></a>

## cv::FileNodeIterator::remaining

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 682 · prototype

```
size_t cv::FileNodeIterator::remaining() const
```

Комментарий исходника

```
! returns the number of remaining (not read yet) elements
```

<a id="sym-710133"></a>

## cv::FileNodeIterator::equalTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 684 · prototype

```
bool cv::FileNodeIterator::equalTo(const FileNodeIterator & it) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710134"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 702 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,int value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710135"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 703 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,float value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710136"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 704 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,double value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710137"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 705 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,const String & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710138"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 706 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,const Mat & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710139"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 707 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,const SparseMat & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710140"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 709 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,const std::vector<KeyPoint> & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710141"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 710 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,const std::vector<DMatch> & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-710142"></a>

## cv::writeScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 713 · prototype

```
CV_EXPORTS void cv::writeScalar(FileStorage & fs,int value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 899](symbols-0711.md#sym-710177) · [строка 905](symbols-0711.md#sym-710178) · [строка 911](symbols-0711.md#sym-710179) · [строка 917](symbols-0711.md#sym-710180)

<a id="sym-710143"></a>

## cv::writeScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 714 · prototype

```
CV_EXPORTS void cv::writeScalar(FileStorage & fs,float value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 899](symbols-0711.md#sym-710177) · [строка 905](symbols-0711.md#sym-710178) · [строка 911](symbols-0711.md#sym-710179) · [строка 917](symbols-0711.md#sym-710180)

<a id="sym-710144"></a>

## cv::writeScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 715 · prototype

```
CV_EXPORTS void cv::writeScalar(FileStorage & fs,double value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 899](symbols-0711.md#sym-710177) · [строка 905](symbols-0711.md#sym-710178) · [строка 911](symbols-0711.md#sym-710179) · [строка 917](symbols-0711.md#sym-710180)

<a id="sym-710145"></a>

## cv::writeScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 716 · prototype

```
CV_EXPORTS void cv::writeScalar(FileStorage & fs,const String & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 899](symbols-0711.md#sym-710177) · [строка 905](symbols-0711.md#sym-710178) · [строка 911](symbols-0711.md#sym-710179) · [строка 917](symbols-0711.md#sym-710180)

<a id="sym-710146"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 723 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,int & value,int default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710147"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 724 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,float & value,float default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710148"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 725 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,double & value,double default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710149"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 726 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,std::string & value,const std::string & default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710150"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 727 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,Mat & mat,const Mat & default_mat=Mat ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710151"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 728 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,SparseMat & mat,const SparseMat & default_mat=SparseMat ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710152"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 730 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,std::vector<KeyPoint> & keypoints)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710153"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 731 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,std::vector<DMatch> & matches)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710154"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 733 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,KeyPoint & value,const KeyPoint & default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710155"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 734 · prototype

```
CV_EXPORTS void cv::read(const FileNode & node,DMatch & value,const DMatch & default_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-710156"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 736 · function

```
void cv::read(const FileNode & node,Point_<_Tp> & value,const Point_<_Tp> & default_value)
```

AST · строки 736–740

```
738 Объявляет — std::vector<_Tp> temp;
738 Объявляет — FileNodeIterator it = node.begin();
738 Операция — it >> temp
739 Записывает в value значение temp.size() != 2 ? default_value : Point_<_Tp>(saturate_cast<_Tp>(temp[0]), saturate_cast<_Tp>(temp[1]))
```

<a id="sym-710157"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 742 · function

```
void cv::read(const FileNode & node,Point3_<_Tp> & value,const Point3_<_Tp> & default_value)
```

AST · строки 742–747

```
744 Объявляет — std::vector<_Tp> temp;
744 Объявляет — FileNodeIterator it = node.begin();
744 Операция — it >> temp
745 Записывает в value значение temp.size() != 3 ? default_value : Point3_<_Tp>(saturate_cast<_Tp>(temp[0]), saturate_cast<_Tp>(temp[1]), saturate_cast<_Tp>(temp[2]))
```

<a id="sym-710158"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 749 · function

```
void cv::read(const FileNode & node,Size_<_Tp> & value,const Size_<_Tp> & default_value)
```

AST · строки 749–753

```
751 Объявляет — std::vector<_Tp> temp;
751 Объявляет — FileNodeIterator it = node.begin();
751 Операция — it >> temp
752 Записывает в value значение temp.size() != 2 ? default_value : Size_<_Tp>(saturate_cast<_Tp>(temp[0]), saturate_cast<_Tp>(temp[1]))
```

<a id="sym-710159"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 755 · function

```
void cv::read(const FileNode & node,Complex<_Tp> & value,const Complex<_Tp> & default_value)
```

AST · строки 755–759

```
757 Объявляет — std::vector<_Tp> temp;
757 Объявляет — FileNodeIterator it = node.begin();
757 Операция — it >> temp
758 Записывает в value значение temp.size() != 2 ? default_value : Complex<_Tp>(saturate_cast<_Tp>(temp[0]), saturate_cast<_Tp>(temp[1]))
```

<a id="sym-710160"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 761 · function

```
void cv::read(const FileNode & node,Rect_<_Tp> & value,const Rect_<_Tp> & default_value)
```

AST · строки 761–766

```
763 Объявляет — std::vector<_Tp> temp;
763 Объявляет — FileNodeIterator it = node.begin();
763 Операция — it >> temp
764 Записывает в value значение temp.size() != 4 ? default_value : Rect_<_Tp>(saturate_cast<_Tp>(temp[0]), saturate_cast<_Tp>(temp[1]), saturate_cast<_Tp>(temp[2]), saturate_cast<_Tp>(temp[3]))
```

<a id="sym-710161"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 768 · function

```
void cv::read(const FileNode & node,Vec<_Tp,cn> & value,const Vec<_Tp,cn> & default_value)
```

AST · строки 768–772

```
770 Объявляет — std::vector<_Tp> temp;
770 Объявляет — FileNodeIterator it = node.begin();
770 Операция — it >> temp
771 Записывает в value значение temp.size() != cn ? default_value : Vec<_Tp, cn>(&temp[0])
```

<a id="sym-710162"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 777 · prototype

```
cv::read(node,temp)
```

Вхождение вызова · строки 777–777

```
777 В теле другой функции вызывается read(node, temp). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-710163"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 785 · function

```
void cv::read(const FileNode & node,Scalar_<_Tp> & value,const Scalar_<_Tp> & default_value)
```

AST · строки 785–790

```
787 Объявляет — std::vector<_Tp> temp;
787 Объявляет — FileNodeIterator it = node.begin();
787 Операция — it >> temp
788 Записывает в value значение temp.size() != 4 ? default_value : Scalar_<_Tp>(saturate_cast<_Tp>(temp[0]), saturate_cast<_Tp>(temp[1]), saturate_cast<_Tp>(temp[2]), saturate_cast<_Tp>(temp[3]))
```

<a id="sym-710164"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 792 · function

```
void cv::read(const FileNode & node,Range & value,const Range & default_value)
```

AST · строки 792–797

```
794 Объявляет — Point2i temp(value.start, value.end);
794 Объявляет — const Point2i default_temp = Point2i(default_value.start, default_value.end);
795 Вызывает read(node, temp, default_temp)
796 Записывает в value.start значение temp.x
796 Записывает в value.end значение temp.y
```

<a id="sym-710165"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 804 · prototype

```
CV_EXPORTS FileStorage & cv::operator <<(FileStorage & fs,const String & str)
```

Комментарий исходника

```
@brief Writes string to a file storage.
@relates cv::FileStorage
```

<a id="sym-710166"></a>

## cv::internal::WriteStructContext::WriteStructContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 813 · prototype

```
cv::internal::WriteStructContext::WriteStructContext(FileStorage & _fs,const String & name,int flags,const String & typeName=String ())
```

Вхождение вызова · строки 813–813

```
813 В теле другой функции вызывается WriteStructContext(FileStorage& _fs, const String& name, int flags, const String& typeName = String()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-710167"></a>

## cv::internal::WriteStructContext::~WriteStructContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 814 · prototype

```
cv::internal::WriteStructContext::~WriteStructContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-710168"></a>

## cv::internal::VecWriterProxy::VecWriterProxy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 822 · function

```
cv::internal::VecWriterProxy::VecWriterProxy(FileStorage * _fs)
```

AST · строки 822–822

```
822 Инициализирует — : fs(_fs)
822 Пустое тело функции.
```

<a id="sym-710169"></a>

## cv::internal::VecWriterProxy::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 823 · function

```
void cv::internal::VecWriterProxy::operator ()(const std::vector<_Tp> & vec) const
```

AST · строки 823–828

```
825 Объявляет — size_t count = vec.size();
826 Цикл — for (size_t i = 0; i < count; i++)
827   Вызывает write(*fs, vec[i])
```

<a id="sym-710170"></a>

## cv::internal::VecWriterProxy::VecWriterProxy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 836 · function

```
cv::internal::VecWriterProxy::VecWriterProxy(FileStorage * _fs)
```

AST · строки 836–836

```
836 Инициализирует — : fs(_fs)
836 Пустое тело функции.
```

<a id="sym-710171"></a>

## cv::internal::VecWriterProxy::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 837 · function

```
void cv::internal::VecWriterProxy::operator ()(const std::vector<_Tp> & vec) const
```

AST · строки 837–842

```
839 Объявляет — int _fmt = traits::SafeFmt<_Tp>::fmt;
840 Объявляет — char fmt[] = { (char)((_fmt >> 8) + '1'), (char)_fmt, '\0' };
841 Вызывает fs->writeRaw(fmt, !vec.empty() ? (uchar*)&vec[0] : 0, vec.size() * sizeof(_Tp))
```

<a id="sym-710172"></a>

## cv::internal::VecReaderProxy::VecReaderProxy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 850 · function

```
cv::internal::VecReaderProxy::VecReaderProxy(FileNodeIterator * _it)
```

AST · строки 850–850

```
850 Инициализирует — : it(_it)
850 Пустое тело функции.
```

<a id="sym-710173"></a>

## cv::internal::VecReaderProxy::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 851 · function

```
void cv::internal::VecReaderProxy::operator ()(std::vector<_Tp> & vec,size_t count) const
```

AST · строки 851–857

```
853 Записывает в count значение std::min(count, it->remaining())
854 Вызывает vec.resize(count)
855 Цикл — for (size_t i = 0; i < count; i++, ++(*it))
856   Вызывает read(**it, vec[i], _Tp())
```

<a id="sym-710174"></a>

## cv::internal::VecReaderProxy::VecReaderProxy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 865 · function

```
cv::internal::VecReaderProxy::VecReaderProxy(FileNodeIterator * _it)
```

AST · строки 865–865

```
865 Инициализирует — : it(_it)
865 Пустое тело функции.
```

<a id="sym-710175"></a>

## cv::internal::VecReaderProxy::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 866 · function

```
void cv::internal::VecReaderProxy::operator ()(std::vector<_Tp> & vec,size_t count) const
```

AST · строки 866–878

```
868 Объявляет — size_t remaining = it->remaining();
869 Объявляет — size_t cn = DataType<_Tp>::channels;
870 Объявляет — int _fmt = traits::SafeFmt<_Tp>::fmt;
871 Вызывает CV_Assert((_fmt >> 8) < 9)
872 Объявляет — char fmt[] = { (char)((_fmt >> 8)+'1'), (char)_fmt, '\0' };
873 Вызывает CV_Assert((remaining % cn) == 0)
874 Объявляет — size_t remaining1 = remaining / cn;
875 Записывает в count значение count > remaining1 ? remaining1 : count
876 Вызывает vec.resize(count)
877 Вызывает it->readRaw(fmt, !vec.empty() ? (uchar*)&vec[0] : 0, count*sizeof(_Tp))
```

<a id="sym-710176"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 891 · function

```
void cv::write(FileStorage & fs,const _Tp & value)
```

AST · строки 891–894

```
893 Вызывает write(fs, String(), value)
```

<a id="sym-710177"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 897 · function

```
void cv::write(FileStorage & fs,const int & value)
```

Передаёт управление writeScalar с аргументами fs, value. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает writeScalar(fs, value)
```

<a id="sym-710178"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 903 · function

```
void cv::write(FileStorage & fs,const float & value)
```

Передаёт управление writeScalar с аргументами fs, value. Сам вызов записан как отдельная инструкция.

AST · строки 903–906

```
905 Вызывает writeScalar(fs, value)
```

<a id="sym-710179"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 909 · function

```
void cv::write(FileStorage & fs,const double & value)
```

Передаёт управление writeScalar с аргументами fs, value. Сам вызов записан как отдельная инструкция.

AST · строки 909–912

```
911 Вызывает writeScalar(fs, value)
```

<a id="sym-710180"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 915 · function

```
void cv::write(FileStorage & fs,const String & value)
```

Передаёт управление writeScalar с аргументами fs, value. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает writeScalar(fs, value)
```

<a id="sym-710181"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 921 · function

```
void cv::write(FileStorage & fs,const Point_<_Tp> & pt)
```

AST · строки 921–925

```
923 Вызывает write(fs, pt.x)
924 Вызывает write(fs, pt.y)
```

<a id="sym-710182"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 928 · function

```
void cv::write(FileStorage & fs,const Point3_<_Tp> & pt)
```

AST · строки 928–933

```
930 Вызывает write(fs, pt.x)
931 Вызывает write(fs, pt.y)
932 Вызывает write(fs, pt.z)
```

<a id="sym-710183"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 936 · function

```
void cv::write(FileStorage & fs,const Size_<_Tp> & sz)
```

AST · строки 936–940

```
938 Вызывает write(fs, sz.width)
939 Вызывает write(fs, sz.height)
```

<a id="sym-710184"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 943 · function

```
void cv::write(FileStorage & fs,const Complex<_Tp> & c)
```

AST · строки 943–947

```
945 Вызывает write(fs, c.re)
946 Вызывает write(fs, c.im)
```

<a id="sym-710185"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 950 · function

```
void cv::write(FileStorage & fs,const Rect_<_Tp> & r)
```

AST · строки 950–956

```
952 Вызывает write(fs, r.x)
953 Вызывает write(fs, r.y)
954 Вызывает write(fs, r.width)
955 Вызывает write(fs, r.height)
```

<a id="sym-710186"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 959 · function

```
void cv::write(FileStorage & fs,const Vec<_Tp,cn> & v)
```

AST · строки 959–963

```
961 Цикл — for(int i = 0; i < cn; i++)
962   Вызывает write(fs, v.val[i])
```

<a id="sym-710187"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 966 · function

```
void cv::write(FileStorage & fs,const Matx<_Tp,m,n> & x)
```

AST · строки 966–969

```
968 Вызывает write(fs, Mat(x))
```

<a id="sym-710188"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 972 · function

```
void cv::write(FileStorage & fs,const Scalar_<_Tp> & s)
```

AST · строки 972–978

```
974 Вызывает write(fs, s.val[0])
975 Вызывает write(fs, s.val[1])
976 Вызывает write(fs, s.val[2])
977 Вызывает write(fs, s.val[3])
```

<a id="sym-710189"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 981 · function

```
void cv::write(FileStorage & fs,const Range & r)
```

AST · строки 981–985

```
983 Вызывает write(fs, r.start)
984 Вызывает write(fs, r.end)
```

<a id="sym-710190"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 988 · function

```
void cv::write(FileStorage & fs,const std::vector<_Tp> & vec)
```

AST · строки 988–992

```
990 Объявляет — cv::internal::VecWriterProxy<_Tp, traits::SafeFmt<_Tp>::fmt != 0> w(&fs);
991 Вызывает w(vec)
```

<a id="sym-710191"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 995 · function

```
void cv::write(FileStorage & fs,const String & name,const Point_<_Tp> & pt)
```

AST · строки 995–999

```
997 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
998 Вызывает write(fs, pt)
```

<a id="sym-710192"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1002 · function

```
void cv::write(FileStorage & fs,const String & name,const Point3_<_Tp> & pt)
```

AST · строки 1002–1006

```
1004 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1005 Вызывает write(fs, pt)
```

<a id="sym-710193"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1009 · function

```
void cv::write(FileStorage & fs,const String & name,const Size_<_Tp> & sz)
```

AST · строки 1009–1013

```
1011 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1012 Вызывает write(fs, sz)
```

<a id="sym-710194"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1016 · function

```
void cv::write(FileStorage & fs,const String & name,const Complex<_Tp> & c)
```

AST · строки 1016–1020

```
1018 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1019 Вызывает write(fs, c)
```

<a id="sym-710195"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1023 · function

```
void cv::write(FileStorage & fs,const String & name,const Rect_<_Tp> & r)
```

AST · строки 1023–1027

```
1025 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1026 Вызывает write(fs, r)
```

<a id="sym-710196"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1030 · function

```
void cv::write(FileStorage & fs,const String & name,const Vec<_Tp,cn> & v)
```

AST · строки 1030–1034

```
1032 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1033 Вызывает write(fs, v)
```

<a id="sym-710197"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1037 · function

```
void cv::write(FileStorage & fs,const String & name,const Matx<_Tp,m,n> & x)
```

AST · строки 1037–1040

```
1039 Вызывает write(fs, name, Mat(x))
```

<a id="sym-710198"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1043 · function

```
void cv::write(FileStorage & fs,const String & name,const Scalar_<_Tp> & s)
```

AST · строки 1043–1047

```
1045 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1046 Вызывает write(fs, s)
```

<a id="sym-710199"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1050 · function

```
void cv::write(FileStorage & fs,const String & name,const Range & r)
```

AST · строки 1050–1054

```
1052 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1053 Вызывает write(fs, r)
```

<a id="sym-710200"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1057 · function

```
void cv::write(FileStorage & fs,const String & name,const KeyPoint & kpt)
```

AST · строки 1057–1067

```
1059 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1060 Вызывает write(fs, kpt.pt.x)
1061 Вызывает write(fs, kpt.pt.y)
1062 Вызывает write(fs, kpt.size)
1063 Вызывает write(fs, kpt.angle)
1064 Вызывает write(fs, kpt.response)
1065 Вызывает write(fs, kpt.octave)
1066 Вызывает write(fs, kpt.class_id)
```

<a id="sym-710201"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1070 · function

```
void cv::write(FileStorage & fs,const String & name,const DMatch & m)
```

AST · строки 1070–1077

```
1072 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+FileNode::FLOW);
1073 Вызывает write(fs, m.queryIdx)
1074 Вызывает write(fs, m.trainIdx)
1075 Вызывает write(fs, m.imgIdx)
1076 Вызывает write(fs, m.distance)
```

<a id="sym-710202"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1080 · function

```
void cv::write(FileStorage & fs,const String & name,const _Tp & val)
```

AST · строки 1080–1083

```
1082 Вызывает write(fs, name, static_cast<int>(val))
```

<a id="sym-710203"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1086 · function

```
void cv::write(FileStorage & fs,const String & name,const std::vector<_Tp> & vec)
```

AST · строки 1086–1090

```
1088 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ+(traits::SafeFmt<_Tp>::fmt != 0 ? FileNode::FLOW : 0));
1089 Вызывает write(fs, vec)
```

<a id="sym-710204"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1093 · function

```
void cv::write(FileStorage & fs,const String & name,const std::vector<std::vector<_Tp>> & vec)
```

AST · строки 1093–1101

```
1095 Объявляет — cv::internal::WriteStructContext ws(fs, name, FileNode::SEQ);
1096 Цикл — for(size_t i = 0; i < vec.size(); i++)
1098   Объявляет — cv::internal::WriteStructContext ws_(fs, name, FileNode::SEQ+(traits::SafeFmt<_Tp>::fmt != 0 ? FileNode::FLOW : 0));
1099   Вызывает write(fs, vec[i])
```

<a id="sym-710205"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1106 · function

```
void cv::write(FileStorage & fs,const KeyPoint & kpt)
```

AST · строки 1106–1106

```
1106 Вызывает write(fs, String(), kpt)
```

<a id="sym-710206"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1107 · function

```
void cv::write(FileStorage & fs,const DMatch & m)
```

AST · строки 1107–1107

```
1107 Вызывает write(fs, String(), m)
```

<a id="sym-710207"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1108 · function

```
void cv::write(FileStorage & fs,const std::vector<KeyPoint> & vec)
```

AST · строки 1108–1112

```
1110 Объявляет — cv::internal::VecWriterProxy<KeyPoint, 0> w(&fs);
1111 Вызывает w(vec)
```

<a id="sym-710208"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1113 · function

```
void cv::write(FileStorage & fs,const std::vector<DMatch> & vec)
```

AST · строки 1113–1118

```
1115 Объявляет — cv::internal::VecWriterProxy<DMatch, 0> w(&fs);
1116 Вызывает w(vec)
```

<a id="sym-710209"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1127 · function

```
void cv::read(const FileNode & node,bool & value,bool default_value)
```

AST · строки 1127–1132

```
1129 Объявляет — int temp;
1130 Вызывает read(node, temp, (int)default_value)
1131 Записывает в value значение temp != 0
```

<a id="sym-710210"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1135 · function

```
void cv::read(const FileNode & node,uchar & value,uchar default_value)
```

AST · строки 1135–1140

```
1137 Объявляет — int temp;
1138 Вызывает read(node, temp, (int)default_value)
1139 Записывает в value значение saturate_cast<uchar>(temp)
```

<a id="sym-710211"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1143 · function

```
void cv::read(const FileNode & node,schar & value,schar default_value)
```

AST · строки 1143–1148

```
1145 Объявляет — int temp;
1146 Вызывает read(node, temp, (int)default_value)
1147 Записывает в value значение saturate_cast<schar>(temp)
```

<a id="sym-710212"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1151 · function

```
void cv::read(const FileNode & node,ushort & value,ushort default_value)
```

AST · строки 1151–1156

```
1153 Объявляет — int temp;
1154 Вызывает read(node, temp, (int)default_value)
1155 Записывает в value значение saturate_cast<ushort>(temp)
```

<a id="sym-710213"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1159 · function

```
void cv::read(const FileNode & node,short & value,short default_value)
```

AST · строки 1159–1164

```
1161 Объявляет — int temp;
1162 Вызывает read(node, temp, (int)default_value)
1163 Записывает в value значение saturate_cast<short>(temp)
```

<a id="sym-710214"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1167 · function

```
void cv::read(FileNodeIterator & it,std::vector<_Tp> & vec,size_t maxCount=(size_t)INT_MAX)
```

AST · строки 1167–1171

```
1169 Объявляет — cv::internal::VecReaderProxy<_Tp, traits::SafeFmt<_Tp>::fmt != 0> r(&it);
1170 Вызывает r(vec, maxCount)
```

<a id="sym-710215"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1174 · function

```
void cv::read(const FileNode & node,_Tp & value,const _Tp & default_value=static_cast<_Tp> (0))
```

AST · строки 1174–1179

```
1176 Объявляет — int temp;
1177 Вызывает read(node, temp, static_cast<int>(default_value))
1178 Записывает в value значение static_cast<_Tp>(temp)
```

<a id="sym-710216"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1182 · function

```
void cv::read(const FileNode & node,std::vector<_Tp> & vec,const std::vector<_Tp> & default_value=std::vector<_Tp> ())
```

AST · строки 1182–1191

```
1184 Если (node.empty())
1185   Записывает в vec значение default_value
1186 Иначе
1188   Объявляет — FileNodeIterator it = node.begin();
1189   Вызывает read( it, vec )
```

<a id="sym-710217"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1194 · function

```
void cv::read(const FileNode & node,std::vector<KeyPoint> & vec,const std::vector<KeyPoint> & default_value)
```

AST · строки 1194–1200

```
1196 Если (node.empty())
1197   Записывает в vec значение default_value
1198 Иначе
1199   Вызывает read(node, vec)
```

<a id="sym-710218"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1203 · function

```
void cv::read(const FileNode & node,std::vector<DMatch> & vec,const std::vector<DMatch> & default_value)
```

AST · строки 1203–1209

```
1205 Если (node.empty())
1206   Записывает в vec значение default_value
1207 Иначе
1208   Вызывает read(node, vec)
```

<a id="sym-710219"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1219 · function

```
FileStorage & cv::operator <<(FileStorage & fs,const _Tp & value)
```

Границы Ctags · строки 1219–1229

```
1221 Если ( !fs.isOpened() )
1222   Возвращает fs
1223 Если ( fs.state == FileStorage::NAME_EXPECTED + FileStorage::INSIDE_MAP )
1224   Вызывает CV_Error( Error::StsError, "No element name has been given" )
1225 Вызывает write( fs, fs.elname, value )
1226 Если ( fs.state & FileStorage::INSIDE_MAP )
1227   Записывает в fs.state значение FileStorage::NAME_EXPECTED + FileStorage::INSIDE_MAP
1228 Возвращает fs
```

<a id="sym-710220"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1234 · function

```
FileStorage & cv::operator <<(FileStorage & fs,const char * str)
```

Границы Ctags · строки 1234–1237

```
1236 Возвращает (fs << String(str))
```

<a id="sym-710221"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1242 · function

```
FileStorage & cv::operator <<(FileStorage & fs,char * value)
```

Границы Ctags · строки 1242–1245

```
1244 Возвращает (fs << String(value))
```

<a id="sym-710222"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1255 · function

```
FileNodeIterator & cv::operator >>(FileNodeIterator & it,_Tp & value)
```

Границы Ctags · строки 1255–1259

```
1257 Вызывает read( *it, value, _Tp())
1258 Возвращает ++it
```

<a id="sym-710223"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1264 · function

```
FileNodeIterator & cv::operator >>(FileNodeIterator & it,std::vector<_Tp> & vec)
```

Границы Ctags · строки 1264–1269

```
1266 Объявляет — cv::internal::VecReaderProxy<_Tp, traits::SafeFmt<_Tp>::fmt != 0> r(&it);
1267 Вызывает r(vec, (size_t)INT_MAX)
1268 Возвращает it
```

<a id="sym-710224"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1279 · function

```
void cv::operator >>(const FileNode & n,_Tp & value)
```

AST · строки 1279–1282

```
1281 Вызывает read( n, value, _Tp())
```

<a id="sym-710225"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1287 · function

```
void cv::operator >>(const FileNode & n,std::vector<_Tp> & vec)
```

AST · строки 1287–1291

```
1289 Объявляет — FileNodeIterator it = n.begin();
1290 Операция — it >> vec
```

<a id="sym-710226"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1297 · function

```
void cv::operator >>(const FileNode & n,KeyPoint & kpt)
```

AST · строки 1297–1301

```
1299 Объявляет — FileNodeIterator it = n.begin();
1300 Операция — it >> kpt.pt.x >> kpt.pt.y >> kpt.size >> kpt.angle >> kpt.response >> kpt.octave >> kpt.class_id
```

<a id="sym-710227"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1305 · function

```
void cv::operator >>(const FileNode & n,std::vector<KeyPoint> & vec)
```

Передаёт управление read с аргументами n, vec. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1308

```
1307 Вызывает read(n, vec)
```

<a id="sym-710228"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1310 · function

```
void cv::operator >>(const FileNode & n,std::vector<DMatch> & vec)
```

Передаёт управление read с аргументами n, vec. Сам вызов записан как отдельная инструкция.

AST · строки 1310–1313

```
1312 Вызывает read(n, vec)
```

<a id="sym-710229"></a>

## cv::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1320 · function

```
void cv::operator >>(const FileNode & n,DMatch & m)
```

AST · строки 1320–1324

```
1322 Объявляет — FileNodeIterator it = n.begin();
1323 Операция — it >> m.queryIdx >> m.trainIdx >> m.imgIdx >> m.distance
```

<a id="sym-710230"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1331 · prototype

```
CV_EXPORTS bool cv::operator ==(const FileNodeIterator & it1,const FileNodeIterator & it2)
```

Реализация для этой записи пока не установлена.

<a id="sym-710231"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1332 · prototype

```
CV_EXPORTS bool cv::operator !=(const FileNodeIterator & it1,const FileNodeIterator & it2)
```

Реализация для этой записи пока не установлена.

<a id="sym-710232"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1335 · function

```
ptrdiff_t cv::operator -(const FileNodeIterator & it1,const FileNodeIterator & it2)
```

AST · строки 1335–1338

```
1337 Возвращает it2.remaining() - it1.remaining()
```

<a id="sym-710233"></a>

## cv::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/persistence.hpp, строка 1341 · function

```
bool cv::operator <(const FileNodeIterator & it1,const FileNodeIterator & it2)
```

AST · строки 1341–1344

```
1343 Возвращает it1.remaining() > it2.remaining()
```

<a id="sym-710234"></a>

## cv::DefaultDeleter::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 52 · function

```
void cv::DefaultDeleter::operator () (Y * p) const
```

AST · строки 52–55

```
54 Операция — delete p
```

<a id="sym-710235"></a>

## cv::detail::PtrOwner::PtrOwner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 62 · function

```
cv::detail::PtrOwner::PtrOwner()
```

AST · строки 62–63

```
62 Инициализирует — : refCount(1)
63 Пустое тело функции.
```

<a id="sym-710236"></a>

## cv::detail::PtrOwner::incRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 65 · function

```
void cv::detail::PtrOwner::incRef()
```

Передаёт управление CV_XADD с аргументами &refCount, 1. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает CV_XADD(&refCount, 1)
```

<a id="sym-710237"></a>

## cv::detail::PtrOwner::decRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 70 · function

```
void cv::detail::PtrOwner::decRef()
```

AST · строки 70–73

```
72 Если (CV_XADD(&refCount, -1) == 1)
72   Вызывает deleteSelf()
```

<a id="sym-710238"></a>

## cv::detail::PtrOwner::~PtrOwner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 78 · function

```
cv::detail::PtrOwner::~PtrOwner()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-710239"></a>

## cv::detail::PtrOwner::deleteSelf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 81 · prototype

```
void cv::detail::PtrOwner::deleteSelf()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-710240"></a>

## cv::detail::PtrOwner::PtrOwner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 87 · prototype

```
cv::detail::PtrOwner::PtrOwner(const PtrOwner &)
```

Комментарий исходника

```
noncopyable
```

<a id="sym-710241"></a>

## cv::detail::PtrOwner::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 88 · prototype

```
PtrOwner & cv::detail::PtrOwner::operator =(const PtrOwner &)
```

Реализация для этой записи пока не установлена.

<a id="sym-710242"></a>

## cv::detail::PtrOwnerImpl::PtrOwnerImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 94 · function

```
cv::detail::PtrOwnerImpl::PtrOwnerImpl(Y * p,D d)
```

AST · строки 94–95

```
94 Инициализирует — : owned(p), deleter(d)
95 Пустое тело функции.
```

<a id="sym-710243"></a>

## cv::detail::PtrOwnerImpl::deleteSelf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 97 · function

```
void cv::detail::PtrOwnerImpl::deleteSelf()
```

AST · строки 97–101

```
99 Вызывает deleter(owned)
100 Операция — delete this
```

<a id="sym-710244"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 112 · function

```
cv::Ptr::Ptr()
```

AST · строки 112–113

```
112 Инициализирует — : owner(NULL), stored(NULL)
113 Пустое тело функции.
```

<a id="sym-710245"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 117 · function

```
cv::Ptr::Ptr(Y * p)
```

AST · строки 117–122

```
118 Инициализирует — : owner(p ? new detail::PtrOwnerImpl<Y, DefaultDeleter<Y> >(p, DefaultDeleter<Y>()) : NULL), stored(p)
122 Пустое тело функции.
```

<a id="sym-710246"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 126 · function

```
cv::Ptr::Ptr(Y * p,D d)
```

AST · строки 126–131

```
127 Инициализирует — : owner(p ? new detail::PtrOwnerImpl<Y, D>(p, d) : NULL), stored(p)
131 Пустое тело функции.
```

<a id="sym-710247"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 134 · function

```
cv::Ptr::Ptr(const Ptr & o)
```

AST · строки 134–137

```
134 Инициализирует — : owner(o.owner), stored(o.stored)
136 Если (owner)
136   Вызывает owner->incRef()
```

<a id="sym-710248"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 141 · function

```
cv::Ptr::Ptr(const Ptr<Y> & o)
```

AST · строки 141–144

```
141 Инициализирует — : owner(o.owner), stored(o.stored)
143 Если (owner)
143   Вызывает owner->incRef()
```

<a id="sym-710249"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 148 · function

```
cv::Ptr::Ptr(const Ptr<Y> & o,T * p)
```

AST · строки 148–151

```
148 Инициализирует — : owner(o.owner), stored(p)
150 Если (owner)
150   Вызывает owner->incRef()
```

<a id="sym-710250"></a>

## cv::Ptr::~Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 154 · function

```
cv::Ptr::~Ptr()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает release()
```

<a id="sym-710251"></a>

## cv::Ptr::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 160 · function

```
Ptr<T> & cv::Ptr::operator =(const Ptr<T> & o)
```

Границы Ctags · строки 160–164

```
162 Вызывает Ptr(o).swap(*this)
163 Возвращает *this
```

<a id="sym-710252"></a>

## cv::Ptr::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 168 · function

```
Ptr<T> & cv::Ptr::operator =(const Ptr<Y> & o)
```

Границы Ctags · строки 168–172

```
170 Вызывает Ptr(o).swap(*this)
171 Возвращает *this
```

<a id="sym-710253"></a>

## cv::Ptr::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 175 · function

```
void cv::Ptr::release()
```

AST · строки 175–180

```
177 Если (owner)
177   Вызывает owner->decRef()
178 Записывает в owner значение NULL
179 Записывает в stored значение NULL
```

<a id="sym-710254"></a>

## cv::Ptr::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 184 · function

```
void cv::Ptr::reset(Y * p)
```

AST · строки 184–187

```
186 Вызывает Ptr(p).swap(*this)
```

<a id="sym-710255"></a>

## cv::Ptr::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 191 · function

```
void cv::Ptr::reset(Y * p,D d)
```

AST · строки 191–194

```
193 Вызывает Ptr(p, d).swap(*this)
```

<a id="sym-710256"></a>

## cv::Ptr::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 197 · function

```
void cv::Ptr::swap(Ptr<T> & o)
```

AST · строки 197–201

```
199 Вызывает std::swap(owner, o.owner)
200 Вызывает std::swap(stored, o.stored)
```

<a id="sym-710257"></a>

## cv::Ptr::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 204 · function

```
T * cv::Ptr::get() const
```

AST · строки 204–207

```
206 Возвращает stored
```

<a id="sym-710258"></a>

## cv::Ptr::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 210 · function

```
detail::RefOrVoid<T>::type cv::Ptr::operator *() const
```

AST · строки 210–213

```
212 Возвращает *stored
```

<a id="sym-710259"></a>

## cv::Ptr::operator ->

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 216 · function

```
T * cv::Ptr::operator ->() const
```

AST · строки 216–219

```
218 Возвращает stored
```

<a id="sym-710260"></a>

## cv::Ptr::operator T*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 222 · function

```
cv::Ptr::operator T*() const
```

Границы Ctags · строки 222–225

```
224 Возвращает stored
```

<a id="sym-710261"></a>

## cv::Ptr::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 229 · function

```
bool cv::Ptr::empty() const
```

Возвращает результат применения оператора ! к stored.

AST · строки 229–232

```
231 Возвращает !stored
```

<a id="sym-710262"></a>

## cv::Ptr::staticCast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 236 · function

```
Ptr<Y> cv::Ptr::staticCast() const
```

AST · строки 236–239

```
238 Возвращает Ptr<Y>(*this, static_cast<Y*>(stored))
```

<a id="sym-710263"></a>

## cv::Ptr::constCast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 243 · function

```
Ptr<Y> cv::Ptr::constCast() const
```

AST · строки 243–246

```
245 Возвращает Ptr<Y>(*this, const_cast<Y*>(stored))
```

<a id="sym-710264"></a>

## cv::Ptr::dynamicCast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 250 · function

```
Ptr<Y> cv::Ptr::dynamicCast() const
```

AST · строки 250–253

```
252 Возвращает Ptr<Y>(*this, dynamic_cast<Y*>(stored))
```

<a id="sym-710265"></a>

## cv::Ptr::Ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 258 · function

```
cv::Ptr::Ptr(Ptr && o)
```

AST · строки 258–262

```
258 Инициализирует — : owner(o.owner), stored(o.stored)
260 Записывает в o.owner значение NULL
261 Записывает в o.stored значение NULL
```

<a id="sym-710266"></a>

## cv::Ptr::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 265 · function

```
Ptr<T> & cv::Ptr::operator =(Ptr<T> && o)
```

Границы Ctags · строки 265–276

```
267 Если (this == &o)
268   Возвращает *this
270 Вызывает release()
271 Записывает в owner значение o.owner
272 Записывает в stored значение o.stored
273 Записывает в o.owner значение NULL
274 Записывает в o.stored значение NULL
275 Возвращает *this
```

<a id="sym-710267"></a>

## cv::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 282 · function

```
void cv::swap(Ptr<T> & ptr1,Ptr<T> & ptr2)
```

Передаёт управление ptr1.swap с аргументами ptr2. Сам вызов записан как отдельная инструкция.

AST · строки 282–284

```
283 Вызывает ptr1.swap(ptr2)
```

<a id="sym-710268"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 287 · function

```
bool cv::operator ==(const Ptr<T> & ptr1,const Ptr<T> & ptr2)
```

AST · строки 287–290

```
289 Возвращает ptr1.get() == ptr2.get()
```

<a id="sym-710269"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 293 · function

```
bool cv::operator !=(const Ptr<T> & ptr1,const Ptr<T> & ptr2)
```

AST · строки 293–296

```
295 Возвращает ptr1.get() != ptr2.get()
```

<a id="sym-710270"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 299 · function

```
Ptr<T> cv::makePtr()
```

AST · строки 299–302

```
301 Возвращает Ptr<T>(new T())
```

<a id="sym-710271"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 305 · function

```
Ptr<T> cv::makePtr(const A1 & a1)
```

AST · строки 305–308

```
307 Возвращает Ptr<T>(new T(a1))
```

<a id="sym-710272"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 311 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2)
```

AST · строки 311–314

```
313 Возвращает Ptr<T>(new T(a1, a2))
```

<a id="sym-710273"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 317 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3)
```

AST · строки 317–320

```
319 Возвращает Ptr<T>(new T(a1, a2, a3))
```

<a id="sym-710274"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 323 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4)
```

AST · строки 323–326

```
325 Возвращает Ptr<T>(new T(a1, a2, a3, a4))
```

<a id="sym-710275"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 329 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5)
```

AST · строки 329–332

```
331 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5))
```

<a id="sym-710276"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 335 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6)
```

AST · строки 335–338

```
337 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6))
```

<a id="sym-710277"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 341 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7)
```

AST · строки 341–344

```
343 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6, a7))
```

<a id="sym-710278"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 347 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8)
```

AST · строки 347–350

```
349 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6, a7, a8))
```

<a id="sym-710279"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 353 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9)
```

AST · строки 353–356

```
355 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6, a7, a8, a9))
```

<a id="sym-710280"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 359 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9,const A10 & a10)
```

AST · строки 359–362

```
361 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10))
```

<a id="sym-710281"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 365 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9,const A10 & a10,const A11 & a11)
```

AST · строки 365–368

```
367 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11))
```

<a id="sym-710282"></a>

## cv::makePtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ptr.inl.hpp, строка 371 · function

```
Ptr<T> cv::makePtr(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9,const A10 & a10,const A11 & a11,const A12 & a12)
```

AST · строки 371–374

```
373 Возвращает Ptr<T>(new T(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12))
```

<a id="sym-710283"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 133 · prototype

```
std::ostream & cv::operator <<(std::ostream &,const Quat<_Tp> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-710284"></a>

## cv::Quat::Quat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 218 · prototype

```
cv::Quat::Quat()
```

[Разбор связанной реализации](symbols-0711.md#sym-710370)

<a id="sym-710285"></a>

## cv::Quat::Quat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 223 · prototype

```
cv::Quat::Quat(const Vec<_Tp,4> & coeff)
```

Комментарий исходника

```
@brief From Vec4d or Vec4f.
```

<a id="sym-710286"></a>

## cv::Quat::Quat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 228 · prototype

```
cv::Quat::Quat(_Tp w,_Tp x,_Tp y,_Tp z)
```

Комментарий исходника

```
@brief from four numbers.
```

<a id="sym-710287"></a>

## cv::Quat::createFromAngleAxis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 236 · prototype

```
Quat<_Tp> cv::Quat::createFromAngleAxis(const _Tp angle,const Vec<_Tp,3> & axis)
```

Комментарий исходника

```
@brief from an angle, axis. Axis will be normalized in this function. And
it generates
\f[q = [\cos\psi, u_x\sin\psi,u_y\sin\psi,  u_z\sin\psi].\f]
where \f$\psi = \frac{\theta}{2}\f$, \f$\theta\f$ is the rotation angle.
```

<a id="sym-710288"></a>

## cv::Quat::createFromRotMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 241 · prototype

```
Quat<_Tp> cv::Quat::createFromRotMat(InputArray R)
```

Комментарий исходника

```
@brief from a 3x3 rotation matrix.
```

<a id="sym-710289"></a>

## cv::Quat::createFromRvec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 261 · prototype

```
Quat<_Tp> cv::Quat::createFromRvec(InputArray rvec)
```

Комментарий исходника

```
@brief from a rotation vector
\f$r\f$ has the form \f$\theta \cdot \boldsymbol{u}\f$, where \f$\theta\f$
represents rotation angle and \f$\boldsymbol{u}\f$ represents normalized rotation axis.

Angle and axis could be easily derived as:
\f[
\begin{equation}
\begin{split}
\psi &= ||r||\\
\boldsymbol{u} &= \frac{r}{\theta}
\end{split}
\end{equation}
\f]
Then a quaternion can be calculated by
 \f[q = [\cos\psi, \boldsymbol{u}\sin\psi]\f]
 where \f$\psi = \theta / 2 \f$
```

<a id="sym-710290"></a>

## cv::Quat::createFromEulerAngles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 278 · prototype

```
Quat<_Tp> cv::Quat::createFromEulerAngles(const Vec<_Tp,3> & angles,QuatEnum::EulerAnglesType eulerAnglesType)
```

Комментарий исходника

```
@brief
from Euler angles

A quaternion can be generated from Euler angles by combining the quaternion representations of the Euler rotations.

For example, if we use intrinsic rotations in the order of X-Y-Z,\f$\theta_1 \f$ is rotation around the X-axis, \f$\theta_2 \f$ is rotation around the Y-axis,
\f$\theta_3 \f$ is rotation around the Z-axis. The final quaternion q can be calculated by

\f[ {q} = q_{X, \theta_1}  q_{Y, \theta_2} q_{Z, \theta_3}\f]
where \f$ q_{X, \theta_1} \f$ is created from @ref createFromXRot,  \f$ q_{Y, \theta_2} \f$ is created from @ref createFromYRot,
 \f$ q_{Z, \theta_3} \f$ is created from @ref createFromZRot.
@param angles the Euler angles in a vector of length 3
@param eulerAnglesType the convertion Euler angles type
```

<a id="sym-710291"></a>

## cv::Quat::createFromYRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 284 · prototype

```
Quat<_Tp> cv::Quat::createFromYRot(const _Tp theta)
```

Комментарий исходника

```
@brief get a quaternion from a rotation about the Y-axis by \f$\theta\f$ .
\f[q = \cos(\theta/2)+0 i+ sin(\theta/2) j +0k \f]
```

<a id="sym-710292"></a>

## cv::Quat::createFromXRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 290 · prototype

```
Quat<_Tp> cv::Quat::createFromXRot(const _Tp theta)
```

Комментарий исходника

```
@brief get a quaternion from a rotation about the X-axis by \f$\theta\f$ .
\f[q = \cos(\theta/2)+sin(\theta/2) i +0 j +0 k \f]
```

<a id="sym-710293"></a>

## cv::Quat::createFromZRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 296 · prototype

```
Quat<_Tp> cv::Quat::createFromZRot(const _Tp theta)
```

Комментарий исходника

```
@brief get a quaternion from a rotation about the Z-axis by \f$\theta\f$.
\f[q = \cos(\theta/2)+0 i +0 j +sin(\theta/2) k \f]
```

<a id="sym-710294"></a>

## cv::Quat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 312 · prototype

```
_Tp cv::Quat::at(size_t index) const
```

Комментарий исходника

```
@brief a way to get element.
@param index over a range [0, 3].

A quaternion q

q.at(0) is equivalent to q.w,

q.at(1) is equivalent to q.x,

q.at(2) is equivalent to q.y,

q.at(3) is equivalent to q.z.
```

<a id="sym-710295"></a>

## cv::Quat::conjugate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 318 · prototype

```
Quat<_Tp> cv::Quat::conjugate() const
```

Комментарий исходника

```
@brief return the conjugate of this quaternion.
\f[q.conjugate() = (w, -x, -y, -z).\f]
```

<a id="sym-710296"></a>

## cv::Quat::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 347 · prototype

```
Quat<_Tp> cv::Quat::exp() const
```

Комментарий исходника

````
@brief return the value of exponential value.
\f[\exp(q) = e^w (\cos||\boldsymbol{v}||+ \frac{v}{||\boldsymbol{v}||}\sin||\boldsymbol{v}||)\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q{1,2,3,4};
cout << q.exp() << endl;
```
````

<a id="sym-710297"></a>

## cv::Quat::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 381 · prototype

```
Quat<_Tp> cv::Quat::log(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief return the value of logarithm function.
 \f[\ln(q) = \ln||q|| + \frac{\boldsymbol{v}}{||\boldsymbol{v}||}\arccos\frac{w}{||q||}\f].
where \f$\boldsymbol{v} = [x, y, z].\f$
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and this function will save some computations.

For example
```
Quatd q(1,2,3,4);
q.log();

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
Quatd q1(1,2,3,4);
q1.normalize().log(assumeUnit);
```
````

<a id="sym-710298"></a>

## cv::Quat::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 424 · prototype

```
Quat<_Tp> cv::Quat::power(const _Tp x,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief return the value of power function with index \f$x\f$.
\f[q^x = ||q||(\cos(x\theta) + \boldsymbol{u}\sin(x\theta))).\f]
@param x index of exponentiation.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and this function will save some computations.

For example
```
Quatd q(1,2,3,4);
q.power(2.0);

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
double angle = CV_PI;
Vec3d axis{0, 0, 1};
Quatd q1 = Quatd::createFromAngleAxis(angle, axis); //generate a unit quat by axis and angle
q1.power(2.0, assumeUnit); //This assumeUnt means q1 is a unit quaternion
```
````

<a id="sym-710299"></a>

## cv::Quat::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 458 · prototype

```
Quat<_Tp> cv::Quat::sqrt(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief return \f$\sqrt{q}\f$.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and this function will save some computations.

For example
```
Quatf q(1,2,3,4);
q.sqrt();

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
q = {1,0,0,0};
q.sqrt(assumeUnit); //This assumeUnit means q is a unit quaternion
```
````

<a id="sym-710300"></a>

## cv::Quat::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 498 · prototype

```
Quat<_Tp> cv::Quat::power(const Quat<_Tp> & q,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief return the value of power function with quaternion \f$q\f$.
\f[p^q = e^{q\ln(p)}.\f]
@param q index quaternion of power function.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and this function will save some computations.

For example
```
Quatd p(1,2,3,4);
Quatd q(5,6,7,8);
p.power(q);

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
p = p.normalize();
p.power(q, assumeUnit); //This assumeUnit means p is a unit quaternion
```
````

<a id="sym-710301"></a>

## cv::Quat::crossProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 529 · prototype

```
Quat<_Tp> cv::Quat::crossProduct(const Quat<_Tp> & q) const
```

Комментарий исходника

````
@brief return the crossProduct between \f$p = (a, b, c, d) = (a, \boldsymbol{u})\f$ and \f$q = (w, x, y, z) = (w, \boldsymbol{v})\f$.
\f[p \times q = \frac{pq- qp}{2}.\f]
\f[p \times q = \boldsymbol{u} \times \boldsymbol{v}.\f]
\f[p \times q = (cz-dy)i + (dx-bz)j + (by-xc)k. \f]

For example
```
Quatd q{1,2,3,4};
Quatd p{5,6,7,8};
p.crossProduct(q)
```
````

<a id="sym-710302"></a>

## cv::Quat::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 535 · prototype

```
_Tp cv::Quat::norm() const
```

Комментарий исходника

```
@brief return the norm of quaternion.
\f[||q|| = \sqrt{w^2 + x^2 + y^2 + z^2}.\f]
```

<a id="sym-710303"></a>

## cv::Quat::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 542 · prototype

```
Quat<_Tp> cv::Quat::normalize() const
```

Комментарий исходника

```
@brief return a normalized \f$p\f$.
\f[p = \frac{q}{||q||}\f]
where \f$p\f$ satisfies \f$(p.x)^2 + (p.y)^2 + (p.z)^2 + (p.w)^2 = 1.\f$
```

<a id="sym-710304"></a>

## cv::Quat::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 578 · prototype

```
Quat<_Tp> cv::Quat::inv(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief return \f$q^{-1}\f$ which is an inverse of \f$q\f$
satisfying \f$q * q^{-1} = 1\f$.
@param assumeUnit if QUAT_ASSUME_UNIT, quaternion q assume to be a unit quaternion and this function will save some computations.

For example
```
Quatd q(1,2,3,4);
q.inv();

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
q = q.normalize();
q.inv(assumeUnit);  //assumeUnit means p is a unit quaternion
```
````

<a id="sym-710305"></a>

## cv::Quat::sinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 606 · prototype

```
Quat<_Tp> cv::Quat::sinh() const
```

Комментарий исходника

````
@brief return sinh value of this quaternion, sinh could be calculated as:
\f$\sinh(p) = \sin(w)\cos(||\boldsymbol{v}||) + \cosh(w)\frac{v}{||\boldsymbol{v}||}\sin||\boldsymbol{v}||\f$
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.sinh();
```
````

<a id="sym-710306"></a>

## cv::Quat::cosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 634 · prototype

```
Quat<_Tp> cv::Quat::cosh() const
```

Комментарий исходника

````
@brief return cosh value of this quaternion, cosh could be calculated as:
\f[\cosh(p) = \cosh(w) * \cos(||\boldsymbol{v}||) + \sinh(w)\frac{\boldsymbol{v}}{||\boldsymbol{v}||}sin(||\boldsymbol{v}||)\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.cosh();
```
````

<a id="sym-710307"></a>

## cv::Quat::tanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 662 · prototype

```
Quat<_Tp> cv::Quat::tanh() const
```

Комментарий исходника

````
@brief return tanh value of this quaternion, tanh could be calculated as:
\f[ \tanh(q) = \frac{\sinh(q)}{\cosh(q)}.\f]

For example
```
Quatd q(1,2,3,4);
q.tanh();
```
@sa sinh, cosh
````

<a id="sym-710308"></a>

## cv::Quat::sin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 690 · prototype

```
Quat<_Tp> cv::Quat::sin() const
```

[Одноимённые определения макроса](macros.md#macro-2343)

Комментарий исходника

````
@brief return sin value of this quaternion, sin could be calculated as:
\f[\sin(p) = \sin(w) * \cosh(||\boldsymbol{v}||) + \cos(w)\frac{\boldsymbol{v}}{||\boldsymbol{v}||}\sinh(||\boldsymbol{v}||)\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.sin();
```
````

<a id="sym-710309"></a>

## cv::Quat::cos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 718 · prototype

```
Quat<_Tp> cv::Quat::cos() const
```

[Одноимённые определения макроса](macros.md#macro-2278)

Комментарий исходника

````
@brief return cos value of this quaternion, cos could be calculated as:
\f[\cos(p) = \cos(w) * \cosh(||\boldsymbol{v}||) - \sin(w)\frac{\boldsymbol{v}}{||\boldsymbol{v}||}\sinh(||\boldsymbol{v}||)\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.cos();
```
````

<a id="sym-710310"></a>

## cv::Quat::tan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 744 · prototype

```
Quat<_Tp> cv::Quat::tan() const
```

Комментарий исходника

````
@brief return tan value of this quaternion, tan could be calculated as:
\f[\tan(q) = \frac{\sin(q)}{\cos(q)}.\f]

For example
```
Quatd q(1,2,3,4);
q.tan();
```
````

<a id="sym-710311"></a>

## cv::Quat::asin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 772 · prototype

```
Quat<_Tp> cv::Quat::asin() const
```

Комментарий исходника

````
@brief return arcsin value of this quaternion, arcsin could be calculated as:
\f[\arcsin(q) = -\frac{\boldsymbol{v}}{||\boldsymbol{v}||}arcsinh(q\frac{\boldsymbol{v}}{||\boldsymbol{v}||})\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.asin();
```
````

<a id="sym-710312"></a>

## cv::Quat::acos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 800 · prototype

```
Quat<_Tp> cv::Quat::acos() const
```

Комментарий исходника

````
@brief return arccos value of this quaternion, arccos could be calculated as:
\f[\arccos(q) = -\frac{\boldsymbol{v}}{||\boldsymbol{v}||}arccosh(q)\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.acos();
```
````

<a id="sym-710313"></a>

## cv::Quat::atan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 828 · prototype

```
Quat<_Tp> cv::Quat::atan() const
```

Комментарий исходника

````
@brief return arctan value of this quaternion, arctan could be calculated as:
\f[\arctan(q) = -\frac{\boldsymbol{v}}{||\boldsymbol{v}||}arctanh(q\frac{\boldsymbol{v}}{||\boldsymbol{v}||})\f]
where \f$\boldsymbol{v} = [x, y, z].\f$

For example
```
Quatd q(1,2,3,4);
q.atan();
```
````

<a id="sym-710314"></a>

## cv::Quat::asinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 854 · prototype

```
Quat<_Tp> cv::Quat::asinh() const
```

Комментарий исходника

````
@brief return arcsinh value of this quaternion, arcsinh could be calculated as:
\f[arcsinh(q) = \ln(q + \sqrt{q^2 + 1})\f].

For example
```
Quatd q(1,2,3,4);
q.asinh();
```
````

<a id="sym-710315"></a>

## cv::Quat::acosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 880 · prototype

```
Quat<_Tp> cv::Quat::acosh() const
```

Комментарий исходника

````
@brief return arccosh value of this quaternion, arccosh could be calculated as:
\f[arcosh(q) = \ln(q + \sqrt{q^2 - 1})\f].

For example
```
Quatd q(1,2,3,4);
q.acosh();
```
````

<a id="sym-710316"></a>

## cv::Quat::atanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 906 · prototype

```
Quat<_Tp> cv::Quat::atanh() const
```

Комментарий исходника

````
@brief return arctanh value of this quaternion, arctanh could be calculated as:
\f[arcsinh(q) = \frac{\ln(q + 1) - \ln(1 - q)}{2}\f].

For example
```
Quatd q(1,2,3,4);
q.atanh();
```
````

<a id="sym-710317"></a>

## cv::Quat::isNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 915 · prototype

```
bool cv::Quat::isNormal(_Tp eps=CV_QUAT_EPS) const
```

Комментарий исходника

```
@brief return true if this quaternion is a unit quaternion.
@param eps tolerance scope of normalization. The eps could be defined as

\f[eps = |1 - dotValue|\f] where \f[dotValue = (this.w^2 + this.x^2 + this,y^2 + this.z^2).\f]
And this function will consider it is normalized when the dotValue over a range \f$[1-eps, 1+eps]\f$.
```

<a id="sym-710318"></a>

## cv::Quat::assertNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 922 · prototype

```
void cv::Quat::assertNormal(_Tp eps=CV_QUAT_EPS) const
```

Комментарий исходника

```
@brief to throw an error if this quaternion is not a unit quaternion.
@param eps tolerance scope of normalization.
@sa isNormal
```

<a id="sym-710319"></a>

## cv::Quat::toRotMat3x3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 956 · prototype

```
Matx<_Tp,3,3> cv::Quat::toRotMat3x3(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief transform a quaternion to a 3x3 rotation matrix.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and
this function will save some computations. Otherwise, this function will normalize this
quaternion at first then do the transformation.

@note Matrix A which is to be rotated should have the form
\f[\begin{bmatrix}
x_0& x_1& x_2&...&x_n\\
y_0& y_1& y_2&...&y_n\\
z_0& z_1& z_2&...&z_n
\end{bmatrix}\f]
where the same subscript represents a point. The shape of A assume to be [3, n]
The points matrix A can be rotated by toRotMat3x3() * A.
The result has 3 rows and n columns too.

For example
```
double angle = CV_PI;
Vec3d axis{0,0,1};
Quatd q_unit = Quatd::createFromAngleAxis(angle, axis); //quaternion could also be get by interpolation by two or more quaternions.

//assume there is two points (1,0,0) and (1,0,1) to be rotated
Mat pointsA = (Mat_<double>(2, 3) << 1,0,0,1,0,1);
//change the shape
pointsA = pointsA.t();
// rotate 180 degrees around the z axis
Mat new_point = q_unit.toRotMat3x3() * pointsA;
// print two points
cout << new_point << endl;
```
````

<a id="sym-710320"></a>

## cv::Quat::toRotMat4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 976 · prototype

```
Matx<_Tp,4,4> cv::Quat::toRotMat4x4(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710321"></a>

## cv::Quat::toVec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 987 · prototype

```
Vec<_Tp,4> cv::Quat::toVec() const
```

Комментарий исходника

````
@brief transform the this quaternion to a Vec<T, 4>.

For example
```
Quatd q(1,2,3,4);
q.toVec();
```
````

<a id="sym-710322"></a>

## cv::Quat::toRotVec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1006 · prototype

```
Vec<_Tp,3> cv::Quat::toRotVec(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief transform this quaternion to a Rotation vector.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and
this function will save some computations.
Rotation vector rVec is defined as:
\f[ rVec = [\theta v_x, \theta v_y, \theta v_z]\f]
where \f$\theta\f$ represents rotation angle, and \f$\boldsymbol{v}\f$ represents the normalized rotation axis.

For example
```
Quatd q(1,2,3,4);
q.toRotVec();

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
q.normalize().toRotVec(assumeUnit); //answer is same as q.toRotVec().
```
````

<a id="sym-710323"></a>

## cv::Quat::getAngle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1024 · prototype

```
_Tp cv::Quat::getAngle(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief get the angle of quaternion, it returns the rotation angle.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and
this function will save some computations.
\f[\psi = 2 *arccos(\frac{w}{||q||})\f]

For example
```
Quatd q(1,2,3,4);
q.getAngle();

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
q.normalize().getAngle(assumeUnit);//same as q.getAngle().
```
@note It always return the value between \f$[0, 2\pi]\f$.
````

<a id="sym-710324"></a>

## cv::Quat::getAxis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1051 · prototype

```
Vec<_Tp,3> cv::Quat::getAxis(QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT) const
```

Комментарий исходника

````
@brief get the axis of quaternion, it returns a vector of length 3.
@param assumeUnit if QUAT_ASSUME_UNIT, this quaternion assume to be a unit quaternion and
this function will save some computations.

the unit axis \f$\boldsymbol{u}\f$ is defined by
\f[\begin{equation}
   \begin{split}
     \boldsymbol{v}
     &= \boldsymbol{u} ||\boldsymbol{v}||\\
     &= \boldsymbol{u}||q||sin(\frac{\theta}{2})
   \end{split}
   \end{equation}\f]
 where \f$v=[x, y ,z]\f$ and \f$\theta\f$ represents rotation angle.


For example
```
Quatd q(1,2,3,4);
q.getAxis();

QuatAssumeType assumeUnit = QUAT_ASSUME_UNIT;
q.normalize().getAxis(assumeUnit);//same as q.getAxis()
```
````

<a id="sym-710325"></a>

## cv::Quat::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1072 · prototype

```
_Tp cv::Quat::dot(Quat<_Tp> q) const
```

Комментарий исходника

````
@brief return the dot between quaternion \f$q\f$ and this quaternion.

dot(p, q) is a good metric of how close the quaternions are.
Indeed, consider the unit quaternion difference \f$p^{-1} * q\f$, its real part is dot(p, q).
At the same time its real part is equal to \f$\cos(\beta/2)\f$ where \f$\beta\f$ is
an angle of rotation between p and q, i.e.,
Therefore, the closer dot(p, q) to 1,
the smaller rotation between them.
\f[p \cdot q = p.w \cdot q.w + p.x \cdot q.x + p.y \cdot q.y + p.z \cdot q.z\f]
@param q the other quaternion.

For example
```
Quatd q(1,2,3,4);
Quatd p(5,6,7,8);
p.dot(q);
```
````

<a id="sym-710326"></a>

## cv::Quat::lerp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1086 · prototype

```
Quat<_Tp> cv::Quat::lerp(const Quat<_Tp> & q0,const Quat & q1,const _Tp t)
```

Комментарий исходника

```
@brief To calculate the interpolation from \f$q_0\f$ to \f$q_1\f$ by Linear Interpolation(Nlerp)
For two quaternions, this interpolation curve can be displayed as:
\f[Lerp(q_0, q_1, t) = (1 - t)q_0 + tq_1.\f]
Obviously, the lerp will interpolate along a straight line if we think of \f$q_0\f$ and \f$q_1\f$ as a vector
in a two-dimensional space. When \f$t = 0\f$, it returns \f$q_0\f$ and when \f$t= 1\f$, it returns \f$q_1\f$.
\f$t\f$ should to be ranged in \f$[0, 1]\f$ normally.
@param q0 a quaternion used in linear interpolation.
@param q1 a quaternion used in linear interpolation.
@param t percent of vector \f$\overrightarrow{q_0q_1}\f$ over a range [0, 1].
@note it returns a non-unit quaternion.
```

<a id="sym-710327"></a>

## cv::Quat::nlerp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1100 · prototype

```
Quat<_Tp> cv::Quat::nlerp(const Quat<_Tp> & q0,const Quat & q1,const _Tp t,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

Комментарий исходника

```
@brief To calculate the interpolation from \f$q_0\f$ to \f$q_1\f$ by Normalized Linear Interpolation(Nlerp).
it returns a normalized quaternion of Linear Interpolation(Lerp).
\f[ Nlerp(q_0, q_1, t) = \frac{(1 - t)q_0 + tq_1}{||(1 - t)q_0 + tq_1||}.\f]
The interpolation will always choose the shortest path but the constant speed is not guaranteed.
@param q0 a quaternion used in normalized linear interpolation.
@param q1 a quaternion used in normalized linear interpolation.
@param t percent of vector \f$\overrightarrow{q_0q_1}\f$ over a range [0, 1].
@param assumeUnit if QUAT_ASSUME_UNIT, all input quaternions assume to be unit quaternion. Otherwise, all inputs
quaternion will be normalized inside the function.
@sa lerp
```

<a id="sym-710328"></a>

## cv::Quat::slerp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1118 · prototype

```
Quat<_Tp> cv::Quat::slerp(const Quat<_Tp> & q0,const Quat & q1,const _Tp t,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT,bool directChange=true)
```

Комментарий исходника

```
@brief To calculate the interpolation between \f$q_0\f$ and \f$q_1\f$ by Spherical Linear
Interpolation(Slerp), which can be defined as:
\f[ Slerp(q_0, q_1, t) = \frac{\sin((1-t)\theta)}{\sin(\theta)}q_0 + \frac{\sin(t\theta)}{\sin(\theta)}q_1\f]
where \f$\theta\f$ can be calculated as:
\f[\theta=cos^{-1}(q_0\cdot q_1)\f]
resulting from the both of their norm is unit.
@param q0 a quaternion used in Slerp.
@param q1 a quaternion used in Slerp.
@param t percent of angle between \f$q_0\f$ and \f$q_1\f$ over a range [0, 1].
@param assumeUnit if QUAT_ASSUME_UNIT, all input quaternions assume to be unit quaternions. Otherwise, all input
quaternions will be normalized inside the function.
@param directChange if QUAT_ASSUME_UNIT, the interpolation will choose the nearest path.
@note If the interpolation angle is small, the error between Nlerp and Slerp is not so large. To improve efficiency and
avoid zero division error, we use Nlerp instead of Slerp.
```

<a id="sym-710329"></a>

## cv::Quat::squad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1140 · prototype

```
Quat<_Tp> cv::Quat::squad(const Quat<_Tp> & q0,const Quat<_Tp> & s0,const Quat<_Tp> & s1,const Quat<_Tp> & q1,const _Tp t,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT,bool directChange=true)
```

Комментарий исходника

```
@brief To calculate the interpolation between \f$q_0\f$,\f$q_1\f$,\f$q_2\f$,\f$q_3\f$  by Spherical and quadrangle(Squad). This could be defined as:
\f[Squad(q_i, s_i, s_{i+1}, q_{i+1}, t) = Slerp(Slerp(q_i, q_{i+1}, t), Slerp(s_i, s_{i+1}, t), 2t(1-t))\f]
where
\f[s_i = q_i\exp(-\frac{\log(q^*_iq_{i+1}) + \log(q^*_iq_{i-1})}{4})\f]

The Squad expression is analogous to the \f$B\acute{e}zier\f$ curve, but involves spherical linear
interpolation instead of simple linear interpolation. Each \f$s_i\f$ needs to be calculated by three
quaternions.

@param q0 the first quaternion.
@param s0 the second quaternion.
@param s1 the third quaternion.
@param q1 thr fourth quaternion.
@param t interpolation parameter of quadratic and linear interpolation over a range \f$[0, 1]\f$.
@param assumeUnit if QUAT_ASSUME_UNIT, all input quaternions assume to be unit quaternion. Otherwise, all input
quaternions will be normalized inside the function.
@param directChange if QUAT_ASSUME_UNIT, squad will find the nearest path to interpolate.
@sa interPoint, spline
```

<a id="sym-710330"></a>

## cv::Quat::interPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1156 · prototype

```
Quat<_Tp> cv::Quat::interPoint(const Quat<_Tp> & q0,const Quat<_Tp> & q1,const Quat<_Tp> & q2,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

Комментарий исходника

```
@brief This is the part calculation of squad.
To calculate the intermedia quaternion \f$s_i\f$ between each three quaternion
\f[s_i = q_i\exp(-\frac{\log(q^*_iq_{i+1}) + \log(q^*_iq_{i-1})}{4}).\f]
@param q0 the first quaternion.
@param q1 the second quaternion.
@param q2 the third quaternion.
@param assumeUnit if QUAT_ASSUME_UNIT, all input quaternions assume to be unit quaternion. Otherwise, all input
quaternions will be normalized inside the function.
@sa squad
```

<a id="sym-710331"></a>

## cv::Quat::spline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1186 · prototype

```
Quat<_Tp> cv::Quat::spline(const Quat<_Tp> & q0,const Quat<_Tp> & q1,const Quat<_Tp> & q2,const Quat<_Tp> & q3,const _Tp t,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

Комментарий исходника

````
@brief to calculate a quaternion which is the result of a \f$C^1\f$ continuous
spline curve constructed by squad at the ratio t. Here, the interpolation values are
between \f$q_1\f$ and \f$q_2\f$. \f$q_0\f$ and \f$q_2\f$ are used to ensure the \f$C^1\f$
continuity. if t = 0, it returns \f$q_1\f$, if t = 1, it returns \f$q_2\f$.
@param q0 the first input quaternion to ensure \f$C^1\f$ continuity.
@param q1 the second input quaternion.
@param q2 the third input quaternion.
@param q3 the fourth input quaternion the same use of \f$q1\f$.
@param t ratio over a range [0, 1].
@param assumeUnit if QUAT_ASSUME_UNIT, \f$q_0, q_1, q_2, q_3\f$ assume to be unit quaternion. Otherwise, all input
quaternions will be normalized inside the function.

For example:

If there are three double quaternions \f$v_0, v_1, v_2\f$ waiting to be interpolated.

Interpolation between \f$v_0\f$ and \f$v_1\f$ with a ratio \f$t_0\f$ could be calculated as
```
Quatd::spline(v0, v0, v1, v2, t0);
```
Interpolation between \f$v_1\f$ and \f$v_2\f$ with a ratio \f$t_0\f$ could be calculated as
```
Quatd::spline(v0, v1, v2, v2, t0);
```
@sa squad, slerp
````

<a id="sym-710332"></a>

## cv::Quat::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1200 · prototype

```
Quat<_Tp> cv::Quat::operator -() const
```

Комментарий исходника

````
@brief Return opposite quaternion \f$-p\f$
which satisfies \f$p + (-p) = 0.\f$

For example
```
Quatd q{1, 2, 3, 4};
std::cout << -q << std::endl; // [-1, -2, -3, -4]
```
````

<a id="sym-710333"></a>

## cv::Quat::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1206 · prototype

```
bool cv::Quat::operator ==(const Quat<_Tp> &) const
```

Комментарий исходника

```
@brief return true if two quaternions p and q are nearly equal, i.e. when the absolute
value of each \f$p_i\f$ and \f$q_i\f$ is less than CV_QUAT_EPS.
```

<a id="sym-710334"></a>

## cv::Quat::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1219 · prototype

```
Quat<_Tp> cv::Quat::operator +(const Quat<_Tp> &) const
```

Комментарий исходника

````
@brief Addition operator of two quaternions p and q.
It returns a new quaternion that each value is the sum of \f$p_i\f$ and \f$q_i\f$.

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
std::cout << p + q << std::endl; //[6, 8, 10, 12]
```
````

<a id="sym-710335"></a>

## cv::Quat::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1234 · prototype

```
Quat<_Tp> & cv::Quat::operator +=(const Quat<_Tp> &)
```

Комментарий исходника

````
@brief Addition assignment operator of two quaternions p and q.
It adds right operand to the left operand and assign the result to left operand.

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
p += q; // equivalent to p = p + q
std::cout << p << std::endl; //[6, 8, 10, 12]

```
````

<a id="sym-710336"></a>

## cv::Quat::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1247 · prototype

```
Quat<_Tp> cv::Quat::operator -(const Quat<_Tp> &) const
```

Комментарий исходника

````
@brief Subtraction operator of two quaternions p and q.
It returns a new quaternion that each value is the sum of \f$p_i\f$ and \f$-q_i\f$.

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
std::cout << p - q << std::endl; //[-4, -4, -4, -4]
```
````

<a id="sym-710337"></a>

## cv::Quat::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1262 · prototype

```
Quat<_Tp> & cv::Quat::operator -=(const Quat<_Tp> &)
```

Комментарий исходника

````
@brief Subtraction assignment operator of two quaternions p and q.
It subtracts right operand from the left operand and assign the result to left operand.

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
p -= q; // equivalent to p = p - q
std::cout << p << std::endl; //[-4, -4, -4, -4]

```
````

<a id="sym-710338"></a>

## cv::Quat::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1287 · prototype

```
Quat<_Tp> & cv::Quat::operator *=(const Quat<_Tp> &)
```

Комментарий исходника

````
@brief Multiplication assignment operator of two quaternions q and p.
It multiplies right operand with the left operand and assign the result to left operand.

Rule of quaternion multiplication:
\f[
\begin{equation}
\begin{split}
p * q &= [p_0, \boldsymbol{u}]*[q_0, \boldsymbol{v}]\\
&=[p_0q_0 - \boldsymbol{u}\cdot \boldsymbol{v}, p_0\boldsymbol{v} + q_0\boldsymbol{u}+ \boldsymbol{u}\times \boldsymbol{v}].
\end{split}
\end{equation}
\f]
where \f$\cdot\f$ means dot product and \f$\times \f$ means cross product.

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
p *= q; // equivalent to p = p * q
std::cout << p << std::endl; //[-60, 12, 30, 24]
```
````

<a id="sym-710339"></a>

## cv::Quat::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1312 · prototype

```
Quat<_Tp> & cv::Quat::operator *=(const _Tp s)
```

Комментарий исходника

````
@brief Multiplication assignment operator of a quaternions and a scalar.
It multiplies right operand with the left operand and assign the result to left operand.

Rule of quaternion multiplication with a scalar:
\f[
\begin{equation}
\begin{split}
p * s &= [w, x, y, z] * s\\
&=[w * s, x * s, y * s, z * s].
\end{split}
\end{equation}
\f]

For example
```
Quatd p{1, 2, 3, 4};
double s = 2.0;
p *= s; // equivalent to p = p * s
std::cout << p << std::endl; //[2.0, 4.0, 6.0, 8.0]
```
@note the type of scalar should be equal to the quaternion.
````

<a id="sym-710340"></a>

## cv::Quat::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1336 · prototype

```
Quat<_Tp> cv::Quat::operator *(const Quat<_Tp> &) const
```

Комментарий исходника

````
@brief Multiplication operator of two quaternions q and p.
Multiplies values on either side of the operator.

Rule of quaternion multiplication:
\f[
\begin{equation}
\begin{split}
p * q &= [p_0, \boldsymbol{u}]*[q_0, \boldsymbol{v}]\\
&=[p_0q_0 - \boldsymbol{u}\cdot \boldsymbol{v}, p_0\boldsymbol{v} + q_0\boldsymbol{u}+ \boldsymbol{u}\times \boldsymbol{v}].
\end{split}
\end{equation}
\f]
where \f$\cdot\f$ means dot product and \f$\times \f$ means cross product.

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
std::cout << p * q << std::endl; //[-60, 12, 30, 24]
```
````

<a id="sym-710341"></a>

## cv::Quat::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1361 · prototype

```
Quat<_Tp> cv::Quat::operator /(const _Tp s) const
```

Комментарий исходника

````
@brief Division operator of a quaternions and a scalar.
It divides left operand with the right operand and assign the result to left operand.

Rule of quaternion division with a scalar:
\f[
\begin{equation}
\begin{split}
p / s &= [w, x, y, z] / s\\
&=[w/s, x/s, y/s, z/s].
\end{split}
\end{equation}
\f]

For example
```
Quatd p{1, 2, 3, 4};
double s = 2.0;
p /= s; // equivalent to p = p / s
std::cout << p << std::endl; //[0.5, 1, 1.5, 2]
```
@note the type of scalar should be equal to this quaternion.
````

<a id="sym-710342"></a>

## cv::Quat::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1383 · prototype

```
Quat<_Tp> cv::Quat::operator /(const Quat<_Tp> &) const
```

Комментарий исходника

````
@brief Division operator of two quaternions p and q.
Divides left hand operand by right hand operand.

Rule of quaternion division with a scalar:
\f[
\begin{equation}
\begin{split}
p / q &= p * q.inv()\\
\end{split}
\end{equation}
\f]

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
std::cout << p / q << std::endl; // equivalent to p * q.inv()
```
````

<a id="sym-710343"></a>

## cv::Quat::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1408 · prototype

```
Quat<_Tp> & cv::Quat::operator /=(const _Tp s)
```

Комментарий исходника

````
@brief Division assignment operator of a quaternions and a scalar.
It divides left operand with the right operand and assign the result to left operand.

Rule of quaternion division with a scalar:
\f[
\begin{equation}
\begin{split}
p / s &= [w, x, y, z] / s\\
&=[w / s, x / s, y / s, z / s].
\end{split}
\end{equation}
\f]

For example
```
Quatd p{1, 2, 3, 4};
double s = 2.0;;
p /= s; // equivalent to p = p / s
std::cout << p << std::endl; //[0.5, 1.0, 1.5, 2.0]
```
@note the type of scalar should be equal to the quaternion.
````

<a id="sym-710344"></a>

## cv::Quat::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1431 · prototype

```
Quat<_Tp> & cv::Quat::operator /=(const Quat<_Tp> &)
```

Комментарий исходника

````
@brief Division assignment operator of two quaternions p and q;
It divides left operand with the right operand and assign the result to left operand.

Rule of quaternion division with a quaternion:
\f[
\begin{equation}
\begin{split}
p / q&= p * q.inv()\\
\end{split}
\end{equation}
\f]

For example
```
Quatd p{1, 2, 3, 4};
Quatd q{5, 6, 7, 8};
p /= q; // equivalent to p = p * q.inv()
std::cout << p << std::endl;
```
````

<a id="sym-710345"></a>

## cv::Quat::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1433 · prototype

```
_Tp & cv::Quat::operator [](std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-710346"></a>

## cv::Quat::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1435 · prototype

```
const _Tp & cv::Quat::operator [](std::size_t n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710347"></a>

## cv::Quat::toEulerAngles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1616 · prototype

```
Vec<_Tp,3> cv::Quat::toEulerAngles(QuatEnum::EulerAnglesType eulerAnglesType)
```

Реализация для этой записи пока не установлена.

<a id="sym-710348"></a>

## cv::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1623 · prototype

```
Quat<T> cv::inv(const Quat<T> & q,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

[Разбор связанной реализации](symbols-0711.md#sym-710415)

<a id="sym-710349"></a>

## cv::sinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1626 · prototype

```
Quat<T> cv::sinh(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710417)

<a id="sym-710350"></a>

## cv::cosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1629 · prototype

```
Quat<T> cv::cosh(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710419)

<a id="sym-710351"></a>

## cv::tanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1632 · prototype

```
Quat<T> cv::tanh(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710421)

<a id="sym-710352"></a>

## cv::sin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1635 · prototype

```
Quat<T> cv::sin(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710423)

<a id="sym-710353"></a>

## cv::cos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1638 · prototype

```
Quat<T> cv::cos(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710425)

<a id="sym-710354"></a>

## cv::tan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1641 · prototype

```
Quat<T> cv::tan(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710427)

<a id="sym-710355"></a>

## cv::asinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1644 · prototype

```
Quat<T> cv::asinh(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710429)

<a id="sym-710356"></a>

## cv::acosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1647 · prototype

```
Quat<T> cv::acosh(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710431)

<a id="sym-710357"></a>

## cv::atanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1650 · prototype

```
Quat<T> cv::atanh(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710433)

<a id="sym-710358"></a>

## cv::asin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1653 · prototype

```
Quat<T> cv::asin(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710435)

<a id="sym-710359"></a>

## cv::acos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1656 · prototype

```
Quat<T> cv::acos(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710437)

<a id="sym-710360"></a>

## cv::atan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1659 · prototype

```
Quat<T> cv::atan(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710439)

<a id="sym-710361"></a>

## cv::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1662 · prototype

```
Quat<T> cv::power(const Quat<T> & q,const Quat<T> & p,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

[Разбор связанной реализации](symbols-0711.md#sym-710409)

<a id="sym-710362"></a>

## cv::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1665 · prototype

```
Quat<T> cv::exp(const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710401)

<a id="sym-710363"></a>

## cv::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1668 · prototype

```
Quat<T> cv::log(const Quat<T> & q,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

[Разбор связанной реализации](symbols-0711.md#sym-710403)

<a id="sym-710364"></a>

## cv::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1671 · prototype

```
Quat<T> cv::power(const Quat<T> & q,const T x,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

[Разбор связанной реализации](symbols-0711.md#sym-710405)

<a id="sym-710365"></a>

## cv::crossProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1674 · prototype

```
Quat<T> cv::crossProduct(const Quat<T> & p,const Quat<T> & q)
```

[Разбор связанной реализации](symbols-0711.md#sym-710412)

<a id="sym-710366"></a>

## cv::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1677 · prototype

```
Quat<S> cv::sqrt(const Quat<S> & q,QuatAssumeType assumeUnit=QUAT_ASSUME_NOT_UNIT)
```

Реализация для этой записи пока не установлена.

<a id="sym-710367"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1680 · prototype

```
Quat<T> cv::operator *(const T,const Quat<T> &)
```

[Разбор связанной реализации](symbols-0711.md#sym-710388)

<a id="sym-710368"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1683 · prototype

```
Quat<T> cv::operator *(const Quat<T> &,const T)
```

[Разбор связанной реализации](symbols-0711.md#sym-710387)

<a id="sym-710369"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.hpp, строка 1686 · prototype

```
std::ostream & cv::operator <<(std::ostream &,const Quat<S> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-710370"></a>

## cv::Quat::Quat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 40 · function

```
cv::Quat::Quat()
```

AST · строки 40–40

```
40 Инициализирует — : w(0), x(0), y(0), z(0)
40 Пустое тело функции.
```

<a id="sym-710371"></a>

## cv::Quat::Quat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 43 · function

```
cv::Quat::Quat(const Vec<T,4> & coeff)
```

AST · строки 43–43

```
43 Инициализирует — :w(coeff[0]), x(coeff[1]), y(coeff[2]), z(coeff[3])
43 Пустое тело функции.
```

<a id="sym-710372"></a>

## cv::Quat::Quat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 46 · function

```
cv::Quat::Quat(const T qw,const T qx,const T qy,const T qz)
```

AST · строки 46–46

```
46 Инициализирует — :w(qw), x(qx), y(qy), z(qz)
46 Пустое тело функции.
```

<a id="sym-710373"></a>

## cv::Quat::createFromAngleAxis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 49 · function

```
Quat<T> cv::Quat::createFromAngleAxis(const T angle,const Vec<T,3> & axis)
```

AST · строки 49–65

```
51 Объявляет — T w, x, y, z;
52 Объявляет — T vNorm = std::sqrt(axis.dot(axis));
53 Если (vNorm < CV_QUAT_EPS)
55   Вызывает CV_Error(Error::StsBadArg, "this quaternion does not represent a rotation")
57 Объявляет — const T angle_half = angle * T(0.5);
58 Записывает в w значение std::cos(angle_half)
59 Объявляет — const T sin_v = std::sin(angle_half);
60 Объявляет — const T sin_norm = sin_v / vNorm;
61 Записывает в x значение sin_norm * axis[0]
62 Записывает в y значение sin_norm * axis[1]
63 Записывает в z значение sin_norm * axis[2]
64 Возвращает Quat<T>(w, x, y, z)
```

<a id="sym-710374"></a>

## cv::Quat::createFromRotMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 68 · function

```
Quat<T> cv::Quat::createFromRotMat(InputArray _R)
```

AST · строки 68–114

```
70 Вызывает CV_CheckTypeEQ(_R.type(), cv::traits::Type<T>::value, "")
71 Если (_R.rows() != 3 || _R.cols() != 3)
73   Вызывает CV_Error(Error::StsBadArg, "Cannot convert matrix to quaternion: rotation matrix should be a 3x3 matrix")
75 Объявляет — Matx<T, 3, 3> R;
76 Вызывает _R.copyTo(R)
78 Объявляет — T S, w, x, y, z;
79 Объявляет — T trace = R(0, 0) + R(1, 1) + R(2, 2);
80 Если (trace > 0)
82   Записывает в S значение std::sqrt(trace + 1) * T(2)
83   Записывает в x значение (R(1, 2) - R(2, 1)) / S
84   Записывает в y значение (R(2, 0) - R(0, 2)) / S
85   Записывает в z значение (R(0, 1) - R(1, 0)) / S
86   Записывает в w значение -T(0.25) * S
88 Иначе
88   Если (R(0, 0) > R(1, 1) && R(0, 0) > R(2, 2))
91     Записывает в S значение std::sqrt(T(1.0) + R(0, 0) - R(1, 1) - R(2, 2)) * T(2)
92     Записывает в x значение -T(0.25) * S
93     Записывает в y значение -(R(1, 0) + R(0, 1)) / S
94     Записывает в z значение -(R(0, 2) + R(2, 0)) / S
95     Записывает в w значение (R(1, 2) - R(2, 1)) / S
97   Иначе
97     Если (R(1, 1) > R(2, 2))
99       Записывает в S значение std::sqrt(T(1.0) - R(0, 0) + R(1, 1) - R(2, 2)) * T(2)
100       Записывает в x значение (R(0, 1) + R(1, 0)) / S
101       Записывает в y значение T(0.25) * S
102       Записывает в z значение (R(1, 2) + R(2, 1)) / S
103       Записывает в w значение (R(0, 2) - R(2, 0)) / S
105     Иначе
107       Записывает в S значение std::sqrt(T(1.0) - R(0, 0) - R(1, 1) + R(2, 2)) * T(2)
108       Записывает в x значение (R(0, 2) + R(2, 0)) / S
109       Записывает в y значение (R(1, 2) + R(2, 1)) / S
110       Записывает в z значение T(0.25) * S
111       Записывает в w значение -(R(0, 1) - R(1, 0)) / S
113 Возвращает Quat<T> (w, x, y, z)
```

<a id="sym-710375"></a>

## cv::Quat::createFromRvec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 117 · function

```
Quat<T> cv::Quat::createFromRvec(InputArray _rvec)
```

AST · строки 117–130

```
119 Если (!((_rvec.cols() == 1 && _rvec.rows() == 3) || (_rvec.cols() == 3 && _rvec.rows() == 1)))
120   Вызывает CV_Error(Error::StsBadArg, "Cannot convert rotation vector to quaternion: The length of rotation vector should be 3")
122 Объявляет — Vec<T, 3> rvec;
123 Вызывает _rvec.copyTo(rvec)
124 Объявляет — T psi = std::sqrt(rvec.dot(rvec));
125 Если (abs(psi) < CV_QUAT_EPS)
126   Возвращает Quat<T> (1, 0, 0, 0)
128 Объявляет — Vec<T, 3> axis = rvec / psi;
129 Возвращает createFromAngleAxis(psi, axis)
```

<a id="sym-710376"></a>

## cv::Quat::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 133 · function

```
Quat<T> cv::Quat::operator -() const
```

AST · строки 133–136

```
135 Возвращает Quat<T>(-w, -x, -y, -z)
```

<a id="sym-710377"></a>

## cv::Quat::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 140 · function

```
bool cv::Quat::operator ==(const Quat<T> & q) const
```

AST · строки 140–143

```
142 Возвращает (abs(w - q.w) < CV_QUAT_EPS && abs(x - q.x) < CV_QUAT_EPS && abs(y - q.y) < CV_QUAT_EPS && abs(z - q.z) < CV_QUAT_EPS)
```

<a id="sym-710378"></a>

## cv::Quat::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 146 · function

```
Quat<T> cv::Quat::operator +(const Quat<T> & q1) const
```

AST · строки 146–149

```
148 Возвращает Quat<T>(w + q1.w, x + q1.x, y + q1.y, z + q1.z)
```

<a id="sym-710379"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 152 · function

```
Quat<T> cv::operator +(const T a,const Quat<T> & q)
```

AST · строки 152–155

```
154 Возвращает Quat<T>(q.w + a, q.x, q.y, q.z)
```

<a id="sym-710380"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 158 · function

```
Quat<T> cv::operator +(const Quat<T> & q,const T a)
```

AST · строки 158–161

```
160 Возвращает Quat<T>(q.w + a, q.x, q.y, q.z)
```

<a id="sym-710381"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 164 · function

```
Quat<T> cv::operator -(const T a,const Quat<T> & q)
```

AST · строки 164–167

```
166 Возвращает Quat<T>(a - q.w, -q.x, -q.y, -q.z)
```

<a id="sym-710382"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 170 · function

```
Quat<T> cv::operator -(const Quat<T> & q,const T a)
```

AST · строки 170–173

```
172 Возвращает Quat<T>(q.w - a, q.x, q.y, q.z)
```

<a id="sym-710383"></a>

## cv::Quat::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 176 · function

```
Quat<T> cv::Quat::operator -(const Quat<T> & q1) const
```

AST · строки 176–179

```
178 Возвращает Quat<T>(w - q1.w, x - q1.x, y - q1.y, z - q1.z)
```

<a id="sym-710384"></a>

## cv::Quat::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 182 · function

```
Quat<T> & cv::Quat::operator +=(const Quat<T> & q1)
```

Границы Ctags · строки 182–189

```
184 Обновляет w операцией += с q1.w
185 Обновляет x операцией += с q1.x
186 Обновляет y операцией += с q1.y
187 Обновляет z операцией += с q1.z
188 Возвращает *this
```

<a id="sym-710385"></a>

## cv::Quat::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 192 · function

```
Quat<T> & cv::Quat::operator -=(const Quat<T> & q1)
```

Границы Ctags · строки 192–199

```
194 Обновляет w операцией -= с q1.w
195 Обновляет x операцией -= с q1.x
196 Обновляет y операцией -= с q1.y
197 Обновляет z операцией -= с q1.z
198 Возвращает *this
```

<a id="sym-710386"></a>

## cv::Quat::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 202 · function

```
Quat<T> cv::Quat::operator *(const Quat<T> & q1) const
```

AST · строки 202–207

```
204 Объявляет — Vec<T, 4> q{w, x, y, z};
205 Объявляет — Vec<T, 4> q2{q1.w, q1.x, q1.y, q1.z};
206 Возвращает Quat<T>(q * q2)
```

<a id="sym-710387"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 211 · function

```
Quat<T> cv::operator *(const Quat<T> & q1,const T a)
```

AST · строки 211–214

```
213 Возвращает Quat<T>(a * q1.w, a * q1.x, a * q1.y, a * q1.z)
```

<a id="sym-710388"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 217 · function

```
Quat<T> cv::operator *(const T a,const Quat<T> & q1)
```

AST · строки 217–220

```
219 Возвращает Quat<T>(a * q1.w, a * q1.x, a * q1.y, a * q1.z)
```

<a id="sym-710389"></a>

## cv::Quat::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 223 · function

```
Quat<T> & cv::Quat::operator *=(const Quat<T> & q1)
```

Границы Ctags · строки 223–235

```
225 Объявляет — T qw, qx, qy, qz;
226 Записывает в qw значение w * q1.w - x * q1.x - y * q1.y - z * q1.z
227 Записывает в qx значение x * q1.w + w * q1.x + y * q1.z - z * q1.y
228 Записывает в qy значение y * q1.w + w * q1.y + z * q1.x - x * q1.z
229 Записывает в qz значение z * q1.w + w * q1.z + x * q1.y - y * q1.x
230 Записывает в w значение qw
231 Записывает в x значение qx
232 Записывает в y значение qy
233 Записывает в z значение qz
234 Возвращает *this
```

<a id="sym-710390"></a>

## cv::Quat::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 238 · function

```
Quat<T> & cv::Quat::operator /=(const Quat<T> & q1)
```

Границы Ctags · строки 238–246

```
240 Объявляет — Quat<T> q(*this * q1.inv());
241 Записывает в w значение q.w
242 Записывает в x значение q.x
243 Записывает в y значение q.y
244 Записывает в z значение q.z
245 Возвращает *this
```

<a id="sym-710391"></a>

## cv::Quat::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 248 · function

```
Quat<T> & cv::Quat::operator *=(const T q1)
```

Границы Ctags · строки 248–255

```
250 Обновляет w операцией *= с q1
251 Обновляет x операцией *= с q1
252 Обновляет y операцией *= с q1
253 Обновляет z операцией *= с q1
254 Возвращает *this
```

<a id="sym-710392"></a>

## cv::Quat::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 258 · function

```
Quat<T> & cv::Quat::operator /=(const T a)
```

Границы Ctags · строки 258–266

```
260 Объявляет — const T a_inv = 1.0 / a;
261 Обновляет w операцией *= с a_inv
262 Обновляет x операцией *= с a_inv
263 Обновляет y операцией *= с a_inv
264 Обновляет z операцией *= с a_inv
265 Возвращает *this
```

<a id="sym-710393"></a>

## cv::Quat::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 269 · function

```
Quat<T> cv::Quat::operator /(const T a) const
```

AST · строки 269–273

```
271 Объявляет — const T a_inv = T(1.0) / a;
272 Возвращает Quat<T>(w * a_inv, x * a_inv, y * a_inv, z * a_inv)
```

<a id="sym-710394"></a>

## cv::Quat::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 276 · function

```
Quat<T> cv::Quat::operator /(const Quat<T> & q) const
```

AST · строки 276–279

```
278 Возвращает *this * q.inv()
```

<a id="sym-710395"></a>

## cv::Quat::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 282 · function

```
const T & cv::Quat::operator [](std::size_t n) const
```

Границы Ctags · строки 282–296

```
284 Выбор ветви — switch (n)
285   Ветка 0
286     Возвращает w
287   Ветка 1
288     Возвращает x
289   Ветка 2
290     Возвращает y
291   Ветка 3
292     Возвращает z
293   Ветка default
294     Вызывает CV_Error(Error::StsOutOfRange, "subscript exceeds the index range")
```

<a id="sym-710396"></a>

## cv::Quat::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 299 · function

```
T & cv::Quat::operator [](std::size_t n)
```

Границы Ctags · строки 299–313

```
301 Выбор ветви — switch (n)
302   Ветка 0
303     Возвращает w
304   Ветка 1
305     Возвращает x
306   Ветка 2
307     Возвращает y
308   Ветка 3
309     Возвращает z
310   Ветка default
311     Вызывает CV_Error(Error::StsOutOfRange, "subscript exceeds the index range")
```

<a id="sym-710397"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 316 · function

```
std::ostream & cv::operator <<(std::ostream & os,const Quat<T> & q)
```

Границы Ctags · строки 316–320

```
318 Операция — os << "Quat " << Vec<T, 4>{q.w, q.x, q.y, q.z}
319 Возвращает os
```

<a id="sym-710398"></a>

## cv::Quat::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 323 · function

```
T cv::Quat::at(size_t index) const
```

AST · строки 323–326

```
325 Возвращает (*this)[index]
```

<a id="sym-710399"></a>

## cv::Quat::conjugate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 329 · function

```
Quat<T> cv::Quat::conjugate() const
```

AST · строки 329–332

```
331 Возвращает Quat<T>(w, -x, -y, -z)
```

<a id="sym-710400"></a>

## cv::Quat::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 335 · function

```
T cv::Quat::norm() const
```

AST · строки 335–338

```
337 Возвращает std::sqrt(dot(*this))
```

<a id="sym-710401"></a>

## cv::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 341 · function

```
Quat<T> cv::exp(const Quat<T> & q)
```

Возвращает результат q.exp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает q.exp()
```

<a id="sym-710402"></a>

## cv::Quat::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 347 · function

```
Quat<T> cv::Quat::exp() const
```

AST · строки 347–353

```
349 Объявляет — Vec<T, 3> v{x, y, z};
350 Объявляет — T normV = std::sqrt(v.dot(v));
351 Объявляет — T k = normV < CV_QUAT_EPS ? 1 : std::sin(normV) / normV;
352 Возвращает std::exp(w) * Quat<T>(std::cos(normV), v[0] * k, v[1] * k, v[2] * k)
```

<a id="sym-710403"></a>

## cv::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 356 · function

```
Quat<T> cv::log(const Quat<T> & q,QuatAssumeType assumeUnit)
```

Возвращает результат q.log с аргументами assumeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает q.log(assumeUnit)
```

<a id="sym-710404"></a>

## cv::Quat::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 362 · function

```
Quat<T> cv::Quat::log(QuatAssumeType assumeUnit) const
```

AST · строки 362–378

```
364 Объявляет — Vec<T, 3> v{x, y, z};
365 Объявляет — T vNorm = std::sqrt(v.dot(v));
366 Если (assumeUnit)
368   Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : std::acos(w) / vNorm;
369   Возвращает Quat<T>(0, v[0] * k, v[1] * k, v[2] * k)
371 Объявляет — T qNorm = norm();
372 Если (qNorm < CV_QUAT_EPS)
374   Вызывает CV_Error(Error::StsBadArg, "Cannot apply this quaternion to log function: undefined")
376 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : std::acos(w / qNorm) / vNorm;
377 Возвращает Quat<T>(std::log(qNorm), v[0] * k, v[1] * k, v[2] *k)
```

<a id="sym-710405"></a>

## cv::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 381 · function

```
Quat<T> cv::power(const Quat<T> & q1,const T alpha,QuatAssumeType assumeUnit)
```

Возвращает результат q1.power с аргументами alpha, assumeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает q1.power(alpha, assumeUnit)
```

<a id="sym-710406"></a>

## cv::Quat::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 387 · function

```
Quat<T> cv::Quat::power(const T alpha,QuatAssumeType assumeUnit) const
```

AST · строки 387–403

```
389 Если (x * x + y * y + z * z > CV_QUAT_EPS)
391   Объявляет — T angle = getAngle(assumeUnit);
392   Объявляет — Vec<T, 3> axis = getAxis(assumeUnit);
393   Если (assumeUnit)
395     Возвращает createFromAngleAxis(alpha * angle, axis)
397   Возвращает std::pow(norm(), alpha) * createFromAngleAxis(alpha * angle, axis)
399 Иначе
401   Возвращает std::pow(norm(), alpha) * Quat<T>(w, x, y, z)
```

<a id="sym-710407"></a>

## cv::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 407 · function

```
Quat<T> cv::sqrt(const Quat<T> & q,QuatAssumeType assumeUnit)
```

Возвращает результат q.sqrt с аргументами assumeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает q.sqrt(assumeUnit)
```

<a id="sym-710408"></a>

## cv::Quat::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 413 · function

```
Quat<T> cv::Quat::sqrt(QuatAssumeType assumeUnit) const
```

Возвращает результат power с аргументами 0.5, assumeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает power(0.5, assumeUnit)
```

<a id="sym-710409"></a>

## cv::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 420 · function

```
Quat<T> cv::power(const Quat<T> & p,const Quat<T> & q,QuatAssumeType assumeUnit)
```

Возвращает результат p.power с аргументами q, assumeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает p.power(q, assumeUnit)
```

<a id="sym-710410"></a>

## cv::Quat::power

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 427 · function

```
Quat<T> cv::Quat::power(const Quat<T> & q,QuatAssumeType assumeUnit) const
```

AST · строки 427–430

```
429 Возвращает cv::exp(q * log(assumeUnit))
```

<a id="sym-710411"></a>

## cv::Quat::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 433 · function

```
T cv::Quat::dot(Quat<T> q1) const
```

AST · строки 433–436

```
435 Возвращает w * q1.w + x * q1.x + y * q1.y + z * q1.z
```

<a id="sym-710412"></a>

## cv::crossProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 440 · function

```
Quat<T> cv::crossProduct(const Quat<T> & p,const Quat<T> & q)
```

Возвращает результат p.crossProduct с аргументами q. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает p.crossProduct(q)
```

<a id="sym-710413"></a>

## cv::Quat::crossProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 447 · function

```
Quat<T> cv::Quat::crossProduct(const Quat<T> & q) const
```

AST · строки 447–450

```
449 Возвращает Quat<T> (0, y * q.z - z * q.y, z * q.x - x * q.z, x * q.y - q.x * y)
```

<a id="sym-710414"></a>

## cv::Quat::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 453 · function

```
Quat<T> cv::Quat::normalize() const
```

AST · строки 453–461

```
455 Объявляет — T normVal = norm();
456 Если (normVal < CV_QUAT_EPS)
458   Вызывает CV_Error(Error::StsBadArg, "Cannot normalize this quaternion: the norm is too small.")
460 Возвращает Quat<T>(w / normVal, x / normVal, y / normVal, z / normVal)
```

<a id="sym-710415"></a>

## cv::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 464 · function

```
Quat<T> cv::inv(const Quat<T> & q,QuatAssumeType assumeUnit)
```

Возвращает результат q.inv с аргументами assumeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает q.inv(assumeUnit)
```

<a id="sym-710416"></a>

## cv::Quat::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 471 · function

```
Quat<T> cv::Quat::inv(QuatAssumeType assumeUnit) const
```

AST · строки 471–483

```
473 Если (assumeUnit)
475   Возвращает conjugate()
477 Объявляет — T norm2 = dot(*this);
478 Если (norm2 < CV_QUAT_EPS)
480   Вызывает CV_Error(Error::StsBadArg, "This quaternion do not have inverse quaternion")
482 Возвращает conjugate() / norm2
```

<a id="sym-710417"></a>

## cv::sinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 486 · function

```
Quat<T> cv::sinh(const Quat<T> & q)
```

Возвращает результат q.sinh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает q.sinh()
```

<a id="sym-710418"></a>

## cv::Quat::sinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 493 · function

```
Quat<T> cv::Quat::sinh() const
```

AST · строки 493–499

```
495 Объявляет — Vec<T, 3> v{x, y ,z};
496 Объявляет — T vNorm = std::sqrt(v.dot(v));
497 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : std::cosh(w) * std::sin(vNorm) / vNorm;
498 Возвращает Quat<T>(std::sinh(w) * std::cos(vNorm), v[0] * k, v[1] * k, v[2] * k)
```

<a id="sym-710419"></a>

## cv::cosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 503 · function

```
Quat<T> cv::cosh(const Quat<T> & q)
```

Возвращает результат q.cosh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает q.cosh()
```

<a id="sym-710420"></a>

## cv::Quat::cosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 510 · function

```
Quat<T> cv::Quat::cosh() const
```

AST · строки 510–516

```
512 Объявляет — Vec<T, 3> v{x, y ,z};
513 Объявляет — T vNorm = std::sqrt(v.dot(v));
514 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : std::sinh(w) * std::sin(vNorm) / vNorm;
515 Возвращает Quat<T>(std::cosh(w) * std::cos(vNorm), v[0] * k, v[1] * k, v[2] * k)
```

<a id="sym-710421"></a>

## cv::tanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 519 · function

```
Quat<T> cv::tanh(const Quat<T> & q)
```

Возвращает результат q.tanh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает q.tanh()
```

<a id="sym-710422"></a>

## cv::Quat::tanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 525 · function

```
Quat<T> cv::Quat::tanh() const
```

AST · строки 525–528

```
527 Возвращает sinh() * cosh().inv()
```

<a id="sym-710423"></a>

## cv::sin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 532 · function

```
Quat<T> cv::sin(const Quat<T> & q)
```

Возвращает результат q.sin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает q.sin()
```

<a id="sym-710424"></a>

## cv::Quat::sin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 539 · function

```
Quat<T> cv::Quat::sin() const
```

AST · строки 539–545

```
541 Объявляет — Vec<T, 3> v{x, y ,z};
542 Объявляет — T vNorm = std::sqrt(v.dot(v));
543 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : std::cos(w) * std::sinh(vNorm) / vNorm;
544 Возвращает Quat<T>(std::sin(w) * std::cosh(vNorm), v[0] * k, v[1] * k, v[2] * k)
```

<a id="sym-710425"></a>

## cv::cos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 548 · function

```
Quat<T> cv::cos(const Quat<T> & q)
```

Возвращает результат q.cos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает q.cos()
```

<a id="sym-710426"></a>

## cv::Quat::cos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 554 · function

```
Quat<T> cv::Quat::cos() const
```

AST · строки 554–560

```
556 Объявляет — Vec<T, 3> v{x, y ,z};
557 Объявляет — T vNorm = std::sqrt(v.dot(v));
558 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : std::sin(w) * std::sinh(vNorm) / vNorm;
559 Возвращает Quat<T>(std::cos(w) * std::cosh(vNorm), -v[0] * k, -v[1] * k, -v[2] * k)
```

<a id="sym-710427"></a>

## cv::tan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 563 · function

```
Quat<T> cv::tan(const Quat<T> & q)
```

Возвращает результат q.tan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает q.tan()
```

<a id="sym-710428"></a>

## cv::Quat::tan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 569 · function

```
Quat<T> cv::Quat::tan() const
```

AST · строки 569–572

```
571 Возвращает sin() * cos().inv()
```

<a id="sym-710429"></a>

## cv::asinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 575 · function

```
Quat<T> cv::asinh(const Quat<T> & q)
```

Возвращает результат q.asinh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает q.asinh()
```

<a id="sym-710430"></a>

## cv::Quat::asinh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 581 · function

```
Quat<T> cv::Quat::asinh() const
```

AST · строки 581–584

```
583 Возвращает cv::log(*this + cv::power(*this * *this + Quat<T>(1, 0, 0, 0), 0.5))
```

<a id="sym-710431"></a>

## cv::acosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 587 · function

```
Quat<T> cv::acosh(const Quat<T> & q)
```

Возвращает результат q.acosh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает q.acosh()
```

<a id="sym-710432"></a>

## cv::Quat::acosh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 593 · function

```
Quat<T> cv::Quat::acosh() const
```

AST · строки 593–596

```
595 Возвращает cv::log(*this + cv::power(*this * *this - Quat<T>(1,0,0,0), 0.5))
```

<a id="sym-710433"></a>

## cv::atanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 599 · function

```
Quat<T> cv::atanh(const Quat<T> & q)
```

Возвращает результат q.atanh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает q.atanh()
```

<a id="sym-710434"></a>

## cv::Quat::atanh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 605 · function

```
Quat<T> cv::Quat::atanh() const
```

AST · строки 605–611

```
607 Объявляет — Quat<T> ident(1, 0, 0, 0);
608 Объявляет — Quat<T> c1 = (ident + *this).log();
609 Объявляет — Quat<T> c2 = (ident - *this).log();
610 Возвращает 0.5 * (c1 - c2)
```

<a id="sym-710435"></a>

## cv::asin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 614 · function

```
Quat<T> cv::asin(const Quat<T> & q)
```

Возвращает результат q.asin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает q.asin()
```

<a id="sym-710436"></a>

## cv::Quat::asin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 620 · function

```
Quat<T> cv::Quat::asin() const
```

AST · строки 620–626

```
622 Объявляет — Quat<T> v(0, x, y, z);
623 Объявляет — T vNorm = v.norm();
624 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : vNorm;
625 Возвращает -v / k * (*this * v / k).asinh()
```

<a id="sym-710437"></a>

## cv::acos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 629 · function

```
Quat<T> cv::acos(const Quat<T> & q)
```

Возвращает результат q.acos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает q.acos()
```

<a id="sym-710438"></a>

## cv::Quat::acos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 635 · function

```
Quat<T> cv::Quat::acos() const
```

AST · строки 635–641

```
637 Объявляет — Quat<T> v(0, x, y, z);
638 Объявляет — T vNorm = v.norm();
639 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : vNorm;
640 Возвращает -v / k * acosh()
```

<a id="sym-710439"></a>

## cv::atan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 644 · function

```
Quat<T> cv::atan(const Quat<T> & q)
```

Возвращает результат q.atan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает q.atan()
```

<a id="sym-710440"></a>

## cv::Quat::atan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 650 · function

```
Quat<T> cv::Quat::atan() const
```

AST · строки 650–656

```
652 Объявляет — Quat<T> v(0, x, y, z);
653 Объявляет — T vNorm = v.norm();
654 Объявляет — T k = vNorm < CV_QUAT_EPS ? 1 : vNorm;
655 Возвращает -v / k * (*this * v / k).atanh()
```

<a id="sym-710441"></a>

## cv::Quat::getAngle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 659 · function

```
T cv::Quat::getAngle(QuatAssumeType assumeUnit) const
```

AST · строки 659–670

```
661 Если (assumeUnit)
663   Возвращает 2 * std::acos(w)
665 Если (norm() < CV_QUAT_EPS)
667   Вызывает CV_Error(Error::StsBadArg, "This quaternion does not represent a rotation")
669 Возвращает 2 * std::acos(w / norm())
```

<a id="sym-710442"></a>

## cv::Quat::getAxis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 673 · function

```
Vec<T,3> cv::Quat::getAxis(QuatAssumeType assumeUnit) const
```

AST · строки 673–682

```
675 Объявляет — T angle = getAngle(assumeUnit);
676 Объявляет — const T sin_v = std::sin(angle * 0.5);
677 Если (assumeUnit)
679   Возвращает Vec<T, 3>{x, y, z} / sin_v
681 Возвращает Vec<T, 3> {x, y, z} / (norm() * sin_v)
```

<a id="sym-710443"></a>

## cv::Quat::toRotMat4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 685 · function

```
Matx<T,4,4> cv::Quat::toRotMat4x4(QuatAssumeType assumeUnit) const
```

AST · строки 685–703

```
687 Объявляет — T a = w, b = x, c = y, d = z;
688 Если (!assumeUnit)
690   Объявляет — Quat<T> qTemp = normalize();
691   Записывает в a значение qTemp.w
692   Записывает в b значение qTemp.x
693   Записывает в c значение qTemp.y
694   Записывает в d значение qTemp.z
696 Объявляет — Matx<T, 4, 4> R{ 1 - 2 * (c * c + d * d), 2 * (b * c - a * d) , 2 * (b * d + a * c) , 0, 2 * (b * c + a * d) , 1 - 2 * (b * b + d * d), 2 * (c * d - a * b) , 0, 2 * (b * d - a * c) , 2 * (c * d + a * b) , 1 - 2 * (b * b + c * c), 0, 0 , 0 , 0 , 1, };
702 Возвращает R
```

<a id="sym-710444"></a>

## cv::Quat::toRotMat3x3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 706 · function

```
Matx<T,3,3> cv::Quat::toRotMat3x3(QuatAssumeType assumeUnit) const
```

AST · строки 706–723

```
708 Объявляет — T a = w, b = x, c = y, d = z;
709 Если (!assumeUnit)
711   Объявляет — Quat<T> qTemp = normalize();
712   Записывает в a значение qTemp.w
713   Записывает в b значение qTemp.x
714   Записывает в c значение qTemp.y
715   Записывает в d значение qTemp.z
717 Объявляет — Matx<T, 3, 3> R{ 1 - 2 * (c * c + d * d), 2 * (b * c - a * d) , 2 * (b * d + a * c), 2 * (b * c + a * d) , 1 - 2 * (b * b + d * d), 2 * (c * d - a * b), 2 * (b * d - a * c) , 2 * (c * d + a * b) , 1 - 2 * (b * b + c * c) };
722 Возвращает R
```

<a id="sym-710445"></a>

## cv::Quat::toRotVec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 726 · function

```
Vec<T,3> cv::Quat::toRotVec(QuatAssumeType assumeUnit) const
```

AST · строки 726–731

```
728 Объявляет — T angle = getAngle(assumeUnit);
729 Объявляет — Vec<T, 3> axis = getAxis(assumeUnit);
730 Возвращает angle * axis
```

<a id="sym-710446"></a>

## cv::Quat::toVec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 734 · function

```
Vec<T,4> cv::Quat::toVec() const
```

AST · строки 734–737

```
736 Возвращает Vec<T, 4>{w, x, y, z}
```

<a id="sym-710447"></a>

## cv::Quat::lerp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 740 · function

```
Quat<T> cv::Quat::lerp(const Quat<T> & q0,const Quat<T> & q1,const T t)
```

AST · строки 740–743

```
742 Возвращает (1 - t) * q0 + t * q1
```

<a id="sym-710448"></a>

## cv::Quat::slerp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 746 · function

```
Quat<T> cv::Quat::slerp(const Quat<T> & q0,const Quat<T> & q1,const T t,QuatAssumeType assumeUnit,bool directChange)
```

AST · строки 746–770

```
748 Объявляет — Quatd v0(q0);
749 Объявляет — Quatd v1(q1);
750 Если (!assumeUnit)
752   Записывает в v0 значение v0.normalize()
753   Записывает в v1 значение v1.normalize()
755 Объявляет — T cosTheta = v0.dot(v1);
756 Объявляет — constexpr T DOT_THRESHOLD = 0.995;
757 Если (cosTheta > DOT_THRESHOLD)
759   Возвращает nlerp(v0, v1, t, QUAT_ASSUME_UNIT)
762 Если (directChange && cosTheta < 0)
764   Записывает в v0 значение -v0
765   Записывает в cosTheta значение -cosTheta
767 Объявляет — T sinTheta = std::sqrt(1 - cosTheta * cosTheta);
768 Объявляет — T angle = atan2(sinTheta, cosTheta);
769 Возвращает (std::sin((1 - t) * angle) / (sinTheta) * v0 + std::sin(t * angle) / (sinTheta) * v1).normalize()
```

<a id="sym-710449"></a>

## cv::Quat::nlerp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 774 · function

```
Quat<T> cv::Quat::nlerp(const Quat<T> & q0,const Quat<T> & q1,const T t,QuatAssumeType assumeUnit)
```

AST · строки 774–788

```
776 Объявляет — Quat<T> v0(q0), v1(q1);
777 Если (v1.dot(v0) < 0)
779   Записывает в v0 значение -v0
781 Если (assumeUnit)
783   Возвращает ((1 - t) * v0 + t * v1).normalize()
785 Записывает в v0 значение v0.normalize()
786 Записывает в v1 значение v1.normalize()
787 Возвращает ((1 - t) * v0 + t * v1).normalize()
```

<a id="sym-710450"></a>

## cv::Quat::isNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 792 · function

```
bool cv::Quat::isNormal(T eps) const
```

AST · строки 792–799

```
795 Объявляет — double normVar = norm();
796 Если ((normVar > 1 - eps) && (normVar < 1 + eps))
797   Возвращает true
798 Возвращает false
```

<a id="sym-710451"></a>

## cv::Quat::assertNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 802 · function

```
void cv::Quat::assertNormal(T eps) const
```

AST · строки 802–806

```
804 Если (!isNormal(eps))
805   Вызывает CV_Error(Error::StsBadArg, "Quaternion should be normalized")
```

<a id="sym-710452"></a>

## cv::Quat::squad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 810 · function

```
Quat<T> cv::Quat::squad(const Quat<T> & q0,const Quat<T> & q1,const Quat<T> & q2,const Quat<T> & q3,const T t,QuatAssumeType assumeUnit,bool directChange)
```

AST · строки 810–827

```
815 Объявляет — Quat<T> v0(q0), v1(q1), v2(q2), v3(q3);
816 Если (!assumeUnit)
818   Записывает в v0 значение v0.normalize()
819   Записывает в v1 значение v1.normalize()
820   Записывает в v2 значение v2.normalize()
821   Записывает в v3 значение v3.normalize()
824 Объявляет — Quat<T> c0 = slerp(v0, v3, t, assumeUnit, directChange);
825 Объявляет — Quat<T> c1 = slerp(v1, v2, t, assumeUnit, directChange);
826 Возвращает slerp(c0, c1, 2 * t * (1 - t), assumeUnit, directChange)
```

<a id="sym-710453"></a>

## cv::Quat::interPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 830 · function

```
Quat<T> cv::Quat::interPoint(const Quat<T> & q0,const Quat<T> & q1,const Quat<T> & q2,QuatAssumeType assumeUnit)
```

AST · строки 830–841

```
833 Объявляет — Quat<T> v0(q0), v1(q1), v2(q2);
834 Если (!assumeUnit)
836   Записывает в v0 значение v0.normalize()
837   Записывает в v1 значение v1.normalize()
838   Записывает в v2 значение v2.normalize()
840 Возвращает v1 * cv::exp(-(cv::log(v1.conjugate() * v0, assumeUnit) + (cv::log(v1.conjugate() * v2, assumeUnit))) / 4)
```

<a id="sym-710454"></a>

## cv::Quat::spline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 844 · function

```
Quat<T> cv::Quat::spline(const Quat<T> & q0,const Quat<T> & q1,const Quat<T> & q2,const Quat<T> & q3,const T t,QuatAssumeType assumeUnit)
```

AST · строки 844–867

```
846 Объявляет — Quatd v0(q0), v1(q1), v2(q2), v3(q3);
847 Если (!assumeUnit)
849   Записывает в v0 значение v0.normalize()
850   Записывает в v1 значение v1.normalize()
851   Записывает в v2 значение v2.normalize()
852   Записывает в v3 значение v3.normalize()
854 Объявляет — T cosTheta;
855 Объявляет — std::vector<Quat<T>> vec{v0, v1, v2, v3};
856 Цикл — for (size_t i = 0; i < 3; ++i)
858   Записывает в cosTheta значение vec[i].dot(vec[i + 1])
859   Если (cosTheta < 0)
861     Записывает в vec[i + 1] значение -vec[i + 1]
864 Объявляет — Quat<T> s1 = interPoint(vec[0], vec[1], vec[2], QUAT_ASSUME_UNIT);
865 Объявляет — Quat<T> s2 = interPoint(vec[1], vec[2], vec[3], QUAT_ASSUME_UNIT);
866 Возвращает squad(vec[1], s1, s2, vec[2], t, assumeUnit, QUAT_ASSUME_NOT_UNIT)
```

<a id="sym-710455"></a>

## cv::detail::createFromAxisRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 872 · function

```
Quat<T> cv::detail::createFromAxisRot(int axis,const T theta)
```

AST · строки 872–881

```
874 Если (axis == 0)
875   Возвращает Quat<T>::createFromXRot(theta)
876 Если (axis == 1)
877   Возвращает Quat<T>::createFromYRot(theta)
878 Если (axis == 2)
879   Возвращает Quat<T>::createFromZRot(theta)
880 Вызывает CV_Assert(0)
```

<a id="sym-710456"></a>

## cv::detail::isIntAngleType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 883 · function

```
bool cv::detail::isIntAngleType(QuatEnum::EulerAnglesType eulerAnglesType)
```

Результат определяет оператор < для левого операнда eulerAnglesType и правого операнда QuatEnum::EXT_XYZ.

AST · строки 883–886

```
885 Возвращает eulerAnglesType < QuatEnum::EXT_XYZ
```

<a id="sym-710457"></a>

## cv::detail::isTaitBryan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 888 · function

```
bool cv::detail::isTaitBryan(QuatEnum::EulerAnglesType eulerAnglesType)
```

AST · строки 888–891

```
890 Возвращает eulerAnglesType/6 == 1 || eulerAnglesType/6 == 3
```

<a id="sym-710458"></a>

## cv::Quat::createFromYRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 895 · function

```
Quat<T> cv::Quat::createFromYRot(const T theta)
```

AST · строки 895–898

```
897 Возвращает Quat<T>{std::cos(theta * 0.5f), 0, std::sin(theta * 0.5f), 0}
```

<a id="sym-710459"></a>

## cv::Quat::createFromXRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 901 · function

```
Quat<T> cv::Quat::createFromXRot(const T theta)
```

AST · строки 901–903

```
902 Возвращает Quat<T>{std::cos(theta * 0.5f), std::sin(theta * 0.5f), 0, 0}
```

<a id="sym-710460"></a>

## cv::Quat::createFromZRot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 906 · function

```
Quat<T> cv::Quat::createFromZRot(const T theta)
```

AST · строки 906–908

```
907 Возвращает Quat<T>{std::cos(theta * 0.5f), 0, 0, std::sin(theta * 0.5f)}
```

<a id="sym-710461"></a>

## cv::Quat::createFromEulerAngles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 912 · function

```
Quat<T> cv::Quat::createFromEulerAngles(const Vec<T,3> & angles,QuatEnum::EulerAnglesType eulerAnglesType)
```

AST · строки 912–951

```
913 Вызывает CV_Assert(eulerAnglesType < QuatEnum::EulerAnglesType::EULER_ANGLES_MAX_VALUE)
914 Объявляет — static const int rotationAxis[24][3] = { {0, 1, 2}, ///< Intrinsic rotations with the Euler angles type X-Y-Z {0, 2, 1}, ///< Intrinsic rotations with the Euler angles type X-Z-Y {1, 0, 2}, ///< Intrinsic rotations with the Euler angles type Y-X-Z {1, 2, 0}, ///< Intrinsic rotations with the Euler angles type Y-Z-X {2, 0, 1}, ///< Intrinsic rotations with the Euler angles type Z-X-Y {2, 1, 0}, ///< Intrinsic rotations with the Euler angles type Z-Y-X {0, 1, 0}, ///< Intrinsic rotations with the Euler angles type X-Y-X {0, 2, 0}, ///< Intrinsic rotations with the Euler angles type X-Z-X {1, 0, 1}, ///< Intrinsic rotations with the Euler angles type Y-X-Y {1, 2, 1}, ///< Intrinsic rotations with the Euler angles type Y-Z-Y {2, 0, 2}, ///< Intrinsic rotations with the Euler angles type Z-X-Z {2, 1, 2}, ///< Intrinsic rotations with the Euler angles type Z-Y-Z {0, 1, 2}, ///< Extrinsic rotations with the Euler angles type X-Y-Z {0, 2, 1}, ///< Extrinsic rotations with the Euler angles type X-Z-Y {1, 0, 2}, ///< Extrinsic rotations with the Euler angles type Y-X-Z {1, 2, 0}, ///< Extrinsic rotations with the Euler angles type Y-Z-X {2, 0, 1}, ///< Extrinsic rotations with the Euler angles type Z-X-Y {2, 1, 0}, ///< Extrinsic rotations with the Euler angles type Z-Y-X {0, 1, 0}, ///< Extrinsic rotations with the Euler angles type X-Y-X {0, 2, 0}, ///< Extrinsic rotations with the Euler angles type X-Z-X {1, 0, 1}, ///< Extrinsic rotations with the Euler angles type Y-X-Y {1, 2, 1}, ///< Extrinsic rotations with the Euler angles type Y-Z-Y {2, 0, 2}, ///< Extrinsic rotations with the Euler angles type Z-X-Z {2, 1, 2} ///< Extrinsic rotations with the Euler angles type Z-Y-Z };
940 Объявляет — Quat<T> q1 = detail::createFromAxisRot(rotationAxis[eulerAnglesType][0], angles(0));
941 Объявляет — Quat<T> q2 = detail::createFromAxisRot(rotationAxis[eulerAnglesType][1], angles(1));
942 Объявляет — Quat<T> q3 = detail::createFromAxisRot(rotationAxis[eulerAnglesType][2], angles(2));
943 Если (detail::isIntAngleType(eulerAnglesType))
945   Возвращает q1 * q2 * q3
947 Иначе
949   Возвращает q3 * q2 * q1
```

<a id="sym-710462"></a>

## cv::Quat::toEulerAngles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/quaternion.inl.hpp, строка 954 · function

```
Vec<T,3> cv::Quat::toEulerAngles(QuatEnum::EulerAnglesType eulerAnglesType)
```

AST · строки 954–1058

```
955 Вызывает CV_Assert(eulerAnglesType < QuatEnum::EulerAnglesType::EULER_ANGLES_MAX_VALUE)
956 Объявляет — Matx33d R = toRotMat3x3();
957 Операция — enum { C_ZERO, C_PI, C_PI_2, N_CONSTANTS, R_0_0 = N_CONSTANTS, R_0_1, R_0_2, R_1_0, R_1_1, R_1_2, R_2_0, R_2_1, R_2_2 }
966 Объявляет — static const T constants_[N_CONSTANTS] = { 0, // C_ZERO (T)CV_PI, // C_PI (T)(CV_PI * 0.5) // C_PI_2, -C_PI_2 };
971 Объявляет — static const int rotationR_[24][12] = { {+R_0_2, +R_1_0, +R_1_1, C_PI_2, +R_2_1, +R_1_1, -C_PI_2, -R_1_2, +R_2_2, +R_0_2, -R_0_1, +R_0_0}, // INT_XYZ {+R_0_1, -R_1_2, +R_2_2, -C_PI_2, +R_2_0, +R_2_2, C_PI_2, +R_2_1, +R_1_1, -R_0_1, +R_0_2, +R_0_0}, // INT_XZY {+R_1_2, -R_0_1, +R_0_0, -C_PI_2, +R_0_1, +R_0_0, C_PI_2, +R_0_2, +R_2_2, -R_1_2, +R_1_0, +R_1_1}, // INT_YXZ {+R_1_0, +R_0_2, +R_2_2, C_PI_2, +R_0_2, +R_0_1, -C_PI_2, -R_2_0, +R_0_0, +R_1_0, -R_1_2, +R_1_1}, // INT_YZX {+R_2_1, +R_1_0, +R_0_0, C_PI_2, +R_1_0, +R_0_0, -C_PI_2, -R_0_1, +R_1_1, +R_2_1, -R_2_0, +R_2_2}, // INT_ZXY {+R_2_0, -R_0_1, +R_1_1, -C_PI_2, +R_1_2, +R_1_1, C_PI_2, +R_1_0, +R_0_0, -R_2_0, +R_2_1, +R_2_2}, // INT_ZYX {+R_0_0, +R_2_1, +R_2_2, C_ZERO, +R_1_2, +R_1_1, C_PI, +R_1_0, -R_2_0, +R_0_0, +R_0_1, +R_0_2}, // INT_XYX {+R_0_0, +R_2_1, +R_2_2, C_ZERO, -R_2_1, +R_2_2, C_PI, +R_2_0, +R_1_0, +R_0_0, +R_0_2, -R_0_1}, // INT_XZX {+R_1_1, +R_0_2, +R_0_0, C_ZERO, -R_2_0, +R_0_0, C_PI, +R_0_1, +R_2_1, +R_1_1, +R_1_0, -R_1_2}, // INT_YXY {+R_1_1, +R_0_2, +R_0_0, C_ZERO, +R_0_2, -R_0_0, C_PI, +R_2_1, -R_0_1, +R_1_1, +R_1_2, +R_1_0}, // INT_YZY {+R_2_2, +R_1_0, +R_1_1, C_ZERO, +R_1_0, +R_0_0, C_PI, +R_0_2, -R_1_2, +R_2_2, +R_2_0, +R_2_1}, // INT_ZXZ {+R_2_2, +R_1_0, +R_0_0, C_ZERO, +R_1_0, +R_0_0, C_PI, +R_1_2, +R_0_2, +R_2_2, +R_2_1, -R_2_0}, // INT_ZYZ {+R_2_0, -C_PI_2, -R_0_1, +R_1_1, C_PI_2, +R_1_2, +R_1_1, +R_2_1, +R_2_2, -R_2_0, +R_1_0, +R_0_0}, // EXT_XYZ {+R_1_0, C_PI_2, +R_0_2, +R_2_2, -C_PI_2, +R_0_2, +R_0_1, -R_1_2, +R_1_1, +R_1_0, -R_2_0, +R_0_0}, // EXT_XZY {+R_2_1, C_PI_2, +R_1_0, +R_0_0, -C_PI_2, +R_1_0, +R_0_0, -R_2_0, +R_2_2, +R_2_1, -R_0_1, +R_1_1}, // EXT_YXZ {+R_0_2, -C_PI_2, -R_1_2, +R_2_2, C_PI_2, +R_2_0, +R_2_2, +R_0_2, +R_0_0, -R_0_1, +R_2_1, +R_1_1}, // EXT_YZX {+R_1_2, -C_PI_2, -R_0_1, +R_0_0, C_PI_2, +R_0_1, +R_0_0, +R_1_0, +R_1_1, -R_1_2, +R_0_2, +R_2_2}, // EXT_ZXY {+R_0_2, C_PI_2, +R_1_0, +R_1_1, -C_PI_2, +R_2_1, +R_1_1, -R_0_1, +R_0_0, +R_0_2, -R_1_2, +R_2_2}, // EXT_ZYX {+R_0_0, C_ZERO, +R_2_1, +R_2_2, C_PI, +R_1_2, +R_1_1, +R_0_1, +R_0_2, +R_0_0, +R_1_0, -R_2_0}, // EXT_XYX {+R_0_0, C_ZERO, +R_2_1, +R_2_2, C_PI, +R_2_1, +R_2_2, +R_0_2, -R_0_1, +R_0_0, +R_2_0, +R_1_0}, // EXT_XZX {+R_1_1, C_ZERO, +R_0_2, +R_0_0, C_PI, -R_2_0, +R_0_0, +R_1_0, -R_1_2, +R_1_1, +R_0_1, +R_2_1}, // EXT_YXY {+R_1_1, C_ZERO, +R_0_2, +R_0_0, C_PI, +R_0_2, -R_0_0, +R_1_2, +R_1_0, +R_1_1, +R_2_1, -R_0_1}, // EXT_YZY {+R_2_2, C_ZERO, +R_1_0, +R_1_1, C_PI, +R_1_0, +R_0_0, +R_2_0, +R_2_1, +R_2_2, +R_0_2, -R_1_2}, // EXT_ZXZ {+R_2_2, C_ZERO, +R_1_0, +R_0_0, C_PI, +R_1_0, +R_0_0, +R_2_1, -R_2_0, +R_2_2, +R_1_2, +R_0_2}, // EXT_ZYZ };
998 Объявляет — T rotationR[12];
999 Цикл — for (int i = 0; i < 12; i++)
1001   Объявляет — int id = rotationR_[eulerAnglesType][i];
1002   Объявляет — unsigned idx = std::abs(id);
1003   Объявляет — T value = 0.0f;
1004   Если (idx < N_CONSTANTS)
1006     Записывает в value значение constants_[idx]
1008   Иначе
1010     Объявляет — unsigned r_idx = idx - N_CONSTANTS;
1011     Вызывает CV_DbgAssert(r_idx < 9)
1012     Записывает в value значение R.val[r_idx]
1014   Объявляет — bool isNegative = id < 0;
1015   Если (isNegative)
1016     Записывает в value значение -value
1017   Записывает в rotationR[i] значение value
1019 Объявляет — Vec<T, 3> angles;
1020 Если (detail::isIntAngleType(eulerAnglesType))
1022   Если (abs(rotationR[0] - 1) < CV_QUAT_CONVERT_THRESHOLD)
1024     Вызывает CV_LOG_WARNING(NULL,"Gimbal Lock occurs. Euler angles are non-unique, we set the third angle to 0")
1025     Записывает в angles значение {std::atan2(rotationR[1], rotationR[2]), rotationR[3], 0}
1026     Возвращает angles
1028   Иначе
1028     Если (abs(rotationR[0] + 1) < CV_QUAT_CONVERT_THRESHOLD)
1030       Вызывает CV_LOG_WARNING(NULL,"Gimbal Lock occurs. Euler angles are non-unique, we set the third angle to 0")
1031       Записывает в angles значение {std::atan2(rotationR[4], rotationR[5]), rotationR[6], 0}
1032       Возвращает angles
1035 Иначе
1037   Если (abs(rotationR[0] - 1) < CV_QUAT_CONVERT_THRESHOLD)
1039     Вызывает CV_LOG_WARNING(NULL,"Gimbal Lock occurs. Euler angles are non-unique, we set the first angle to 0")
1040     Записывает в angles значение {0, rotationR[1], std::atan2(rotationR[2], rotationR[3])}
1041     Возвращает angles
1043   Иначе
1043     Если (abs(rotationR[0] + 1) < CV_QUAT_CONVERT_THRESHOLD)
1045       Вызывает CV_LOG_WARNING(NULL,"Gimbal Lock occurs. Euler angles are non-unique, we set the first angle to 0")
1046       Записывает в angles значение {0, rotationR[4], std::atan2(rotationR[5], rotationR[6])}
1047       Возвращает angles
1051 Записывает в angles(0) значение std::atan2(rotationR[7], rotationR[8])
1052 Если (detail::isTaitBryan(eulerAnglesType))
1053   Записывает в angles(1) значение std::acos(rotationR[9])
1054 Иначе
1055   Записывает в angles(1) значение std::asin(rotationR[9])
1056 Записывает в angles(2) значение std::atan2(rotationR[10], rotationR[11])
1057 Возвращает angles
```

<a id="sym-710463"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 80 · function

```
_Tp cv::saturate_cast(uchar v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает _Tp(v)
```

<a id="sym-710464"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 82 · function

```
_Tp cv::saturate_cast(schar v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает _Tp(v)
```

<a id="sym-710465"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 84 · function

```
_Tp cv::saturate_cast(ushort v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает _Tp(v)
```

<a id="sym-710466"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 86 · function

```
_Tp cv::saturate_cast(short v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает _Tp(v)
```

<a id="sym-710467"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 88 · function

```
_Tp cv::saturate_cast(unsigned v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает _Tp(v)
```

<a id="sym-710468"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 90 · function

```
_Tp cv::saturate_cast(int v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает _Tp(v)
```

<a id="sym-710469"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 92 · function

```
_Tp cv::saturate_cast(float v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает _Tp(v)
```

<a id="sym-710470"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 94 · function

```
_Tp cv::saturate_cast(double v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает _Tp(v)
```

<a id="sym-710471"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 96 · function

```
_Tp cv::saturate_cast(int64 v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает _Tp(v)
```

<a id="sym-710472"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 98 · function

```
_Tp cv::saturate_cast(uint64 v)
```

Возвращает результат _Tp с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает _Tp(v)
```

<a id="sym-710473"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 100 · function

```
uchar cv::saturate_cast(schar v)
```

AST · строки 100–100

```
100 Возвращает (uchar)std::max((int)v, 0)
```

<a id="sym-710474"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 101 · function

```
uchar cv::saturate_cast(ushort v)
```

AST · строки 101–101

```
101 Возвращает (uchar)std::min((unsigned)v, (unsigned)UCHAR_MAX)
```

<a id="sym-710475"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 102 · function

```
uchar cv::saturate_cast(int v)
```

AST · строки 102–102

```
102 Возвращает (uchar)((unsigned)v <= UCHAR_MAX ? v : v > 0 ? UCHAR_MAX : 0)
```

<a id="sym-710476"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 103 · function

```
uchar cv::saturate_cast(short v)
```

AST · строки 103–103

```
103 Возвращает saturate_cast<uchar>((int)v)
```

<a id="sym-710477"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 104 · function

```
uchar cv::saturate_cast(unsigned v)
```

AST · строки 104–104

```
104 Возвращает (uchar)std::min(v, (unsigned)UCHAR_MAX)
```

<a id="sym-710478"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 105 · function

```
uchar cv::saturate_cast(float v)
```

AST · строки 105–105

```
105 Объявляет — int iv = cvRound(v);
105 Возвращает saturate_cast<uchar>(iv)
```

<a id="sym-710479"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 106 · function

```
uchar cv::saturate_cast(double v)
```

AST · строки 106–106

```
106 Объявляет — int iv = cvRound(v);
106 Возвращает saturate_cast<uchar>(iv)
```

<a id="sym-710480"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 107 · function

```
uchar cv::saturate_cast(int64 v)
```

AST · строки 107–107

```
107 Возвращает (uchar)((uint64)v <= (uint64)UCHAR_MAX ? v : v > 0 ? UCHAR_MAX : 0)
```

<a id="sym-710481"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 108 · function

```
uchar cv::saturate_cast(uint64 v)
```

AST · строки 108–108

```
108 Возвращает (uchar)std::min(v, (uint64)UCHAR_MAX)
```

<a id="sym-710482"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 110 · function

```
schar cv::saturate_cast(uchar v)
```

AST · строки 110–110

```
110 Возвращает (schar)std::min((int)v, SCHAR_MAX)
```

<a id="sym-710483"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 111 · function

```
schar cv::saturate_cast(ushort v)
```

AST · строки 111–111

```
111 Возвращает (schar)std::min((unsigned)v, (unsigned)SCHAR_MAX)
```

<a id="sym-710484"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 112 · function

```
schar cv::saturate_cast(int v)
```

AST · строки 112–112

```
112 Возвращает (schar)((unsigned)(v-SCHAR_MIN) <= (unsigned)UCHAR_MAX ? v : v > 0 ? SCHAR_MAX : SCHAR_MIN)
```

<a id="sym-710485"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 113 · function

```
schar cv::saturate_cast(short v)
```

AST · строки 113–113

```
113 Возвращает saturate_cast<schar>((int)v)
```

<a id="sym-710486"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 114 · function

```
schar cv::saturate_cast(unsigned v)
```

AST · строки 114–114

```
114 Возвращает (schar)std::min(v, (unsigned)SCHAR_MAX)
```

<a id="sym-710487"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 115 · function

```
schar cv::saturate_cast(float v)
```

AST · строки 115–115

```
115 Объявляет — int iv = cvRound(v);
115 Возвращает saturate_cast<schar>(iv)
```

<a id="sym-710488"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 116 · function

```
schar cv::saturate_cast(double v)
```

AST · строки 116–116

```
116 Объявляет — int iv = cvRound(v);
116 Возвращает saturate_cast<schar>(iv)
```

<a id="sym-710489"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 117 · function

```
schar cv::saturate_cast(int64 v)
```

AST · строки 117–117

```
117 Возвращает (schar)((uint64)((int64)v-SCHAR_MIN) <= (uint64)UCHAR_MAX ? v : v > 0 ? SCHAR_MAX : SCHAR_MIN)
```

<a id="sym-710490"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 118 · function

```
schar cv::saturate_cast(uint64 v)
```

AST · строки 118–118

```
118 Возвращает (schar)std::min(v, (uint64)SCHAR_MAX)
```

<a id="sym-710491"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 120 · function

```
ushort cv::saturate_cast(schar v)
```

AST · строки 120–120

```
120 Возвращает (ushort)std::max((int)v, 0)
```

<a id="sym-710492"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 121 · function

```
ushort cv::saturate_cast(short v)
```

AST · строки 121–121

```
121 Возвращает (ushort)std::max((int)v, 0)
```

<a id="sym-710493"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 122 · function

```
ushort cv::saturate_cast(int v)
```

AST · строки 122–122

```
122 Возвращает (ushort)((unsigned)v <= (unsigned)USHRT_MAX ? v : v > 0 ? USHRT_MAX : 0)
```

<a id="sym-710494"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 123 · function

```
ushort cv::saturate_cast(unsigned v)
```

AST · строки 123–123

```
123 Возвращает (ushort)std::min(v, (unsigned)USHRT_MAX)
```

<a id="sym-710495"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 124 · function

```
ushort cv::saturate_cast(float v)
```

AST · строки 124–124

```
124 Объявляет — int iv = cvRound(v);
124 Возвращает saturate_cast<ushort>(iv)
```

<a id="sym-710496"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 125 · function

```
ushort cv::saturate_cast(double v)
```

AST · строки 125–125

```
125 Объявляет — int iv = cvRound(v);
125 Возвращает saturate_cast<ushort>(iv)
```

<a id="sym-710497"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 126 · function

```
ushort cv::saturate_cast(int64 v)
```

AST · строки 126–126

```
126 Возвращает (ushort)((uint64)v <= (uint64)USHRT_MAX ? v : v > 0 ? USHRT_MAX : 0)
```

<a id="sym-710498"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 127 · function

```
ushort cv::saturate_cast(uint64 v)
```

AST · строки 127–127

```
127 Возвращает (ushort)std::min(v, (uint64)USHRT_MAX)
```

<a id="sym-710499"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 129 · function

```
short cv::saturate_cast(ushort v)
```

AST · строки 129–129

```
129 Возвращает (short)std::min((int)v, SHRT_MAX)
```

<a id="sym-710500"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 130 · function

```
short cv::saturate_cast(int v)
```

AST · строки 130–130

```
130 Возвращает (short)((unsigned)(v - SHRT_MIN) <= (unsigned)USHRT_MAX ? v : v > 0 ? SHRT_MAX : SHRT_MIN)
```

<a id="sym-710501"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 131 · function

```
short cv::saturate_cast(unsigned v)
```

AST · строки 131–131

```
131 Возвращает (short)std::min(v, (unsigned)SHRT_MAX)
```

<a id="sym-710502"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 132 · function

```
short cv::saturate_cast(float v)
```

AST · строки 132–132

```
132 Объявляет — int iv = cvRound(v);
132 Возвращает saturate_cast<short>(iv)
```

<a id="sym-710503"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 133 · function

```
short cv::saturate_cast(double v)
```

AST · строки 133–133

```
133 Объявляет — int iv = cvRound(v);
133 Возвращает saturate_cast<short>(iv)
```

<a id="sym-710504"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 134 · function

```
short cv::saturate_cast(int64 v)
```

AST · строки 134–134

```
134 Возвращает (short)((uint64)((int64)v - SHRT_MIN) <= (uint64)USHRT_MAX ? v : v > 0 ? SHRT_MAX : SHRT_MIN)
```

<a id="sym-710505"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 135 · function

```
short cv::saturate_cast(uint64 v)
```

AST · строки 135–135

```
135 Возвращает (short)std::min(v, (uint64)SHRT_MAX)
```

<a id="sym-710506"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 137 · function

```
int cv::saturate_cast(unsigned v)
```

AST · строки 137–137

```
137 Возвращает (int)std::min(v, (unsigned)INT_MAX)
```

<a id="sym-710507"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 138 · function

```
int cv::saturate_cast(int64 v)
```

AST · строки 138–138

```
138 Возвращает (int)((uint64)(v - INT_MIN) <= (uint64)UINT_MAX ? v : v > 0 ? INT_MAX : INT_MIN)
```

<a id="sym-710508"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 139 · function

```
int cv::saturate_cast(uint64 v)
```

AST · строки 139–139

```
139 Возвращает (int)std::min(v, (uint64)INT_MAX)
```

<a id="sym-710509"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 140 · function

```
int cv::saturate_cast(float v)
```

Возвращает результат cvRound с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает cvRound(v)
```

<a id="sym-710510"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 141 · function

```
int cv::saturate_cast(double v)
```

Возвращает результат cvRound с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает cvRound(v)
```

<a id="sym-710511"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 143 · function

```
unsigned cv::saturate_cast(schar v)
```

AST · строки 143–143

```
143 Возвращает (unsigned)std::max(v, (schar)0)
```

<a id="sym-710512"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 144 · function

```
unsigned cv::saturate_cast(short v)
```

AST · строки 144–144

```
144 Возвращает (unsigned)std::max(v, (short)0)
```

<a id="sym-710513"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 145 · function

```
unsigned cv::saturate_cast(int v)
```

AST · строки 145–145

```
145 Возвращает (unsigned)std::max(v, (int)0)
```

<a id="sym-710514"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 146 · function

```
unsigned cv::saturate_cast(int64 v)
```

AST · строки 146–146

```
146 Возвращает (unsigned)((uint64)v <= (uint64)UINT_MAX ? v : v > 0 ? UINT_MAX : 0)
```

<a id="sym-710515"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 147 · function

```
unsigned cv::saturate_cast(uint64 v)
```

AST · строки 147–147

```
147 Возвращает (unsigned)std::min(v, (uint64)UINT_MAX)
```

<a id="sym-710516"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 149 · function

```
unsigned cv::saturate_cast(float v)
```

AST · строки 149–149

```
149 Возвращает static_cast<unsigned>(cvRound(v))
```

<a id="sym-710517"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 150 · function

```
unsigned cv::saturate_cast(double v)
```

AST · строки 150–150

```
150 Возвращает static_cast<unsigned>(cvRound(v))
```

<a id="sym-710518"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 152 · function

```
uint64 cv::saturate_cast(schar v)
```

AST · строки 152–152

```
152 Возвращает (uint64)std::max(v, (schar)0)
```

<a id="sym-710519"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 153 · function

```
uint64 cv::saturate_cast(short v)
```

AST · строки 153–153

```
153 Возвращает (uint64)std::max(v, (short)0)
```

<a id="sym-710520"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 154 · function

```
uint64 cv::saturate_cast(int v)
```

AST · строки 154–154

```
154 Возвращает (uint64)std::max(v, (int)0)
```

<a id="sym-710521"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 155 · function

```
uint64 cv::saturate_cast(int64 v)
```

AST · строки 155–155

```
155 Возвращает (uint64)std::max(v, (int64)0)
```

<a id="sym-710522"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 157 · function

```
int64 cv::saturate_cast(uint64 v)
```

AST · строки 157–157

```
157 Возвращает (int64)std::min(v, (uint64)LLONG_MAX)
```

<a id="sym-710523"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 160 · function

```
_Tp cv::saturate_cast(float16_t v)
```

AST · строки 160–160

```
160 Возвращает saturate_cast<_Tp>((float)v)
```

<a id="sym-710524"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 164 · function

```
float16_t cv::saturate_cast(uchar v)
```

AST · строки 164–164

```
164 Возвращает float16_t((float)v)
```

<a id="sym-710525"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 165 · function

```
float16_t cv::saturate_cast(schar v)
```

AST · строки 165–165

```
165 Возвращает float16_t((float)v)
```

<a id="sym-710526"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 166 · function

```
float16_t cv::saturate_cast(ushort v)
```

AST · строки 166–166

```
166 Возвращает float16_t((float)v)
```

<a id="sym-710527"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 167 · function

```
float16_t cv::saturate_cast(short v)
```

AST · строки 167–167

```
167 Возвращает float16_t((float)v)
```

<a id="sym-710528"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 168 · function

```
float16_t cv::saturate_cast(unsigned v)
```

AST · строки 168–168

```
168 Возвращает float16_t((float)v)
```

<a id="sym-710529"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 169 · function

```
float16_t cv::saturate_cast(int v)
```

AST · строки 169–169

```
169 Возвращает float16_t((float)v)
```

<a id="sym-710530"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 170 · function

```
float16_t cv::saturate_cast(uint64 v)
```

AST · строки 170–170

```
170 Возвращает float16_t((float)v)
```

<a id="sym-710531"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 171 · function

```
float16_t cv::saturate_cast(int64 v)
```

AST · строки 171–171

```
171 Возвращает float16_t((float)v)
```

<a id="sym-710532"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 172 · function

```
float16_t cv::saturate_cast(float v)
```

Возвращает результат float16_t с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает float16_t(v)
```

<a id="sym-710533"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/saturate.hpp, строка 173 · function

```
float16_t cv::saturate_cast(double v)
```

AST · строки 173–173

```
173 Возвращает float16_t((float)v)
```

<a id="sym-710534"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 93 · function

```
cv::softfloat::softfloat()
```

Выполняет присваивание v из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в v значение 0
```

<a id="sym-710535"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 95 · function

```
cv::softfloat::softfloat(const softfloat & c)
```

Выполняет присваивание v из c.v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в v значение c.v
```

<a id="sym-710536"></a>

## cv::softfloat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 97 · function

```
softfloat & cv::softfloat::operator =(const softfloat & c)
```

Границы Ctags · строки 97–101

```
99 Если (&c != this)
99   Записывает в v значение c.v
100 Возвращает *this
```

<a id="sym-710537"></a>

## cv::softfloat::fromRaw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 106 · function

```
const softfloat cv::softfloat::fromRaw(const uint32_t a)
```

AST · строки 106–106

```
106 Объявляет — softfloat x;
106 Записывает в x.v значение a
106 Возвращает x
```

<a id="sym-710538"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 109 · prototype

```
cv::softfloat::softfloat(const uint32_t)
```

Комментарий исходника

```
@brief Construct from integer
```

<a id="sym-710539"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 110 · prototype

```
cv::softfloat::softfloat(const uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-710540"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 111 · prototype

```
cv::softfloat::softfloat(const int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-710541"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 112 · prototype

```
cv::softfloat::softfloat(const int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-710542"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 116 · function

```
cv::softfloat::softfloat(const int a)
```

AST · строки 116–116

```
116 Записывает в *this значение softfloat(static_cast<int32_t>(a))
```

<a id="sym-710543"></a>

## cv::softfloat::softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 120 · function

```
cv::softfloat::softfloat(const float a)
```

AST · строки 120–120

```
120 Объявляет — Cv32suf s;
120 Записывает в s.f значение a
120 Записывает в v значение s.u
```

<a id="sym-710544"></a>

## cv::softfloat::operator softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 123 · prototype

```
cv::softfloat::operator softdouble() const
```

Комментарий исходника

```
@brief Type casts
```

<a id="sym-710545"></a>

## cv::softfloat::operator float

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 124 · function

```
cv::softfloat::operator float() const
```

Границы Ctags · строки 124–124

```
124 Объявляет — Cv32suf s;
124 Записывает в s.u значение v
124 Возвращает s.f
```

<a id="sym-710546"></a>

## cv::softfloat::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 127 · prototype

```
softfloat cv::softfloat::operator +(const softfloat &) const
```

Комментарий исходника

```
@brief Basic arithmetics
```

<a id="sym-710547"></a>

## cv::softfloat::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 128 · prototype

```
softfloat cv::softfloat::operator -(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710548"></a>

## cv::softfloat::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 129 · prototype

```
softfloat cv::softfloat::operator *(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710549"></a>

## cv::softfloat::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 130 · prototype

```
softfloat cv::softfloat::operator /(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710550"></a>

## cv::softfloat::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 131 · function

```
softfloat cv::softfloat::operator -() const
```

AST · строки 131–131

```
131 Объявляет — softfloat x;
131 Записывает в x.v значение v ^ (1U << 31)
131 Возвращает x
```

<a id="sym-710551"></a>

## cv::softfloat::operator %

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 146 · prototype

```
softfloat cv::softfloat::operator %(const softfloat &) const
```

Комментарий исходника

```
@brief Remainder operator

A quote from original SoftFloat manual:

> The IEEE Standard remainder operation computes the value
> a - n * b, where n is the integer closest to a / b.
> If a / b is exactly halfway between two integers, n is the even integer
> closest to a / b. The IEEE Standard’s remainder operation is always exact and so requires no rounding.
> Depending on the relative magnitudes of the operands, the remainder functions
> can take considerably longer to execute than the other SoftFloat functions.
> This is an inherent characteristic of the remainder operation itself and is not a flaw
> in the SoftFloat implementation.
```

<a id="sym-710552"></a>

## cv::softfloat::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 148 · function

```
softfloat & cv::softfloat::operator +=(const softfloat & a)
```

Границы Ctags · строки 148–148

```
148 Записывает в *this значение *this + a
148 Возвращает *this
```

<a id="sym-710553"></a>

## cv::softfloat::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 149 · function

```
softfloat & cv::softfloat::operator -=(const softfloat & a)
```

Границы Ctags · строки 149–149

```
149 Записывает в *this значение *this - a
149 Возвращает *this
```

<a id="sym-710554"></a>

## cv::softfloat::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 150 · function

```
softfloat & cv::softfloat::operator *=(const softfloat & a)
```

Границы Ctags · строки 150–150

```
150 Записывает в *this значение *this * a
150 Возвращает *this
```

<a id="sym-710555"></a>

## cv::softfloat::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 151 · function

```
softfloat & cv::softfloat::operator /=(const softfloat & a)
```

Границы Ctags · строки 151–151

```
151 Записывает в *this значение *this / a
151 Возвращает *this
```

<a id="sym-710556"></a>

## cv::softfloat::operator %=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 152 · function

```
softfloat & cv::softfloat::operator %=(const softfloat & a)
```

Границы Ctags · строки 152–152

```
152 Записывает в *this значение *this % a
152 Возвращает *this
```

<a id="sym-710557"></a>

## cv::softfloat::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 160 · prototype

```
bool cv::softfloat::operator ==(const softfloat &) const
```

Комментарий исходника

```
@brief Comparison operations

- Any operation with NaN produces false
+ The only exception is when x is NaN: x != y for any y.
- Positive and negative zeros are equal
```

<a id="sym-710558"></a>

## cv::softfloat::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 161 · prototype

```
bool cv::softfloat::operator !=(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710559"></a>

## cv::softfloat::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 162 · prototype

```
bool cv::softfloat::operator >(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710560"></a>

## cv::softfloat::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 163 · prototype

```
bool cv::softfloat::operator >=(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710561"></a>

## cv::softfloat::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 164 · prototype

```
bool cv::softfloat::operator <(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710562"></a>

## cv::softfloat::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 165 · prototype

```
bool cv::softfloat::operator <=(const softfloat &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710563"></a>

## cv::softfloat::isNaN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 168 · function

```
bool cv::softfloat::isNaN() const
```

AST · строки 168–168

```
168 Возвращает (v & 0x7fffffff) > 0x7f800000
```

<a id="sym-710564"></a>

## cv::softfloat::isInf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 170 · function

```
bool cv::softfloat::isInf() const
```

AST · строки 170–170

```
170 Возвращает (v & 0x7fffffff) == 0x7f800000
```

<a id="sym-710565"></a>

## cv::softfloat::isSubnormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 172 · function

```
bool cv::softfloat::isSubnormal() const
```

AST · строки 172–172

```
172 Возвращает ((v >> 23) & 0xFF) == 0
```

<a id="sym-710566"></a>

## cv::softfloat::getSign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 175 · function

```
bool cv::softfloat::getSign() const
```

AST · строки 175–175

```
175 Возвращает (v >> 31) != 0
```

<a id="sym-710567"></a>

## cv::softfloat::setSign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 177 · function

```
softfloat cv::softfloat::setSign(bool sign) const
```

AST · строки 177–177

```
177 Объявляет — softfloat x;
177 Записывает в x.v значение (v & ((1U << 31) - 1)) | ((uint32_t)sign << 31)
177 Возвращает x
```

<a id="sym-710568"></a>

## cv::softfloat::getExp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 179 · function

```
int cv::softfloat::getExp() const
```

AST · строки 179–179

```
179 Возвращает ((v >> 23) & 0xFF) - 127
```

<a id="sym-710569"></a>

## cv::softfloat::setExp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 181 · function

```
softfloat cv::softfloat::setExp(int e) const
```

AST · строки 181–181

```
181 Объявляет — softfloat x;
181 Записывает в x.v значение (v & 0x807fffff) | (((e + 127) & 0xFF) << 23 )
181 Возвращает x
```

<a id="sym-710570"></a>

## cv::softfloat::getFrac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 187 · function

```
softfloat cv::softfloat::getFrac() const
```

AST · строки 187–191

```
189 Объявляет — uint_fast32_t vv = (v & 0x007fffff) | (127 << 23);
190 Возвращает softfloat::fromRaw(vv)
```

<a id="sym-710571"></a>

## cv::softfloat::setFrac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 196 · function

```
softfloat cv::softfloat::setFrac(const softfloat & s) const
```

AST · строки 196–201

```
198 Объявляет — softfloat x;
199 Записывает в x.v значение (v & 0xff800000) | (s.v & 0x007fffff)
200 Возвращает x
```

<a id="sym-710572"></a>

## cv::softfloat::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 204 · function

```
softfloat cv::softfloat::zero()
```

Возвращает результат softfloat::fromRaw с аргументами  0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает softfloat::fromRaw( 0 )
```

<a id="sym-710573"></a>

## cv::softfloat::inf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 206 · function

```
softfloat cv::softfloat::inf()
```

Возвращает результат softfloat::fromRaw с аргументами  0xFF << 23 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает softfloat::fromRaw( 0xFF << 23 )
```

<a id="sym-710574"></a>

## cv::softfloat::nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 208 · function

```
softfloat cv::softfloat::nan()
```

Возвращает результат softfloat::fromRaw с аргументами  0x7fffffff . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает softfloat::fromRaw( 0x7fffffff )
```

<a id="sym-710575"></a>

## cv::softfloat::one

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 210 · function

```
softfloat cv::softfloat::one()
```

Возвращает результат softfloat::fromRaw с аргументами  127 << 23 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает softfloat::fromRaw( 127 << 23 )
```

<a id="sym-710576"></a>

## cv::softfloat::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 212 · function

```
softfloat cv::softfloat::min()
```

Возвращает результат softfloat::fromRaw с аргументами  0x01 << 23 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает softfloat::fromRaw( 0x01 << 23 )
```

<a id="sym-710577"></a>

## cv::softfloat::eps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 214 · function

```
softfloat cv::softfloat::eps()
```

AST · строки 214–214

```
214 Возвращает softfloat::fromRaw( (127 - 23) << 23 )
```

<a id="sym-710578"></a>

## cv::softfloat::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 216 · function

```
softfloat cv::softfloat::max()
```

AST · строки 216–216

```
216 Возвращает softfloat::fromRaw( (0xFF << 23) - 1 )
```

<a id="sym-710579"></a>

## cv::softfloat::pi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 218 · function

```
softfloat cv::softfloat::pi()
```

Возвращает результат softfloat::fromRaw с аргументами  0x40490fdb . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает softfloat::fromRaw( 0x40490fdb )
```

<a id="sym-710580"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 230 · function

```
cv::softdouble::softdouble()
```

AST · строки 230–230

```
230 Инициализирует — : v(0)
230 Пустое тело функции.
```

<a id="sym-710581"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 232 · function

```
cv::softdouble::softdouble(const softdouble & c)
```

Выполняет присваивание v из c.v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в v значение c.v
```

<a id="sym-710582"></a>

## cv::softdouble::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 234 · function

```
softdouble & cv::softdouble::operator =(const softdouble & c)
```

Границы Ctags · строки 234–238

```
236 Если (&c != this)
236   Записывает в v значение c.v
237 Возвращает *this
```

<a id="sym-710583"></a>

## cv::softdouble::fromRaw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 243 · function

```
softdouble cv::softdouble::fromRaw(const uint64_t a)
```

AST · строки 243–243

```
243 Объявляет — softdouble x;
243 Записывает в x.v значение a
243 Возвращает x
```

<a id="sym-710584"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 246 · prototype

```
cv::softdouble::softdouble(const uint32_t)
```

Комментарий исходника

```
@brief Construct from integer
```

<a id="sym-710585"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 247 · prototype

```
cv::softdouble::softdouble(const uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-710586"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 248 · prototype

```
cv::softdouble::softdouble(const int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-710587"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 249 · prototype

```
cv::softdouble::softdouble(const int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-710588"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 253 · function

```
cv::softdouble::softdouble(const int a)
```

AST · строки 253–253

```
253 Записывает в *this значение softdouble(static_cast<int32_t>(a))
```

<a id="sym-710589"></a>

## cv::softdouble::softdouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 257 · function

```
cv::softdouble::softdouble(const double a)
```

AST · строки 257–257

```
257 Объявляет — Cv64suf s;
257 Записывает в s.f значение a
257 Записывает в v значение s.u
```

<a id="sym-710590"></a>

## cv::softdouble::operator softfloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 260 · prototype

```
cv::softdouble::operator softfloat() const
```

Комментарий исходника

```
@brief Type casts
```

<a id="sym-710591"></a>

## cv::softdouble::operator double

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 261 · function

```
cv::softdouble::operator double() const
```

Границы Ctags · строки 261–261

```
261 Объявляет — Cv64suf s;
261 Записывает в s.u значение v
261 Возвращает s.f
```

<a id="sym-710592"></a>

## cv::softdouble::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 264 · prototype

```
softdouble cv::softdouble::operator +(const softdouble &) const
```

Комментарий исходника

```
@brief Basic arithmetics
```

<a id="sym-710593"></a>

## cv::softdouble::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 265 · prototype

```
softdouble cv::softdouble::operator -(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710594"></a>

## cv::softdouble::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 266 · prototype

```
softdouble cv::softdouble::operator *(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710595"></a>

## cv::softdouble::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 267 · prototype

```
softdouble cv::softdouble::operator /(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710596"></a>

## cv::softdouble::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 268 · function

```
softdouble cv::softdouble::operator -() const
```

AST · строки 268–268

```
268 Объявляет — softdouble x;
268 Записывает в x.v значение v ^ (1ULL << 63)
268 Возвращает x
```

<a id="sym-710597"></a>

## cv::softdouble::operator %

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 283 · prototype

```
softdouble cv::softdouble::operator %(const softdouble &) const
```

Комментарий исходника

```
@brief Remainder operator

A quote from original SoftFloat manual:

> The IEEE Standard remainder operation computes the value
> a - n * b, where n is the integer closest to a / b.
> If a / b is exactly halfway between two integers, n is the even integer
> closest to a / b. The IEEE Standard’s remainder operation is always exact and so requires no rounding.
> Depending on the relative magnitudes of the operands, the remainder functions
> can take considerably longer to execute than the other SoftFloat functions.
> This is an inherent characteristic of the remainder operation itself and is not a flaw
> in the SoftFloat implementation.
```

<a id="sym-710598"></a>

## cv::softdouble::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 285 · function

```
softdouble & cv::softdouble::operator +=(const softdouble & a)
```

Границы Ctags · строки 285–285

```
285 Записывает в *this значение *this + a
285 Возвращает *this
```

<a id="sym-710599"></a>

## cv::softdouble::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 286 · function

```
softdouble & cv::softdouble::operator -=(const softdouble & a)
```

Границы Ctags · строки 286–286

```
286 Записывает в *this значение *this - a
286 Возвращает *this
```

<a id="sym-710600"></a>

## cv::softdouble::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 287 · function

```
softdouble & cv::softdouble::operator *=(const softdouble & a)
```

Границы Ctags · строки 287–287

```
287 Записывает в *this значение *this * a
287 Возвращает *this
```

<a id="sym-710601"></a>

## cv::softdouble::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 288 · function

```
softdouble & cv::softdouble::operator /=(const softdouble & a)
```

Границы Ctags · строки 288–288

```
288 Записывает в *this значение *this / a
288 Возвращает *this
```

<a id="sym-710602"></a>

## cv::softdouble::operator %=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 289 · function

```
softdouble & cv::softdouble::operator %=(const softdouble & a)
```

Границы Ctags · строки 289–289

```
289 Записывает в *this значение *this % a
289 Возвращает *this
```

<a id="sym-710603"></a>

## cv::softdouble::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 297 · prototype

```
bool cv::softdouble::operator ==(const softdouble &) const
```

Комментарий исходника

```
@brief Comparison operations

- Any operation with NaN produces false
+ The only exception is when x is NaN: x != y for any y.
- Positive and negative zeros are equal
```

<a id="sym-710604"></a>

## cv::softdouble::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 298 · prototype

```
bool cv::softdouble::operator !=(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710605"></a>

## cv::softdouble::operator >

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 299 · prototype

```
bool cv::softdouble::operator >(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710606"></a>

## cv::softdouble::operator >=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 300 · prototype

```
bool cv::softdouble::operator >=(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710607"></a>

## cv::softdouble::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 301 · prototype

```
bool cv::softdouble::operator <(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710608"></a>

## cv::softdouble::operator <=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 302 · prototype

```
bool cv::softdouble::operator <=(const softdouble &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-710609"></a>

## cv::softdouble::isNaN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 305 · function

```
bool cv::softdouble::isNaN() const
```

AST · строки 305–305

```
305 Возвращает (v & 0x7fffffffffffffff) > 0x7ff0000000000000
```

<a id="sym-710610"></a>

## cv::softdouble::isInf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 307 · function

```
bool cv::softdouble::isInf() const
```

AST · строки 307–307

```
307 Возвращает (v & 0x7fffffffffffffff) == 0x7ff0000000000000
```

<a id="sym-710611"></a>

## cv::softdouble::isSubnormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 309 · function

```
bool cv::softdouble::isSubnormal() const
```

AST · строки 309–309

```
309 Возвращает ((v >> 52) & 0x7FF) == 0
```

<a id="sym-710612"></a>

## cv::softdouble::getSign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 312 · function

```
bool cv::softdouble::getSign() const
```

AST · строки 312–312

```
312 Возвращает (v >> 63) != 0
```

<a id="sym-710613"></a>

## cv::softdouble::setSign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 314 · function

```
softdouble cv::softdouble::setSign(bool sign) const
```

AST · строки 314–314

```
314 Объявляет — softdouble x;
314 Записывает в x.v значение (v & ((1ULL << 63) - 1)) | ((uint_fast64_t)(sign) << 63)
314 Возвращает x
```

<a id="sym-710614"></a>

## cv::softdouble::getExp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 316 · function

```
int cv::softdouble::getExp() const
```

AST · строки 316–316

```
316 Возвращает ((v >> 52) & 0x7FF) - 1023
```

<a id="sym-710615"></a>

## cv::softdouble::setExp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 318 · function

```
softdouble cv::softdouble::setExp(int e) const
```

AST · строки 318–323

```
320 Объявляет — softdouble x;
321 Записывает в x.v значение (v & 0x800FFFFFFFFFFFFF) | ((uint_fast64_t)((e + 1023) & 0x7FF) << 52)
322 Возвращает x
```

<a id="sym-710616"></a>

## cv::softdouble::getFrac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 329 · function

```
softdouble cv::softdouble::getFrac() const
```

AST · строки 329–333

```
331 Объявляет — uint_fast64_t vv = (v & 0x000FFFFFFFFFFFFF) | ((uint_fast64_t)(1023) << 52);
332 Возвращает softdouble::fromRaw(vv)
```

<a id="sym-710617"></a>

## cv::softdouble::setFrac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 338 · function

```
softdouble cv::softdouble::setFrac(const softdouble & s) const
```

AST · строки 338–343

```
340 Объявляет — softdouble x;
341 Записывает в x.v значение (v & 0xFFF0000000000000) | (s.v & 0x000FFFFFFFFFFFFF)
342 Возвращает x
```

<a id="sym-710618"></a>

## cv::softdouble::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 346 · function

```
softdouble cv::softdouble::zero()
```

Возвращает результат softdouble::fromRaw с аргументами  0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает softdouble::fromRaw( 0 )
```

<a id="sym-710619"></a>

## cv::softdouble::inf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 348 · function

```
softdouble cv::softdouble::inf()
```

AST · строки 348–348

```
348 Возвращает softdouble::fromRaw( (uint_fast64_t)(0x7FF) << 52 )
```

<a id="sym-710620"></a>

## cv::softdouble::nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 350 · function

```
softdouble cv::softdouble::nan()
```

AST · строки 350–350

```
350 Возвращает softdouble::fromRaw( CV_BIG_INT(0x7FFFFFFFFFFFFFFF) )
```

<a id="sym-710621"></a>

## cv::softdouble::one

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 352 · function

```
softdouble cv::softdouble::one()
```

AST · строки 352–352

```
352 Возвращает softdouble::fromRaw( (uint_fast64_t)( 1023) << 52 )
```

<a id="sym-710622"></a>

## cv::softdouble::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 354 · function

```
softdouble cv::softdouble::min()
```

AST · строки 354–354

```
354 Возвращает softdouble::fromRaw( (uint_fast64_t)( 0x01) << 52 )
```

<a id="sym-710623"></a>

## cv::softdouble::eps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 356 · function

```
softdouble cv::softdouble::eps()
```

AST · строки 356–356

```
356 Возвращает softdouble::fromRaw( (uint_fast64_t)( 1023 - 52 ) << 52 )
```

<a id="sym-710624"></a>

## cv::softdouble::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 358 · function

```
softdouble cv::softdouble::max()
```

AST · строки 358–358

```
358 Возвращает softdouble::fromRaw( ((uint_fast64_t)(0x7FF) << 52) - 1 )
```

<a id="sym-710625"></a>

## cv::softdouble::pi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 360 · function

```
softdouble cv::softdouble::pi()
```

AST · строки 360–360

```
360 Возвращает softdouble::fromRaw( CV_BIG_INT(0x400921FB54442D18) )
```

<a id="sym-710626"></a>

## cv::mulAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 372 · prototype

```
CV_EXPORTS softfloat cv::mulAdd(const softfloat & a,const softfloat & b,const softfloat & c)
```

Комментарий исходника

```
@brief Fused Multiplication and Addition

Computes (a*b)+c with single rounding
```

<a id="sym-710627"></a>

## cv::mulAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 373 · prototype

```
CV_EXPORTS softdouble cv::mulAdd(const softdouble & a,const softdouble & b,const softdouble & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-710628"></a>

## cv::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 376 · prototype

```
CV_EXPORTS softfloat cv::sqrt(const softfloat & a)
```

Комментарий исходника

```
@brief Square root
```

<a id="sym-710629"></a>

## cv::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 377 · prototype

```
CV_EXPORTS softdouble cv::sqrt(const softdouble & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-710630"></a>

## cvTrunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 385 · prototype

```
CV_EXPORTS int cvTrunc(const cv::softfloat & a)
```

Комментарий исходника

```
@brief Truncates number to integer with minimum magnitude
```

<a id="sym-710631"></a>

## cvTrunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 386 · prototype

```
CV_EXPORTS int cvTrunc(const cv::softdouble & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-710632"></a>

## cvRound

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 389 · prototype

```
CV_EXPORTS int cvRound(const cv::softfloat & a)
```

Комментарий исходника

```
@brief Rounds a number to nearest even integer
```

<a id="sym-710633"></a>

## cvRound

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 390 · prototype

```
CV_EXPORTS int cvRound(const cv::softdouble & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-710634"></a>

## cvRound64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 393 · prototype

```
CV_EXPORTS int64_t cvRound64(const cv::softdouble & a)
```

Комментарий исходника

```
@brief Rounds a number to nearest even long long integer
```

<a id="sym-710635"></a>

## cvFloor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 396 · prototype

```
CV_EXPORTS int cvFloor(const cv::softfloat & a)
```

Комментарий исходника

```
@brief Rounds a number down to integer
```

<a id="sym-710636"></a>

## cvFloor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 397 · prototype

```
CV_EXPORTS int cvFloor(const cv::softdouble & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-710637"></a>

## cvCeil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 400 · prototype

```
CV_EXPORTS int cvCeil(const cv::softfloat & a)
```

Комментарий исходника

```
@brief Rounds number up to integer
```

<a id="sym-710638"></a>

## cvCeil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 401 · prototype

```
CV_EXPORTS int cvCeil(const cv::softdouble & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-710639"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 406 · function

```
_Tp cv::saturate_cast(softfloat a)
```

Возвращает результат _Tp с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает _Tp(a)
```

<a id="sym-710640"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 407 · function

```
_Tp cv::saturate_cast(softdouble a)
```

Возвращает результат _Tp с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–407

```
407 Возвращает _Tp(a)
```

<a id="sym-710641"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 409 · function

```
uchar cv::saturate_cast(softfloat a)
```

AST · строки 409–409

```
409 Возвращает (uchar)std::max(std::min(cvRound(a), (int)UCHAR_MAX), 0)
```

<a id="sym-710642"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 410 · function

```
uchar cv::saturate_cast(softdouble a)
```

AST · строки 410–410

```
410 Возвращает (uchar)std::max(std::min(cvRound(a), (int)UCHAR_MAX), 0)
```

<a id="sym-710643"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 412 · function

```
schar cv::saturate_cast(softfloat a)
```

AST · строки 412–412

```
412 Возвращает (schar)std::min(std::max(cvRound(a), (int)SCHAR_MIN), (int)SCHAR_MAX)
```

<a id="sym-710644"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 413 · function

```
schar cv::saturate_cast(softdouble a)
```

AST · строки 413–413

```
413 Возвращает (schar)std::min(std::max(cvRound(a), (int)SCHAR_MIN), (int)SCHAR_MAX)
```

<a id="sym-710645"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 415 · function

```
ushort cv::saturate_cast(softfloat a)
```

AST · строки 415–415

```
415 Возвращает (ushort)std::max(std::min(cvRound(a), (int)USHRT_MAX), 0)
```

<a id="sym-710646"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 416 · function

```
ushort cv::saturate_cast(softdouble a)
```

AST · строки 416–416

```
416 Возвращает (ushort)std::max(std::min(cvRound(a), (int)USHRT_MAX), 0)
```

<a id="sym-710647"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 418 · function

```
short cv::saturate_cast(softfloat a)
```

AST · строки 418–418

```
418 Возвращает (short)std::min(std::max(cvRound(a), (int)SHRT_MIN), (int)SHRT_MAX)
```

<a id="sym-710648"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 419 · function

```
short cv::saturate_cast(softdouble a)
```

AST · строки 419–419

```
419 Возвращает (short)std::min(std::max(cvRound(a), (int)SHRT_MIN), (int)SHRT_MAX)
```

<a id="sym-710649"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 421 · function

```
int cv::saturate_cast(softfloat a)
```

Возвращает результат cvRound с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает cvRound(a)
```

<a id="sym-710650"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 422 · function

```
int cv::saturate_cast(softdouble a)
```

Возвращает результат cvRound с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает cvRound(a)
```

<a id="sym-710651"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 424 · function

```
int64_t cv::saturate_cast(softfloat a)
```

Возвращает результат cvRound с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает cvRound(a)
```

<a id="sym-710652"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 425 · function

```
int64_t cv::saturate_cast(softdouble a)
```

Возвращает результат cvRound64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает cvRound64(a)
```

<a id="sym-710653"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 430 · function

```
unsigned cv::saturate_cast(softfloat a)
```

Возвращает результат cvRound с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает cvRound(a)
```

<a id="sym-710654"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 431 · function

```
unsigned cv::saturate_cast(softdouble a)
```

Возвращает результат cvRound с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–431

```
431 Возвращает cvRound(a)
```

<a id="sym-710655"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 433 · function

```
uint64_t cv::saturate_cast(softfloat a)
```

Возвращает результат cvRound с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает cvRound(a)
```

<a id="sym-710656"></a>

## cv::saturate_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 434 · function

```
uint64_t cv::saturate_cast(softdouble a)
```

Возвращает результат cvRound64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает cvRound64(a)
```

<a id="sym-710657"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 437 · function

```
softfloat cv::min(const softfloat & a,const softfloat & b)
```

AST · строки 437–437

```
437 Возвращает (a > b) ? b : a
```

<a id="sym-710658"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 438 · function

```
softdouble cv::min(const softdouble & a,const softdouble & b)
```

AST · строки 438–438

```
438 Возвращает (a > b) ? b : a
```

<a id="sym-710659"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 440 · function

```
softfloat cv::max(const softfloat & a,const softfloat & b)
```

AST · строки 440–440

```
440 Возвращает (a > b) ? a : b
```

<a id="sym-710660"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 441 · function

```
softdouble cv::max(const softdouble & a,const softdouble & b)
```

AST · строки 441–441

```
441 Возвращает (a > b) ? a : b
```

<a id="sym-710661"></a>

## cv::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 444 · function

```
softfloat cv::abs(softfloat a)
```

AST · строки 444–444

```
444 Объявляет — softfloat x;
444 Записывает в x.v значение a.v & ((1U << 31) - 1)
444 Возвращает x
```

<a id="sym-710662"></a>

## cv::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 445 · function

```
softdouble cv::abs(softdouble a)
```

AST · строки 445–445

```
445 Объявляет — softdouble x;
445 Записывает в x.v значение a.v & ((1ULL << 63) - 1)
445 Возвращает x
```

<a id="sym-710663"></a>

## cv::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 454 · prototype

```
CV_EXPORTS softfloat cv::exp(const softfloat & a)
```

Употребления имени в той же области · [строка 429](symbols-0711.md#sym-710410)

Комментарий исходника

```
@brief Exponent

Special cases:
- exp(NaN) is NaN
- exp(-Inf) == 0
- exp(+Inf) == +Inf
```

<a id="sym-710664"></a>

## cv::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 455 · prototype

```
CV_EXPORTS softdouble cv::exp(const softdouble & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 429](symbols-0711.md#sym-710410)

<a id="sym-710665"></a>

## cv::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 463 · prototype

```
CV_EXPORTS softfloat cv::log(const softfloat & a)
```

Употребления имени в той же области · [строка 583](symbols-0711.md#sym-710430) · [строка 595](symbols-0711.md#sym-710432)

Комментарий исходника

```
@brief Natural logarithm

Special cases:
- log(NaN), log(x < 0) are NaN
- log(0) == -Inf
```

<a id="sym-710666"></a>

## cv::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 464 · prototype

```
CV_EXPORTS softdouble cv::log(const softdouble & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 583](symbols-0711.md#sym-710430) · [строка 595](symbols-0711.md#sym-710432)

<a id="sym-710667"></a>

## cv::pow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 483 · prototype

```
CV_EXPORTS softfloat cv::pow(const softfloat & a,const softfloat & b)
```

Комментарий исходника

```
@brief Raising to the power

Special cases:
- x**NaN is NaN for any x
- ( |x| == 1 )**Inf is NaN
- ( |x|  > 1 )**+Inf or ( |x| < 1 )**-Inf is +Inf
- ( |x|  > 1 )**-Inf or ( |x| < 1 )**+Inf is 0
- x ** 0 == 1 for any x
- x ** 1 == 1 for any x
- NaN ** y is NaN for any other y
- Inf**(y < 0) == 0
- Inf ** y is +Inf for any other y
- (x < 0)**y is NaN for any other y if x can't be correctly rounded to integer
- 0 ** 0 == 1
- 0 ** (y < 0) is +Inf
- 0 ** (y > 0) is 0
```

<a id="sym-710668"></a>

## cv::pow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 484 · prototype

```
CV_EXPORTS softdouble cv::pow(const softdouble & a,const softdouble & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-710669"></a>

## cv::cbrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 492 · prototype

```
CV_EXPORTS softfloat cv::cbrt(const softfloat & a)
```

Комментарий исходника

```
@brief Cube root

Special cases:
- cbrt(NaN) is NaN
- cbrt(+/-Inf) is +/-Inf
```

<a id="sym-710670"></a>

## cv::sin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 500 · prototype

```
CV_EXPORTS softdouble cv::sin(const softdouble & a)
```

[Одноимённые определения макроса](macros.md#macro-2343)

Комментарий исходника

```
@brief Sine

Special cases:
- sin(Inf) or sin(NaN) is NaN
- sin(x) == x when sin(x) is close to zero
```

<a id="sym-710671"></a>

## cv::cos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/softfloat.hpp, строка 508 · prototype

```
CV_EXPORTS softdouble cv::cos(const softdouble & a)
```

[Одноимённые определения макроса](macros.md#macro-2278)

Комментарий исходника

```
@brief Cosine

Special cases:
- cos(Inf) or cos(NaN) is NaN
- cos(x) == +/- 1 when cos(x) is close to +/- 1
```

<a id="sym-710672"></a>

## _mm_deinterleave_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 56 · function

```
void _mm_deinterleave_epi8(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1)
```

AST · строки 56–82

```
58 Объявляет — __m128i layer1_chunk0 = _mm_unpacklo_epi8(v_r0, v_g0);
59 Объявляет — __m128i layer1_chunk1 = _mm_unpackhi_epi8(v_r0, v_g0);
60 Объявляет — __m128i layer1_chunk2 = _mm_unpacklo_epi8(v_r1, v_g1);
61 Объявляет — __m128i layer1_chunk3 = _mm_unpackhi_epi8(v_r1, v_g1);
63 Объявляет — __m128i layer2_chunk0 = _mm_unpacklo_epi8(layer1_chunk0, layer1_chunk2);
64 Объявляет — __m128i layer2_chunk1 = _mm_unpackhi_epi8(layer1_chunk0, layer1_chunk2);
65 Объявляет — __m128i layer2_chunk2 = _mm_unpacklo_epi8(layer1_chunk1, layer1_chunk3);
66 Объявляет — __m128i layer2_chunk3 = _mm_unpackhi_epi8(layer1_chunk1, layer1_chunk3);
68 Объявляет — __m128i layer3_chunk0 = _mm_unpacklo_epi8(layer2_chunk0, layer2_chunk2);
69 Объявляет — __m128i layer3_chunk1 = _mm_unpackhi_epi8(layer2_chunk0, layer2_chunk2);
70 Объявляет — __m128i layer3_chunk2 = _mm_unpacklo_epi8(layer2_chunk1, layer2_chunk3);
71 Объявляет — __m128i layer3_chunk3 = _mm_unpackhi_epi8(layer2_chunk1, layer2_chunk3);
73 Объявляет — __m128i layer4_chunk0 = _mm_unpacklo_epi8(layer3_chunk0, layer3_chunk2);
74 Объявляет — __m128i layer4_chunk1 = _mm_unpackhi_epi8(layer3_chunk0, layer3_chunk2);
75 Объявляет — __m128i layer4_chunk2 = _mm_unpacklo_epi8(layer3_chunk1, layer3_chunk3);
76 Объявляет — __m128i layer4_chunk3 = _mm_unpackhi_epi8(layer3_chunk1, layer3_chunk3);
78 Записывает в v_r0 значение _mm_unpacklo_epi8(layer4_chunk0, layer4_chunk2)
79 Записывает в v_r1 значение _mm_unpackhi_epi8(layer4_chunk0, layer4_chunk2)
80 Записывает в v_g0 значение _mm_unpacklo_epi8(layer4_chunk1, layer4_chunk3)
81 Записывает в v_g1 значение _mm_unpackhi_epi8(layer4_chunk1, layer4_chunk3)
```

<a id="sym-710673"></a>

## _mm_deinterleave_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 84 · function

```
void _mm_deinterleave_epi8(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1)
```

AST · строки 84–121

```
87 Объявляет — __m128i layer1_chunk0 = _mm_unpacklo_epi8(v_r0, v_g1);
88 Объявляет — __m128i layer1_chunk1 = _mm_unpackhi_epi8(v_r0, v_g1);
89 Объявляет — __m128i layer1_chunk2 = _mm_unpacklo_epi8(v_r1, v_b0);
90 Объявляет — __m128i layer1_chunk3 = _mm_unpackhi_epi8(v_r1, v_b0);
91 Объявляет — __m128i layer1_chunk4 = _mm_unpacklo_epi8(v_g0, v_b1);
92 Объявляет — __m128i layer1_chunk5 = _mm_unpackhi_epi8(v_g0, v_b1);
94 Объявляет — __m128i layer2_chunk0 = _mm_unpacklo_epi8(layer1_chunk0, layer1_chunk3);
95 Объявляет — __m128i layer2_chunk1 = _mm_unpackhi_epi8(layer1_chunk0, layer1_chunk3);
96 Объявляет — __m128i layer2_chunk2 = _mm_unpacklo_epi8(layer1_chunk1, layer1_chunk4);
97 Объявляет — __m128i layer2_chunk3 = _mm_unpackhi_epi8(layer1_chunk1, layer1_chunk4);
98 Объявляет — __m128i layer2_chunk4 = _mm_unpacklo_epi8(layer1_chunk2, layer1_chunk5);
99 Объявляет — __m128i layer2_chunk5 = _mm_unpackhi_epi8(layer1_chunk2, layer1_chunk5);
101 Объявляет — __m128i layer3_chunk0 = _mm_unpacklo_epi8(layer2_chunk0, layer2_chunk3);
102 Объявляет — __m128i layer3_chunk1 = _mm_unpackhi_epi8(layer2_chunk0, layer2_chunk3);
103 Объявляет — __m128i layer3_chunk2 = _mm_unpacklo_epi8(layer2_chunk1, layer2_chunk4);
104 Объявляет — __m128i layer3_chunk3 = _mm_unpackhi_epi8(layer2_chunk1, layer2_chunk4);
105 Объявляет — __m128i layer3_chunk4 = _mm_unpacklo_epi8(layer2_chunk2, layer2_chunk5);
106 Объявляет — __m128i layer3_chunk5 = _mm_unpackhi_epi8(layer2_chunk2, layer2_chunk5);
108 Объявляет — __m128i layer4_chunk0 = _mm_unpacklo_epi8(layer3_chunk0, layer3_chunk3);
109 Объявляет — __m128i layer4_chunk1 = _mm_unpackhi_epi8(layer3_chunk0, layer3_chunk3);
110 Объявляет — __m128i layer4_chunk2 = _mm_unpacklo_epi8(layer3_chunk1, layer3_chunk4);
111 Объявляет — __m128i layer4_chunk3 = _mm_unpackhi_epi8(layer3_chunk1, layer3_chunk4);
112 Объявляет — __m128i layer4_chunk4 = _mm_unpacklo_epi8(layer3_chunk2, layer3_chunk5);
113 Объявляет — __m128i layer4_chunk5 = _mm_unpackhi_epi8(layer3_chunk2, layer3_chunk5);
115 Записывает в v_r0 значение _mm_unpacklo_epi8(layer4_chunk0, layer4_chunk3)
116 Записывает в v_r1 значение _mm_unpackhi_epi8(layer4_chunk0, layer4_chunk3)
117 Записывает в v_g0 значение _mm_unpacklo_epi8(layer4_chunk1, layer4_chunk4)
118 Записывает в v_g1 значение _mm_unpackhi_epi8(layer4_chunk1, layer4_chunk4)
119 Записывает в v_b0 значение _mm_unpacklo_epi8(layer4_chunk2, layer4_chunk5)
120 Записывает в v_b1 значение _mm_unpackhi_epi8(layer4_chunk2, layer4_chunk5)
```

<a id="sym-710674"></a>

## _mm_deinterleave_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 123 · function

```
void _mm_deinterleave_epi8(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1,__m128i & v_a0,__m128i & v_a1)
```

AST · строки 123–170

```
126 Объявляет — __m128i layer1_chunk0 = _mm_unpacklo_epi8(v_r0, v_b0);
127 Объявляет — __m128i layer1_chunk1 = _mm_unpackhi_epi8(v_r0, v_b0);
128 Объявляет — __m128i layer1_chunk2 = _mm_unpacklo_epi8(v_r1, v_b1);
129 Объявляет — __m128i layer1_chunk3 = _mm_unpackhi_epi8(v_r1, v_b1);
130 Объявляет — __m128i layer1_chunk4 = _mm_unpacklo_epi8(v_g0, v_a0);
131 Объявляет — __m128i layer1_chunk5 = _mm_unpackhi_epi8(v_g0, v_a0);
132 Объявляет — __m128i layer1_chunk6 = _mm_unpacklo_epi8(v_g1, v_a1);
133 Объявляет — __m128i layer1_chunk7 = _mm_unpackhi_epi8(v_g1, v_a1);
135 Объявляет — __m128i layer2_chunk0 = _mm_unpacklo_epi8(layer1_chunk0, layer1_chunk4);
136 Объявляет — __m128i layer2_chunk1 = _mm_unpackhi_epi8(layer1_chunk0, layer1_chunk4);
137 Объявляет — __m128i layer2_chunk2 = _mm_unpacklo_epi8(layer1_chunk1, layer1_chunk5);
138 Объявляет — __m128i layer2_chunk3 = _mm_unpackhi_epi8(layer1_chunk1, layer1_chunk5);
139 Объявляет — __m128i layer2_chunk4 = _mm_unpacklo_epi8(layer1_chunk2, layer1_chunk6);
140 Объявляет — __m128i layer2_chunk5 = _mm_unpackhi_epi8(layer1_chunk2, layer1_chunk6);
141 Объявляет — __m128i layer2_chunk6 = _mm_unpacklo_epi8(layer1_chunk3, layer1_chunk7);
142 Объявляет — __m128i layer2_chunk7 = _mm_unpackhi_epi8(layer1_chunk3, layer1_chunk7);
144 Объявляет — __m128i layer3_chunk0 = _mm_unpacklo_epi8(layer2_chunk0, layer2_chunk4);
145 Объявляет — __m128i layer3_chunk1 = _mm_unpackhi_epi8(layer2_chunk0, layer2_chunk4);
146 Объявляет — __m128i layer3_chunk2 = _mm_unpacklo_epi8(layer2_chunk1, layer2_chunk5);
147 Объявляет — __m128i layer3_chunk3 = _mm_unpackhi_epi8(layer2_chunk1, layer2_chunk5);
148 Объявляет — __m128i layer3_chunk4 = _mm_unpacklo_epi8(layer2_chunk2, layer2_chunk6);
149 Объявляет — __m128i layer3_chunk5 = _mm_unpackhi_epi8(layer2_chunk2, layer2_chunk6);
150 Объявляет — __m128i layer3_chunk6 = _mm_unpacklo_epi8(layer2_chunk3, layer2_chunk7);
151 Объявляет — __m128i layer3_chunk7 = _mm_unpackhi_epi8(layer2_chunk3, layer2_chunk7);
153 Объявляет — __m128i layer4_chunk0 = _mm_unpacklo_epi8(layer3_chunk0, layer3_chunk4);
154 Объявляет — __m128i layer4_chunk1 = _mm_unpackhi_epi8(layer3_chunk0, layer3_chunk4);
155 Объявляет — __m128i layer4_chunk2 = _mm_unpacklo_epi8(layer3_chunk1, layer3_chunk5);
156 Объявляет — __m128i layer4_chunk3 = _mm_unpackhi_epi8(layer3_chunk1, layer3_chunk5);
157 Объявляет — __m128i layer4_chunk4 = _mm_unpacklo_epi8(layer3_chunk2, layer3_chunk6);
158 Объявляет — __m128i layer4_chunk5 = _mm_unpackhi_epi8(layer3_chunk2, layer3_chunk6);
159 Объявляет — __m128i layer4_chunk6 = _mm_unpacklo_epi8(layer3_chunk3, layer3_chunk7);
160 Объявляет — __m128i layer4_chunk7 = _mm_unpackhi_epi8(layer3_chunk3, layer3_chunk7);
162 Записывает в v_r0 значение _mm_unpacklo_epi8(layer4_chunk0, layer4_chunk4)
163 Записывает в v_r1 значение _mm_unpackhi_epi8(layer4_chunk0, layer4_chunk4)
164 Записывает в v_g0 значение _mm_unpacklo_epi8(layer4_chunk1, layer4_chunk5)
165 Записывает в v_g1 значение _mm_unpackhi_epi8(layer4_chunk1, layer4_chunk5)
166 Записывает в v_b0 значение _mm_unpacklo_epi8(layer4_chunk2, layer4_chunk6)
167 Записывает в v_b1 значение _mm_unpackhi_epi8(layer4_chunk2, layer4_chunk6)
168 Записывает в v_a0 значение _mm_unpacklo_epi8(layer4_chunk3, layer4_chunk7)
169 Записывает в v_a1 значение _mm_unpackhi_epi8(layer4_chunk3, layer4_chunk7)
```

<a id="sym-710675"></a>

## _mm_interleave_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 172 · function

```
void _mm_interleave_epi8(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1)
```

AST · строки 172–200

```
174 Объявляет — __m128i v_mask = _mm_set1_epi16(0x00ff);
176 Объявляет — __m128i layer4_chunk0 = _mm_packus_epi16(_mm_and_si128(v_r0, v_mask), _mm_and_si128(v_r1, v_mask));
177 Объявляет — __m128i layer4_chunk2 = _mm_packus_epi16(_mm_srli_epi16(v_r0, 8), _mm_srli_epi16(v_r1, 8));
178 Объявляет — __m128i layer4_chunk1 = _mm_packus_epi16(_mm_and_si128(v_g0, v_mask), _mm_and_si128(v_g1, v_mask));
179 Объявляет — __m128i layer4_chunk3 = _mm_packus_epi16(_mm_srli_epi16(v_g0, 8), _mm_srli_epi16(v_g1, 8));
181 Объявляет — __m128i layer3_chunk0 = _mm_packus_epi16(_mm_and_si128(layer4_chunk0, v_mask), _mm_and_si128(layer4_chunk1, v_mask));
182 Объявляет — __m128i layer3_chunk2 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk0, 8), _mm_srli_epi16(layer4_chunk1, 8));
183 Объявляет — __m128i layer3_chunk1 = _mm_packus_epi16(_mm_and_si128(layer4_chunk2, v_mask), _mm_and_si128(layer4_chunk3, v_mask));
184 Объявляет — __m128i layer3_chunk3 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk2, 8), _mm_srli_epi16(layer4_chunk3, 8));
186 Объявляет — __m128i layer2_chunk0 = _mm_packus_epi16(_mm_and_si128(layer3_chunk0, v_mask), _mm_and_si128(layer3_chunk1, v_mask));
187 Объявляет — __m128i layer2_chunk2 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk0, 8), _mm_srli_epi16(layer3_chunk1, 8));
188 Объявляет — __m128i layer2_chunk1 = _mm_packus_epi16(_mm_and_si128(layer3_chunk2, v_mask), _mm_and_si128(layer3_chunk3, v_mask));
189 Объявляет — __m128i layer2_chunk3 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk2, 8), _mm_srli_epi16(layer3_chunk3, 8));
191 Объявляет — __m128i layer1_chunk0 = _mm_packus_epi16(_mm_and_si128(layer2_chunk0, v_mask), _mm_and_si128(layer2_chunk1, v_mask));
192 Объявляет — __m128i layer1_chunk2 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk0, 8), _mm_srli_epi16(layer2_chunk1, 8));
193 Объявляет — __m128i layer1_chunk1 = _mm_packus_epi16(_mm_and_si128(layer2_chunk2, v_mask), _mm_and_si128(layer2_chunk3, v_mask));
194 Объявляет — __m128i layer1_chunk3 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk2, 8), _mm_srli_epi16(layer2_chunk3, 8));
196 Записывает в v_r0 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk0, v_mask), _mm_and_si128(layer1_chunk1, v_mask))
197 Записывает в v_g0 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk0, 8), _mm_srli_epi16(layer1_chunk1, 8))
198 Записывает в v_r1 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk2, v_mask), _mm_and_si128(layer1_chunk3, v_mask))
199 Записывает в v_g1 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk2, 8), _mm_srli_epi16(layer1_chunk3, 8))
```

<a id="sym-710676"></a>

## _mm_interleave_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 202 · function

```
void _mm_interleave_epi8(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1)
```

AST · строки 202–241

```
205 Объявляет — __m128i v_mask = _mm_set1_epi16(0x00ff);
207 Объявляет — __m128i layer4_chunk0 = _mm_packus_epi16(_mm_and_si128(v_r0, v_mask), _mm_and_si128(v_r1, v_mask));
208 Объявляет — __m128i layer4_chunk3 = _mm_packus_epi16(_mm_srli_epi16(v_r0, 8), _mm_srli_epi16(v_r1, 8));
209 Объявляет — __m128i layer4_chunk1 = _mm_packus_epi16(_mm_and_si128(v_g0, v_mask), _mm_and_si128(v_g1, v_mask));
210 Объявляет — __m128i layer4_chunk4 = _mm_packus_epi16(_mm_srli_epi16(v_g0, 8), _mm_srli_epi16(v_g1, 8));
211 Объявляет — __m128i layer4_chunk2 = _mm_packus_epi16(_mm_and_si128(v_b0, v_mask), _mm_and_si128(v_b1, v_mask));
212 Объявляет — __m128i layer4_chunk5 = _mm_packus_epi16(_mm_srli_epi16(v_b0, 8), _mm_srli_epi16(v_b1, 8));
214 Объявляет — __m128i layer3_chunk0 = _mm_packus_epi16(_mm_and_si128(layer4_chunk0, v_mask), _mm_and_si128(layer4_chunk1, v_mask));
215 Объявляет — __m128i layer3_chunk3 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk0, 8), _mm_srli_epi16(layer4_chunk1, 8));
216 Объявляет — __m128i layer3_chunk1 = _mm_packus_epi16(_mm_and_si128(layer4_chunk2, v_mask), _mm_and_si128(layer4_chunk3, v_mask));
217 Объявляет — __m128i layer3_chunk4 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk2, 8), _mm_srli_epi16(layer4_chunk3, 8));
218 Объявляет — __m128i layer3_chunk2 = _mm_packus_epi16(_mm_and_si128(layer4_chunk4, v_mask), _mm_and_si128(layer4_chunk5, v_mask));
219 Объявляет — __m128i layer3_chunk5 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk4, 8), _mm_srli_epi16(layer4_chunk5, 8));
221 Объявляет — __m128i layer2_chunk0 = _mm_packus_epi16(_mm_and_si128(layer3_chunk0, v_mask), _mm_and_si128(layer3_chunk1, v_mask));
222 Объявляет — __m128i layer2_chunk3 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk0, 8), _mm_srli_epi16(layer3_chunk1, 8));
223 Объявляет — __m128i layer2_chunk1 = _mm_packus_epi16(_mm_and_si128(layer3_chunk2, v_mask), _mm_and_si128(layer3_chunk3, v_mask));
224 Объявляет — __m128i layer2_chunk4 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk2, 8), _mm_srli_epi16(layer3_chunk3, 8));
225 Объявляет — __m128i layer2_chunk2 = _mm_packus_epi16(_mm_and_si128(layer3_chunk4, v_mask), _mm_and_si128(layer3_chunk5, v_mask));
226 Объявляет — __m128i layer2_chunk5 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk4, 8), _mm_srli_epi16(layer3_chunk5, 8));
228 Объявляет — __m128i layer1_chunk0 = _mm_packus_epi16(_mm_and_si128(layer2_chunk0, v_mask), _mm_and_si128(layer2_chunk1, v_mask));
229 Объявляет — __m128i layer1_chunk3 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk0, 8), _mm_srli_epi16(layer2_chunk1, 8));
230 Объявляет — __m128i layer1_chunk1 = _mm_packus_epi16(_mm_and_si128(layer2_chunk2, v_mask), _mm_and_si128(layer2_chunk3, v_mask));
231 Объявляет — __m128i layer1_chunk4 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk2, 8), _mm_srli_epi16(layer2_chunk3, 8));
232 Объявляет — __m128i layer1_chunk2 = _mm_packus_epi16(_mm_and_si128(layer2_chunk4, v_mask), _mm_and_si128(layer2_chunk5, v_mask));
233 Объявляет — __m128i layer1_chunk5 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk4, 8), _mm_srli_epi16(layer2_chunk5, 8));
235 Записывает в v_r0 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk0, v_mask), _mm_and_si128(layer1_chunk1, v_mask))
236 Записывает в v_g1 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk0, 8), _mm_srli_epi16(layer1_chunk1, 8))
237 Записывает в v_r1 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk2, v_mask), _mm_and_si128(layer1_chunk3, v_mask))
238 Записывает в v_b0 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk2, 8), _mm_srli_epi16(layer1_chunk3, 8))
239 Записывает в v_g0 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk4, v_mask), _mm_and_si128(layer1_chunk5, v_mask))
240 Записывает в v_b1 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk4, 8), _mm_srli_epi16(layer1_chunk5, 8))
```

<a id="sym-710677"></a>

## _mm_interleave_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 243 · function

```
void _mm_interleave_epi8(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1,__m128i & v_a0,__m128i & v_a1)
```

AST · строки 243–292

```
246 Объявляет — __m128i v_mask = _mm_set1_epi16(0x00ff);
248 Объявляет — __m128i layer4_chunk0 = _mm_packus_epi16(_mm_and_si128(v_r0, v_mask), _mm_and_si128(v_r1, v_mask));
249 Объявляет — __m128i layer4_chunk4 = _mm_packus_epi16(_mm_srli_epi16(v_r0, 8), _mm_srli_epi16(v_r1, 8));
250 Объявляет — __m128i layer4_chunk1 = _mm_packus_epi16(_mm_and_si128(v_g0, v_mask), _mm_and_si128(v_g1, v_mask));
251 Объявляет — __m128i layer4_chunk5 = _mm_packus_epi16(_mm_srli_epi16(v_g0, 8), _mm_srli_epi16(v_g1, 8));
252 Объявляет — __m128i layer4_chunk2 = _mm_packus_epi16(_mm_and_si128(v_b0, v_mask), _mm_and_si128(v_b1, v_mask));
253 Объявляет — __m128i layer4_chunk6 = _mm_packus_epi16(_mm_srli_epi16(v_b0, 8), _mm_srli_epi16(v_b1, 8));
254 Объявляет — __m128i layer4_chunk3 = _mm_packus_epi16(_mm_and_si128(v_a0, v_mask), _mm_and_si128(v_a1, v_mask));
255 Объявляет — __m128i layer4_chunk7 = _mm_packus_epi16(_mm_srli_epi16(v_a0, 8), _mm_srli_epi16(v_a1, 8));
257 Объявляет — __m128i layer3_chunk0 = _mm_packus_epi16(_mm_and_si128(layer4_chunk0, v_mask), _mm_and_si128(layer4_chunk1, v_mask));
258 Объявляет — __m128i layer3_chunk4 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk0, 8), _mm_srli_epi16(layer4_chunk1, 8));
259 Объявляет — __m128i layer3_chunk1 = _mm_packus_epi16(_mm_and_si128(layer4_chunk2, v_mask), _mm_and_si128(layer4_chunk3, v_mask));
260 Объявляет — __m128i layer3_chunk5 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk2, 8), _mm_srli_epi16(layer4_chunk3, 8));
261 Объявляет — __m128i layer3_chunk2 = _mm_packus_epi16(_mm_and_si128(layer4_chunk4, v_mask), _mm_and_si128(layer4_chunk5, v_mask));
262 Объявляет — __m128i layer3_chunk6 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk4, 8), _mm_srli_epi16(layer4_chunk5, 8));
263 Объявляет — __m128i layer3_chunk3 = _mm_packus_epi16(_mm_and_si128(layer4_chunk6, v_mask), _mm_and_si128(layer4_chunk7, v_mask));
264 Объявляет — __m128i layer3_chunk7 = _mm_packus_epi16(_mm_srli_epi16(layer4_chunk6, 8), _mm_srli_epi16(layer4_chunk7, 8));
266 Объявляет — __m128i layer2_chunk0 = _mm_packus_epi16(_mm_and_si128(layer3_chunk0, v_mask), _mm_and_si128(layer3_chunk1, v_mask));
267 Объявляет — __m128i layer2_chunk4 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk0, 8), _mm_srli_epi16(layer3_chunk1, 8));
268 Объявляет — __m128i layer2_chunk1 = _mm_packus_epi16(_mm_and_si128(layer3_chunk2, v_mask), _mm_and_si128(layer3_chunk3, v_mask));
269 Объявляет — __m128i layer2_chunk5 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk2, 8), _mm_srli_epi16(layer3_chunk3, 8));
270 Объявляет — __m128i layer2_chunk2 = _mm_packus_epi16(_mm_and_si128(layer3_chunk4, v_mask), _mm_and_si128(layer3_chunk5, v_mask));
271 Объявляет — __m128i layer2_chunk6 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk4, 8), _mm_srli_epi16(layer3_chunk5, 8));
272 Объявляет — __m128i layer2_chunk3 = _mm_packus_epi16(_mm_and_si128(layer3_chunk6, v_mask), _mm_and_si128(layer3_chunk7, v_mask));
273 Объявляет — __m128i layer2_chunk7 = _mm_packus_epi16(_mm_srli_epi16(layer3_chunk6, 8), _mm_srli_epi16(layer3_chunk7, 8));
275 Объявляет — __m128i layer1_chunk0 = _mm_packus_epi16(_mm_and_si128(layer2_chunk0, v_mask), _mm_and_si128(layer2_chunk1, v_mask));
276 Объявляет — __m128i layer1_chunk4 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk0, 8), _mm_srli_epi16(layer2_chunk1, 8));
277 Объявляет — __m128i layer1_chunk1 = _mm_packus_epi16(_mm_and_si128(layer2_chunk2, v_mask), _mm_and_si128(layer2_chunk3, v_mask));
278 Объявляет — __m128i layer1_chunk5 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk2, 8), _mm_srli_epi16(layer2_chunk3, 8));
279 Объявляет — __m128i layer1_chunk2 = _mm_packus_epi16(_mm_and_si128(layer2_chunk4, v_mask), _mm_and_si128(layer2_chunk5, v_mask));
280 Объявляет — __m128i layer1_chunk6 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk4, 8), _mm_srli_epi16(layer2_chunk5, 8));
281 Объявляет — __m128i layer1_chunk3 = _mm_packus_epi16(_mm_and_si128(layer2_chunk6, v_mask), _mm_and_si128(layer2_chunk7, v_mask));
282 Объявляет — __m128i layer1_chunk7 = _mm_packus_epi16(_mm_srli_epi16(layer2_chunk6, 8), _mm_srli_epi16(layer2_chunk7, 8));
284 Записывает в v_r0 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk0, v_mask), _mm_and_si128(layer1_chunk1, v_mask))
285 Записывает в v_b0 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk0, 8), _mm_srli_epi16(layer1_chunk1, 8))
286 Записывает в v_r1 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk2, v_mask), _mm_and_si128(layer1_chunk3, v_mask))
287 Записывает в v_b1 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk2, 8), _mm_srli_epi16(layer1_chunk3, 8))
288 Записывает в v_g0 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk4, v_mask), _mm_and_si128(layer1_chunk5, v_mask))
289 Записывает в v_a0 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk4, 8), _mm_srli_epi16(layer1_chunk5, 8))
290 Записывает в v_g1 значение _mm_packus_epi16(_mm_and_si128(layer1_chunk6, v_mask), _mm_and_si128(layer1_chunk7, v_mask))
291 Записывает в v_a1 значение _mm_packus_epi16(_mm_srli_epi16(layer1_chunk6, 8), _mm_srli_epi16(layer1_chunk7, 8))
```

<a id="sym-710678"></a>

## _mm_deinterleave_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 294 · function

```
void _mm_deinterleave_epi16(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1)
```

AST · строки 294–315

```
296 Объявляет — __m128i layer1_chunk0 = _mm_unpacklo_epi16(v_r0, v_g0);
297 Объявляет — __m128i layer1_chunk1 = _mm_unpackhi_epi16(v_r0, v_g0);
298 Объявляет — __m128i layer1_chunk2 = _mm_unpacklo_epi16(v_r1, v_g1);
299 Объявляет — __m128i layer1_chunk3 = _mm_unpackhi_epi16(v_r1, v_g1);
301 Объявляет — __m128i layer2_chunk0 = _mm_unpacklo_epi16(layer1_chunk0, layer1_chunk2);
302 Объявляет — __m128i layer2_chunk1 = _mm_unpackhi_epi16(layer1_chunk0, layer1_chunk2);
303 Объявляет — __m128i layer2_chunk2 = _mm_unpacklo_epi16(layer1_chunk1, layer1_chunk3);
304 Объявляет — __m128i layer2_chunk3 = _mm_unpackhi_epi16(layer1_chunk1, layer1_chunk3);
306 Объявляет — __m128i layer3_chunk0 = _mm_unpacklo_epi16(layer2_chunk0, layer2_chunk2);
307 Объявляет — __m128i layer3_chunk1 = _mm_unpackhi_epi16(layer2_chunk0, layer2_chunk2);
308 Объявляет — __m128i layer3_chunk2 = _mm_unpacklo_epi16(layer2_chunk1, layer2_chunk3);
309 Объявляет — __m128i layer3_chunk3 = _mm_unpackhi_epi16(layer2_chunk1, layer2_chunk3);
311 Записывает в v_r0 значение _mm_unpacklo_epi16(layer3_chunk0, layer3_chunk2)
312 Записывает в v_r1 значение _mm_unpackhi_epi16(layer3_chunk0, layer3_chunk2)
313 Записывает в v_g0 значение _mm_unpacklo_epi16(layer3_chunk1, layer3_chunk3)
314 Записывает в v_g1 значение _mm_unpackhi_epi16(layer3_chunk1, layer3_chunk3)
```

<a id="sym-710679"></a>

## _mm_deinterleave_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 317 · function

```
void _mm_deinterleave_epi16(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1)
```

AST · строки 317–347

```
320 Объявляет — __m128i layer1_chunk0 = _mm_unpacklo_epi16(v_r0, v_g1);
321 Объявляет — __m128i layer1_chunk1 = _mm_unpackhi_epi16(v_r0, v_g1);
322 Объявляет — __m128i layer1_chunk2 = _mm_unpacklo_epi16(v_r1, v_b0);
323 Объявляет — __m128i layer1_chunk3 = _mm_unpackhi_epi16(v_r1, v_b0);
324 Объявляет — __m128i layer1_chunk4 = _mm_unpacklo_epi16(v_g0, v_b1);
325 Объявляет — __m128i layer1_chunk5 = _mm_unpackhi_epi16(v_g0, v_b1);
327 Объявляет — __m128i layer2_chunk0 = _mm_unpacklo_epi16(layer1_chunk0, layer1_chunk3);
328 Объявляет — __m128i layer2_chunk1 = _mm_unpackhi_epi16(layer1_chunk0, layer1_chunk3);
329 Объявляет — __m128i layer2_chunk2 = _mm_unpacklo_epi16(layer1_chunk1, layer1_chunk4);
330 Объявляет — __m128i layer2_chunk3 = _mm_unpackhi_epi16(layer1_chunk1, layer1_chunk4);
331 Объявляет — __m128i layer2_chunk4 = _mm_unpacklo_epi16(layer1_chunk2, layer1_chunk5);
332 Объявляет — __m128i layer2_chunk5 = _mm_unpackhi_epi16(layer1_chunk2, layer1_chunk5);
334 Объявляет — __m128i layer3_chunk0 = _mm_unpacklo_epi16(layer2_chunk0, layer2_chunk3);
335 Объявляет — __m128i layer3_chunk1 = _mm_unpackhi_epi16(layer2_chunk0, layer2_chunk3);
336 Объявляет — __m128i layer3_chunk2 = _mm_unpacklo_epi16(layer2_chunk1, layer2_chunk4);
337 Объявляет — __m128i layer3_chunk3 = _mm_unpackhi_epi16(layer2_chunk1, layer2_chunk4);
338 Объявляет — __m128i layer3_chunk4 = _mm_unpacklo_epi16(layer2_chunk2, layer2_chunk5);
339 Объявляет — __m128i layer3_chunk5 = _mm_unpackhi_epi16(layer2_chunk2, layer2_chunk5);
341 Записывает в v_r0 значение _mm_unpacklo_epi16(layer3_chunk0, layer3_chunk3)
342 Записывает в v_r1 значение _mm_unpackhi_epi16(layer3_chunk0, layer3_chunk3)
343 Записывает в v_g0 значение _mm_unpacklo_epi16(layer3_chunk1, layer3_chunk4)
344 Записывает в v_g1 значение _mm_unpackhi_epi16(layer3_chunk1, layer3_chunk4)
345 Записывает в v_b0 значение _mm_unpacklo_epi16(layer3_chunk2, layer3_chunk5)
346 Записывает в v_b1 значение _mm_unpackhi_epi16(layer3_chunk2, layer3_chunk5)
```

<a id="sym-710680"></a>

## _mm_deinterleave_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 349 · function

```
void _mm_deinterleave_epi16(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1,__m128i & v_a0,__m128i & v_a1)
```

AST · строки 349–387

```
352 Объявляет — __m128i layer1_chunk0 = _mm_unpacklo_epi16(v_r0, v_b0);
353 Объявляет — __m128i layer1_chunk1 = _mm_unpackhi_epi16(v_r0, v_b0);
354 Объявляет — __m128i layer1_chunk2 = _mm_unpacklo_epi16(v_r1, v_b1);
355 Объявляет — __m128i layer1_chunk3 = _mm_unpackhi_epi16(v_r1, v_b1);
356 Объявляет — __m128i layer1_chunk4 = _mm_unpacklo_epi16(v_g0, v_a0);
357 Объявляет — __m128i layer1_chunk5 = _mm_unpackhi_epi16(v_g0, v_a0);
358 Объявляет — __m128i layer1_chunk6 = _mm_unpacklo_epi16(v_g1, v_a1);
359 Объявляет — __m128i layer1_chunk7 = _mm_unpackhi_epi16(v_g1, v_a1);
361 Объявляет — __m128i layer2_chunk0 = _mm_unpacklo_epi16(layer1_chunk0, layer1_chunk4);
362 Объявляет — __m128i layer2_chunk1 = _mm_unpackhi_epi16(layer1_chunk0, layer1_chunk4);
363 Объявляет — __m128i layer2_chunk2 = _mm_unpacklo_epi16(layer1_chunk1, layer1_chunk5);
364 Объявляет — __m128i layer2_chunk3 = _mm_unpackhi_epi16(layer1_chunk1, layer1_chunk5);
365 Объявляет — __m128i layer2_chunk4 = _mm_unpacklo_epi16(layer1_chunk2, layer1_chunk6);
366 Объявляет — __m128i layer2_chunk5 = _mm_unpackhi_epi16(layer1_chunk2, layer1_chunk6);
367 Объявляет — __m128i layer2_chunk6 = _mm_unpacklo_epi16(layer1_chunk3, layer1_chunk7);
368 Объявляет — __m128i layer2_chunk7 = _mm_unpackhi_epi16(layer1_chunk3, layer1_chunk7);
370 Объявляет — __m128i layer3_chunk0 = _mm_unpacklo_epi16(layer2_chunk0, layer2_chunk4);
371 Объявляет — __m128i layer3_chunk1 = _mm_unpackhi_epi16(layer2_chunk0, layer2_chunk4);
372 Объявляет — __m128i layer3_chunk2 = _mm_unpacklo_epi16(layer2_chunk1, layer2_chunk5);
373 Объявляет — __m128i layer3_chunk3 = _mm_unpackhi_epi16(layer2_chunk1, layer2_chunk5);
374 Объявляет — __m128i layer3_chunk4 = _mm_unpacklo_epi16(layer2_chunk2, layer2_chunk6);
375 Объявляет — __m128i layer3_chunk5 = _mm_unpackhi_epi16(layer2_chunk2, layer2_chunk6);
376 Объявляет — __m128i layer3_chunk6 = _mm_unpacklo_epi16(layer2_chunk3, layer2_chunk7);
377 Объявляет — __m128i layer3_chunk7 = _mm_unpackhi_epi16(layer2_chunk3, layer2_chunk7);
379 Записывает в v_r0 значение _mm_unpacklo_epi16(layer3_chunk0, layer3_chunk4)
380 Записывает в v_r1 значение _mm_unpackhi_epi16(layer3_chunk0, layer3_chunk4)
381 Записывает в v_g0 значение _mm_unpacklo_epi16(layer3_chunk1, layer3_chunk5)
382 Записывает в v_g1 значение _mm_unpackhi_epi16(layer3_chunk1, layer3_chunk5)
383 Записывает в v_b0 значение _mm_unpacklo_epi16(layer3_chunk2, layer3_chunk6)
384 Записывает в v_b1 значение _mm_unpackhi_epi16(layer3_chunk2, layer3_chunk6)
385 Записывает в v_a0 значение _mm_unpacklo_epi16(layer3_chunk3, layer3_chunk7)
386 Записывает в v_a1 значение _mm_unpackhi_epi16(layer3_chunk3, layer3_chunk7)
```

<a id="sym-710681"></a>

## _mm_interleave_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 391 · function

```
void _mm_interleave_epi16(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1)
```

AST · строки 391–414

```
393 Объявляет — __m128i v_mask = _mm_set1_epi32(0x0000ffff);
395 Объявляет — __m128i layer3_chunk0 = _mm_packus_epi32(_mm_and_si128(v_r0, v_mask), _mm_and_si128(v_r1, v_mask));
396 Объявляет — __m128i layer3_chunk2 = _mm_packus_epi32(_mm_srli_epi32(v_r0, 16), _mm_srli_epi32(v_r1, 16));
397 Объявляет — __m128i layer3_chunk1 = _mm_packus_epi32(_mm_and_si128(v_g0, v_mask), _mm_and_si128(v_g1, v_mask));
398 Объявляет — __m128i layer3_chunk3 = _mm_packus_epi32(_mm_srli_epi32(v_g0, 16), _mm_srli_epi32(v_g1, 16));
400 Объявляет — __m128i layer2_chunk0 = _mm_packus_epi32(_mm_and_si128(layer3_chunk0, v_mask), _mm_and_si128(layer3_chunk1, v_mask));
401 Объявляет — __m128i layer2_chunk2 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk0, 16), _mm_srli_epi32(layer3_chunk1, 16));
402 Объявляет — __m128i layer2_chunk1 = _mm_packus_epi32(_mm_and_si128(layer3_chunk2, v_mask), _mm_and_si128(layer3_chunk3, v_mask));
403 Объявляет — __m128i layer2_chunk3 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk2, 16), _mm_srli_epi32(layer3_chunk3, 16));
405 Объявляет — __m128i layer1_chunk0 = _mm_packus_epi32(_mm_and_si128(layer2_chunk0, v_mask), _mm_and_si128(layer2_chunk1, v_mask));
406 Объявляет — __m128i layer1_chunk2 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk0, 16), _mm_srli_epi32(layer2_chunk1, 16));
407 Объявляет — __m128i layer1_chunk1 = _mm_packus_epi32(_mm_and_si128(layer2_chunk2, v_mask), _mm_and_si128(layer2_chunk3, v_mask));
408 Объявляет — __m128i layer1_chunk3 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk2, 16), _mm_srli_epi32(layer2_chunk3, 16));
410 Записывает в v_r0 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk0, v_mask), _mm_and_si128(layer1_chunk1, v_mask))
411 Записывает в v_g0 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk0, 16), _mm_srli_epi32(layer1_chunk1, 16))
412 Записывает в v_r1 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk2, v_mask), _mm_and_si128(layer1_chunk3, v_mask))
413 Записывает в v_g1 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk2, 16), _mm_srli_epi32(layer1_chunk3, 16))
```

<a id="sym-710682"></a>

## _mm_interleave_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 416 · function

```
void _mm_interleave_epi16(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1)
```

AST · строки 416–448

```
419 Объявляет — __m128i v_mask = _mm_set1_epi32(0x0000ffff);
421 Объявляет — __m128i layer3_chunk0 = _mm_packus_epi32(_mm_and_si128(v_r0, v_mask), _mm_and_si128(v_r1, v_mask));
422 Объявляет — __m128i layer3_chunk3 = _mm_packus_epi32(_mm_srli_epi32(v_r0, 16), _mm_srli_epi32(v_r1, 16));
423 Объявляет — __m128i layer3_chunk1 = _mm_packus_epi32(_mm_and_si128(v_g0, v_mask), _mm_and_si128(v_g1, v_mask));
424 Объявляет — __m128i layer3_chunk4 = _mm_packus_epi32(_mm_srli_epi32(v_g0, 16), _mm_srli_epi32(v_g1, 16));
425 Объявляет — __m128i layer3_chunk2 = _mm_packus_epi32(_mm_and_si128(v_b0, v_mask), _mm_and_si128(v_b1, v_mask));
426 Объявляет — __m128i layer3_chunk5 = _mm_packus_epi32(_mm_srli_epi32(v_b0, 16), _mm_srli_epi32(v_b1, 16));
428 Объявляет — __m128i layer2_chunk0 = _mm_packus_epi32(_mm_and_si128(layer3_chunk0, v_mask), _mm_and_si128(layer3_chunk1, v_mask));
429 Объявляет — __m128i layer2_chunk3 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk0, 16), _mm_srli_epi32(layer3_chunk1, 16));
430 Объявляет — __m128i layer2_chunk1 = _mm_packus_epi32(_mm_and_si128(layer3_chunk2, v_mask), _mm_and_si128(layer3_chunk3, v_mask));
431 Объявляет — __m128i layer2_chunk4 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk2, 16), _mm_srli_epi32(layer3_chunk3, 16));
432 Объявляет — __m128i layer2_chunk2 = _mm_packus_epi32(_mm_and_si128(layer3_chunk4, v_mask), _mm_and_si128(layer3_chunk5, v_mask));
433 Объявляет — __m128i layer2_chunk5 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk4, 16), _mm_srli_epi32(layer3_chunk5, 16));
435 Объявляет — __m128i layer1_chunk0 = _mm_packus_epi32(_mm_and_si128(layer2_chunk0, v_mask), _mm_and_si128(layer2_chunk1, v_mask));
436 Объявляет — __m128i layer1_chunk3 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk0, 16), _mm_srli_epi32(layer2_chunk1, 16));
437 Объявляет — __m128i layer1_chunk1 = _mm_packus_epi32(_mm_and_si128(layer2_chunk2, v_mask), _mm_and_si128(layer2_chunk3, v_mask));
438 Объявляет — __m128i layer1_chunk4 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk2, 16), _mm_srli_epi32(layer2_chunk3, 16));
439 Объявляет — __m128i layer1_chunk2 = _mm_packus_epi32(_mm_and_si128(layer2_chunk4, v_mask), _mm_and_si128(layer2_chunk5, v_mask));
440 Объявляет — __m128i layer1_chunk5 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk4, 16), _mm_srli_epi32(layer2_chunk5, 16));
442 Записывает в v_r0 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk0, v_mask), _mm_and_si128(layer1_chunk1, v_mask))
443 Записывает в v_g1 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk0, 16), _mm_srli_epi32(layer1_chunk1, 16))
444 Записывает в v_r1 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk2, v_mask), _mm_and_si128(layer1_chunk3, v_mask))
445 Записывает в v_b0 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk2, 16), _mm_srli_epi32(layer1_chunk3, 16))
446 Записывает в v_g0 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk4, v_mask), _mm_and_si128(layer1_chunk5, v_mask))
447 Записывает в v_b1 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk4, 16), _mm_srli_epi32(layer1_chunk5, 16))
```

<a id="sym-710683"></a>

## _mm_interleave_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 450 · function

```
void _mm_interleave_epi16(__m128i & v_r0,__m128i & v_r1,__m128i & v_g0,__m128i & v_g1,__m128i & v_b0,__m128i & v_b1,__m128i & v_a0,__m128i & v_a1)
```

AST · строки 450–490

```
453 Объявляет — __m128i v_mask = _mm_set1_epi32(0x0000ffff);
455 Объявляет — __m128i layer3_chunk0 = _mm_packus_epi32(_mm_and_si128(v_r0, v_mask), _mm_and_si128(v_r1, v_mask));
456 Объявляет — __m128i layer3_chunk4 = _mm_packus_epi32(_mm_srli_epi32(v_r0, 16), _mm_srli_epi32(v_r1, 16));
457 Объявляет — __m128i layer3_chunk1 = _mm_packus_epi32(_mm_and_si128(v_g0, v_mask), _mm_and_si128(v_g1, v_mask));
458 Объявляет — __m128i layer3_chunk5 = _mm_packus_epi32(_mm_srli_epi32(v_g0, 16), _mm_srli_epi32(v_g1, 16));
459 Объявляет — __m128i layer3_chunk2 = _mm_packus_epi32(_mm_and_si128(v_b0, v_mask), _mm_and_si128(v_b1, v_mask));
460 Объявляет — __m128i layer3_chunk6 = _mm_packus_epi32(_mm_srli_epi32(v_b0, 16), _mm_srli_epi32(v_b1, 16));
461 Объявляет — __m128i layer3_chunk3 = _mm_packus_epi32(_mm_and_si128(v_a0, v_mask), _mm_and_si128(v_a1, v_mask));
462 Объявляет — __m128i layer3_chunk7 = _mm_packus_epi32(_mm_srli_epi32(v_a0, 16), _mm_srli_epi32(v_a1, 16));
464 Объявляет — __m128i layer2_chunk0 = _mm_packus_epi32(_mm_and_si128(layer3_chunk0, v_mask), _mm_and_si128(layer3_chunk1, v_mask));
465 Объявляет — __m128i layer2_chunk4 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk0, 16), _mm_srli_epi32(layer3_chunk1, 16));
466 Объявляет — __m128i layer2_chunk1 = _mm_packus_epi32(_mm_and_si128(layer3_chunk2, v_mask), _mm_and_si128(layer3_chunk3, v_mask));
467 Объявляет — __m128i layer2_chunk5 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk2, 16), _mm_srli_epi32(layer3_chunk3, 16));
468 Объявляет — __m128i layer2_chunk2 = _mm_packus_epi32(_mm_and_si128(layer3_chunk4, v_mask), _mm_and_si128(layer3_chunk5, v_mask));
469 Объявляет — __m128i layer2_chunk6 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk4, 16), _mm_srli_epi32(layer3_chunk5, 16));
470 Объявляет — __m128i layer2_chunk3 = _mm_packus_epi32(_mm_and_si128(layer3_chunk6, v_mask), _mm_and_si128(layer3_chunk7, v_mask));
471 Объявляет — __m128i layer2_chunk7 = _mm_packus_epi32(_mm_srli_epi32(layer3_chunk6, 16), _mm_srli_epi32(layer3_chunk7, 16));
473 Объявляет — __m128i layer1_chunk0 = _mm_packus_epi32(_mm_and_si128(layer2_chunk0, v_mask), _mm_and_si128(layer2_chunk1, v_mask));
474 Объявляет — __m128i layer1_chunk4 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk0, 16), _mm_srli_epi32(layer2_chunk1, 16));
475 Объявляет — __m128i layer1_chunk1 = _mm_packus_epi32(_mm_and_si128(layer2_chunk2, v_mask), _mm_and_si128(layer2_chunk3, v_mask));
476 Объявляет — __m128i layer1_chunk5 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk2, 16), _mm_srli_epi32(layer2_chunk3, 16));
477 Объявляет — __m128i layer1_chunk2 = _mm_packus_epi32(_mm_and_si128(layer2_chunk4, v_mask), _mm_and_si128(layer2_chunk5, v_mask));
478 Объявляет — __m128i layer1_chunk6 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk4, 16), _mm_srli_epi32(layer2_chunk5, 16));
479 Объявляет — __m128i layer1_chunk3 = _mm_packus_epi32(_mm_and_si128(layer2_chunk6, v_mask), _mm_and_si128(layer2_chunk7, v_mask));
480 Объявляет — __m128i layer1_chunk7 = _mm_packus_epi32(_mm_srli_epi32(layer2_chunk6, 16), _mm_srli_epi32(layer2_chunk7, 16));
482 Записывает в v_r0 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk0, v_mask), _mm_and_si128(layer1_chunk1, v_mask))
483 Записывает в v_b0 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk0, 16), _mm_srli_epi32(layer1_chunk1, 16))
484 Записывает в v_r1 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk2, v_mask), _mm_and_si128(layer1_chunk3, v_mask))
485 Записывает в v_b1 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk2, 16), _mm_srli_epi32(layer1_chunk3, 16))
486 Записывает в v_g0 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk4, v_mask), _mm_and_si128(layer1_chunk5, v_mask))
487 Записывает в v_a0 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk4, 16), _mm_srli_epi32(layer1_chunk5, 16))
488 Записывает в v_g1 значение _mm_packus_epi32(_mm_and_si128(layer1_chunk6, v_mask), _mm_and_si128(layer1_chunk7, v_mask))
489 Записывает в v_a1 значение _mm_packus_epi32(_mm_srli_epi32(layer1_chunk6, 16), _mm_srli_epi32(layer1_chunk7, 16))
```

<a id="sym-710684"></a>

## _mm_deinterleave_ps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 494 · function

```
void _mm_deinterleave_ps(__m128 & v_r0,__m128 & v_r1,__m128 & v_g0,__m128 & v_g1)
```

AST · строки 494–510

```
496 Объявляет — __m128 layer1_chunk0 = _mm_unpacklo_ps(v_r0, v_g0);
497 Объявляет — __m128 layer1_chunk1 = _mm_unpackhi_ps(v_r0, v_g0);
498 Объявляет — __m128 layer1_chunk2 = _mm_unpacklo_ps(v_r1, v_g1);
499 Объявляет — __m128 layer1_chunk3 = _mm_unpackhi_ps(v_r1, v_g1);
501 Объявляет — __m128 layer2_chunk0 = _mm_unpacklo_ps(layer1_chunk0, layer1_chunk2);
502 Объявляет — __m128 layer2_chunk1 = _mm_unpackhi_ps(layer1_chunk0, layer1_chunk2);
503 Объявляет — __m128 layer2_chunk2 = _mm_unpacklo_ps(layer1_chunk1, layer1_chunk3);
504 Объявляет — __m128 layer2_chunk3 = _mm_unpackhi_ps(layer1_chunk1, layer1_chunk3);
506 Записывает в v_r0 значение _mm_unpacklo_ps(layer2_chunk0, layer2_chunk2)
507 Записывает в v_r1 значение _mm_unpackhi_ps(layer2_chunk0, layer2_chunk2)
508 Записывает в v_g0 значение _mm_unpacklo_ps(layer2_chunk1, layer2_chunk3)
509 Записывает в v_g1 значение _mm_unpackhi_ps(layer2_chunk1, layer2_chunk3)
```

<a id="sym-710685"></a>

## _mm_deinterleave_ps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 512 · function

```
void _mm_deinterleave_ps(__m128 & v_r0,__m128 & v_r1,__m128 & v_g0,__m128 & v_g1,__m128 & v_b0,__m128 & v_b1)
```

AST · строки 512–535

```
515 Объявляет — __m128 layer1_chunk0 = _mm_unpacklo_ps(v_r0, v_g1);
516 Объявляет — __m128 layer1_chunk1 = _mm_unpackhi_ps(v_r0, v_g1);
517 Объявляет — __m128 layer1_chunk2 = _mm_unpacklo_ps(v_r1, v_b0);
518 Объявляет — __m128 layer1_chunk3 = _mm_unpackhi_ps(v_r1, v_b0);
519 Объявляет — __m128 layer1_chunk4 = _mm_unpacklo_ps(v_g0, v_b1);
520 Объявляет — __m128 layer1_chunk5 = _mm_unpackhi_ps(v_g0, v_b1);
522 Объявляет — __m128 layer2_chunk0 = _mm_unpacklo_ps(layer1_chunk0, layer1_chunk3);
523 Объявляет — __m128 layer2_chunk1 = _mm_unpackhi_ps(layer1_chunk0, layer1_chunk3);
524 Объявляет — __m128 layer2_chunk2 = _mm_unpacklo_ps(layer1_chunk1, layer1_chunk4);
525 Объявляет — __m128 layer2_chunk3 = _mm_unpackhi_ps(layer1_chunk1, layer1_chunk4);
526 Объявляет — __m128 layer2_chunk4 = _mm_unpacklo_ps(layer1_chunk2, layer1_chunk5);
527 Объявляет — __m128 layer2_chunk5 = _mm_unpackhi_ps(layer1_chunk2, layer1_chunk5);
529 Записывает в v_r0 значение _mm_unpacklo_ps(layer2_chunk0, layer2_chunk3)
530 Записывает в v_r1 значение _mm_unpackhi_ps(layer2_chunk0, layer2_chunk3)
531 Записывает в v_g0 значение _mm_unpacklo_ps(layer2_chunk1, layer2_chunk4)
532 Записывает в v_g1 значение _mm_unpackhi_ps(layer2_chunk1, layer2_chunk4)
533 Записывает в v_b0 значение _mm_unpacklo_ps(layer2_chunk2, layer2_chunk5)
534 Записывает в v_b1 значение _mm_unpackhi_ps(layer2_chunk2, layer2_chunk5)
```

<a id="sym-710686"></a>

## _mm_deinterleave_ps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 537 · function

```
void _mm_deinterleave_ps(__m128 & v_r0,__m128 & v_r1,__m128 & v_g0,__m128 & v_g1,__m128 & v_b0,__m128 & v_b1,__m128 & v_a0,__m128 & v_a1)
```

AST · строки 537–566

```
540 Объявляет — __m128 layer1_chunk0 = _mm_unpacklo_ps(v_r0, v_b0);
541 Объявляет — __m128 layer1_chunk1 = _mm_unpackhi_ps(v_r0, v_b0);
542 Объявляет — __m128 layer1_chunk2 = _mm_unpacklo_ps(v_r1, v_b1);
543 Объявляет — __m128 layer1_chunk3 = _mm_unpackhi_ps(v_r1, v_b1);
544 Объявляет — __m128 layer1_chunk4 = _mm_unpacklo_ps(v_g0, v_a0);
545 Объявляет — __m128 layer1_chunk5 = _mm_unpackhi_ps(v_g0, v_a0);
546 Объявляет — __m128 layer1_chunk6 = _mm_unpacklo_ps(v_g1, v_a1);
547 Объявляет — __m128 layer1_chunk7 = _mm_unpackhi_ps(v_g1, v_a1);
549 Объявляет — __m128 layer2_chunk0 = _mm_unpacklo_ps(layer1_chunk0, layer1_chunk4);
550 Объявляет — __m128 layer2_chunk1 = _mm_unpackhi_ps(layer1_chunk0, layer1_chunk4);
551 Объявляет — __m128 layer2_chunk2 = _mm_unpacklo_ps(layer1_chunk1, layer1_chunk5);
552 Объявляет — __m128 layer2_chunk3 = _mm_unpackhi_ps(layer1_chunk1, layer1_chunk5);
553 Объявляет — __m128 layer2_chunk4 = _mm_unpacklo_ps(layer1_chunk2, layer1_chunk6);
554 Объявляет — __m128 layer2_chunk5 = _mm_unpackhi_ps(layer1_chunk2, layer1_chunk6);
555 Объявляет — __m128 layer2_chunk6 = _mm_unpacklo_ps(layer1_chunk3, layer1_chunk7);
556 Объявляет — __m128 layer2_chunk7 = _mm_unpackhi_ps(layer1_chunk3, layer1_chunk7);
558 Записывает в v_r0 значение _mm_unpacklo_ps(layer2_chunk0, layer2_chunk4)
559 Записывает в v_r1 значение _mm_unpackhi_ps(layer2_chunk0, layer2_chunk4)
560 Записывает в v_g0 значение _mm_unpacklo_ps(layer2_chunk1, layer2_chunk5)
561 Записывает в v_g1 значение _mm_unpackhi_ps(layer2_chunk1, layer2_chunk5)
562 Записывает в v_b0 значение _mm_unpacklo_ps(layer2_chunk2, layer2_chunk6)
563 Записывает в v_b1 значение _mm_unpackhi_ps(layer2_chunk2, layer2_chunk6)
564 Записывает в v_a0 значение _mm_unpacklo_ps(layer2_chunk3, layer2_chunk7)
565 Записывает в v_a1 значение _mm_unpackhi_ps(layer2_chunk3, layer2_chunk7)
```

<a id="sym-710687"></a>

## _mm_interleave_ps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 568 · function

```
void _mm_interleave_ps(__m128 & v_r0,__m128 & v_r1,__m128 & v_g0,__m128 & v_g1)
```

AST · строки 568–586

```
570 Операция — enum { mask_lo = _MM_SHUFFLE(2, 0, 2, 0), mask_hi = _MM_SHUFFLE(3, 1, 3, 1) }
572 Объявляет — __m128 layer2_chunk0 = _mm_shuffle_ps(v_r0, v_r1, mask_lo);
573 Объявляет — __m128 layer2_chunk2 = _mm_shuffle_ps(v_r0, v_r1, mask_hi);
574 Объявляет — __m128 layer2_chunk1 = _mm_shuffle_ps(v_g0, v_g1, mask_lo);
575 Объявляет — __m128 layer2_chunk3 = _mm_shuffle_ps(v_g0, v_g1, mask_hi);
577 Объявляет — __m128 layer1_chunk0 = _mm_shuffle_ps(layer2_chunk0, layer2_chunk1, mask_lo);
578 Объявляет — __m128 layer1_chunk2 = _mm_shuffle_ps(layer2_chunk0, layer2_chunk1, mask_hi);
579 Объявляет — __m128 layer1_chunk1 = _mm_shuffle_ps(layer2_chunk2, layer2_chunk3, mask_lo);
580 Объявляет — __m128 layer1_chunk3 = _mm_shuffle_ps(layer2_chunk2, layer2_chunk3, mask_hi);
582 Записывает в v_r0 значение _mm_shuffle_ps(layer1_chunk0, layer1_chunk1, mask_lo)
583 Записывает в v_g0 значение _mm_shuffle_ps(layer1_chunk0, layer1_chunk1, mask_hi)
584 Записывает в v_r1 значение _mm_shuffle_ps(layer1_chunk2, layer1_chunk3, mask_lo)
585 Записывает в v_g1 значение _mm_shuffle_ps(layer1_chunk2, layer1_chunk3, mask_hi)
```

<a id="sym-710688"></a>

## _mm_interleave_ps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 588 · function

```
void _mm_interleave_ps(__m128 & v_r0,__m128 & v_r1,__m128 & v_g0,__m128 & v_g1,__m128 & v_b0,__m128 & v_b1)
```

AST · строки 588–613

```
591 Операция — enum { mask_lo = _MM_SHUFFLE(2, 0, 2, 0), mask_hi = _MM_SHUFFLE(3, 1, 3, 1) }
593 Объявляет — __m128 layer2_chunk0 = _mm_shuffle_ps(v_r0, v_r1, mask_lo);
594 Объявляет — __m128 layer2_chunk3 = _mm_shuffle_ps(v_r0, v_r1, mask_hi);
595 Объявляет — __m128 layer2_chunk1 = _mm_shuffle_ps(v_g0, v_g1, mask_lo);
596 Объявляет — __m128 layer2_chunk4 = _mm_shuffle_ps(v_g0, v_g1, mask_hi);
597 Объявляет — __m128 layer2_chunk2 = _mm_shuffle_ps(v_b0, v_b1, mask_lo);
598 Объявляет — __m128 layer2_chunk5 = _mm_shuffle_ps(v_b0, v_b1, mask_hi);
600 Объявляет — __m128 layer1_chunk0 = _mm_shuffle_ps(layer2_chunk0, layer2_chunk1, mask_lo);
601 Объявляет — __m128 layer1_chunk3 = _mm_shuffle_ps(layer2_chunk0, layer2_chunk1, mask_hi);
602 Объявляет — __m128 layer1_chunk1 = _mm_shuffle_ps(layer2_chunk2, layer2_chunk3, mask_lo);
603 Объявляет — __m128 layer1_chunk4 = _mm_shuffle_ps(layer2_chunk2, layer2_chunk3, mask_hi);
604 Объявляет — __m128 layer1_chunk2 = _mm_shuffle_ps(layer2_chunk4, layer2_chunk5, mask_lo);
605 Объявляет — __m128 layer1_chunk5 = _mm_shuffle_ps(layer2_chunk4, layer2_chunk5, mask_hi);
607 Записывает в v_r0 значение _mm_shuffle_ps(layer1_chunk0, layer1_chunk1, mask_lo)
608 Записывает в v_g1 значение _mm_shuffle_ps(layer1_chunk0, layer1_chunk1, mask_hi)
609 Записывает в v_r1 значение _mm_shuffle_ps(layer1_chunk2, layer1_chunk3, mask_lo)
610 Записывает в v_b0 значение _mm_shuffle_ps(layer1_chunk2, layer1_chunk3, mask_hi)
611 Записывает в v_g0 значение _mm_shuffle_ps(layer1_chunk4, layer1_chunk5, mask_lo)
612 Записывает в v_b1 значение _mm_shuffle_ps(layer1_chunk4, layer1_chunk5, mask_hi)
```

<a id="sym-710689"></a>

## _mm_interleave_ps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/sse_utils.hpp, строка 615 · function

```
void _mm_interleave_ps(__m128 & v_r0,__m128 & v_r1,__m128 & v_g0,__m128 & v_g1,__m128 & v_b0,__m128 & v_b1,__m128 & v_a0,__m128 & v_a1)
```

AST · строки 615–646

```
618 Операция — enum { mask_lo = _MM_SHUFFLE(2, 0, 2, 0), mask_hi = _MM_SHUFFLE(3, 1, 3, 1) }
620 Объявляет — __m128 layer2_chunk0 = _mm_shuffle_ps(v_r0, v_r1, mask_lo);
621 Объявляет — __m128 layer2_chunk4 = _mm_shuffle_ps(v_r0, v_r1, mask_hi);
622 Объявляет — __m128 layer2_chunk1 = _mm_shuffle_ps(v_g0, v_g1, mask_lo);
623 Объявляет — __m128 layer2_chunk5 = _mm_shuffle_ps(v_g0, v_g1, mask_hi);
624 Объявляет — __m128 layer2_chunk2 = _mm_shuffle_ps(v_b0, v_b1, mask_lo);
625 Объявляет — __m128 layer2_chunk6 = _mm_shuffle_ps(v_b0, v_b1, mask_hi);
626 Объявляет — __m128 layer2_chunk3 = _mm_shuffle_ps(v_a0, v_a1, mask_lo);
627 Объявляет — __m128 layer2_chunk7 = _mm_shuffle_ps(v_a0, v_a1, mask_hi);
629 Объявляет — __m128 layer1_chunk0 = _mm_shuffle_ps(layer2_chunk0, layer2_chunk1, mask_lo);
630 Объявляет — __m128 layer1_chunk4 = _mm_shuffle_ps(layer2_chunk0, layer2_chunk1, mask_hi);
631 Объявляет — __m128 layer1_chunk1 = _mm_shuffle_ps(layer2_chunk2, layer2_chunk3, mask_lo);
632 Объявляет — __m128 layer1_chunk5 = _mm_shuffle_ps(layer2_chunk2, layer2_chunk3, mask_hi);
633 Объявляет — __m128 layer1_chunk2 = _mm_shuffle_ps(layer2_chunk4, layer2_chunk5, mask_lo);
634 Объявляет — __m128 layer1_chunk6 = _mm_shuffle_ps(layer2_chunk4, layer2_chunk5, mask_hi);
635 Объявляет — __m128 layer1_chunk3 = _mm_shuffle_ps(layer2_chunk6, layer2_chunk7, mask_lo);
636 Объявляет — __m128 layer1_chunk7 = _mm_shuffle_ps(layer2_chunk6, layer2_chunk7, mask_hi);
638 Записывает в v_r0 значение _mm_shuffle_ps(layer1_chunk0, layer1_chunk1, mask_lo)
639 Записывает в v_b0 значение _mm_shuffle_ps(layer1_chunk0, layer1_chunk1, mask_hi)
640 Записывает в v_r1 значение _mm_shuffle_ps(layer1_chunk2, layer1_chunk3, mask_lo)
641 Записывает в v_b1 значение _mm_shuffle_ps(layer1_chunk2, layer1_chunk3, mask_hi)
642 Записывает в v_g0 значение _mm_shuffle_ps(layer1_chunk4, layer1_chunk5, mask_lo)
643 Записывает в v_a0 значение _mm_shuffle_ps(layer1_chunk4, layer1_chunk5, mask_hi)
644 Записывает в v_g1 значение _mm_shuffle_ps(layer1_chunk6, layer1_chunk7, mask_lo)
645 Записывает в v_a1 значение _mm_shuffle_ps(layer1_chunk6, layer1_chunk7, mask_hi)
```

<a id="sym-710690"></a>

## cv::Complex::Complex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 79 · prototype

```
cv::Complex::Complex()
```

[Разбор связанной реализации](symbols-0711.md#sym-710790)

Комментарий исходника

```
! default constructor
```

<a id="sym-710691"></a>

## cv::Complex::Complex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 80 · prototype

```
cv::Complex::Complex(_Tp _re,_Tp _im=0)
```

[Разбор связанной реализации](symbols-0711.md#sym-710791)

<a id="sym-710692"></a>

## cv::Complex::operator Complex<T2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 83 · prototype

```
cv::Complex::operator Complex<T2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710792)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-710693"></a>

## cv::Complex::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 85 · prototype

```
Complex cv::Complex::conj() const
```

Комментарий исходника

```
! conjugation
```

<a id="sym-710694"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 163 · prototype

```
cv::Point_::Point_()
```

[Разбор связанной реализации](symbols-0711.md#sym-710817)

Комментарий исходника

```
! default constructor
```

<a id="sym-710695"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 164 · prototype

```
cv::Point_::Point_(_Tp _x,_Tp _y)
```

[Разбор связанной реализации](symbols-0711.md#sym-710818)

<a id="sym-710696"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 166 · prototype

```
cv::Point_::Point_(const Point_ & pt)
```

[Разбор связанной реализации](symbols-0711.md#sym-710819)

<a id="sym-710697"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 167 · prototype

```
cv::Point_::Point_(Point_ && pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710698"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 169 · prototype

```
cv::Point_::Point_(const Point_ & pt)
```

[Разбор связанной реализации](symbols-0711.md#sym-710819)

<a id="sym-710699"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 170 · prototype

```
cv::Point_::Point_(Point_ && pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710700"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 172 · prototype

```
cv::Point_::Point_(const Size_<_Tp> & sz)
```

[Разбор связанной реализации](symbols-0711.md#sym-710820)

<a id="sym-710701"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 173 · prototype

```
cv::Point_::Point_(const Vec<_Tp,2> & v)
```

[Разбор связанной реализации](symbols-0711.md#sym-710821)

<a id="sym-710702"></a>

## cv::Point_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 176 · prototype

```
Point_ & cv::Point_::operator =(const Point_ & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710703"></a>

## cv::Point_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 177 · prototype

```
Point_ & cv::Point_::operator =(Point_ && pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710704"></a>

## cv::Point_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 179 · prototype

```
Point_ & cv::Point_::operator =(const Point_ & pt)
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710705"></a>

## cv::Point_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 180 · prototype

```
Point_ & cv::Point_::operator =(Point_ && pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710706"></a>

## cv::Point_::operator Point_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 183 · prototype

```
cv::Point_::operator Point_<_Tp2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710823)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-710707"></a>

## cv::Point_::operator Vec<_Tp,2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 186 · prototype

```
cv::Point_::operator Vec<_Tp,2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710824)

Комментарий исходника

```
! conversion to the old-style C structures
```

<a id="sym-710708"></a>

## cv::Point_::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 189 · prototype

```
_Tp cv::Point_::dot(const Point_ & pt) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710825)

Комментарий исходника

```
! dot product
```

<a id="sym-710709"></a>

## cv::Point_::ddot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 191 · prototype

```
double cv::Point_::ddot(const Point_ & pt) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710826)

Комментарий исходника

```
! dot product computed in double-precision arithmetics
```

<a id="sym-710710"></a>

## cv::Point_::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 193 · prototype

```
double cv::Point_::cross(const Point_ & pt) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710827)

Комментарий исходника

```
! cross-product
```

<a id="sym-710711"></a>

## cv::Point_::inside

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 195 · prototype

```
bool cv::Point_::inside(const Rect_<_Tp> & r) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710828)

Комментарий исходника

```
! checks whether the point is inside the specified rectangle
```

<a id="sym-710712"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 255 · prototype

```
cv::Point3_::Point3_()
```

[Разбор связанной реализации](symbols-0711.md#sym-710864)

Комментарий исходника

```
! default constructor
```

<a id="sym-710713"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 256 · prototype

```
cv::Point3_::Point3_(_Tp _x,_Tp _y,_Tp _z)
```

[Разбор связанной реализации](symbols-0711.md#sym-710865)

<a id="sym-710714"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 258 · prototype

```
cv::Point3_::Point3_(const Point3_ & pt)
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710715"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 259 · prototype

```
cv::Point3_::Point3_(Point3_ && pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710716"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 261 · prototype

```
cv::Point3_::Point3_(const Point_<_Tp> & pt)
```

[Разбор связанной реализации](symbols-0711.md#sym-710866)

<a id="sym-710717"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 262 · prototype

```
cv::Point3_::Point3_(const Vec<_Tp,3> & v)
```

[Разбор связанной реализации](symbols-0711.md#sym-710867)

<a id="sym-710718"></a>

## cv::Point3_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 265 · prototype

```
Point3_ & cv::Point3_::operator =(const Point3_ & pt)
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710719"></a>

## cv::Point3_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 266 · prototype

```
Point3_ & cv::Point3_::operator =(Point3_ && pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710720"></a>

## cv::Point3_::operator Point3_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 269 · prototype

```
cv::Point3_::operator Point3_<_Tp2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710868)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-710721"></a>

## cv::Point3_::operator Vec<_Tp,3>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 271 · prototype

```
cv::Point3_::operator Vec<_Tp,3>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710869)

Комментарий исходника

```
! conversion to cv::Vec<>
```

<a id="sym-710722"></a>

## cv::Point3_::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 274 · prototype

```
_Tp cv::Point3_::dot(const Point3_ & pt) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710870)

Комментарий исходника

```
! dot product
```

<a id="sym-710723"></a>

## cv::Point3_::ddot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 276 · prototype

```
double cv::Point3_::ddot(const Point3_ & pt) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710871)

Комментарий исходника

```
! dot product computed in double-precision arithmetics
```

<a id="sym-710724"></a>

## cv::Point3_::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 278 · prototype

```
Point3_ cv::Point3_::cross(const Point3_ & pt) const
```

Комментарий исходника

```
! cross product of the 2 3D points
```

<a id="sym-710725"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 335 · prototype

```
cv::Size_::Size_()
```

[Разбор связанной реализации](symbols-0711.md#sym-710898)

Комментарий исходника

```
! default constructor
```

<a id="sym-710726"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 336 · prototype

```
cv::Size_::Size_(_Tp _width,_Tp _height)
```

[Разбор связанной реализации](symbols-0711.md#sym-710899)

<a id="sym-710727"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 338 · prototype

```
cv::Size_::Size_(const Size_ & sz)
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710728"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 339 · prototype

```
cv::Size_::Size_(Size_ && sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-710729"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 341 · prototype

```
cv::Size_::Size_(const Point_<_Tp> & pt)
```

[Разбор связанной реализации](symbols-0711.md#sym-710900)

<a id="sym-710730"></a>

## cv::Size_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 344 · prototype

```
Size_ & cv::Size_::operator =(const Size_ & sz)
```

Явное объявление · строки 344–344

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710731"></a>

## cv::Size_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 345 · prototype

```
Size_ & cv::Size_::operator =(Size_ && sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-710732"></a>

## cv::Size_::area

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 348 · prototype

```
_Tp cv::Size_::area() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710902)

Комментарий исходника

```
! the area (width*height)
```

<a id="sym-710733"></a>

## cv::Size_::aspectRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 350 · prototype

```
double cv::Size_::aspectRatio() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710903)

Комментарий исходника

```
! aspect ratio (width/height)
```

<a id="sym-710734"></a>

## cv::Size_::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 352 · prototype

```
bool cv::Size_::empty() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710904)

Комментарий исходника

```
! true if empty
```

<a id="sym-710735"></a>

## cv::Size_::operator Size_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 355 · prototype

```
cv::Size_::operator Size_<_Tp2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710901)

Комментарий исходника

```
! conversion of another data type.
```

<a id="sym-710736"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 444 · prototype

```
cv::Rect_::Rect_()
```

[Разбор связанной реализации](symbols-0711.md#sym-710915)

Комментарий исходника

```
! default constructor
```

<a id="sym-710737"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 445 · prototype

```
cv::Rect_::Rect_(_Tp _x,_Tp _y,_Tp _width,_Tp _height)
```

[Разбор связанной реализации](symbols-0711.md#sym-710916)

<a id="sym-710738"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 447 · prototype

```
cv::Rect_::Rect_(const Rect_ & r)
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710739"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 448 · prototype

```
cv::Rect_::Rect_(Rect_ && r)
```

Реализация для этой записи пока не установлена.

<a id="sym-710740"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 450 · prototype

```
cv::Rect_::Rect_(const Point_<_Tp> & org,const Size_<_Tp> & sz)
```

[Разбор связанной реализации](symbols-0711.md#sym-710917)

<a id="sym-710741"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 451 · prototype

```
cv::Rect_::Rect_(const Point_<_Tp> & pt1,const Point_<_Tp> & pt2)
```

[Разбор связанной реализации](symbols-0711.md#sym-710918)

<a id="sym-710742"></a>

## cv::Rect_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 454 · prototype

```
Rect_ & cv::Rect_::operator =(const Rect_ & r)
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-710743"></a>

## cv::Rect_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 455 · prototype

```
Rect_ & cv::Rect_::operator =(Rect_ && r)
```

Реализация для этой записи пока не установлена.

<a id="sym-710744"></a>

## cv::Rect_::tl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 458 · prototype

```
Point_<_Tp> cv::Rect_::tl() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710919)

Комментарий исходника

```
! the top-left corner
```

<a id="sym-710745"></a>

## cv::Rect_::br

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 460 · prototype

```
Point_<_Tp> cv::Rect_::br() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710920)

Комментарий исходника

```
! the bottom-right corner
```

<a id="sym-710746"></a>

## cv::Rect_::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 463 · prototype

```
Size_<_Tp> cv::Rect_::size() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710921)

Комментарий исходника

```
! size (width, height) of the rectangle
```

<a id="sym-710747"></a>

## cv::Rect_::area

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 465 · prototype

```
_Tp cv::Rect_::area() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710922)

Комментарий исходника

```
! area (width*height) of the rectangle
```

<a id="sym-710748"></a>

## cv::Rect_::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 467 · prototype

```
bool cv::Rect_::empty() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710923)

Комментарий исходника

```
! true if empty
```

<a id="sym-710749"></a>

## cv::Rect_::operator Rect_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 470 · prototype

```
cv::Rect_::operator Rect_<_Tp2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710924)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-710750"></a>

## cv::Rect_::contains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 473 · prototype

```
bool cv::Rect_::contains(const Point_<_Tp> & pt) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710925)

Комментарий исходника

```
! checks whether the rectangle contains the point
```

<a id="sym-710751"></a>

## cv::RotatedRect::RotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 529 · prototype

```
cv::RotatedRect::RotatedRect()
```

[Разбор связанной реализации](symbols-0711.md#sym-710941)

Комментарий исходника

```
! default constructor
```

<a id="sym-710752"></a>

## cv::RotatedRect::RotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 536 · prototype

```
cv::RotatedRect::RotatedRect(const Point2f & center,const Size2f & size,float angle)
```

[Разбор связанной реализации](symbols-0711.md#sym-710942)

Комментарий исходника

```
full constructor
@param center The rectangle mass center.
@param size Width and height of the rectangle.
@param angle The rotation angle in a clockwise direction. When the angle is 0, 90, 180, 270 etc.,
the rectangle becomes an up-right rectangle.
```

<a id="sym-710753"></a>

## cv::RotatedRect::RotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 541 · prototype

```
cv::RotatedRect::RotatedRect(const Point2f & point1,const Point2f & point2,const Point2f & point3)
```

Комментарий исходника

```
Any 3 end points of the RotatedRect. They must be given in order (either clockwise or
anticlockwise).
```

<a id="sym-710754"></a>

## cv::RotatedRect::points

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 546 · prototype

```
void cv::RotatedRect::points(Point2f pts[]) const
```

Комментарий исходника

```
returns 4 vertices of the rectangle
@param pts The points array for storing rectangle vertices. The order is bottomLeft, topLeft, topRight, bottomRight.
```

<a id="sym-710755"></a>

## cv::RotatedRect::boundingRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 548 · prototype

```
Rect cv::RotatedRect::boundingRect() const
```

Комментарий исходника

```
! returns the minimal up-right integer rectangle containing the rotated rectangle
```

<a id="sym-710756"></a>

## cv::RotatedRect::boundingRect2f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 550 · prototype

```
Rect_<float> cv::RotatedRect::boundingRect2f() const
```

Комментарий исходника

```
! returns the minimal (exact) floating point rectangle containing the rotated rectangle, not intended for use with images
```

<a id="sym-710757"></a>

## cv::Range::Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 614 · prototype

```
cv::Range::Range()
```

[Разбор связанной реализации](symbols-0711.md#sym-710943)

<a id="sym-710758"></a>

## cv::Range::Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 615 · prototype

```
cv::Range::Range(int _start,int _end)
```

[Разбор связанной реализации](symbols-0711.md#sym-710944)

<a id="sym-710759"></a>

## cv::Range::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 616 · prototype

```
int cv::Range::size() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710945)

<a id="sym-710760"></a>

## cv::Range::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 617 · prototype

```
bool cv::Range::empty() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710946)

<a id="sym-710761"></a>

## cv::Range::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 618 · prototype

```
Range cv::Range::all()
```

[Разбор связанной реализации](symbols-0711.md#sym-710947)

<a id="sym-710762"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 662 · prototype

```
cv::Scalar_::Scalar_()
```

[Разбор связанной реализации](symbols-0711.md#sym-710956)

Комментарий исходника

```
! default constructor
```

<a id="sym-710763"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 663 · prototype

```
cv::Scalar_::Scalar_(_Tp v0,_Tp v1,_Tp v2=0,_Tp v3=0)
```

[Разбор связанной реализации](symbols-0711.md#sym-710957)

<a id="sym-710764"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 664 · prototype

```
cv::Scalar_::Scalar_(_Tp v0)
```

[Разбор связанной реализации](symbols-0711.md#sym-710963)

<a id="sym-710765"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 666 · prototype

```
cv::Scalar_::Scalar_(const Scalar_ & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-710766"></a>

## cv::Scalar_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 669 · prototype

```
Scalar_ & cv::Scalar_::operator =(const Scalar_ & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-710767"></a>

## cv::Scalar_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 670 · prototype

```
Scalar_ & cv::Scalar_::operator =(Scalar_ && s)
```

Реализация для этой записи пока не установлена.

<a id="sym-710768"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 673 · prototype

```
cv::Scalar_::Scalar_(const Vec<_Tp2,cn> & v)
```

[Разбор связанной реализации](symbols-0711.md#sym-710962)

<a id="sym-710769"></a>

## cv::Scalar_::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 676 · prototype

```
Scalar_<_Tp> cv::Scalar_::all(_Tp v0)
```

[Разбор связанной реализации](symbols-0711.md#sym-710964)

Комментарий исходника

```
! returns a scalar with all elements set to v0
```

<a id="sym-710770"></a>

## cv::Scalar_::operator Scalar_<T2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 679 · prototype

```
cv::Scalar_::operator Scalar_<T2>() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710968)

Комментарий исходника

```
! conversion to another data type
```

<a id="sym-710771"></a>

## cv::Scalar_::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 682 · prototype

```
Scalar_<_Tp> cv::Scalar_::mul(const Scalar_<_Tp> & a,double scale=1) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710965)

Комментарий исходника

```
! per-element product
```

<a id="sym-710772"></a>

## cv::Scalar_::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 685 · prototype

```
Scalar_<_Tp> cv::Scalar_::conj() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710966)

Комментарий исходника

```
! returns (v0, -v1, -v2, -v3)
```

<a id="sym-710773"></a>

## cv::Scalar_::isReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 688 · prototype

```
bool cv::Scalar_::isReal() const
```

[Разбор связанной реализации](symbols-0711.md#sym-710967)

Комментарий исходника

```
! returns true iff v1 == v2 == v3 == 0
```

<a id="sym-710774"></a>

## cv::KeyPoint::KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 737 · prototype

```
CV_WRAP cv::KeyPoint::KeyPoint()
```

Комментарий исходника

```
! the default constructor
```

<a id="sym-710775"></a>

## cv::KeyPoint::KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 746 · prototype

```
cv::KeyPoint::KeyPoint(Point2f pt,float size,float angle=-1,float response=0,int octave=0,int class_id=-1)
```

[Разбор связанной реализации](symbols-0711.md#sym-710991)

Комментарий исходника

```
@param pt x & y coordinates of the keypoint
@param size keypoint diameter
@param angle keypoint orientation
@param response keypoint detector response on the keypoint (that is, strength of the keypoint)
@param octave pyramid octave in which the keypoint has been detected
@param class_id object id
```

<a id="sym-710776"></a>

## cv::KeyPoint::KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 756 · prototype

```
CV_WRAP cv::KeyPoint::KeyPoint(float x,float y,float size,float angle=-1,float response=0,int octave=0,int class_id=-1)
```

Комментарий исходника

```
@param x x-coordinate of the keypoint
@param y y-coordinate of the keypoint
@param size keypoint diameter
@param angle keypoint orientation
@param response keypoint detector response on the keypoint (that is, strength of the keypoint)
@param octave pyramid octave in which the keypoint has been detected
@param class_id object id
```

<a id="sym-710777"></a>

## cv::KeyPoint::hash

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 758 · prototype

```
size_t cv::KeyPoint::hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-710778"></a>

## cv::KeyPoint::convert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 769 · prototype

```
CV_WRAP void cv::KeyPoint::convert(const std::vector<KeyPoint> & keypoints,CV_OUT std::vector<Point2f> & points2f,const std::vector<int> & keypointIndexes=std::vector<int> ())
```

Комментарий исходника

```
This method converts vector of keypoints to vector of points or the reverse, where each keypoint is
assigned the same size and the same orientation.

@param keypoints Keypoints obtained from any feature detection algorithm like SIFT/SURF/ORB
@param points2f Array of (x,y) coordinates of each keypoint
@param keypointIndexes Array of indexes of keypoints to be converted to points. (Acts like a mask to
convert only specified keypoints)
```

<a id="sym-710779"></a>

## cv::KeyPoint::convert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 780 · prototype

```
CV_WRAP void cv::KeyPoint::convert(const std::vector<Point2f> & points2f,CV_OUT std::vector<KeyPoint> & keypoints,float size=1,float response=1,int octave=0,int class_id=-1)
```

Комментарий исходника

```
@overload
@param points2f Array of (x,y) coordinates of each keypoint
@param keypoints Keypoints obtained from any feature detection algorithm like SIFT/SURF/ORB
@param size keypoint diameter
@param response keypoint detector response on the keypoint (that is, strength of the keypoint)
@param octave pyramid octave in which the keypoint has been detected
@param class_id object id
```

<a id="sym-710780"></a>

## cv::KeyPoint::overlap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 791 · prototype

```
CV_WRAP float cv::KeyPoint::overlap(const KeyPoint & kp1,const KeyPoint & kp2)
```

Комментарий исходника

```
This method computes overlap for pair of keypoints. Overlap is the ratio between area of keypoint
regions' intersection and area of keypoint regions' union (considering keypoint region as circle).
If they don't overlap, we get zero. If they coincide at same location with same size, we get 1.
@param kp1 First keypoint
@param kp2 Second keypoint
```

<a id="sym-710781"></a>

## cv::DMatch::DMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 833 · prototype

```
CV_WRAP cv::DMatch::DMatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-710782"></a>

## cv::DMatch::DMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 834 · prototype

```
CV_WRAP cv::DMatch::DMatch(int _queryIdx,int _trainIdx,float _distance)
```

Реализация для этой записи пока не установлена.

<a id="sym-710783"></a>

## cv::DMatch::DMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 835 · prototype

```
CV_WRAP cv::DMatch::DMatch(int _queryIdx,int _trainIdx,int _imgIdx,float _distance)
```

Реализация для этой записи пока не установлена.

<a id="sym-710784"></a>

## cv::DMatch::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 844 · prototype

```
bool cv::DMatch::operator <(const DMatch & m) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710996)

Комментарий исходника

```
less is better
```

<a id="sym-710785"></a>

## cv::TermCriteria::TermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 888 · prototype

```
cv::TermCriteria::TermCriteria()
```

[Разбор связанной реализации](symbols-0711.md#sym-710997)

Комментарий исходника

```
! default constructor
```

<a id="sym-710786"></a>

## cv::TermCriteria::TermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 894 · prototype

```
cv::TermCriteria::TermCriteria(int type,int maxCount,double epsilon)
```

[Разбор связанной реализации](symbols-0711.md#sym-710998)

Комментарий исходника

```
@param type The type of termination criteria, one of TermCriteria::Type
@param maxCount The maximum number of iterations or elements to compute.
@param epsilon The desired accuracy or change in parameters at which the iterative algorithm stops.
```

<a id="sym-710787"></a>

## cv::TermCriteria::isValid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 896 · function

```
bool cv::TermCriteria::isValid() const
```

AST · строки 896–901

```
898 Объявляет — const bool isCount = (type & COUNT) && maxCount > 0;
899 Объявляет — const bool isEps = (type & EPS) && !cvIsNaN(epsilon);
900 Возвращает isCount || isEps
```

<a id="sym-710788"></a>

## cv::Moments::Moments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 952 · prototype

```
cv::Moments::Moments()
```

Комментарий исходника

```
! the default constructor
```

<a id="sym-710789"></a>

## cv::Moments::Moments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 954 · prototype

```
cv::Moments::Moments(double m00,double m10,double m01,double m20,double m11,double m02,double m30,double m21,double m12,double m03)
```

Комментарий исходника

```
! the full constructor
```

<a id="sym-710790"></a>

## cv::Complex::Complex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1014 · function

```
cv::Complex::Complex()
```

AST · строки 1014–1015

```
1015 Инициализирует — : re(0), im(0)
1015 Пустое тело функции.
```

<a id="sym-710791"></a>

## cv::Complex::Complex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1018 · function

```
cv::Complex::Complex(_Tp _re,_Tp _im)
```

AST · строки 1018–1019

```
1019 Инициализирует — : re(_re), im(_im)
1019 Пустое тело функции.
```

<a id="sym-710792"></a>

## cv::Complex::operator Complex<T2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1022 · function

```
cv::Complex::operator Complex<T2>() const
```

Границы Ctags · строки 1022–1025

```
1024 Возвращает Complex<T2>(saturate_cast<T2>(re), saturate_cast<T2>(im))
```

<a id="sym-710793"></a>

## cv::Complex::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1028 · function

```
Complex<_Tp> cv::Complex::conj() const
```

AST · строки 1028–1031

```
1030 Возвращает Complex<_Tp>(re, -im)
```

<a id="sym-710794"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1035 · function

```
bool cv::operator ==(const Complex<_Tp> & a,const Complex<_Tp> & b)
```

AST · строки 1035–1038

```
1037 Возвращает a.re == b.re && a.im == b.im
```

<a id="sym-710795"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1041 · function

```
bool cv::operator !=(const Complex<_Tp> & a,const Complex<_Tp> & b)
```

AST · строки 1041–1044

```
1043 Возвращает a.re != b.re || a.im != b.im
```

<a id="sym-710796"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1047 · function

```
Complex<_Tp> cv::operator +(const Complex<_Tp> & a,const Complex<_Tp> & b)
```

AST · строки 1047–1050

```
1049 Возвращает Complex<_Tp>( a.re + b.re, a.im + b.im )
```

<a id="sym-710797"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1053 · function

```
Complex<_Tp> & cv::operator +=(Complex<_Tp> & a,const Complex<_Tp> & b)
```

Границы Ctags · строки 1053–1057

```
1055 Обновляет a.re операцией += с b.re
1055 Обновляет a.im операцией += с b.im
1056 Возвращает a
```

<a id="sym-710798"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1060 · function

```
Complex<_Tp> cv::operator -(const Complex<_Tp> & a,const Complex<_Tp> & b)
```

AST · строки 1060–1063

```
1062 Возвращает Complex<_Tp>( a.re - b.re, a.im - b.im )
```

<a id="sym-710799"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1066 · function

```
Complex<_Tp> & cv::operator -=(Complex<_Tp> & a,const Complex<_Tp> & b)
```

Границы Ctags · строки 1066–1070

```
1068 Обновляет a.re операцией -= с b.re
1068 Обновляет a.im операцией -= с b.im
1069 Возвращает a
```

<a id="sym-710800"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1073 · function

```
Complex<_Tp> cv::operator -(const Complex<_Tp> & a)
```

AST · строки 1073–1076

```
1075 Возвращает Complex<_Tp>(-a.re, -a.im)
```

<a id="sym-710801"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1079 · function

```
Complex<_Tp> cv::operator *(const Complex<_Tp> & a,const Complex<_Tp> & b)
```

AST · строки 1079–1082

```
1081 Возвращает Complex<_Tp>( a.re*b.re - a.im*b.im, a.re*b.im + a.im*b.re )
```

<a id="sym-710802"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1085 · function

```
Complex<_Tp> cv::operator *(const Complex<_Tp> & a,_Tp b)
```

AST · строки 1085–1088

```
1087 Возвращает Complex<_Tp>( a.re*b, a.im*b )
```

<a id="sym-710803"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1091 · function

```
Complex<_Tp> cv::operator *(_Tp b,const Complex<_Tp> & a)
```

AST · строки 1091–1094

```
1093 Возвращает Complex<_Tp>( a.re*b, a.im*b )
```

<a id="sym-710804"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1097 · function

```
Complex<_Tp> cv::operator +(const Complex<_Tp> & a,_Tp b)
```

AST · строки 1097–1100

```
1099 Возвращает Complex<_Tp>( a.re + b, a.im )
```

<a id="sym-710805"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1103 · function

```
Complex<_Tp> cv::operator -(const Complex<_Tp> & a,_Tp b)
```

AST · строки 1103–1104

```
1104 Возвращает Complex<_Tp>( a.re - b, a.im )
```

<a id="sym-710806"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1107 · function

```
Complex<_Tp> cv::operator +(_Tp b,const Complex<_Tp> & a)
```

AST · строки 1107–1110

```
1109 Возвращает Complex<_Tp>( a.re + b, a.im )
```

<a id="sym-710807"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1113 · function

```
Complex<_Tp> cv::operator -(_Tp b,const Complex<_Tp> & a)
```

AST · строки 1113–1116

```
1115 Возвращает Complex<_Tp>( b - a.re, -a.im )
```

<a id="sym-710808"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1119 · function

```
Complex<_Tp> & cv::operator +=(Complex<_Tp> & a,_Tp b)
```

Границы Ctags · строки 1119–1122

```
1121 Обновляет a.re операцией += с b
1121 Возвращает a
```

<a id="sym-710809"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1125 · function

```
Complex<_Tp> & cv::operator -=(Complex<_Tp> & a,_Tp b)
```

Границы Ctags · строки 1125–1128

```
1127 Обновляет a.re операцией -= с b
1127 Возвращает a
```

<a id="sym-710810"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1131 · function

```
Complex<_Tp> & cv::operator *=(Complex<_Tp> & a,_Tp b)
```

Границы Ctags · строки 1131–1134

```
1133 Обновляет a.re операцией *= с b
1133 Обновляет a.im операцией *= с b
1133 Возвращает a
```

<a id="sym-710811"></a>

## cv::abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1137 · function

```
double cv::abs(const Complex<_Tp> & a)
```

AST · строки 1137–1140

```
1139 Возвращает std::sqrt( (double)a.re*a.re + (double)a.im*a.im)
```

<a id="sym-710812"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1143 · function

```
Complex<_Tp> cv::operator /(const Complex<_Tp> & a,const Complex<_Tp> & b)
```

AST · строки 1143–1148

```
1145 Объявляет — double t = 1./((double)b.re*b.re + (double)b.im*b.im);
1146 Возвращает Complex<_Tp>( (_Tp)((a.re*b.re + a.im*b.im)*t), (_Tp)((-a.re*b.im + a.im*b.re)*t) )
```

<a id="sym-710813"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1151 · function

```
Complex<_Tp> & cv::operator /=(Complex<_Tp> & a,const Complex<_Tp> & b)
```

Границы Ctags · строки 1151–1155

```
1153 Записывает в a значение a / b
1154 Возвращает a
```

<a id="sym-710814"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1158 · function

```
Complex<_Tp> cv::operator /(const Complex<_Tp> & a,_Tp b)
```

AST · строки 1158–1162

```
1160 Объявляет — _Tp t = (_Tp)1/b;
1161 Возвращает Complex<_Tp>( a.re*t, a.im*t )
```

<a id="sym-710815"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1165 · function

```
Complex<_Tp> cv::operator /(_Tp b,const Complex<_Tp> & a)
```

AST · строки 1165–1168

```
1167 Возвращает Complex<_Tp>(b)/a
```

<a id="sym-710816"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1171 · function

```
Complex<_Tp> cv::operator /=(const Complex<_Tp> & a,_Tp b)
```

AST · строки 1171–1175

```
1173 Объявляет — _Tp t = (_Tp)1/b;
1174 Обновляет a.re операцией *= с t
1174 Обновляет a.im операцией *= с t
1174 Возвращает a
```

<a id="sym-710817"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1182 · function

```
cv::Point_::Point_()
```

AST · строки 1182–1183

```
1183 Инициализирует — : x(0), y(0)
1183 Пустое тело функции.
```

<a id="sym-710818"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1186 · function

```
cv::Point_::Point_(_Tp _x,_Tp _y)
```

AST · строки 1186–1187

```
1187 Инициализирует — : x(_x), y(_y)
1187 Пустое тело функции.
```

<a id="sym-710819"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1191 · function

```
cv::Point_::Point_(const Point_ & pt)
```

AST · строки 1191–1192

```
1192 Инициализирует — : x(pt.x), y(pt.y)
1192 Пустое тело функции.
```

<a id="sym-710820"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1196 · function

```
cv::Point_::Point_(const Size_<_Tp> & sz)
```

AST · строки 1196–1197

```
1197 Инициализирует — : x(sz.width), y(sz.height)
1197 Пустое тело функции.
```

<a id="sym-710821"></a>

## cv::Point_::Point_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1200 · function

```
cv::Point_::Point_(const Vec<_Tp,2> & v)
```

AST · строки 1200–1201

```
1201 Инициализирует — : x(v[0]), y(v[1])
1201 Пустое тело функции.
```

<a id="sym-710822"></a>

## cv::Point_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1205 · function

```
Point_<_Tp> & cv::Point_::operator =(const Point_ & pt)
```

Границы Ctags · строки 1205–1209

```
1207 Записывает в x значение pt.x
1207 Записывает в y значение pt.y
1208 Возвращает *this
```

<a id="sym-710823"></a>

## cv::Point_::operator Point_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1213 · function

```
cv::Point_::operator Point_<_Tp2>() const
```

Границы Ctags · строки 1213–1216

```
1215 Возвращает Point_<_Tp2>(saturate_cast<_Tp2>(x), saturate_cast<_Tp2>(y))
```

<a id="sym-710824"></a>

## cv::Point_::operator Vec<_Tp,2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1219 · function

```
cv::Point_::operator Vec<_Tp,2>() const
```

Границы Ctags · строки 1219–1222

```
1221 Возвращает Vec<_Tp, 2>(x, y)
```

<a id="sym-710825"></a>

## cv::Point_::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1225 · function

```
_Tp cv::Point_::dot(const Point_ & pt) const
```

AST · строки 1225–1228

```
1227 Возвращает saturate_cast<_Tp>(x*pt.x + y*pt.y)
```

<a id="sym-710826"></a>

## cv::Point_::ddot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1231 · function

```
double cv::Point_::ddot(const Point_ & pt) const
```

AST · строки 1231–1234

```
1233 Возвращает (double)x*(double)(pt.x) + (double)y*(double)(pt.y)
```

<a id="sym-710827"></a>

## cv::Point_::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1237 · function

```
double cv::Point_::cross(const Point_ & pt) const
```

AST · строки 1237–1240

```
1239 Возвращает (double)x*pt.y - (double)y*pt.x
```

<a id="sym-710828"></a>

## cv::Point_::inside

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1243 · function

```
bool cv::Point_::inside(const Rect_<_Tp> & r) const
```

Возвращает результат r.contains с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1246

```
1245 Возвращает r.contains(*this)
```

<a id="sym-710829"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1250 · function

```
Point_<_Tp> & cv::operator +=(Point_<_Tp> & a,const Point_<_Tp> & b)
```

Границы Ctags · строки 1250–1255

```
1252 Обновляет a.x операцией += с b.x
1253 Обновляет a.y операцией += с b.y
1254 Возвращает a
```

<a id="sym-710830"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1258 · function

```
Point_<_Tp> & cv::operator -=(Point_<_Tp> & a,const Point_<_Tp> & b)
```

Границы Ctags · строки 1258–1263

```
1260 Обновляет a.x операцией -= с b.x
1261 Обновляет a.y операцией -= с b.y
1262 Возвращает a
```

<a id="sym-710831"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1266 · function

```
Point_<_Tp> & cv::operator *=(Point_<_Tp> & a,int b)
```

Границы Ctags · строки 1266–1271

```
1268 Записывает в a.x значение saturate_cast<_Tp>(a.x * b)
1269 Записывает в a.y значение saturate_cast<_Tp>(a.y * b)
1270 Возвращает a
```

<a id="sym-710832"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1274 · function

```
Point_<_Tp> & cv::operator *=(Point_<_Tp> & a,float b)
```

Границы Ctags · строки 1274–1279

```
1276 Записывает в a.x значение saturate_cast<_Tp>(a.x * b)
1277 Записывает в a.y значение saturate_cast<_Tp>(a.y * b)
1278 Возвращает a
```

<a id="sym-710833"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1282 · function

```
Point_<_Tp> & cv::operator *=(Point_<_Tp> & a,double b)
```

Границы Ctags · строки 1282–1287

```
1284 Записывает в a.x значение saturate_cast<_Tp>(a.x * b)
1285 Записывает в a.y значение saturate_cast<_Tp>(a.y * b)
1286 Возвращает a
```

<a id="sym-710834"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1290 · function

```
Point_<_Tp> & cv::operator /=(Point_<_Tp> & a,int b)
```

Границы Ctags · строки 1290–1295

```
1292 Записывает в a.x значение saturate_cast<_Tp>(a.x / b)
1293 Записывает в a.y значение saturate_cast<_Tp>(a.y / b)
1294 Возвращает a
```

<a id="sym-710835"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1298 · function

```
Point_<_Tp> & cv::operator /=(Point_<_Tp> & a,float b)
```

Границы Ctags · строки 1298–1303

```
1300 Записывает в a.x значение saturate_cast<_Tp>(a.x / b)
1301 Записывает в a.y значение saturate_cast<_Tp>(a.y / b)
1302 Возвращает a
```

<a id="sym-710836"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1306 · function

```
Point_<_Tp> & cv::operator /=(Point_<_Tp> & a,double b)
```

Границы Ctags · строки 1306–1311

```
1308 Записывает в a.x значение saturate_cast<_Tp>(a.x / b)
1309 Записывает в a.y значение saturate_cast<_Tp>(a.y / b)
1310 Возвращает a
```

<a id="sym-710837"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1314 · function

```
double cv::norm(const Point_<_Tp> & pt)
```

AST · строки 1314–1317

```
1316 Возвращает std::sqrt((double)pt.x*pt.x + (double)pt.y*pt.y)
```

<a id="sym-710838"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1320 · function

```
bool cv::operator ==(const Point_<_Tp> & a,const Point_<_Tp> & b)
```

AST · строки 1320–1323

```
1322 Возвращает a.x == b.x && a.y == b.y
```

<a id="sym-710839"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1326 · function

```
bool cv::operator !=(const Point_<_Tp> & a,const Point_<_Tp> & b)
```

AST · строки 1326–1329

```
1328 Возвращает a.x != b.x || a.y != b.y
```

<a id="sym-710840"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1332 · function

```
Point_<_Tp> cv::operator +(const Point_<_Tp> & a,const Point_<_Tp> & b)
```

AST · строки 1332–1335

```
1334 Возвращает Point_<_Tp>( saturate_cast<_Tp>(a.x + b.x), saturate_cast<_Tp>(a.y + b.y) )
```

<a id="sym-710841"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1338 · function

```
Point_<_Tp> cv::operator -(const Point_<_Tp> & a,const Point_<_Tp> & b)
```

AST · строки 1338–1341

```
1340 Возвращает Point_<_Tp>( saturate_cast<_Tp>(a.x - b.x), saturate_cast<_Tp>(a.y - b.y) )
```

<a id="sym-710842"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1344 · function

```
Point_<_Tp> cv::operator -(const Point_<_Tp> & a)
```

AST · строки 1344–1347

```
1346 Возвращает Point_<_Tp>( saturate_cast<_Tp>(-a.x), saturate_cast<_Tp>(-a.y) )
```

<a id="sym-710843"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1350 · function

```
Point_<_Tp> cv::operator *(const Point_<_Tp> & a,int b)
```

AST · строки 1350–1353

```
1352 Возвращает Point_<_Tp>( saturate_cast<_Tp>(a.x*b), saturate_cast<_Tp>(a.y*b) )
```

<a id="sym-710844"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1356 · function

```
Point_<_Tp> cv::operator *(int a,const Point_<_Tp> & b)
```

AST · строки 1356–1359

```
1358 Возвращает Point_<_Tp>( saturate_cast<_Tp>(b.x*a), saturate_cast<_Tp>(b.y*a) )
```

<a id="sym-710845"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1362 · function

```
Point_<_Tp> cv::operator *(const Point_<_Tp> & a,float b)
```

AST · строки 1362–1365

```
1364 Возвращает Point_<_Tp>( saturate_cast<_Tp>(a.x*b), saturate_cast<_Tp>(a.y*b) )
```

<a id="sym-710846"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1368 · function

```
Point_<_Tp> cv::operator *(float a,const Point_<_Tp> & b)
```

AST · строки 1368–1371

```
1370 Возвращает Point_<_Tp>( saturate_cast<_Tp>(b.x*a), saturate_cast<_Tp>(b.y*a) )
```

<a id="sym-710847"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1374 · function

```
Point_<_Tp> cv::operator *(const Point_<_Tp> & a,double b)
```

AST · строки 1374–1377

```
1376 Возвращает Point_<_Tp>( saturate_cast<_Tp>(a.x*b), saturate_cast<_Tp>(a.y*b) )
```

<a id="sym-710848"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1380 · function

```
Point_<_Tp> cv::operator *(double a,const Point_<_Tp> & b)
```

AST · строки 1380–1383

```
1382 Возвращает Point_<_Tp>( saturate_cast<_Tp>(b.x*a), saturate_cast<_Tp>(b.y*a) )
```

<a id="sym-710849"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1386 · function

```
Point_<_Tp> cv::operator *(const Matx<_Tp,2,2> & a,const Point_<_Tp> & b)
```

AST · строки 1386–1390

```
1388 Объявляет — Matx<_Tp, 2, 1> tmp = a * Vec<_Tp,2>(b.x, b.y);
1389 Возвращает Point_<_Tp>(tmp.val[0], tmp.val[1])
```

<a id="sym-710850"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1393 · function

```
Point3_<_Tp> cv::operator *(const Matx<_Tp,3,3> & a,const Point_<_Tp> & b)
```

AST · строки 1393–1397

```
1395 Объявляет — Matx<_Tp, 3, 1> tmp = a * Vec<_Tp,3>(b.x, b.y, 1);
1396 Возвращает Point3_<_Tp>(tmp.val[0], tmp.val[1], tmp.val[2])
```

<a id="sym-710851"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1400 · function

```
Point_<_Tp> cv::operator /(const Point_<_Tp> & a,int b)
```

AST · строки 1400–1405

```
1402 Объявляет — Point_<_Tp> tmp(a);
1403 Обновляет tmp операцией /= с b
1404 Возвращает tmp
```

<a id="sym-710852"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1408 · function

```
Point_<_Tp> cv::operator /(const Point_<_Tp> & a,float b)
```

AST · строки 1408–1413

```
1410 Объявляет — Point_<_Tp> tmp(a);
1411 Обновляет tmp операцией /= с b
1412 Возвращает tmp
```

<a id="sym-710853"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1416 · function

```
Point_<_Tp> cv::operator /(const Point_<_Tp> & a,double b)
```

AST · строки 1416–1421

```
1418 Объявляет — Point_<_Tp> tmp(a);
1419 Обновляет tmp операцией /= с b
1420 Возвращает tmp
```

<a id="sym-710854"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1424 · prototype

```
_AccTp cv::normL2Sqr(const Point_<int> & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710855"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1425 · prototype

```
_AccTp cv::normL2Sqr(const Point_<int64> & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710856"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1426 · prototype

```
_AccTp cv::normL2Sqr(const Point_<float> & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710857"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1427 · prototype

```
_AccTp cv::normL2Sqr(const Point_<double> & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-710858"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1429 · function

```
int cv::normL2Sqr(const Point_<int> & pt)
```

Возвращает результат pt.dot с аргументами pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1429–1429

```
1429 Возвращает pt.dot(pt)
```

<a id="sym-710859"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1430 · function

```
int64 cv::normL2Sqr(const Point_<int64> & pt)
```

Возвращает результат pt.dot с аргументами pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1430–1430

```
1430 Возвращает pt.dot(pt)
```

<a id="sym-710860"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1431 · function

```
float cv::normL2Sqr(const Point_<float> & pt)
```

Возвращает результат pt.dot с аргументами pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1431

```
1431 Возвращает pt.dot(pt)
```

<a id="sym-710861"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1432 · function

```
double cv::normL2Sqr(const Point_<int> & pt)
```

Возвращает результат pt.dot с аргументами pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1432–1432

```
1432 Возвращает pt.dot(pt)
```

<a id="sym-710862"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1434 · function

```
double cv::normL2Sqr(const Point_<float> & pt)
```

Возвращает результат pt.ddot с аргументами pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1434–1434

```
1434 Возвращает pt.ddot(pt)
```

<a id="sym-710863"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1435 · function

```
double cv::normL2Sqr(const Point_<double> & pt)
```

Возвращает результат pt.ddot с аргументами pt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1435–1435

```
1435 Возвращает pt.ddot(pt)
```

<a id="sym-710864"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1442 · function

```
cv::Point3_::Point3_()
```

AST · строки 1442–1443

```
1443 Инициализирует — : x(0), y(0), z(0)
1443 Пустое тело функции.
```

<a id="sym-710865"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1446 · function

```
cv::Point3_::Point3_(_Tp _x,_Tp _y,_Tp _z)
```

AST · строки 1446–1447

```
1447 Инициализирует — : x(_x), y(_y), z(_z)
1447 Пустое тело функции.
```

<a id="sym-710866"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1450 · function

```
cv::Point3_::Point3_(const Point_<_Tp> & pt)
```

AST · строки 1450–1451

```
1451 Инициализирует — : x(pt.x), y(pt.y), z(_Tp())
1451 Пустое тело функции.
```

<a id="sym-710867"></a>

## cv::Point3_::Point3_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1454 · function

```
cv::Point3_::Point3_(const Vec<_Tp,3> & v)
```

AST · строки 1454–1455

```
1455 Инициализирует — : x(v[0]), y(v[1]), z(v[2])
1455 Пустое тело функции.
```

<a id="sym-710868"></a>

## cv::Point3_::operator Point3_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1458 · function

```
cv::Point3_::operator Point3_<_Tp2>() const
```

Границы Ctags · строки 1458–1461

```
1460 Возвращает Point3_<_Tp2>(saturate_cast<_Tp2>(x), saturate_cast<_Tp2>(y), saturate_cast<_Tp2>(z))
```

<a id="sym-710869"></a>

## cv::Point3_::operator Vec<_Tp,3>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1464 · function

```
cv::Point3_::operator Vec<_Tp,3>() const
```

Границы Ctags · строки 1464–1467

```
1466 Возвращает Vec<_Tp, 3>(x, y, z)
```

<a id="sym-710870"></a>

## cv::Point3_::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1470 · function

```
_Tp cv::Point3_::dot(const Point3_ & pt) const
```

AST · строки 1470–1473

```
1472 Возвращает saturate_cast<_Tp>(x*pt.x + y*pt.y + z*pt.z)
```

<a id="sym-710871"></a>

## cv::Point3_::ddot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1476 · function

```
double cv::Point3_::ddot(const Point3_ & pt) const
```

AST · строки 1476–1479

```
1478 Возвращает (double)x*pt.x + (double)y*pt.y + (double)z*pt.z
```

<a id="sym-710872"></a>

## cv::Point3_::cross

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1482 · function

```
Point3_<_Tp> cv::Point3_::cross(const Point3_<_Tp> & pt) const
```

AST · строки 1482–1485

```
1484 Возвращает Point3_<_Tp>(y*pt.z - z*pt.y, z*pt.x - x*pt.z, x*pt.y - y*pt.x)
```

<a id="sym-710873"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1489 · function

```
Point3_<_Tp> & cv::operator +=(Point3_<_Tp> & a,const Point3_<_Tp> & b)
```

Границы Ctags · строки 1489–1495

```
1491 Обновляет a.x операцией += с b.x
1492 Обновляет a.y операцией += с b.y
1493 Обновляет a.z операцией += с b.z
1494 Возвращает a
```

<a id="sym-710874"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1498 · function

```
Point3_<_Tp> & cv::operator -=(Point3_<_Tp> & a,const Point3_<_Tp> & b)
```

Границы Ctags · строки 1498–1504

```
1500 Обновляет a.x операцией -= с b.x
1501 Обновляет a.y операцией -= с b.y
1502 Обновляет a.z операцией -= с b.z
1503 Возвращает a
```

<a id="sym-710875"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1507 · function

```
Point3_<_Tp> & cv::operator *=(Point3_<_Tp> & a,int b)
```

Границы Ctags · строки 1507–1513

```
1509 Записывает в a.x значение saturate_cast<_Tp>(a.x * b)
1510 Записывает в a.y значение saturate_cast<_Tp>(a.y * b)
1511 Записывает в a.z значение saturate_cast<_Tp>(a.z * b)
1512 Возвращает a
```

<a id="sym-710876"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1516 · function

```
Point3_<_Tp> & cv::operator *=(Point3_<_Tp> & a,float b)
```

Границы Ctags · строки 1516–1522

```
1518 Записывает в a.x значение saturate_cast<_Tp>(a.x * b)
1519 Записывает в a.y значение saturate_cast<_Tp>(a.y * b)
1520 Записывает в a.z значение saturate_cast<_Tp>(a.z * b)
1521 Возвращает a
```

<a id="sym-710877"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1525 · function

```
Point3_<_Tp> & cv::operator *=(Point3_<_Tp> & a,double b)
```

Границы Ctags · строки 1525–1531

```
1527 Записывает в a.x значение saturate_cast<_Tp>(a.x * b)
1528 Записывает в a.y значение saturate_cast<_Tp>(a.y * b)
1529 Записывает в a.z значение saturate_cast<_Tp>(a.z * b)
1530 Возвращает a
```

<a id="sym-710878"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1534 · function

```
Point3_<_Tp> & cv::operator /=(Point3_<_Tp> & a,int b)
```

Границы Ctags · строки 1534–1540

```
1536 Записывает в a.x значение saturate_cast<_Tp>(a.x / b)
1537 Записывает в a.y значение saturate_cast<_Tp>(a.y / b)
1538 Записывает в a.z значение saturate_cast<_Tp>(a.z / b)
1539 Возвращает a
```

<a id="sym-710879"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1543 · function

```
Point3_<_Tp> & cv::operator /=(Point3_<_Tp> & a,float b)
```

Границы Ctags · строки 1543–1549

```
1545 Записывает в a.x значение saturate_cast<_Tp>(a.x / b)
1546 Записывает в a.y значение saturate_cast<_Tp>(a.y / b)
1547 Записывает в a.z значение saturate_cast<_Tp>(a.z / b)
1548 Возвращает a
```

<a id="sym-710880"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1552 · function

```
Point3_<_Tp> & cv::operator /=(Point3_<_Tp> & a,double b)
```

Границы Ctags · строки 1552–1558

```
1554 Записывает в a.x значение saturate_cast<_Tp>(a.x / b)
1555 Записывает в a.y значение saturate_cast<_Tp>(a.y / b)
1556 Записывает в a.z значение saturate_cast<_Tp>(a.z / b)
1557 Возвращает a
```

<a id="sym-710881"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1561 · function

```
double cv::norm(const Point3_<_Tp> & pt)
```

AST · строки 1561–1564

```
1563 Возвращает std::sqrt((double)pt.x*pt.x + (double)pt.y*pt.y + (double)pt.z*pt.z)
```

<a id="sym-710882"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1567 · function

```
bool cv::operator ==(const Point3_<_Tp> & a,const Point3_<_Tp> & b)
```

AST · строки 1567–1570

```
1569 Возвращает a.x == b.x && a.y == b.y && a.z == b.z
```

<a id="sym-710883"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1573 · function

```
bool cv::operator !=(const Point3_<_Tp> & a,const Point3_<_Tp> & b)
```

AST · строки 1573–1576

```
1575 Возвращает a.x != b.x || a.y != b.y || a.z != b.z
```

<a id="sym-710884"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1579 · function

```
Point3_<_Tp> cv::operator +(const Point3_<_Tp> & a,const Point3_<_Tp> & b)
```

AST · строки 1579–1582

```
1581 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(a.x + b.x), saturate_cast<_Tp>(a.y + b.y), saturate_cast<_Tp>(a.z + b.z))
```

<a id="sym-710885"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1585 · function

```
Point3_<_Tp> cv::operator -(const Point3_<_Tp> & a,const Point3_<_Tp> & b)
```

AST · строки 1585–1588

```
1587 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(a.x - b.x), saturate_cast<_Tp>(a.y - b.y), saturate_cast<_Tp>(a.z - b.z))
```

<a id="sym-710886"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1591 · function

```
Point3_<_Tp> cv::operator -(const Point3_<_Tp> & a)
```

AST · строки 1591–1594

```
1593 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(-a.x), saturate_cast<_Tp>(-a.y), saturate_cast<_Tp>(-a.z) )
```

<a id="sym-710887"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1597 · function

```
Point3_<_Tp> cv::operator *(const Point3_<_Tp> & a,int b)
```

AST · строки 1597–1600

```
1599 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(a.x*b), saturate_cast<_Tp>(a.y*b), saturate_cast<_Tp>(a.z*b) )
```

<a id="sym-710888"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1603 · function

```
Point3_<_Tp> cv::operator *(int a,const Point3_<_Tp> & b)
```

AST · строки 1603–1606

```
1605 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(b.x * a), saturate_cast<_Tp>(b.y * a), saturate_cast<_Tp>(b.z * a) )
```

<a id="sym-710889"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1609 · function

```
Point3_<_Tp> cv::operator *(const Point3_<_Tp> & a,float b)
```

AST · строки 1609–1612

```
1611 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(a.x * b), saturate_cast<_Tp>(a.y * b), saturate_cast<_Tp>(a.z * b) )
```

<a id="sym-710890"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1615 · function

```
Point3_<_Tp> cv::operator *(float a,const Point3_<_Tp> & b)
```

AST · строки 1615–1618

```
1617 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(b.x * a), saturate_cast<_Tp>(b.y * a), saturate_cast<_Tp>(b.z * a) )
```

<a id="sym-710891"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1621 · function

```
Point3_<_Tp> cv::operator *(const Point3_<_Tp> & a,double b)
```

AST · строки 1621–1624

```
1623 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(a.x * b), saturate_cast<_Tp>(a.y * b), saturate_cast<_Tp>(a.z * b) )
```

<a id="sym-710892"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1627 · function

```
Point3_<_Tp> cv::operator *(double a,const Point3_<_Tp> & b)
```

AST · строки 1627–1630

```
1629 Возвращает Point3_<_Tp>( saturate_cast<_Tp>(b.x * a), saturate_cast<_Tp>(b.y * a), saturate_cast<_Tp>(b.z * a) )
```

<a id="sym-710893"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1633 · function

```
Point3_<_Tp> cv::operator *(const Matx<_Tp,3,3> & a,const Point3_<_Tp> & b)
```

AST · строки 1633–1637

```
1635 Объявляет — Matx<_Tp, 3, 1> tmp = a * Vec<_Tp,3>(b.x, b.y, b.z);
1636 Возвращает Point3_<_Tp>(tmp.val[0], tmp.val[1], tmp.val[2])
```

<a id="sym-710894"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1640 · function

```
Matx<_Tp,4,1> cv::operator *(const Matx<_Tp,4,4> & a,const Point3_<_Tp> & b)
```

AST · строки 1640–1643

```
1642 Возвращает a * Matx<_Tp, 4, 1>(b.x, b.y, b.z, 1)
```

<a id="sym-710895"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1646 · function

```
Point3_<_Tp> cv::operator /(const Point3_<_Tp> & a,int b)
```

AST · строки 1646–1651

```
1648 Объявляет — Point3_<_Tp> tmp(a);
1649 Обновляет tmp операцией /= с b
1650 Возвращает tmp
```

<a id="sym-710896"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1654 · function

```
Point3_<_Tp> cv::operator /(const Point3_<_Tp> & a,float b)
```

AST · строки 1654–1659

```
1656 Объявляет — Point3_<_Tp> tmp(a);
1657 Обновляет tmp операцией /= с b
1658 Возвращает tmp
```

<a id="sym-710897"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1662 · function

```
Point3_<_Tp> cv::operator /(const Point3_<_Tp> & a,double b)
```

AST · строки 1662–1667

```
1664 Объявляет — Point3_<_Tp> tmp(a);
1665 Обновляет tmp операцией /= с b
1666 Возвращает tmp
```

<a id="sym-710898"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1674 · function

```
cv::Size_::Size_()
```

AST · строки 1674–1675

```
1675 Инициализирует — : width(0), height(0)
1675 Пустое тело функции.
```

<a id="sym-710899"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1678 · function

```
cv::Size_::Size_(_Tp _width,_Tp _height)
```

AST · строки 1678–1679

```
1679 Инициализирует — : width(_width), height(_height)
1679 Пустое тело функции.
```

<a id="sym-710900"></a>

## cv::Size_::Size_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1682 · function

```
cv::Size_::Size_(const Point_<_Tp> & pt)
```

AST · строки 1682–1683

```
1683 Инициализирует — : width(pt.x), height(pt.y)
1683 Пустое тело функции.
```

<a id="sym-710901"></a>

## cv::Size_::operator Size_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1686 · function

```
cv::Size_::operator Size_<_Tp2>() const
```

Границы Ctags · строки 1686–1689

```
1688 Возвращает Size_<_Tp2>(saturate_cast<_Tp2>(width), saturate_cast<_Tp2>(height))
```

<a id="sym-710902"></a>

## cv::Size_::area

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1692 · function

```
_Tp cv::Size_::area() const
```

AST · строки 1692–1698

```
1694 Объявляет — const _Tp result = width * height;
1695 Вызывает CV_DbgAssert(!std::numeric_limits<_Tp>::is_integer || width == 0 || result / width == height)
1697 Возвращает result
```

<a id="sym-710903"></a>

## cv::Size_::aspectRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1701 · function

```
double cv::Size_::aspectRatio() const
```

AST · строки 1701–1704

```
1703 Возвращает width / static_cast<double>(height)
```

<a id="sym-710904"></a>

## cv::Size_::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1707 · function

```
bool cv::Size_::empty() const
```

AST · строки 1707–1710

```
1709 Возвращает width <= 0 || height <= 0
```

<a id="sym-710905"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1714 · function

```
Size_<_Tp> & cv::operator *=(Size_<_Tp> & a,_Tp b)
```

Границы Ctags · строки 1714–1719

```
1716 Обновляет a.width операцией *= с b
1717 Обновляет a.height операцией *= с b
1718 Возвращает a
```

<a id="sym-710906"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1722 · function

```
Size_<_Tp> cv::operator *(const Size_<_Tp> & a,_Tp b)
```

AST · строки 1722–1727

```
1724 Объявляет — Size_<_Tp> tmp(a);
1725 Обновляет tmp операцией *= с b
1726 Возвращает tmp
```

<a id="sym-710907"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1730 · function

```
Size_<_Tp> & cv::operator /=(Size_<_Tp> & a,_Tp b)
```

Границы Ctags · строки 1730–1735

```
1732 Обновляет a.width операцией /= с b
1733 Обновляет a.height операцией /= с b
1734 Возвращает a
```

<a id="sym-710908"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1738 · function

```
Size_<_Tp> cv::operator /(const Size_<_Tp> & a,_Tp b)
```

AST · строки 1738–1743

```
1740 Объявляет — Size_<_Tp> tmp(a);
1741 Обновляет tmp операцией /= с b
1742 Возвращает tmp
```

<a id="sym-710909"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1746 · function

```
Size_<_Tp> & cv::operator +=(Size_<_Tp> & a,const Size_<_Tp> & b)
```

Границы Ctags · строки 1746–1751

```
1748 Обновляет a.width операцией += с b.width
1749 Обновляет a.height операцией += с b.height
1750 Возвращает a
```

<a id="sym-710910"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1754 · function

```
Size_<_Tp> cv::operator +(const Size_<_Tp> & a,const Size_<_Tp> & b)
```

AST · строки 1754–1759

```
1756 Объявляет — Size_<_Tp> tmp(a);
1757 Обновляет tmp операцией += с b
1758 Возвращает tmp
```

<a id="sym-710911"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1762 · function

```
Size_<_Tp> & cv::operator -=(Size_<_Tp> & a,const Size_<_Tp> & b)
```

Границы Ctags · строки 1762–1767

```
1764 Обновляет a.width операцией -= с b.width
1765 Обновляет a.height операцией -= с b.height
1766 Возвращает a
```

<a id="sym-710912"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1770 · function

```
Size_<_Tp> cv::operator -(const Size_<_Tp> & a,const Size_<_Tp> & b)
```

AST · строки 1770–1775

```
1772 Объявляет — Size_<_Tp> tmp(a);
1773 Обновляет tmp операцией -= с b
1774 Возвращает tmp
```

<a id="sym-710913"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1778 · function

```
bool cv::operator ==(const Size_<_Tp> & a,const Size_<_Tp> & b)
```

AST · строки 1778–1781

```
1780 Возвращает a.width == b.width && a.height == b.height
```

<a id="sym-710914"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1784 · function

```
bool cv::operator !=(const Size_<_Tp> & a,const Size_<_Tp> & b)
```

AST · строки 1784–1787

```
1786 Возвращает !(a == b)
```

<a id="sym-710915"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1794 · function

```
cv::Rect_::Rect_()
```

AST · строки 1794–1795

```
1795 Инициализирует — : x(0), y(0), width(0), height(0)
1795 Пустое тело функции.
```

<a id="sym-710916"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1798 · function

```
cv::Rect_::Rect_(_Tp _x,_Tp _y,_Tp _width,_Tp _height)
```

AST · строки 1798–1799

```
1799 Инициализирует — : x(_x), y(_y), width(_width), height(_height)
1799 Пустое тело функции.
```

<a id="sym-710917"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1802 · function

```
cv::Rect_::Rect_(const Point_<_Tp> & org,const Size_<_Tp> & sz)
```

AST · строки 1802–1803

```
1803 Инициализирует — : x(org.x), y(org.y), width(sz.width), height(sz.height)
1803 Пустое тело функции.
```

<a id="sym-710918"></a>

## cv::Rect_::Rect_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1806 · function

```
cv::Rect_::Rect_(const Point_<_Tp> & pt1,const Point_<_Tp> & pt2)
```

AST · строки 1806–1812

```
1808 Записывает в x значение std::min(pt1.x, pt2.x)
1809 Записывает в y значение std::min(pt1.y, pt2.y)
1810 Записывает в width значение std::max(pt1.x, pt2.x) - x
1811 Записывает в height значение std::max(pt1.y, pt2.y) - y
```

<a id="sym-710919"></a>

## cv::Rect_::tl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1815 · function

```
Point_<_Tp> cv::Rect_::tl() const
```

AST · строки 1815–1818

```
1817 Возвращает Point_<_Tp>(x,y)
```

<a id="sym-710920"></a>

## cv::Rect_::br

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1821 · function

```
Point_<_Tp> cv::Rect_::br() const
```

AST · строки 1821–1824

```
1823 Возвращает Point_<_Tp>(x + width, y + height)
```

<a id="sym-710921"></a>

## cv::Rect_::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1827 · function

```
Size_<_Tp> cv::Rect_::size() const
```

AST · строки 1827–1830

```
1829 Возвращает Size_<_Tp>(width, height)
```

<a id="sym-710922"></a>

## cv::Rect_::area

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1833 · function

```
_Tp cv::Rect_::area() const
```

AST · строки 1833–1839

```
1835 Объявляет — const _Tp result = width * height;
1836 Вызывает CV_DbgAssert(!std::numeric_limits<_Tp>::is_integer || width == 0 || result / width == height)
1838 Возвращает result
```

<a id="sym-710923"></a>

## cv::Rect_::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1842 · function

```
bool cv::Rect_::empty() const
```

AST · строки 1842–1845

```
1844 Возвращает width <= 0 || height <= 0
```

<a id="sym-710924"></a>

## cv::Rect_::operator Rect_<_Tp2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1848 · function

```
cv::Rect_::operator Rect_<_Tp2>() const
```

Границы Ctags · строки 1848–1851

```
1850 Возвращает Rect_<_Tp2>(saturate_cast<_Tp2>(x), saturate_cast<_Tp2>(y), saturate_cast<_Tp2>(width), saturate_cast<_Tp2>(height))
```

<a id="sym-710925"></a>

## cv::Rect_::contains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1854 · function

```
bool cv::Rect_::contains(const Point_<_Tp> & pt) const
```

AST · строки 1854–1857

```
1856 Возвращает x <= pt.x && pt.x < x + width && y <= pt.y && pt.y < y + height
```

<a id="sym-710926"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1861 · function

```
Rect_<_Tp> & cv::operator +=(Rect_<_Tp> & a,const Point_<_Tp> & b)
```

Границы Ctags · строки 1861–1866

```
1863 Обновляет a.x операцией += с b.x
1864 Обновляет a.y операцией += с b.y
1865 Возвращает a
```

<a id="sym-710927"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1869 · function

```
Rect_<_Tp> & cv::operator -=(Rect_<_Tp> & a,const Point_<_Tp> & b)
```

Границы Ctags · строки 1869–1874

```
1871 Обновляет a.x операцией -= с b.x
1872 Обновляет a.y операцией -= с b.y
1873 Возвращает a
```

<a id="sym-710928"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1877 · function

```
Rect_<_Tp> & cv::operator +=(Rect_<_Tp> & a,const Size_<_Tp> & b)
```

Границы Ctags · строки 1877–1882

```
1879 Обновляет a.width операцией += с b.width
1880 Обновляет a.height операцией += с b.height
1881 Возвращает a
```

<a id="sym-710929"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1885 · function

```
Rect_<_Tp> & cv::operator -=(Rect_<_Tp> & a,const Size_<_Tp> & b)
```

Границы Ctags · строки 1885–1893

```
1887 Объявляет — const _Tp width = a.width - b.width;
1888 Объявляет — const _Tp height = a.height - b.height;
1889 Вызывает CV_DbgAssert(width >= 0 && height >= 0)
1890 Записывает в a.width значение width
1891 Записывает в a.height значение height
1892 Возвращает a
```

<a id="sym-710930"></a>

## cv::operator &=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1896 · function

```
Rect_<_Tp> & cv::operator &=(Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

Границы Ctags · строки 1896–1927

```
1898 Если (a.empty() || b.empty())
1899   Записывает в a значение Rect()
1900   Возвращает a
1902 Объявляет — const Rect_<_Tp>& Rx_min = (a.x < b.x) ? a : b;
1903 Объявляет — const Rect_<_Tp>& Rx_max = (a.x < b.x) ? b : a;
1904 Объявляет — const Rect_<_Tp>& Ry_min = (a.y < b.y) ? a : b;
1905 Объявляет — const Rect_<_Tp>& Ry_max = (a.y < b.y) ? b : a;
1911 Если ((Rx_min.x < 0 && Rx_min.x + Rx_min.width < Rx_max.x) || (Ry_min.y < 0 && Ry_min.y + Ry_min.height < Ry_max.y))
1913   Записывает в a значение Rect()
1914   Возвращает a
1920 Записывает в a.width значение std::min(Rx_min.width - (Rx_max.x - Rx_min.x), Rx_max.width)
1921 Записывает в a.height значение std::min(Ry_min.height - (Ry_max.y - Ry_min.y), Ry_max.height)
1922 Записывает в a.x значение Rx_max.x
1923 Записывает в a.y значение Ry_max.y
1924 Если (a.empty())
1925   Записывает в a значение Rect()
1926 Возвращает a
```

<a id="sym-710931"></a>

## cv::operator |=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1930 · function

```
Rect_<_Tp> & cv::operator |=(Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

Границы Ctags · строки 1930–1944

```
1932 Если (a.empty())
1933   Записывает в a значение b
1935 Иначе
1935   Если (!b.empty())
1936     Объявляет — _Tp x1 = std::min(a.x, b.x);
1937     Объявляет — _Tp y1 = std::min(a.y, b.y);
1938     Записывает в a.width значение std::max(a.x + a.width, b.x + b.width) - x1
1939     Записывает в a.height значение std::max(a.y + a.height, b.y + b.height) - y1
1940     Записывает в a.x значение x1
1941     Записывает в a.y значение y1
1943 Возвращает a
```

<a id="sym-710932"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1947 · function

```
bool cv::operator ==(const Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

AST · строки 1947–1950

```
1949 Возвращает a.x == b.x && a.y == b.y && a.width == b.width && a.height == b.height
```

<a id="sym-710933"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1953 · function

```
bool cv::operator !=(const Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

AST · строки 1953–1956

```
1955 Возвращает a.x != b.x || a.y != b.y || a.width != b.width || a.height != b.height
```

<a id="sym-710934"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1959 · function

```
Rect_<_Tp> cv::operator +(const Rect_<_Tp> & a,const Point_<_Tp> & b)
```

AST · строки 1959–1962

```
1961 Возвращает Rect_<_Tp>( a.x + b.x, a.y + b.y, a.width, a.height )
```

<a id="sym-710935"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1965 · function

```
Rect_<_Tp> cv::operator -(const Rect_<_Tp> & a,const Point_<_Tp> & b)
```

AST · строки 1965–1968

```
1967 Возвращает Rect_<_Tp>( a.x - b.x, a.y - b.y, a.width, a.height )
```

<a id="sym-710936"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1971 · function

```
Rect_<_Tp> cv::operator +(const Rect_<_Tp> & a,const Size_<_Tp> & b)
```

AST · строки 1971–1974

```
1973 Возвращает Rect_<_Tp>( a.x, a.y, a.width + b.width, a.height + b.height )
```

<a id="sym-710937"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1977 · function

```
Rect_<_Tp> cv::operator -(const Rect_<_Tp> & a,const Size_<_Tp> & b)
```

AST · строки 1977–1983

```
1979 Объявляет — const _Tp width = a.width - b.width;
1980 Объявляет — const _Tp height = a.height - b.height;
1981 Вызывает CV_DbgAssert(width >= 0 && height >= 0)
1982 Возвращает Rect_<_Tp>( a.x, a.y, width, height )
```

<a id="sym-710938"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1986 · function

```
Rect_<_Tp> cv::operator &(const Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

AST · строки 1986–1990

```
1988 Объявляет — Rect_<_Tp> c = a;
1989 Возвращает c &= b
```

<a id="sym-710939"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 1993 · function

```
Rect_<_Tp> cv::operator |(const Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

AST · строки 1993–1997

```
1995 Объявляет — Rect_<_Tp> c = a;
1996 Возвращает c |= b
```

<a id="sym-710940"></a>

## cv::jaccardDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2006 · function

```
double cv::jaccardDistance(const Rect_<_Tp> & a,const Rect_<_Tp> & b)
```

AST · строки 2006–2018

```
2007 Объявляет — _Tp Aa = a.area();
2008 Объявляет — _Tp Ab = b.area();
2010 Если ((Aa + Ab) <= std::numeric_limits<_Tp>::epsilon())
2012   Возвращает 0.0
2015 Объявляет — double Aab = (a & b).area();
2017 Возвращает 1.0 - Aab / (Aa + Ab - Aab)
```

<a id="sym-710941"></a>

## cv::RotatedRect::RotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2023 · function

```
cv::RotatedRect::RotatedRect()
```

AST · строки 2023–2024

```
2024 Инициализирует — : center(), size(), angle(0)
2024 Пустое тело функции.
```

<a id="sym-710942"></a>

## cv::RotatedRect::RotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2027 · function

```
cv::RotatedRect::RotatedRect(const Point2f & _center,const Size2f & _size,float _angle)
```

AST · строки 2027–2028

```
2028 Инициализирует — : center(_center), size(_size), angle(_angle)
2028 Пустое тело функции.
```

<a id="sym-710943"></a>

## cv::Range::Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2033 · function

```
cv::Range::Range()
```

AST · строки 2033–2034

```
2034 Инициализирует — : start(0), end(0)
2034 Пустое тело функции.
```

<a id="sym-710944"></a>

## cv::Range::Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2037 · function

```
cv::Range::Range(int _start,int _end)
```

AST · строки 2037–2038

```
2038 Инициализирует — : start(_start), end(_end)
2038 Пустое тело функции.
```

<a id="sym-710945"></a>

## cv::Range::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2041 · function

```
int cv::Range::size() const
```

AST · строки 2041–2044

```
2043 Возвращает end - start
```

<a id="sym-710946"></a>

## cv::Range::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2047 · function

```
bool cv::Range::empty() const
```

Результат определяет оператор == для левого операнда start и правого операнда end.

AST · строки 2047–2050

```
2049 Возвращает start == end
```

<a id="sym-710947"></a>

## cv::Range::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2053 · function

```
Range cv::Range::all()
```

Возвращает результат Range с аргументами INT_MIN, INT_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2053–2056

```
2055 Возвращает Range(INT_MIN, INT_MAX)
```

<a id="sym-710948"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2060 · function

```
bool cv::operator ==(const Range & r1,const Range & r2)
```

AST · строки 2060–2063

```
2062 Возвращает r1.start == r2.start && r1.end == r2.end
```

<a id="sym-710949"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2066 · function

```
bool cv::operator !=(const Range & r1,const Range & r2)
```

AST · строки 2066–2069

```
2068 Возвращает !(r1 == r2)
```

<a id="sym-710950"></a>

## cv::operator !

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2072 · function

```
bool cv::operator !(const Range & r)
```

Результат определяет оператор == для левого операнда r.start и правого операнда r.end.

AST · строки 2072–2075

```
2074 Возвращает r.start == r.end
```

<a id="sym-710951"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2078 · function

```
Range cv::operator &(const Range & r1,const Range & r2)
```

AST · строки 2078–2083

```
2080 Объявляет — Range r(std::max(r1.start, r2.start), std::min(r1.end, r2.end));
2081 Записывает в r.end значение std::max(r.end, r.start)
2082 Возвращает r
```

<a id="sym-710952"></a>

## cv::operator &=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2086 · function

```
Range & cv::operator &=(Range & r1,const Range & r2)
```

Границы Ctags · строки 2086–2090

```
2088 Записывает в r1 значение r1 & r2
2089 Возвращает r1
```

<a id="sym-710953"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2093 · function

```
Range cv::operator +(const Range & r1,int delta)
```

Возвращает результат Range с аргументами r1.start + delta, r1.end + delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2093–2096

```
2095 Возвращает Range(r1.start + delta, r1.end + delta)
```

<a id="sym-710954"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2099 · function

```
Range cv::operator +(int delta,const Range & r1)
```

Возвращает результат Range с аргументами r1.start + delta, r1.end + delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2099–2102

```
2101 Возвращает Range(r1.start + delta, r1.end + delta)
```

<a id="sym-710955"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2105 · function

```
Range cv::operator -(const Range & r1,int delta)
```

AST · строки 2105–2108

```
2107 Возвращает r1 + (-delta)
```

<a id="sym-710956"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2115 · function

```
cv::Scalar_::Scalar_()
```

AST · строки 2115–2118

```
2117 Записывает в this->val[0] значение this->val[1] = this->val[2] = this->val[3] = 0
```

<a id="sym-710957"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2121 · function

```
cv::Scalar_::Scalar_(_Tp v0,_Tp v1,_Tp v2,_Tp v3)
```

AST · строки 2121–2127

```
2123 Записывает в this->val[0] значение v0
2124 Записывает в this->val[1] значение v1
2125 Записывает в this->val[2] значение v2
2126 Записывает в this->val[3] значение v3
```

<a id="sym-710958"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2130 · function

```
cv::Scalar_::Scalar_(const Scalar_<_Tp> & s)
```

AST · строки 2130–2131

```
2130 Инициализирует — : Vec<_Tp, 4>(s)
2130 Пустое тело функции.
```

<a id="sym-710959"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2134 · function

```
cv::Scalar_::Scalar_(Scalar_<_Tp> && s)
```

Границы Ctags · строки 2134–2139

```
2135 Записывает в this->val[0] значение std::move(s.val[0])
2136 Записывает в this->val[1] значение std::move(s.val[1])
2137 Записывает в this->val[2] значение std::move(s.val[2])
2138 Записывает в this->val[3] значение std::move(s.val[3])
```

<a id="sym-710960"></a>

## cv::Scalar_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2142 · function

```
Scalar_<_Tp> & cv::Scalar_::operator =(const Scalar_<_Tp> & s)
```

Границы Ctags · строки 2142–2148

```
2143 Записывает в this->val[0] значение s.val[0]
2144 Записывает в this->val[1] значение s.val[1]
2145 Записывает в this->val[2] значение s.val[2]
2146 Записывает в this->val[3] значение s.val[3]
2147 Возвращает *this
```

<a id="sym-710961"></a>

## cv::Scalar_::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2151 · function

```
Scalar_<_Tp> & cv::Scalar_::operator =(Scalar_<_Tp> && s)
```

Границы Ctags · строки 2151–2157

```
2152 Записывает в this->val[0] значение std::move(s.val[0])
2153 Записывает в this->val[1] значение std::move(s.val[1])
2154 Записывает в this->val[2] значение std::move(s.val[2])
2155 Записывает в this->val[3] значение std::move(s.val[3])
2156 Возвращает *this
```

<a id="sym-710962"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2160 · function

```
cv::Scalar_::Scalar_(const Vec<_Tp2,cn> & v)
```

AST · строки 2160–2167

```
2162 Объявляет — int i;
2163 Цикл — for( i = 0; i < (cn < 4 ? cn : 4); i++ )
2164   Записывает в this->val[i] значение cv::saturate_cast<_Tp>(v.val[i])
2165 Цикл — for( ; i < 4; i++ )
2166   Записывает в this->val[i] значение 0
```

<a id="sym-710963"></a>

## cv::Scalar_::Scalar_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2170 · function

```
cv::Scalar_::Scalar_(_Tp v0)
```

AST · строки 2170–2174

```
2172 Записывает в this->val[0] значение v0
2173 Записывает в this->val[1] значение this->val[2] = this->val[3] = 0
```

<a id="sym-710964"></a>

## cv::Scalar_::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2177 · function

```
Scalar_<_Tp> cv::Scalar_::all(_Tp v0)
```

AST · строки 2177–2180

```
2179 Возвращает Scalar_<_Tp>(v0, v0, v0, v0)
```

<a id="sym-710965"></a>

## cv::Scalar_::mul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2184 · function

```
Scalar_<_Tp> cv::Scalar_::mul(const Scalar_<_Tp> & a,double scale) const
```

AST · строки 2184–2190

```
2186 Возвращает Scalar_<_Tp>(saturate_cast<_Tp>(this->val[0] * a.val[0] * scale), saturate_cast<_Tp>(this->val[1] * a.val[1] * scale), saturate_cast<_Tp>(this->val[2] * a.val[2] * scale), saturate_cast<_Tp>(this->val[3] * a.val[3] * scale))
```

<a id="sym-710966"></a>

## cv::Scalar_::conj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2193 · function

```
Scalar_<_Tp> cv::Scalar_::conj() const
```

AST · строки 2193–2199

```
2195 Возвращает Scalar_<_Tp>(saturate_cast<_Tp>( this->val[0]), saturate_cast<_Tp>(-this->val[1]), saturate_cast<_Tp>(-this->val[2]), saturate_cast<_Tp>(-this->val[3]))
```

<a id="sym-710967"></a>

## cv::Scalar_::isReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2202 · function

```
bool cv::Scalar_::isReal() const
```

AST · строки 2202–2205

```
2204 Возвращает this->val[1] == 0 && this->val[2] == 0 && this->val[3] == 0
```

<a id="sym-710968"></a>

## cv::Scalar_::operator Scalar_<T2>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2209 · function

```
cv::Scalar_::operator Scalar_<T2>() const
```

Границы Ctags · строки 2209–2215

```
2211 Возвращает Scalar_<T2>(saturate_cast<T2>(this->val[0]), saturate_cast<T2>(this->val[1]), saturate_cast<T2>(this->val[2]), saturate_cast<T2>(this->val[3]))
```

<a id="sym-710969"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2219 · function

```
Scalar_<_Tp> & cv::operator +=(Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

Границы Ctags · строки 2219–2226

```
2221 Обновляет a.val[0] операцией += с b.val[0]
2222 Обновляет a.val[1] операцией += с b.val[1]
2223 Обновляет a.val[2] операцией += с b.val[2]
2224 Обновляет a.val[3] операцией += с b.val[3]
2225 Возвращает a
```

<a id="sym-710970"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2229 · function

```
Scalar_<_Tp> & cv::operator -=(Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

Границы Ctags · строки 2229–2236

```
2231 Обновляет a.val[0] операцией -= с b.val[0]
2232 Обновляет a.val[1] операцией -= с b.val[1]
2233 Обновляет a.val[2] операцией -= с b.val[2]
2234 Обновляет a.val[3] операцией -= с b.val[3]
2235 Возвращает a
```

<a id="sym-710971"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2239 · function

```
Scalar_<_Tp> & cv::operator *=(Scalar_<_Tp> & a,_Tp v)
```

Границы Ctags · строки 2239–2246

```
2241 Обновляет a.val[0] операцией *= с v
2242 Обновляет a.val[1] операцией *= с v
2243 Обновляет a.val[2] операцией *= с v
2244 Обновляет a.val[3] операцией *= с v
2245 Возвращает a
```

<a id="sym-710972"></a>

## cv::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2249 · function

```
bool cv::operator ==(const Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

AST · строки 2249–2253

```
2251 Возвращает a.val[0] == b.val[0] && a.val[1] == b.val[1] && a.val[2] == b.val[2] && a.val[3] == b.val[3]
```

<a id="sym-710973"></a>

## cv::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2256 · function

```
bool cv::operator !=(const Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

AST · строки 2256–2260

```
2258 Возвращает a.val[0] != b.val[0] || a.val[1] != b.val[1] || a.val[2] != b.val[2] || a.val[3] != b.val[3]
```

<a id="sym-710974"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2263 · function

```
Scalar_<_Tp> cv::operator +(const Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

AST · строки 2263–2269

```
2265 Возвращает Scalar_<_Tp>(a.val[0] + b.val[0], a.val[1] + b.val[1], a.val[2] + b.val[2], a.val[3] + b.val[3])
```

<a id="sym-710975"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2272 · function

```
Scalar_<_Tp> cv::operator -(const Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

AST · строки 2272–2278

```
2274 Возвращает Scalar_<_Tp>(saturate_cast<_Tp>(a.val[0] - b.val[0]), saturate_cast<_Tp>(a.val[1] - b.val[1]), saturate_cast<_Tp>(a.val[2] - b.val[2]), saturate_cast<_Tp>(a.val[3] - b.val[3]))
```

<a id="sym-710976"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2281 · function

```
Scalar_<_Tp> cv::operator *(const Scalar_<_Tp> & a,_Tp alpha)
```

AST · строки 2281–2287

```
2283 Возвращает Scalar_<_Tp>(a.val[0] * alpha, a.val[1] * alpha, a.val[2] * alpha, a.val[3] * alpha)
```

<a id="sym-710977"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2290 · function

```
Scalar_<_Tp> cv::operator *(_Tp alpha,const Scalar_<_Tp> & a)
```

AST · строки 2290–2293

```
2292 Возвращает a*alpha
```

<a id="sym-710978"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2296 · function

```
Scalar_<_Tp> cv::operator -(const Scalar_<_Tp> & a)
```

AST · строки 2296–2302

```
2298 Возвращает Scalar_<_Tp>(saturate_cast<_Tp>(-a.val[0]), saturate_cast<_Tp>(-a.val[1]), saturate_cast<_Tp>(-a.val[2]), saturate_cast<_Tp>(-a.val[3]))
```

<a id="sym-710979"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2306 · function

```
Scalar_<_Tp> cv::operator *(const Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

AST · строки 2306–2312

```
2308 Возвращает Scalar_<_Tp>(saturate_cast<_Tp>(a[0]*b[0] - a[1]*b[1] - a[2]*b[2] - a[3]*b[3]), saturate_cast<_Tp>(a[0]*b[1] + a[1]*b[0] + a[2]*b[3] - a[3]*b[2]), saturate_cast<_Tp>(a[0]*b[2] - a[1]*b[3] + a[2]*b[0] + a[3]*b[1]), saturate_cast<_Tp>(a[0]*b[3] + a[1]*b[2] - a[2]*b[1] + a[3]*b[0]))
```

<a id="sym-710980"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2315 · function

```
Scalar_<_Tp> & cv::operator *=(Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

Границы Ctags · строки 2315–2319

```
2317 Записывает в a значение a * b
2318 Возвращает a
```

<a id="sym-710981"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2322 · function

```
Scalar_<_Tp> cv::operator /(const Scalar_<_Tp> & a,_Tp alpha)
```

AST · строки 2322–2328

```
2324 Возвращает Scalar_<_Tp>(a.val[0] / alpha, a.val[1] / alpha, a.val[2] / alpha, a.val[3] / alpha)
```

<a id="sym-710982"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2331 · function

```
Scalar_<float> cv::operator /(const Scalar_<float> & a,float alpha)
```

AST · строки 2331–2335

```
2333 Объявляет — float s = 1 / alpha;
2334 Возвращает Scalar_<float>(a.val[0] * s, a.val[1] * s, a.val[2] * s, a.val[3] * s)
```

<a id="sym-710983"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2338 · function

```
Scalar_<double> cv::operator /(const Scalar_<double> & a,double alpha)
```

AST · строки 2338–2342

```
2340 Объявляет — double s = 1 / alpha;
2341 Возвращает Scalar_<double>(a.val[0] * s, a.val[1] * s, a.val[2] * s, a.val[3] * s)
```

<a id="sym-710984"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2345 · function

```
Scalar_<_Tp> & cv::operator /=(Scalar_<_Tp> & a,_Tp alpha)
```

Границы Ctags · строки 2345–2349

```
2347 Записывает в a значение a / alpha
2348 Возвращает a
```

<a id="sym-710985"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2352 · function

```
Scalar_<_Tp> cv::operator /(_Tp a,const Scalar_<_Tp> & b)
```

AST · строки 2352–2356

```
2354 Объявляет — _Tp s = a / (b[0]*b[0] + b[1]*b[1] + b[2]*b[2] + b[3]*b[3]);
2355 Возвращает b.conj() * s
```

<a id="sym-710986"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2359 · function

```
Scalar_<_Tp> cv::operator /(const Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

AST · строки 2359–2362

```
2361 Возвращает a * ((_Tp)1 / b)
```

<a id="sym-710987"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2365 · function

```
Scalar_<_Tp> & cv::operator /=(Scalar_<_Tp> & a,const Scalar_<_Tp> & b)
```

Границы Ctags · строки 2365–2369

```
2367 Записывает в a значение a / b
2368 Возвращает a
```

<a id="sym-710988"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2372 · function

```
Scalar cv::operator *(const Matx<_Tp,4,4> & a,const Scalar & b)
```

AST · строки 2372–2376

```
2374 Объявляет — Matx<double, 4, 1> c((Matx<double, 4, 4>)a, b, Matx_MatMulOp());
2375 Возвращает reinterpret_cast<const Scalar&>(c)
```

<a id="sym-710989"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2379 · function

```
Scalar cv::operator *(const Matx<double,4,4> & a,const Scalar & b)
```

AST · строки 2379–2383

```
2381 Объявляет — Matx<double, 4, 1> c(a, b, Matx_MatMulOp());
2382 Возвращает reinterpret_cast<const Scalar&>(c)
```

<a id="sym-710990"></a>

## cv::KeyPoint::KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2390 · function

```
cv::KeyPoint::KeyPoint()
```

AST · строки 2390–2391

```
2391 Инициализирует — : pt(0,0), size(0), angle(-1), response(0), octave(0), class_id(-1)
2391 Пустое тело функции.
```

<a id="sym-710991"></a>

## cv::KeyPoint::KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2394 · function

```
cv::KeyPoint::KeyPoint(Point2f _pt,float _size,float _angle,float _response,int _octave,int _class_id)
```

AST · строки 2394–2395

```
2395 Инициализирует — : pt(_pt), size(_size), angle(_angle), response(_response), octave(_octave), class_id(_class_id)
2395 Пустое тело функции.
```

<a id="sym-710992"></a>

## cv::KeyPoint::KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2398 · function

```
cv::KeyPoint::KeyPoint(float x,float y,float _size,float _angle,float _response,int _octave,int _class_id)
```

AST · строки 2398–2399

```
2399 Инициализирует — : pt(x, y), size(_size), angle(_angle), response(_response), octave(_octave), class_id(_class_id)
2399 Пустое тело функции.
```

<a id="sym-710993"></a>

## cv::DMatch::DMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2406 · function

```
cv::DMatch::DMatch()
```

AST · строки 2406–2407

```
2407 Инициализирует — : queryIdx(-1), trainIdx(-1), imgIdx(-1), distance(FLT_MAX)
2407 Пустое тело функции.
```

<a id="sym-710994"></a>

## cv::DMatch::DMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2410 · function

```
cv::DMatch::DMatch(int _queryIdx,int _trainIdx,float _distance)
```

AST · строки 2410–2411

```
2411 Инициализирует — : queryIdx(_queryIdx), trainIdx(_trainIdx), imgIdx(-1), distance(_distance)
2411 Пустое тело функции.
```

<a id="sym-710995"></a>

## cv::DMatch::DMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2414 · function

```
cv::DMatch::DMatch(int _queryIdx,int _trainIdx,int _imgIdx,float _distance)
```

AST · строки 2414–2415

```
2415 Инициализирует — : queryIdx(_queryIdx), trainIdx(_trainIdx), imgIdx(_imgIdx), distance(_distance)
2415 Пустое тело функции.
```

<a id="sym-710996"></a>

## cv::DMatch::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2418 · function

```
bool cv::DMatch::operator <(const DMatch & m) const
```

Результат определяет оператор < для левого операнда distance и правого операнда m.distance.

AST · строки 2418–2421

```
2420 Возвращает distance < m.distance
```

<a id="sym-710997"></a>

## cv::TermCriteria::TermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2428 · function

```
cv::TermCriteria::TermCriteria()
```

AST · строки 2428–2429

```
2429 Инициализирует — : type(0), maxCount(0), epsilon(0)
2429 Пустое тело функции.
```

<a id="sym-710998"></a>

## cv::TermCriteria::TermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types.hpp, строка 2432 · function

```
cv::TermCriteria::TermCriteria(int _type,int _maxCount,double _epsilon)
```

AST · строки 2432–2433

```
2433 Инициализирует — : type(_type), maxCount(_maxCount), epsilon(_epsilon)
2433 Пустое тело функции.
```

<a id="sym-710999"></a>

## cvRandInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 253 · function

```
CV_INLINE unsigned cvRandInt(CvRNG * rng)
```

AST · строки 253–259

```
255 Объявляет — uint64 temp = *rng;
256 Записывает в temp значение (uint64)(unsigned)temp*CV_RNG_COEFF + (temp >> 32)
257 Записывает в *rng значение temp
258 Возвращает (unsigned)temp
```

<a id="sym-711000"></a>

## cvRandReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 267 · function

```
CV_INLINE double cvRandReal(CvRNG * rng)
```

AST · строки 267–270

```
269 Возвращает cvRandInt(rng)*2.3283064365386962890625e-10 /* 2^-32 */
```

