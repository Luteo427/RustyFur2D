# Записи 761001–762000

[По модулям](README.md) · [Предыдущий том](symbols-0761.md) · [Следующий том](symbols-0763.md)

<a id="sym-761001"></a>

## Tf_MakePyConstructor::NewCtor::NewCtor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 437 · function

```
Tf_MakePyConstructor::NewCtor::NewCtor(Sig * func)
```

Передаёт управление Base::SetFunc с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 437–437

```
437 Вызывает Base::SetFunc(func)
```

<a id="sym-761002"></a>

## Tf_MakePyConstructor::NewCtor::__new__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 440 · function

```
bp::object Tf_MakePyConstructor::NewCtor::__new__(object & cls,Args...args)
```

AST · строки 440–458

```
441 Операция — typedef typename CLS::metadata::held_type HeldType;
442 Объявляет — TfErrorMark m;
443 Объявляет — R r((Base::_func(args...)));
444 Объявляет — HeldType h((r));
445 Если (TfPyConvertTfErrorsToPythonException(m))
446   Вызывает bp::throw_error_already_set()
447 Объявляет — bp::object ret = TfPyObject(h);
448 Если (TfPyIsNone(ret))
449   Вызывает TfPyThrowRuntimeError("could not construct " + ArchGetDemangled(typeid(HeldType)))
452 Вызывает bp::detail::initialize_wrapper(ret.ptr(), get_pointer(h))
454 Вызывает bp::setattr(ret, "__class__", cls)
456 Вызывает InstallPolicy<R>::PostInstall(ret, r, h.GetUniqueIdentifier())
457 Возвращает ret
```

<a id="sym-761003"></a>

## Tf_MakePyConstructor::InitCtorWithVarArgs::InitCtorWithVarArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 473 · function

```
Tf_MakePyConstructor::InitCtorWithVarArgs::InitCtorWithVarArgs(Sig * func)
```

Передаёт управление Base::SetFunc с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 473–473

```
473 Вызывает Base::SetFunc(func)
```

<a id="sym-761004"></a>

## Tf_MakePyConstructor::InitCtorWithVarArgs::init_callable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 486 · function

```
bp::object Tf_MakePyConstructor::InitCtorWithVarArgs::init_callable()
```

Возвращает результат bp::raw_function с аргументами __init__<CLS>, /* min_args = */ 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–491

```
490 Возвращает bp::raw_function(__init__<CLS>, /* min_args = */ 1)
```

<a id="sym-761005"></a>

## Tf_MakePyConstructor::InitCtorWithVarArgs::init_callable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 494 · function

```
bp::object Tf_MakePyConstructor::InitCtorWithVarArgs::init_callable(Options & options)
```

AST · строки 494–500

```
497 Возвращает bp::raw_function( bp::make_function(__init__<CLS>, options.policies()), /* min_args = */ 1)
```

<a id="sym-761006"></a>

## Tf_MakePyConstructor::InitCtorWithVarArgs::__init__impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 503 · function

```
bp::object Tf_MakePyConstructor::InitCtorWithVarArgs::__init__impl(const bp::tuple & args,const bp::dict & kwargs,std::index_sequence<I...>)
```

AST · строки 503–547

```
506 Объявляет — TfErrorMark m;
510 Объявляет — const unsigned int expectedNamedArgs = Arity::value - 2;
512 Объявляет — const unsigned int positionalArgs = bp::len(args) - 1;
513 Если (positionalArgs < expectedNamedArgs)
514   Объявляет — std::array<std::string, Arity::value - 2> positionalArgTypes = {{ (bp::type_id<typename Base::Traits::template NthArg<I>>().name())... }};
518   Объявляет — std::string joinedTypes = TfStringJoin( std::begin(positionalArgTypes), std::end(positionalArgTypes), ", " );
522   Если (!joinedTypes.empty())
523     Обновляет joinedTypes операцией += с ", "
527   Вызывает TfPyThrowTypeError( TfStringPrintf( "Arguments to __init__ did not match C++ signature:\n" "\t__init__(%s...)", joinedTypes.c_str() ) )
533   Возвращает bp::object()
536 Вызывает Install<CLS>( // self object for new instance is the first arg to __init__ args[0], Base::_func( bp::extract< std::remove_reference_t< typename Base::Traits::template NthArg<I>>>(args[I + 1])..., bp::tuple(args.slice(expectedNamedArgs + 1, bp::len(args))), kwargs), m)
546 Возвращает bp::object()
```

<a id="sym-761007"></a>

## Tf_MakePyConstructor::InitCtorWithVarArgs::__init__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 550 · function

```
bp::object Tf_MakePyConstructor::InitCtorWithVarArgs::__init__(const bp::tuple & args,const bp::dict & kwargs)
```

AST · строки 550–555

```
552 Возвращает __init__impl<CLS>( args, kwargs, std::make_index_sequence<Arity::value - 2>())
```

<a id="sym-761008"></a>

## Tf_MakePyConstructor::InitCtorWithBackReference::InitCtorWithBackReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 568 · function

```
Tf_MakePyConstructor::InitCtorWithBackReference::InitCtorWithBackReference(Sig * func)
```

Передаёт управление Base::SetFunc с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 568–568

```
568 Вызывает Base::SetFunc(func)
```

<a id="sym-761009"></a>

## Tf_MakePyConstructor::InitCtorWithBackReference::init_callable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 571 · function

```
bp::object Tf_MakePyConstructor::InitCtorWithBackReference::init_callable()
```

Возвращает результат bp::make_function с аргументами __init__<CLS>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–573

```
572 Возвращает bp::make_function(__init__<CLS>)
```

<a id="sym-761010"></a>

## Tf_MakePyConstructor::InitCtorWithBackReference::init_callable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 576 · function

```
bp::object Tf_MakePyConstructor::InitCtorWithBackReference::init_callable(Options & o)
```

AST · строки 576–578

```
577 Возвращает bp::make_function(__init__<CLS>, o.policies(), o.keywords())
```

<a id="sym-761011"></a>

## Tf_MakePyConstructor::InitCtorWithBackReference::__init__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 581 · function

```
void Tf_MakePyConstructor::InitCtorWithBackReference::__init__(SelfRef self,Args...args)
```

AST · строки 581–584

```
582 Объявляет — TfErrorMark m;
583 Вызывает Install<CLS>(self, Base::_func(self, args...), m)
```

<a id="sym-761012"></a>

## Tf_MakePyConstructor::NewCtorWithClassReference::NewCtorWithClassReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 592 · function

```
Tf_MakePyConstructor::NewCtorWithClassReference::NewCtorWithClassReference(Sig * func)
```

Передаёт управление Base::SetFunc с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 592–592

```
592 Вызывает Base::SetFunc(func)
```

<a id="sym-761013"></a>

## Tf_MakePyConstructor::NewCtorWithClassReference::__new__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/makePyConstructor.h, строка 595 · function

```
bp::object Tf_MakePyConstructor::NewCtorWithClassReference::__new__(ClsRef cls,Args...args)
```

AST · строки 595–613

```
596 Операция — typedef typename CLS::metadata::held_type HeldType;
597 Объявляет — TfErrorMark m;
598 Объявляет — R r(Base::_func(cls, args...));
599 Объявляет — HeldType h(r);
600 Если (TfPyConvertTfErrorsToPythonException(m))
601   Вызывает bp::throw_error_already_set()
602 Объявляет — bp::object ret = TfPyObject(h);
603 Если (TfPyIsNone(ret))
604   Вызывает TfPyThrowRuntimeError("could not construct " + ArchGetDemangled(typeid(HeldType)))
607 Вызывает bp::detail::initialize_wrapper(ret.ptr(), get_pointer(h))
609 Вызывает bp::setattr(ret, "__class__", cls)
611 Вызывает InstallPolicy<R>::PostInstall(ret, r, h.GetUniqueIdentifier())
612 Возвращает ret
```

<a id="sym-761014"></a>

## TfMallocTag::CallTree::GetPrettyPrintString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 118 · prototype

```
TF_API std::string TfMallocTag::CallTree::GetPrettyPrintString(PrintSetting setting=BOTH,size_t maxPrintedNodes=100000) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761015"></a>

## TfMallocTag::CallTree::Report

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 126 · prototype

```
TF_API void TfMallocTag::CallTree::Report(std::ostream & out,const std::string & rootName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761016"></a>

## TfMallocTag::CallTree::Report

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 132 · prototype

```
TF_API void TfMallocTag::CallTree::Report(std::ostream & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761017"></a>

## TfMallocTag::CallTree::LoadReport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 139 · prototype

```
TF_API bool TfMallocTag::CallTree::LoadReport(std::istream & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-761018"></a>

## TfMallocTag::Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 183 · prototype

```
TF_API bool TfMallocTag::Initialize(std::string * errMsg)
```

Комментарий исходника

```
Initialize the memory tagging system.

This function returns \c true if the memory tagging system can be
successfully initialized or it has already been initialized. Otherwise,
\p *errMsg is set with an explanation for the failure.

Until the system is initialized, the various memory reporting calls
will indicate that no memory has been allocated.  Note also that
memory allocated prior to calling \c Initialize() is not tracked i.e.
all data refers to allocations that happen subsequent to calling \c
Initialize().
```

<a id="sym-761019"></a>

## TfMallocTag::IsInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 189 · function

```
bool TfMallocTag::IsInitialized()
```

AST · строки 189–191

```
190 Возвращает TfMallocTag::_isInitialized
```

<a id="sym-761020"></a>

## TfMallocTag::GetTotalBytes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 198 · prototype

```
TF_API size_t TfMallocTag::GetTotalBytes()
```

Комментарий исходника

```
Return total number of allocated bytes.

The current total memory that has been allocated and not freed is
returned. Memory allocated before calling \c Initialize() is not
accounted for.
```

<a id="sym-761021"></a>

## TfMallocTag::GetMaxTotalBytes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 205 · prototype

```
TF_API size_t TfMallocTag::GetMaxTotalBytes()
```

Комментарий исходника

```
Return the maximum total number of bytes that have ever been allocated
at one time.

This is simply the maximum value of GetTotalBytes() since Initialize()
was called.
```

<a id="sym-761022"></a>

## TfMallocTag::GetCallTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 219 · prototype

```
TF_API bool TfMallocTag::GetCallTree(CallTree * tree,bool skipRepeated=true)
```

Комментарий исходника

```
Return a snapshot of memory usage.

Returns a snapshot by writing into \c *tree.  See the \c C *tree
structure for documentation.  If \c Initialize() has not been called,
\ *tree is set to a rather blank structure (empty vectors, empty
strings, zero in all integral fields) and \c false is returned;
otherwise, \p *tree is set with the contents of the current memory
snapshot and \c true is returned. It is fine to call this function on
the same \p *tree instance; each call simply overwrites the data from
the last call. If /p skipRepeated is \c true, then any repeated
callsite is skipped. See the \c CallTree documentation for more
details.
```

<a id="sym-761023"></a>

## TfMallocTag::Auto::Auto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 252 · prototype

```
TfMallocTag::Auto::Auto(const Auto &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-761024"></a>

## TfMallocTag::Auto::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 253 · prototype

```
Auto & TfMallocTag::Auto::operator =(const Auto &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-761025"></a>

## TfMallocTag::Auto::Auto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 255 · prototype

```
TfMallocTag::Auto::Auto(Auto &&)
```

Явное объявление · строки 255–255

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-761026"></a>

## TfMallocTag::Auto::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 256 · prototype

```
Auto & TfMallocTag::Auto::operator =(Auto &&)
```

Явное объявление · строки 256–256

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-761027"></a>

## TfMallocTag::Auto::Auto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 276 · function

```
TfMallocTag::Auto::Auto(Str && name1,Strs &&...nameN)
```

AST · строки 276–283

```
277 Инициализирует — : _threadData(TfMallocTag::_Push(_CStr(std::forward<Str>(name1)))) , _nTags(_threadData ? 1 + sizeof...(Strs) : 0)
279 Если (_threadData)
280   Операция — (..., TfMallocTag::_Begin( _CStr(std::forward<Strs>(nameN)), _threadData))
```

<a id="sym-761028"></a>

## TfMallocTag::Auto::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 295 · function

```
void TfMallocTag::Auto::Release()
```

AST · строки 295–300

```
296 Если (_threadData)
297   Вызывает TfMallocTag::_End(_nTags, _threadData)
298   Записывает в _threadData значение nullptr
```

<a id="sym-761029"></a>

## TfMallocTag::Auto::~Auto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 307 · function

```
TfMallocTag::Auto::~Auto()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–309

```
308 Вызывает Release()
```

<a id="sym-761030"></a>

## TfMallocTag::Auto::_CStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 313 · function

```
char const * TfMallocTag::Auto::_CStr(char const * cstr) const
```

AST · строки 313–313

```
313 Возвращает cstr
```

<a id="sym-761031"></a>

## TfMallocTag::Auto::_CStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 314 · function

```
char const * TfMallocTag::Auto::_CStr(std::string const & str) const
```

Возвращает результат str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает str.c_str()
```

<a id="sym-761032"></a>

## TfMallocTag::StackState::StackState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 338 · prototype

```
TfMallocTag::StackState::StackState()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761033"></a>

## TfMallocTag::StackState::StackState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 341 · function

```
TfMallocTag::StackState::StackState(Tf_MallocPathNode * top)
```

AST · строки 341–341

```
341 Инициализирует — : _top(top)
341 Пустое тело функции.
```

<a id="sym-761034"></a>

## TfMallocTag::StackOverride::StackOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 363 · function

```
TfMallocTag::StackOverride::StackOverride(StackState state)
```

AST · строки 363–365

```
364 Инициализирует — : _state(state) , _tls(state._top ? _Push() : nullptr)
365 Пустое тело функции.
```

<a id="sym-761035"></a>

## TfMallocTag::StackOverride::StackOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 368 · prototype

```
TfMallocTag::StackOverride::StackOverride(const StackOverride &)
```

Явное объявление · строки 368–368

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-761036"></a>

## TfMallocTag::StackOverride::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 369 · prototype

```
StackOverride & TfMallocTag::StackOverride::operator =(const StackOverride &)
```

Явное объявление · строки 369–369

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-761037"></a>

## TfMallocTag::StackOverride::~StackOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 371 · function

```
TfMallocTag::StackOverride::~StackOverride()
```

AST · строки 371–375

```
372 Если (ARCH_UNLIKELY(_tls))
373   Вызывает _Pop()
```

<a id="sym-761038"></a>

## TfMallocTag::StackOverride::_Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 378 · prototype

```
TF_API _ThreadData * TfMallocTag::StackOverride::_Push() const
```

Реализация для этой записи пока не установлена.

<a id="sym-761039"></a>

## TfMallocTag::StackOverride::_Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 379 · prototype

```
TF_API void TfMallocTag::StackOverride::_Pop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-761040"></a>

## TfMallocTag::GetCurrentStackState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 393 · function

```
StackState TfMallocTag::GetCurrentStackState()
```

AST · строки 393–396

```
394 Возвращает ARCH_UNLIKELY(TfMallocTag::_isInitialized) ? _GetCurrentStackState() : StackState {}
```

<a id="sym-761041"></a>

## TfMallocTag::Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 407 · function

```
void TfMallocTag::Push(const std::string & name)
```

AST · строки 407–409

```
408 Вызывает _Push(name.c_str())
```

<a id="sym-761042"></a>

## TfMallocTag::Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 412 · function

```
void TfMallocTag::Push(const char * name)
```

Передаёт управление _Push с аргументами name. Сам вызов записан как отдельная инструкция.

AST · строки 412–414

```
413 Вызывает _Push(name)
```

<a id="sym-761043"></a>

## TfMallocTag::Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 421 · function

```
void TfMallocTag::Pop()
```

AST · строки 421–425

```
422 Если (TfMallocTag::_isInitialized)
423   Вызывает _End()
```

<a id="sym-761044"></a>

## TfMallocTag::SetDebugMatchList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 444 · prototype

```
TF_API void TfMallocTag::SetDebugMatchList(const std::string & matchList)
```

Комментарий исходника

```
Sets the tags to trap in the debugger.

When memory is allocated or freed for any tag that matches \p
matchList the debugger trap is invoked. If a debugger is attached the
program will stop in the debugger, otherwise the program will continue
to run. See \c ArchDebuggerTrap() and \c ArchDebuggerWait().

\p matchList is a comma, tab or newline separated list of malloc tag
names. The names can have internal spaces but leading and trailing
spaces are stripped. If a name ends in '*' then the suffix is
wildcarded. A name can have a leading '-' or '+' to prevent or allow a
match. Each name is considered in order and later matches override
earlier matches. For example, 'Csd*, -CsdScene::_Populate*,
+CsdScene::_PopulatePrimCacheLocal' matches any malloc tag starting
with 'Csd' but nothing starting with 'CsdScene::_Populate' except
'CsdScene::_PopulatePrimCacheLocal'. Use the empty string to disable
debugging traps.
```

<a id="sym-761045"></a>

## TfMallocTag::SetCapturedMallocStacksMatchList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 468 · prototype

```
TF_API void TfMallocTag::SetCapturedMallocStacksMatchList(const std::string & matchList)
```

Реализация для этой записи пока не установлена.

<a id="sym-761046"></a>

## TfMallocTag::GetCapturedMallocStacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 475 · prototype

```
TF_API std::vector<std::vector<uintptr_t>> TfMallocTag::GetCapturedMallocStacks()
```

Комментарий исходника

```
Returns the captured malloc stack traces for allocations billed to the
malloc tags passed to SetCapturedMallocStacksMatchList().

\note This method also clears the internally held set of captured
stacks.
```

<a id="sym-761047"></a>

## TfMallocTag::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 482 · prototype

```
bool TfMallocTag::_Initialize(std::string * errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-761048"></a>

## TfMallocTag::_Push

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 484 · function

```
_ThreadData * TfMallocTag::_Push(char const * name)
```

AST · строки 484–489

```
485 Если (TfMallocTag::_isInitialized)
486   Возвращает _Begin(name)
488 Возвращает nullptr
```

<a id="sym-761049"></a>

## TfMallocTag::_Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 491 · prototype

```
TF_API _ThreadData * TfMallocTag::_Begin(char const * name,_ThreadData * threadData=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-761050"></a>

## TfMallocTag::_End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 493 · prototype

```
TF_API void TfMallocTag::_End(int nTags=1,_ThreadData * threadData=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-761051"></a>

## TfMallocTag::_GetCurrentStackState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 495 · prototype

```
TF_API StackState TfMallocTag::_GetCurrentStackState()
```

Реализация для этой записи пока не установлена.

<a id="sym-761052"></a>

## TfMallocTag::_MallocWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 497 · prototype

```
void * TfMallocTag::_MallocWrapper(size_t,const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-761053"></a>

## TfMallocTag::_ReallocWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 498 · prototype

```
void * TfMallocTag::_ReallocWrapper(void *,size_t,const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-761054"></a>

## TfMallocTag::_MemalignWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 499 · prototype

```
void * TfMallocTag::_MemalignWrapper(size_t,size_t,const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-761055"></a>

## TfMallocTag::_FreeWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/mallocTag.h, строка 500 · prototype

```
void TfMallocTag::_FreeWrapper(void *,const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-761056"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 91 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(LPtr const & listener,void (L::* method)(const Notice &,DeliveredSPtr const &),SPtr const & sender)
```

AST с фрагментами · строки 91–101

```
95 Объявляет — DeliveredSPtr weakSender(sender);
96 Возвращает new _DelivererWithSender< LPtr, DeliveredSPtr, void (L::*)(const Notice &, DeliveredSPtr const &), Notice >(listener, method, weakSender)
```

<a id="sym-761057"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 106 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(LPtr const & listener,void (L::* method)(const Notice &,DeliveredSPtr const &)const,SPtr const & sender)
```

AST с фрагментами · строки 106–116

```
110 Объявляет — DeliveredSPtr weakSender(sender);
111 Возвращает new _DelivererWithSender< LPtr, DeliveredSPtr, void (L::*)(const Notice &, DeliveredSPtr const &) const, Notice >(listener, method, weakSender)
```

<a id="sym-761058"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 122 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(LPtr const & listener,void (L::* method)(const Notice &),SPtr const & sender)
```

AST с фрагментами · строки 122–128

```
125 Возвращает new _Deliverer< LPtr, SPtr, void (L::*)(const Notice &), Notice >(listener, method, sender)
```

<a id="sym-761059"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 132 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(LPtr const & listener,void (L::* method)(const Notice &)const,SPtr const & sender)
```

AST с фрагментами · строки 132–138

```
135 Возвращает new _Deliverer< LPtr, SPtr, void (L::*)(const Notice &) const, Notice >(listener, method, sender)
```

<a id="sym-761060"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 144 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(LPtr const & listener,void (L::* method)(const Notice &))
```

AST с фрагментами · строки 144–149

```
146 Возвращает new _Deliverer< LPtr, TfAnyWeakPtr, void (L::*)(const Notice &), Notice >(listener, method)
```

<a id="sym-761061"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 153 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(LPtr const & listener,void (L::* method)(const Notice &)const)
```

AST с фрагментами · строки 153–158

```
155 Возвращает new _Deliverer< LPtr, TfAnyWeakPtr, void (L::*)(const Notice &) const, Notice >(listener, method)
```

<a id="sym-761062"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 164 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(TfType const & noticeType,LPtr const & listener,void (L::* method)(const TfNotice &,const TfType &,TfWeakBase *,const void *,const std::type_info &),TfAnyWeakPtr const & sender)
```

AST с фрагментами · строки 164–176

```
171 Возвращает new _RawDeliverer<LPtr, void (L::*)(const TfNotice &, const TfType &, TfWeakBase *, const void *, const std::type_info &)> (listener, method, sender, noticeType)
```

<a id="sym-761063"></a>

## TfNotice::_MakeDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 180 · function

```
_DelivererBase * TfNotice::_MakeDeliverer(TfType const & noticeType,LPtr const & listener,void (L::* method)(const TfNotice &,const TfType &,TfWeakBase *,const void *,const std::type_info &)const,TfAnyWeakPtr const & sender)
```

AST с фрагментами · строки 180–193

```
188 Возвращает new _RawDeliverer<LPtr, void (L::*)(const TfNotice &, const TfType &, TfWeakBase *, const void *, const std::type_info &) const> (listener, method, sender, noticeType)
```

<a id="sym-761064"></a>

## TfNotice::Probe::~Probe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 208 · prototype

```
TF_API TfNotice::Probe::~Probe()
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761065"></a>

## TfNotice::Probe::BeginSend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 213 · prototype

```
void TfNotice::Probe::BeginSend(const TfNotice & notice,const TfWeakBase * sender,const std::type_info & senderType)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761066"></a>

## TfNotice::Probe::EndSend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 219 · prototype

```
void TfNotice::Probe::EndSend()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761067"></a>

## TfNotice::Probe::BeginDelivery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 225 · prototype

```
void TfNotice::Probe::BeginDelivery(const TfNotice & notice,const TfWeakBase * sender,const std::type_info & senderType,const TfWeakBase * listener,const std::type_info & listenerType)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761068"></a>

## TfNotice::Probe::EndDelivery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 234 · prototype

```
void TfNotice::Probe::EndDelivery()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761069"></a>

## TfNotice::Key::Key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 245 · function

```
TfNotice::Key::Key()
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-761070"></a>

## TfNotice::Key::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 251 · function

```
bool TfNotice::Key::IsValid() const
```

AST · строки 251–253

```
252 Возвращает _deliverer && _deliverer->_IsActive()
```

<a id="sym-761071"></a>

## TfNotice::Key::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 258 · function

```
TfNotice::Key::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–260

```
259 Возвращает IsValid()
```

<a id="sym-761072"></a>

## TfNotice::Key::Key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 263 · function

```
TfNotice::Key::Key(const _DelivererWeakPtr & d)
```

AST · строки 263–263

```
263 Инициализирует — : _deliverer(d)
263 Пустое тело функции.
```

<a id="sym-761073"></a>

## TfNotice::InsertProbe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 282 · prototype

```
TF_API void TfNotice::InsertProbe(const WeakProbePtr & probe)
```

Реализация для этой записи пока не установлена.

<a id="sym-761074"></a>

## TfNotice::RemoveProbe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 287 · prototype

```
TF_API void TfNotice::RemoveProbe(const WeakProbePtr & probe)
```

Реализация для этой записи пока не установлена.

<a id="sym-761075"></a>

## TfNotice::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 348 · function

```
TfNotice::Key TfNotice::Register(LPtr const & listener,MethodPtr method)
```

AST · строки 348–351

```
349 Объявляет — TfAutoMallocTag tag("Tf", "Tf_NoticeRegistry::_Register");
350 Возвращает _Register(_MakeDeliverer(listener, method))
```

<a id="sym-761076"></a>

## TfNotice::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 355 · function

```
TfNotice::Key TfNotice::Register(LPtr const & listener,MethodPtr method,SenderPtr const & sender)
```

AST · строки 355–358

```
356 Объявляет — TfAutoMallocTag tag("Tf", "Tf_NoticeRegistry::_Register");
357 Возвращает _Register(_MakeDeliverer(listener, method, sender))
```

<a id="sym-761077"></a>

## TfNotice::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 362 · function

```
TfNotice::Key TfNotice::Register(LPtr const & listener,MethodPtr method,const TfType & noticeType,const TfAnyWeakPtr & sender)
```

AST · строки 362–366

```
364 Объявляет — TfAutoMallocTag tag("Tf", "Tf_NoticeRegistry::_Register");
365 Возвращает _Register(_MakeDeliverer(noticeType, listener, method, sender))
```

<a id="sym-761078"></a>

## TfNotice::Revoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 377 · prototype

```
TF_API bool TfNotice::Revoke(TfNotice::Key & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-761079"></a>

## TfNotice::Revoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 385 · prototype

```
TF_API void TfNotice::Revoke(TfNotice::Keys * keys)
```

Реализация для этой записи пока не установлена.

<a id="sym-761080"></a>

## TfNotice::RevokeAndWait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 397 · prototype

```
TF_API bool TfNotice::RevokeAndWait(TfNotice::Key & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-761081"></a>

## TfNotice::RevokeAndWait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 406 · prototype

```
TF_API void TfNotice::RevokeAndWait(TfNotice::Keys * keys)
```

Реализация для этой записи пока не установлена.

<a id="sym-761082"></a>

## TfNotice::Send

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 423 · prototype

```
TF_API size_t TfNotice::Send() const
```

Реализация для этой записи пока не установлена.

<a id="sym-761083"></a>

## TfNotice::Send

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 440 · prototype

```
size_t TfNotice::Send(SenderPtr const & s) const
```

[Разбор связанной реализации](symbols-0762.md#sym-761126)

Комментарий исходника

```
Deliver the notice to interested listeners, returning the number of
interested listeners.

This is the recommended form of Send.  It takes the sender as an
argument.

Listeners that registered for the given sender AND listeners that
registered globally will get the notice.

Listeners are invoked synchronously and in arbitrary order. The value
returned is the total number of times the notice was sent to
listeners. Note that a listener is called in the thread in which \c
Send() is called and \e not necessarily in the thread that \c
Register() was called in.
```

<a id="sym-761084"></a>

## TfNotice::SendWithWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 449 · prototype

```
TF_API size_t TfNotice::SendWithWeakBase(const TfWeakBase * senderWeakBase,const void * senderUniqueId,const std::type_info & type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761085"></a>

## TfNotice::~TfNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 454 · prototype

```
TF_API TfNotice::~TfNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-761086"></a>

## TfNotice::Block::Block

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 466 · prototype

```
TF_API TfNotice::Block::Block()
```

Реализация для этой записи пока не установлена.

<a id="sym-761087"></a>

## TfNotice::Block::~Block

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 467 · prototype

```
TF_API TfNotice::Block::~Block()
```

Реализация для этой записи пока не установлена.

<a id="sym-761088"></a>

## TfNotice::_DelivererBase::_DelivererBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 475 · function

```
TfNotice::_DelivererBase::_DelivererBase()
```

AST · строки 475–478

```
476 Инициализирует — : _list(0), _active(true), _markedForRemoval(false)
477 Пустое тело функции.
```

<a id="sym-761089"></a>

## TfNotice::_DelivererBase::~_DelivererBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 481 · prototype

```
TF_API TfNotice::_DelivererBase::~_DelivererBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-761090"></a>

## TfNotice::_DelivererBase::_BeginDelivery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 484 · prototype

```
TF_API void TfNotice::_DelivererBase::_BeginDelivery(const TfNotice & notice,const TfWeakBase * sender,const std::type_info & senderType,const TfWeakBase * listener,const std::type_info & listenerType,const std::vector<TfNotice::WeakProbePtr> & probes)
```

Реализация для этой записи пока не установлена.

<a id="sym-761091"></a>

## TfNotice::_DelivererBase::_EndDelivery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 492 · prototype

```
TF_API void TfNotice::_DelivererBase::_EndDelivery(const std::vector<TfNotice::WeakProbePtr> & probes)
```

Реализация для этой записи пока не установлена.

<a id="sym-761092"></a>

## TfNotice::_DelivererBase::_SendToListenerImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 500 · prototype

```
bool TfNotice::_DelivererBase::_SendToListenerImpl(const TfNotice & n,const TfType & type,const TfWeakBase * s,const void * senderUniqueId,const std::type_info & senderType,const std::vector<TfNotice::WeakProbePtr> &)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761093"></a>

## TfNotice::_DelivererBase::_Deactivate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 507 · function

```
void TfNotice::_DelivererBase::_Deactivate()
```

Выполняет присваивание _active из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 507–509

```
508 Записывает в _active значение false
```

<a id="sym-761094"></a>

## TfNotice::_DelivererBase::_IsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 511 · function

```
bool TfNotice::_DelivererBase::_IsActive() const
```

AST · строки 511–513

```
512 Возвращает _active
```

<a id="sym-761095"></a>

## TfNotice::_DelivererBase::_MarkForRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 515 · function

```
void TfNotice::_DelivererBase::_MarkForRemoval()
```

Выполняет присваивание _markedForRemoval из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 515–517

```
516 Записывает в _markedForRemoval значение true
```

<a id="sym-761096"></a>

## TfNotice::_DelivererBase::_IsMarkedForRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 521 · function

```
bool TfNotice::_DelivererBase::_IsMarkedForRemoval() const
```

AST · строки 521–523

```
522 Возвращает _markedForRemoval
```

<a id="sym-761097"></a>

## TfNotice::_DelivererBase::GetNoticeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 525 · prototype

```
TfType TfNotice::_DelivererBase::GetNoticeType() const
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761098"></a>

## TfNotice::_DelivererBase::Delivers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 527 · prototype

```
bool TfNotice::_DelivererBase::Delivers(TfType const & noticeType,const TfWeakBase * sender) const
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761099"></a>

## TfNotice::_DelivererBase::GetSenderWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 530 · prototype

```
TfWeakBase const * TfNotice::_DelivererBase::GetSenderWeakBase() const
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761100"></a>

## TfNotice::_DelivererBase::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 532 · prototype

```
_DelivererBase * TfNotice::_DelivererBase::Clone() const
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761101"></a>

## TfNotice::_DelivererBase::_SendToListener

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 535 · function

```
bool TfNotice::_DelivererBase::_SendToListener(const TfNotice & n,const TfType & type,const TfWeakBase * s,const void * senderUniqueId,const std::type_info & senderType,const std::vector<TfNotice::WeakProbePtr> & probes)
```

AST · строки 535–565

```
543 Если (_busy.fetch_add(1, std::memory_order_release) & _waitBit)
551   Вызывает _busy.fetch_add(-1, std::memory_order_release)
552   Возвращает false
556 Объявляет — TfScoped cleanup([this]() { // Decrement the number of sends in progress. _busy.fetch_add(-1, std::memory_order_release); });
561 Объявляет — const auto result = _SendToListenerImpl(n, type, s, senderUniqueId, senderType, probes);
564 Возвращает result
```

<a id="sym-761102"></a>

## TfNotice::_DelivererBase::_SendToListener::__anon74303fa90102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 556 · function

```
TfNotice::_DelivererBase::_SendToListener::__anon74303fa90102()
```

Лямбда AST · строки 556–559

```
556 Захват лямбды — [this]
558 Вызывает _busy.fetch_add(-1, std::memory_order_release)
```

<a id="sym-761103"></a>

## TfNotice::_DelivererBase::_WaitForSendsToFinish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 569 · function

```
void TfNotice::_DelivererBase::_WaitForSendsToFinish()
```

AST · строки 569–577

```
573 Если (_busy.fetch_or(_waitBit, std::memory_order_release))
575   Вызывает _WaitUntilNotSending()
```

<a id="sym-761104"></a>

## TfNotice::_DelivererBase::_CastNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 583 · function

```
ToNoticeType const * TfNotice::_DelivererBase::_CastNotice(FromNoticeType const * from)
```

AST · строки 583–597

```
586 Если (TF_DEV_BUILD)
587   Если (!dynamic_cast<ToNoticeType const *>(from))
588     Объявляет — ToNoticeType const *castNotice = TfSafeDynamic_cast<ToNoticeType const *>(from);
592     Вызывает TfNotice::_VerifyFailedCast(typeid(ToNoticeType), *from, castNotice)
596 Возвращает static_cast<ToNoticeType const *>(from)
```

<a id="sym-761105"></a>

## TfNotice::_DelivererBase::_WaitUntilNotSending

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 601 · prototype

```
void TfNotice::_DelivererBase::_WaitUntilNotSending()
```

Комментарий исходника

```
Wait until there are no sends in progress.
```

<a id="sym-761106"></a>

## TfNotice::_StandardDeliverer::~_StandardDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 620 · function

```
TfNotice::_StandardDeliverer::~_StandardDeliverer()
```

AST · строки 620–620

```
620 Пустое тело функции.
```

<a id="sym-761107"></a>

## TfNotice::_StandardDeliverer::GetNoticeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 622 · function

```
TfType TfNotice::_StandardDeliverer::GetNoticeType() const
```

AST · строки 622–629

```
623 Операция — typedef typename Derived::NoticeType NoticeType;
624 Объявляет — TfType ret = TfType::Find<NoticeType>();
625 Если (ret.IsUnknown())
626   Вызывает TF_FATAL_ERROR("notice type " + ArchGetDemangled<NoticeType>() + " undefined in the TfType system")
628 Возвращает ret
```

<a id="sym-761108"></a>

## TfNotice::_StandardDeliverer::Delivers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 631 · function

```
bool TfNotice::_StandardDeliverer::Delivers(TfType const & noticeType,TfWeakBase const * sender) const
```

AST · строки 631–637

```
633 Объявляет — Derived const *derived = this->AsDerived();
634 Возвращает noticeType.IsA(GetNoticeType()) && !derived->_sender.IsInvalid() && sender && derived->_sender.GetWeakBase() == sender
```

<a id="sym-761109"></a>

## TfNotice::_StandardDeliverer::GetSenderWeakBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 639 · function

```
TfWeakBase const * TfNotice::_StandardDeliverer::GetSenderWeakBase() const
```

AST · строки 639–642

```
640 Объявляет — Derived const *derived = this->AsDerived();
641 Возвращает derived->_sender ? derived->_sender.GetWeakBase() : 0
```

<a id="sym-761110"></a>

## TfNotice::_StandardDeliverer::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 644 · function

```
_DelivererBase * TfNotice::_StandardDeliverer::Clone() const
```

AST · строки 644–650

```
645 Объявляет — Derived const *derived = this->AsDerived();
646 Возвращает new Derived(derived->_listener, derived->_method, derived->_sender, GetNoticeType())
```

<a id="sym-761111"></a>

## TfNotice::_StandardDeliverer::_SendToListenerImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 653 · function

```
bool TfNotice::_StandardDeliverer::_SendToListenerImpl(const TfNotice & notice,const TfType & noticeType,const TfWeakBase * sender,const void * senderUniqueId,const std::type_info & senderType,const std::vector<TfNotice::WeakProbePtr> & probes)
```

AST с фрагментами · строки 653–693

```
660 Объявляет — Derived *derived = this->AsDerived();
661 Операция — typedef typename Derived::ListenerType ListenerType;
662 Операция — typedef typename Derived::NoticeType NoticeType;
663 Объявляет — ListenerType *listener = get_pointer(derived->_listener);
665 Если (listener && !derived->_sender.IsInvalid())
667   Объявляет — std::optional<TfScoped<>> endDeliveryScope;
668   Если (ARCH_UNLIKELY(!probes.empty()))
669     Объявляет — TfWeakBase const *senderWeakBase = GetSenderWeakBase(), *listenerWeakBase = derived->_listener.GetWeakBase();
671     Вызывает _BeginDelivery(notice, senderWeakBase, senderWeakBase ? senderType : typeid(void), listenerWeakBase, typeid(ListenerType), probes)
679     Вызывает endDeliveryScope.emplace([this, &probes]() { _EndDelivery(probes); })
684   Вызывает derived-> _InvokeListenerMethod(listener, *_CastNotice<NoticeType>(&notice), noticeType, sender, senderUniqueId, senderType)
690   Возвращает true
692 Возвращает false
```

<a id="sym-761112"></a>

## TfNotice::_StandardDeliverer::_SendToListenerImpl::__anon74303fa90202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 679 · function

```
TfNotice::_StandardDeliverer::_SendToListenerImpl::__anon74303fa90202()
```

Лямбда AST · строки 679–681

```
679 Захват лямбды — [this, &probes]
680 Вызывает _EndDelivery(probes)
```

<a id="sym-761113"></a>

## TfNotice::_StandardDeliverer::AsDerived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 696 · function

```
Derived * TfNotice::_StandardDeliverer::AsDerived()
```

AST · строки 696–698

```
697 Возвращает static_cast<Derived *>(this)
```

<a id="sym-761114"></a>

## TfNotice::_StandardDeliverer::AsDerived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 700 · function

```
Derived const * TfNotice::_StandardDeliverer::AsDerived() const
```

AST · строки 700–702

```
701 Возвращает static_cast<Derived const *>(this)
```

<a id="sym-761115"></a>

## TfNotice::_Deliverer::_Deliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 715 · function

```
TfNotice::_Deliverer::_Deliverer(LPtr const & listener,MethodPtr const & methodPtr,SPtr const & sender=SPtr (),TfType const & noticeType=TfType ())
```

AST · строки 715–723

```
719 Инициализирует — : _listener(listener) , _sender(sender) , _method(methodPtr)
722 Пустое тело функции.
```

<a id="sym-761116"></a>

## TfNotice::_Deliverer::_InvokeListenerMethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 725 · function

```
void TfNotice::_Deliverer::_InvokeListenerMethod(ListenerType * listener,const NoticeType & notice,const TfType & noticeType,const TfWeakBase *,const void *,const std::type_info &)
```

AST с фрагментами · строки 725–733

```
732 Вызывает (listener->*_method)(notice)
```

<a id="sym-761117"></a>

## TfNotice::_RawDeliverer::_RawDeliverer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 749 · function

```
TfNotice::_RawDeliverer::_RawDeliverer(LPtr const & listener,MethodPtr const & methodPtr,TfAnyWeakPtr const & sender,TfType const & noticeType)
```

AST · строки 749–758

```
753 Инициализирует — : _noticeType(noticeType), _listener(listener), _method(methodPtr), _sender(sender)
757 Пустое тело функции.
```

<a id="sym-761118"></a>

## TfNotice::_RawDeliverer::GetNoticeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 760 · function

```
TfType TfNotice::_RawDeliverer::GetNoticeType() const
```

AST · строки 760–762

```
761 Возвращает _noticeType
```

<a id="sym-761119"></a>

## TfNotice::_RawDeliverer::_InvokeListenerMethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 764 · function

```
void TfNotice::_RawDeliverer::_InvokeListenerMethod(ListenerType * listener,const NoticeType & notice,const TfType & noticeType,const TfWeakBase * sender,const void * senderUniqueId,const std::type_info & senderType)
```

AST с фрагментами · строки 764–774

```
771 Вызывает (listener->*_method)(notice, noticeType, const_cast<TfWeakBase *>(sender), senderUniqueId, senderType)
```

<a id="sym-761120"></a>

## TfNotice::_DelivererWithSender::_DelivererWithSender

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 795 · function

```
TfNotice::_DelivererWithSender::_DelivererWithSender(LPtr const & listener,MethodPtr const & methodPtr,SPtr const & sender,TfType const & noticeType=TfType ())
```

AST · строки 795–803

```
799 Инициализирует — : _listener(listener), _sender(sender), _method(methodPtr)
802 Пустое тело функции.
```

<a id="sym-761121"></a>

## TfNotice::_DelivererWithSender::_InvokeListenerMethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 805 · function

```
void TfNotice::_DelivererWithSender::_InvokeListenerMethod(ListenerType * listener,const NoticeType & notice,const TfType & noticeType,const TfWeakBase * sender,const void *,const std::type_info &)
```

AST с фрагментами · строки 805–816

```
812 Объявляет — SenderType *deliveredSender = static_cast<SenderType *>(const_cast<TfWeakBase *>(sender));
814 Объявляет — SPtr deliveredSPtr(deliveredSender);
815 Вызывает (listener->*_method)(notice, deliveredSPtr)
```

<a id="sym-761122"></a>

## TfNotice::_Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 826 · prototype

```
TF_API Key TfNotice::_Register(_DelivererBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-761123"></a>

## TfNotice::_VerifyFailedCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 829 · prototype

```
TF_API void TfNotice::_VerifyFailedCast(const std::type_info & toType,const TfNotice & notice,const TfNotice * castNotice)
```

Реализация для этой записи пока не установлена.

<a id="sym-761124"></a>

## TfNotice::_Send

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 834 · prototype

```
TF_API size_t TfNotice::_Send(const TfWeakBase * sender,const void * senderUniqueId,const std::type_info & senderType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761125"></a>

## TfNotice::_SendWithType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 838 · prototype

```
TF_API size_t TfNotice::_SendWithType(const TfType & noticeType,const TfWeakBase * sender,const void * senderUniqueId,const std::type_info & senderType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761126"></a>

## TfNotice::Send

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/notice.h, строка 852 · function

```
size_t TfNotice::Send(SenderPtr const & s) const
```

AST с фрагментами · строки 852–858

```
854 Объявляет — const TfWeakBase *senderWeakBase = s ? s.GetWeakBase() : NULL;
855 Возвращает _Send(senderWeakBase, senderWeakBase ? s.GetUniqueIdentifier() : 0, senderWeakBase ? typeid(typename SenderPtr::DataType) : typeid(void))
```

<a id="sym-761127"></a>

## Tf_IsOstreamable_Impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 39 · function

```
decltype(std::declval<std::ostream &> ()<<std::declval<T> (),bool ()) Tf_IsOstreamable_Impl(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–43

```
42 Возвращает true
```

<a id="sym-761128"></a>

## Tf_IsOstreamable_Impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 46 · function

```
bool Tf_IsOstreamable_Impl(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–48

```
47 Возвращает false
```

<a id="sym-761129"></a>

## Tf_IsOstreamable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 51 · function

```
bool Tf_IsOstreamable()
```

AST · строки 51–53

```
52 Возвращает Tf_IsOstreamable_Impl<T>(0)
```

<a id="sym-761130"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 59 · function

```
std::enable_if<PXR_NS::Tf_IsOstreamable<T> (),std::ostream &>::type operator <<(std::ostream & out,const TfSmallVector<T,N> & v)
```

AST · строки 59–67

```
61 Операция — out << "[ "
62 Перебор — for (auto const &obj: v)
63   Операция — out << obj << " "
64 Операция — out << "]"
66 Возвращает out
```

<a id="sym-761131"></a>

## std::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 79 · function

```
std::enable_if<PXR_NS::Tf_IsOstreamable<T> (),std::ostream &>::type std::operator <<(std::ostream & out,const std::vector<T> & v)
```

AST · строки 79–87

```
81 Операция — out << "[ "
82 Перебор — for (auto const &obj: v)
83   Операция — out << obj << " "
84 Операция — out << "]"
86 Возвращает out
```

<a id="sym-761132"></a>

## std::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 93 · function

```
std::enable_if<PXR_NS::Tf_IsOstreamable<T> (),std::ostream &>::type std::operator <<(std::ostream & out,const std::set<T> & v)
```

AST · строки 93–101

```
95 Операция — out << "( "
96 Перебор — for (auto const &obj: v)
97   Операция — out << obj << " "
98 Операция — out << ")"
100 Возвращает out
```

<a id="sym-761133"></a>

## std::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 107 · function

```
std::enable_if<PXR_NS::Tf_IsOstreamable<T> (),std::ostream &>::type std::operator <<(std::ostream & out,const std::list<T> & l)
```

AST · строки 107–115

```
109 Операция — out << "{ "
110 Перебор — for (auto const &obj: l)
111   Операция — out << obj << " "
112 Операция — out << "}"
114 Возвращает out
```

<a id="sym-761134"></a>

## std::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 122 · function

```
std::enable_if<PXR_NS::Tf_IsOstreamable<K> ()&& PXR_NS::Tf_IsOstreamable<M> (),std::ostream &>::type std::operator <<(std::ostream & out,const PXR_NS::TfHashMap<K,M,H,C,A> & h)
```

AST · строки 122–129

```
124 Операция — out << "< "
125 Перебор — for (auto const &p: h)
126   Операция — out << "<" << p.first << ": " << p.second << "> "
127 Операция — out << ">"
128 Возвращает out
```

<a id="sym-761135"></a>

## std::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/ostreamMethods.h, строка 136 · function

```
std::enable_if<PXR_NS::Tf_IsOstreamable<K> ()&& PXR_NS::Tf_IsOstreamable<M> (),std::ostream &>::type std::operator <<(std::ostream & out,const std::map<K,M> & h)
```

AST · строки 136–143

```
138 Операция — out << "< "
139 Перебор — for (auto const &p: h)
140   Операция — out << "<" << p.first << ": " << p.second << "> "
141 Операция — out << ">"
142 Возвращает out
```

<a id="sym-761136"></a>

## TfRealPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 41 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_API std::string TfRealPath(std::string const & path,bool allowInaccessibleSuffix=false,std::string * error=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-761137"></a>

## TfNormPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 56 · prototype

```
TF_API std::string TfNormPath(std::string const & path,bool stripDriveSpecifier=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-761138"></a>

## TfFindLongestAccessiblePrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 79 · prototype

```
TF_API std::string::size_type TfFindLongestAccessiblePrefix(std::string const & path,std::string * error=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-761139"></a>

## TfAbsPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 89 · prototype

```
TF_API std::string TfAbsPath(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-761140"></a>

## TfGetExtension

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 106 · prototype

```
TF_API std::string TfGetExtension(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-761141"></a>

## TfReadLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 111 · prototype

```
TF_API std::string TfReadLink(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-761142"></a>

## TfIsRelativePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 115 · prototype

```
TF_API bool TfIsRelativePath(std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-761143"></a>

## TfGlob

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 125 · prototype

```
TF_API std::vector<std::string> TfGlob(std::vector<std::string> const & paths,unsigned int flags=ARCH_GLOB_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-761144"></a>

## TfGlob

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pathUtils.h, строка 135 · prototype

```
TF_API std::vector<std::string> TfGlob(std::string const & path,unsigned int flags=ARCH_GLOB_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-761145"></a>

## TfPatternMatcher::TfPatternMatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 37 · prototype

```
TF_API TfPatternMatcher::TfPatternMatcher()
```

Комментарий исходника

```
Construct an empty (invalid) TfPatternMatcher.
```

<a id="sym-761146"></a>

## TfPatternMatcher::TfPatternMatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 39 · prototype

```
TF_API TfPatternMatcher::TfPatternMatcher(TfPatternMatcher &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761147"></a>

## TfPatternMatcher::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 40 · prototype

```
TF_API TfPatternMatcher & TfPatternMatcher::operator =(TfPatternMatcher &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-761148"></a>

## TfPatternMatcher::TfPatternMatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 46 · prototype

```
TF_API TfPatternMatcher::TfPatternMatcher(const std::string & pattern,bool caseSensitive=false,bool isGlob=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-761149"></a>

## TfPatternMatcher::~TfPatternMatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 51 · prototype

```
TF_API TfPatternMatcher::~TfPatternMatcher()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-761150"></a>

## TfPatternMatcher::GetInvalidReason

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 54 · prototype

```
TF_API std::string TfPatternMatcher::GetInvalidReason() const
```

Комментарий исходника

```
If \a IsValid() returns true, this will return the reason why (if any).
```

<a id="sym-761151"></a>

## TfPatternMatcher::IsCaseSensitive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 58 · function

```
bool TfPatternMatcher::IsCaseSensitive() const
```

AST · строки 58–60

```
59 Возвращает _caseSensitive
```

<a id="sym-761152"></a>

## TfPatternMatcher::IsGlobPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 64 · function

```
bool TfPatternMatcher::IsGlobPattern() const
```

AST · строки 64–66

```
65 Возвращает _isGlob
```

<a id="sym-761153"></a>

## TfPatternMatcher::GetPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 69 · function

```
TF_API const std::string & TfPatternMatcher::GetPattern() const
```

Границы Ctags · строки 69–71

```
70 Возвращает _pattern
```

<a id="sym-761154"></a>

## TfPatternMatcher::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 75 · prototype

```
TF_API bool TfPatternMatcher::IsValid() const
```

Комментарий исходника

```
Returns true if the matcher has a valid pattern.  Note that empty
patterns are considered invalid.  This will cause a compile of
```

<a id="sym-761155"></a>

## TfPatternMatcher::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 89 · prototype

```
TF_API bool TfPatternMatcher::Match(const std::string & query,std::string * errorMsg=NULL) const
```

Комментарий исходника

```
Returns true if \a query matches the matcher's pattern.

If there is an error in matching and errorMsg is not NULL, it will be
set with the error message. If the matcher is not valid, this will
return false. Note that this will cause a compile of the matcher's
pattern if it was not already compiled.

\warning Unlike 'match' functions in other regular expression
libraries, this method does not implicitly anchor the pattern. If a
partial match is not acceptable, it is necessary to anchor the pattern
passed to the constructor, e.g. "^mypattern$".
```

<a id="sym-761156"></a>

## TfPatternMatcher::SetIsCaseSensitive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 93 · prototype

```
TF_API void TfPatternMatcher::SetIsCaseSensitive(bool sensitive)
```

Комментарий исходника

```
Set this matcher to match case-sensitively or not.
```

<a id="sym-761157"></a>

## TfPatternMatcher::SetIsGlobPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 99 · prototype

```
TF_API void TfPatternMatcher::SetIsGlobPattern(bool isGlob)
```

Комментарий исходника

```
Set this matcher to treat its pattern as a glob pattern. Currently,
this means that the pattern will be transformed by replacing all
instances of '.' with '\.', '*' with '.*', and '?' with '.', in that
order before being compiled as a normal regular expression.
```

<a id="sym-761158"></a>

## TfPatternMatcher::SetPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 102 · prototype

```
TF_API void TfPatternMatcher::SetPattern(const std::string & pattern)
```

Комментарий исходника

```
Set the pattern that this matcher will use to match against.
```

<a id="sym-761159"></a>

## TfPatternMatcher::_Compile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/patternMatcher.h, строка 105 · prototype

```
void TfPatternMatcher::_Compile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-761160"></a>

## Tf_IsPow2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 20 · function

```
PXR_NAMESPACE_OPEN_SCOPE bool Tf_IsPow2(uintptr_t val)
```

AST · строки 20–22

```
21 Возвращает val && !(val & (val - 1))
```

<a id="sym-761161"></a>

## TfPointerAndBits::_GetAlign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 53 · function

```
uintptr_t TfPointerAndBits::_GetAlign()
```

AST · строки 53–55

```
54 Возвращает _AlignOf<T, std::is_abstract<T>::value>::value
```

<a id="sym-761162"></a>

## TfPointerAndBits::_SupportsAtLeastOneBit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 57 · function

```
bool TfPointerAndBits::_SupportsAtLeastOneBit()
```

AST · строки 57–59

```
58 Возвращает _GetAlign() > 1 && Tf_IsPow2(_GetAlign())
```

<a id="sym-761163"></a>

## TfPointerAndBits::TfPointerAndBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 64 · function

```
TfPointerAndBits::TfPointerAndBits()
```

AST · строки 64–67

```
64 Инициализирует — : _ptrAndBits(0)
65 Операция — static_assert(_SupportsAtLeastOneBit(), "T's alignment does not support any bits");
```

<a id="sym-761164"></a>

## TfPointerAndBits::TfPointerAndBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 70 · function

```
TfPointerAndBits::TfPointerAndBits(T * p,uintptr_t bits=0)
```

AST · строки 70–75

```
71 Инициализирует — : _ptrAndBits(_Combine(p, bits))
73 Операция — static_assert(_SupportsAtLeastOneBit(), "T's alignment does not support any bits");
```

<a id="sym-761165"></a>

## TfPointerAndBits::GetMaxValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 77 · function

```
uintptr_t TfPointerAndBits::GetMaxValue()
```

AST · строки 77–79

```
78 Возвращает _GetAlign() - 1
```

<a id="sym-761166"></a>

## TfPointerAndBits::GetNumBitsValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 81 · function

```
uintptr_t TfPointerAndBits::GetNumBitsValues()
```

Возвращает результат _GetAlign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает _GetAlign()
```

<a id="sym-761167"></a>

## TfPointerAndBits::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 86 · function

```
TfPointerAndBits & TfPointerAndBits::operator =(T * ptr)
```

Границы Ctags · строки 86–89

```
87 Вызывает _SetPtr(ptr)
88 Возвращает *this
```

<a id="sym-761168"></a>

## TfPointerAndBits::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 92 · function

```
T * TfPointerAndBits::operator ->() const
```

Возвращает результат _GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает _GetPtr()
```

<a id="sym-761169"></a>

## TfPointerAndBits::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 97 · function

```
T & TfPointerAndBits::operator *() const
```

Границы Ctags · строки 97–99

```
98 Возвращает *_GetPtr()
```

<a id="sym-761170"></a>

## TfPointerAndBits::BitsAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 103 · function

```
Integral TfPointerAndBits::BitsAs() const
```

AST с фрагментами · строки 103–110

```
104 Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_FORCING_TO_BOOL // XXX: http://bug/DEV-16691 ARCH_PRAGMA_MAYBE_UNINITIALIZED return static_cast<Integral>(_GetBits());
109 Операция — ARCH_PRAGMA_POP
```

<a id="sym-761171"></a>

## TfPointerAndBits::SetBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 114 · function

```
void TfPointerAndBits::SetBits(Integral val)
```

AST · строки 114–116

```
115 Вызывает _SetBits(static_cast<uintptr_t>(val))
```

<a id="sym-761172"></a>

## TfPointerAndBits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 119 · function

```
void TfPointerAndBits::Set(T * ptr)
```

Передаёт управление _SetPtr с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает _SetPtr(ptr)
```

<a id="sym-761173"></a>

## TfPointerAndBits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 125 · function

```
void TfPointerAndBits::Set(T * ptr,Integral val)
```

AST · строки 125–127

```
126 Записывает в _ptrAndBits значение _Combine(ptr, val)
```

<a id="sym-761174"></a>

## TfPointerAndBits::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 130 · function

```
T * TfPointerAndBits::Get() const
```

Возвращает результат _GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает _GetPtr()
```

<a id="sym-761175"></a>

## TfPointerAndBits::GetLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 139 · function

```
uintptr_t TfPointerAndBits::GetLiteral() const
```

Возвращает результат _AsInt с аргументами _ptrAndBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает _AsInt(_ptrAndBits)
```

<a id="sym-761176"></a>

## TfPointerAndBits::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 144 · function

```
void TfPointerAndBits::Swap(TfPointerAndBits & other)
```

AST · строки 144–146

```
145 Вызывает ::std::swap(_ptrAndBits, other._ptrAndBits)
```

<a id="sym-761177"></a>

## TfPointerAndBits::_GetBitMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 149 · function

```
uintptr_t TfPointerAndBits::_GetBitMask() const
```

Возвращает результат GetMaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает GetMaxValue()
```

<a id="sym-761178"></a>

## TfPointerAndBits::_Combine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 154 · function

```
T * TfPointerAndBits::_Combine(T * p,uintptr_t bits) const
```

AST · строки 154–156

```
155 Возвращает _AsPtr(_AsInt(p) | (bits & _GetBitMask()))
```

<a id="sym-761179"></a>

## TfPointerAndBits::_AsInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 160 · function

```
uintptr_t TfPointerAndBits::_AsInt(T * p) const
```

AST · строки 160–162

```
161 Возвращает (uintptr_t)p
```

<a id="sym-761180"></a>

## TfPointerAndBits::_AsPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 166 · function

```
T * TfPointerAndBits::_AsPtr(uintptr_t i) const
```

AST · строки 166–168

```
167 Возвращает (T *)i
```

<a id="sym-761181"></a>

## TfPointerAndBits::_GetPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 171 · function

```
T * TfPointerAndBits::_GetPtr() const
```

AST · строки 171–173

```
172 Возвращает _AsPtr(_AsInt(_ptrAndBits) & ~_GetBitMask())
```

<a id="sym-761182"></a>

## TfPointerAndBits::_SetPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 176 · function

```
void TfPointerAndBits::_SetPtr(T * p)
```

AST · строки 176–178

```
177 Записывает в _ptrAndBits значение _Combine(p, _GetBits())
```

<a id="sym-761183"></a>

## TfPointerAndBits::_GetBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 181 · function

```
uintptr_t TfPointerAndBits::_GetBits() const
```

AST · строки 181–183

```
182 Возвращает _AsInt(_ptrAndBits) & _GetBitMask()
```

<a id="sym-761184"></a>

## TfPointerAndBits::_SetBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pointerAndBits.h, строка 186 · function

```
void TfPointerAndBits::_SetBits(uintptr_t bits)
```

AST · строки 186–188

```
187 Записывает в _ptrAndBits значение _Combine(_GetPtr(), bits)
```

<a id="sym-761185"></a>

## pxr_CLI::CLI::enums::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 203 · function

```
std::ostream & pxr_CLI::CLI::enums::operator <<(std::ostream & in,const T & item)
```

Границы Ctags · строки 203–206

```
205 Возвращает in << static_cast<typename std::underlying_type<T>::type>(item)
```

<a id="sym-761186"></a>

## pxr_CLI::CLI::detail::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 219 · prototype

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::split(const std::string & s,char delim)
```

[Разбор связанной реализации](symbols-0762.md#sym-761220)

Комментарий исходника

```
Based on http://stackoverflow.com/questions/236129/split-a-string-in-c
Split a string by a delim
```

<a id="sym-761187"></a>

## pxr_CLI::CLI::detail::join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 222 · function

```
std::string pxr_CLI::CLI::detail::join(const T & v,std::string delim=",")
```

AST · строки 222–232

```
223 Объявляет — std::ostringstream s;
224 Объявляет — auto beg = std::begin(v);
225 Объявляет — auto end = std::end(v);
226 Если (beg != end)
227   Операция — s << *beg++
228 Цикл с условием — while(beg != end)
229   Операция — s << delim << *beg++
231 Возвращает s.str()
```

<a id="sym-761188"></a>

## pxr_CLI::CLI::detail::join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 238 · function

```
std::string pxr_CLI::CLI::detail::join(const T & v,Callable func,std::string delim=",")
```

AST · строки 238–252

```
239 Объявляет — std::ostringstream s;
240 Объявляет — auto beg = std::begin(v);
241 Объявляет — auto end = std::end(v);
242 Объявляет — auto loc = s.tellp();
243 Цикл с условием — while(beg != end)
244   Объявляет — auto nloc = s.tellp();
245   Если (nloc > loc)
246     Операция — s << delim
247     Записывает в loc значение nloc
249   Операция — s << func(*beg++)
251 Возвращает s.str()
```

<a id="sym-761189"></a>

## pxr_CLI::CLI::detail::rjoin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 255 · function

```
std::string pxr_CLI::CLI::detail::rjoin(const T & v,std::string delim=",")
```

AST · строки 255–263

```
256 Объявляет — std::ostringstream s;
257 Цикл — for(std::size_t start = 0; start < v.size(); start++)
258   Если (start > 0)
259     Операция — s << delim
260   Операция — s << v[v.size() - start - 1]
262 Возвращает s.str()
```

<a id="sym-761190"></a>

## pxr_CLI::CLI::detail::ltrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 268 · prototype

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::ltrim(std::string & str)
```

[Разбор связанной реализации](symbols-0762.md#sym-761221)

Комментарий исходника

```
Trim whitespace from left of string
```

<a id="sym-761191"></a>

## pxr_CLI::CLI::detail::ltrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 271 · prototype

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::ltrim(std::string & str,const std::string & filter)
```

[Разбор связанной реализации](symbols-0762.md#sym-761223)

Комментарий исходника

```
Trim anything from left of string
```

<a id="sym-761192"></a>

## pxr_CLI::CLI::detail::rtrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 274 · prototype

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::rtrim(std::string & str)
```

[Разбор связанной реализации](symbols-0762.md#sym-761225)

Комментарий исходника

```
Trim whitespace from right of string
```

<a id="sym-761193"></a>

## pxr_CLI::CLI::detail::rtrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 277 · prototype

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::rtrim(std::string & str,const std::string & filter)
```

[Разбор связанной реализации](symbols-0762.md#sym-761227)

Комментарий исходника

```
Trim anything from right of string
```

<a id="sym-761194"></a>

## pxr_CLI::CLI::detail::trim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 280 · function

```
std::string & pxr_CLI::CLI::detail::trim(std::string & str)
```

Границы Ctags · строки 280–280

```
280 Возвращает ltrim(rtrim(str))
```

<a id="sym-761195"></a>

## pxr_CLI::CLI::detail::trim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 283 · function

```
std::string & pxr_CLI::CLI::detail::trim(std::string & str,const std::string filter)
```

Границы Ctags · строки 283–283

```
283 Возвращает ltrim(rtrim(str, filter), filter)
```

<a id="sym-761196"></a>

## pxr_CLI::CLI::detail::trim_copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 286 · function

```
std::string pxr_CLI::CLI::detail::trim_copy(const std::string & str)
```

AST · строки 286–289

```
287 Объявляет — std::string s = str;
288 Возвращает trim(s)
```

<a id="sym-761197"></a>

## pxr_CLI::CLI::detail::remove_quotes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 292 · prototype

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::remove_quotes(std::string & str)
```

[Разбор связанной реализации](symbols-0762.md#sym-761229)

Комментарий исходника

```
remove quotes at the front and back of a string either '"' or '\''
```

<a id="sym-761198"></a>

## pxr_CLI::CLI::detail::fix_newlines

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 298 · prototype

```
CLI11_INLINE std::string pxr_CLI::CLI::detail::fix_newlines(const std::string & leader,std::string input)
```

[Разбор связанной реализации](symbols-0762.md#sym-761230)

Комментарий исходника

```
Add a leader to the beginning of all new lines (nothing is added
at the start of the first line). `"; "` would be for ini files

Can't use Regex, or this would be a subs.
```

<a id="sym-761199"></a>

## pxr_CLI::CLI::detail::trim_copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 301 · function

```
std::string pxr_CLI::CLI::detail::trim_copy(const std::string & str,const std::string & filter)
```

AST · строки 301–304

```
302 Объявляет — std::string s = str;
303 Возвращает trim(s, filter)
```

<a id="sym-761200"></a>

## pxr_CLI::CLI::detail::format_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 307 · prototype

```
CLI11_INLINE std::ostream & pxr_CLI::CLI::detail::format_help(std::ostream & out,std::string name,const std::string & description,std::size_t wid)
```

[Разбор связанной реализации](symbols-0762.md#sym-761231)

<a id="sym-761201"></a>

## pxr_CLI::CLI::detail::format_aliases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 310 · prototype

```
CLI11_INLINE std::ostream & pxr_CLI::CLI::detail::format_aliases(std::ostream & out,const std::vector<std::string> & aliases,std::size_t wid)
```

[Разбор связанной реализации](symbols-0762.md#sym-761232)

Комментарий исходника

```
Print subcommand aliases
```

<a id="sym-761202"></a>

## pxr_CLI::CLI::detail::valid_first_char

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 314 · function

```
bool pxr_CLI::CLI::detail::valid_first_char(T c)
```

AST · строки 314–314

```
314 Возвращает ((c != '-') && (c != '!') && (c != ' ') && c != '\n')
```

<a id="sym-761203"></a>

## pxr_CLI::CLI::detail::valid_later_char

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 317 · function

```
bool pxr_CLI::CLI::detail::valid_later_char(T c)
```

AST · строки 317–322

```
321 Возвращает ((c != '=') && (c != ':') && (c != '{') && (c != ' ') && c != '\n')
```

<a id="sym-761204"></a>

## pxr_CLI::CLI::detail::valid_name_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 325 · prototype

```
CLI11_INLINE bool pxr_CLI::CLI::detail::valid_name_string(const std::string & str)
```

[Разбор связанной реализации](symbols-0762.md#sym-761233)

Комментарий исходника

```
Verify an option/subcommand name
```

<a id="sym-761205"></a>

## pxr_CLI::CLI::detail::valid_alias_name_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 328 · function

```
bool pxr_CLI::CLI::detail::valid_alias_name_string(const std::string & str)
```

AST · строки 328–331

```
329 Объявляет — static const std::string badChars(std::string("\n") + '\0');
330 Возвращает (str.find_first_of(badChars) == std::string::npos)
```

<a id="sym-761206"></a>

## pxr_CLI::CLI::detail::is_separator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 334 · function

```
bool pxr_CLI::CLI::detail::is_separator(const std::string & str)
```

AST · строки 334–337

```
335 Объявляет — static const std::string sep("%%");
336 Возвращает (str.empty() || str == sep)
```

<a id="sym-761207"></a>

## pxr_CLI::CLI::detail::isalpha

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 340 · function

```
bool pxr_CLI::CLI::detail::isalpha(const std::string & str)
```

AST · строки 340–342

```
341 Возвращает std::all_of(str.begin(), str.end(), [](char c) { return std::isalpha(c, std::locale()); })
```

<a id="sym-761208"></a>

## pxr_CLI::CLI::detail::isalpha::__anon06fa16e40102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 341 · function

```
pxr_CLI::CLI::detail::isalpha::__anon06fa16e40102(char c)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — []
341 Возвращает std::isalpha(c, std::locale())
```

<a id="sym-761209"></a>

## pxr_CLI::CLI::detail::to_lower

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 345 · function

```
std::string pxr_CLI::CLI::detail::to_lower(std::string str)
```

AST · строки 345–350

```
346 Вызывает std::transform(std::begin(str), std::end(str), std::begin(str), [](const std::string::value_type &x) { return std::tolower(x, std::locale()); })
349 Возвращает str
```

<a id="sym-761210"></a>

## pxr_CLI::CLI::detail::to_lower::__anon06fa16e40202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 346 · function

```
pxr_CLI::CLI::detail::to_lower::__anon06fa16e40202(const std::string::value_type &x)
```

Лямбда AST · строки 346–348

```
346 Захват лямбды — []
347 Возвращает std::tolower(x, std::locale())
```

<a id="sym-761211"></a>

## pxr_CLI::CLI::detail::remove_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 353 · function

```
std::string pxr_CLI::CLI::detail::remove_underscore(std::string str)
```

AST · строки 353–356

```
354 Вызывает str.erase(std::remove(std::begin(str), std::end(str), '_'), std::end(str))
355 Возвращает str
```

<a id="sym-761212"></a>

## pxr_CLI::CLI::detail::find_and_replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 359 · prototype

```
CLI11_INLINE std::string pxr_CLI::CLI::detail::find_and_replace(std::string str,std::string from,std::string to)
```

[Разбор связанной реализации](symbols-0762.md#sym-761234)

Комментарий исходника

```
Find and replace a substring with another substring
```

<a id="sym-761213"></a>

## pxr_CLI::CLI::detail::has_default_flag_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 362 · function

```
bool pxr_CLI::CLI::detail::has_default_flag_values(const std::string & flags)
```

AST · строки 362–364

```
363 Возвращает (flags.find_first_of("{!") != std::string::npos)
```

<a id="sym-761214"></a>

## pxr_CLI::CLI::detail::remove_default_flag_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 366 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::detail::remove_default_flag_values(std::string & flags)
```

[Разбор связанной реализации](symbols-0762.md#sym-761235)

<a id="sym-761215"></a>

## pxr_CLI::CLI::detail::find_member

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 369 · prototype

```
CLI11_INLINE std::ptrdiff_t pxr_CLI::CLI::detail::find_member(std::string name,const std::vector<std::string> names,bool ignore_case=false,bool ignore_underscore=false)
```

[Разбор связанной реализации](symbols-0762.md#sym-761236)

Комментарий исходника

```
Check if a string is a member of a list of strings and optionally ignore case or ignore underscores
```

<a id="sym-761216"></a>

## pxr_CLI::CLI::detail::find_and_modify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 376 · function

```
std::string pxr_CLI::CLI::detail::find_and_modify(std::string str,std::string trigger,Callable modify)
```

AST · строки 376–382

```
377 Объявляет — std::size_t start_pos = 0;
378 Цикл с условием — while((start_pos = str.find(trigger, start_pos)) != std::string::npos)
379   Записывает в start_pos значение modify(str, start_pos)
381 Возвращает str
```

<a id="sym-761217"></a>

## pxr_CLI::CLI::detail::split_up

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 386 · prototype

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::split_up(std::string str,char delimiter='\0')
```

[Разбор связанной реализации](symbols-0762.md#sym-761240)

Комментарий исходника

```
Split a string '"one two" "three"' into 'one two', 'three'
Quote characters can be ` ' or "
```

<a id="sym-761218"></a>

## pxr_CLI::CLI::detail::escape_detect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 392 · prototype

```
CLI11_INLINE std::size_t pxr_CLI::CLI::detail::escape_detect(std::string & str,std::size_t offset)
```

[Разбор связанной реализации](symbols-0762.md#sym-761242)

Комментарий исходника

```
This function detects an equal or colon followed by an escaped quote after an argument
then modifies the string to replace the equality with a space.  This is needed
to allow the split up function to work properly and is intended to be used with the find_and_modify function
the return value is the offset+1 which is required by the find_and_modify function.
```

<a id="sym-761219"></a>

## pxr_CLI::CLI::detail::add_quotes_if_needed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 395 · prototype

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::add_quotes_if_needed(std::string & str)
```

[Разбор связанной реализации](symbols-0762.md#sym-761243)

Комментарий исходника

```
Add quotes if the string contains spaces
```

<a id="sym-761220"></a>

## pxr_CLI::CLI::detail::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 403 · function

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::split(const std::string & s,char delim)
```

Границы Ctags · строки 403–417

```
404 Объявляет — std::vector<std::string> elems;
406 Если (s.empty())
407   Вызывает elems.emplace_back()
408 Иначе
409   Объявляет — std::stringstream ss;
410   Вызывает ss.str(s)
411   Объявляет — std::string item;
412   Цикл с условием — while(std::getline(ss, item, delim))
413     Вызывает elems.push_back(item)
416 Возвращает elems
```

<a id="sym-761221"></a>

## pxr_CLI::CLI::detail::ltrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 419 · function

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::ltrim(std::string & str)
```

Границы Ctags · строки 419–423

```
420 Объявляет — auto it = std::find_if(str.begin(), str.end(), [](char ch) { return !std::isspace<char>(ch, std::locale()); });
421 Вызывает str.erase(str.begin(), it)
422 Возвращает str
```

<a id="sym-761222"></a>

## pxr_CLI::CLI::detail::ltrim::__anon06fa16e40302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 420 · function

```
pxr_CLI::CLI::detail::ltrim::__anon06fa16e40302(char ch)
```

Лямбда AST · строки 420–420

```
420 Захват лямбды — []
420 Возвращает !std::isspace<char>(ch, std::locale())
```

<a id="sym-761223"></a>

## pxr_CLI::CLI::detail::ltrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 425 · function

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::ltrim(std::string & str,const std::string & filter)
```

Границы Ctags · строки 425–429

```
426 Объявляет — auto it = std::find_if(str.begin(), str.end(), [&filter](char ch) { return filter.find(ch) == std::string::npos; });
427 Вызывает str.erase(str.begin(), it)
428 Возвращает str
```

<a id="sym-761224"></a>

## pxr_CLI::CLI::detail::ltrim::__anon06fa16e40402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 426 · function

```
pxr_CLI::CLI::detail::ltrim::__anon06fa16e40402(char ch)
```

Лямбда AST · строки 426–426

```
426 Захват лямбды — [&filter]
426 Возвращает filter.find(ch) == std::string::npos
```

<a id="sym-761225"></a>

## pxr_CLI::CLI::detail::rtrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 431 · function

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::rtrim(std::string & str)
```

Границы Ctags · строки 431–435

```
432 Объявляет — auto it = std::find_if(str.rbegin(), str.rend(), [](char ch) { return !std::isspace<char>(ch, std::locale()); });
433 Вызывает str.erase(it.base(), str.end())
434 Возвращает str
```

<a id="sym-761226"></a>

## pxr_CLI::CLI::detail::rtrim::__anon06fa16e40502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 432 · function

```
pxr_CLI::CLI::detail::rtrim::__anon06fa16e40502(char ch)
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — []
432 Возвращает !std::isspace<char>(ch, std::locale())
```

<a id="sym-761227"></a>

## pxr_CLI::CLI::detail::rtrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 437 · function

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::rtrim(std::string & str,const std::string & filter)
```

Границы Ctags · строки 437–442

```
438 Объявляет — auto it = std::find_if(str.rbegin(), str.rend(), [&filter](char ch) { return filter.find(ch) == std::string::npos; });
440 Вызывает str.erase(it.base(), str.end())
441 Возвращает str
```

<a id="sym-761228"></a>

## pxr_CLI::CLI::detail::rtrim::__anon06fa16e40602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 439 · function

```
pxr_CLI::CLI::detail::rtrim::__anon06fa16e40602(char ch)
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — [&filter]
439 Возвращает filter.find(ch) == std::string::npos
```

<a id="sym-761229"></a>

## pxr_CLI::CLI::detail::remove_quotes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 444 · function

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::remove_quotes(std::string & str)
```

Границы Ctags · строки 444–452

```
445 Если (str.length() > 1 && (str.front() == '"' || str.front() == '\''))
446   Если (str.front() == str.back())
447     Вызывает str.pop_back()
448     Вызывает str.erase(str.begin(), str.begin() + 1)
451 Возвращает str
```

<a id="sym-761230"></a>

## pxr_CLI::CLI::detail::fix_newlines

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 454 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::detail::fix_newlines(const std::string & leader,std::string input)
```

Границы Ctags · строки 454–464

```
455 Объявляет — std::string::size_type n = 0;
456 Цикл с условием — while(n != std::string::npos && n < input.size())
457   Записывает в n значение input.find('\n', n)
458   Если (n != std::string::npos)
459     Записывает в input значение input.substr(0, n + 1) + leader + input.substr(n + 1)
460     Обновляет n операцией += с leader.size()
463 Возвращает input
```

<a id="sym-761231"></a>

## pxr_CLI::CLI::detail::format_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 467 · function

```
CLI11_INLINE std::ostream & pxr_CLI::CLI::detail::format_help(std::ostream & out,std::string name,const std::string & description,std::size_t wid)
```

AST · строки 467–482

```
468 Записывает в name значение "  " + name
469 Операция — out << std::setw(static_cast<int>(wid)) << std::left << name
470 Если (!description.empty())
471   Если (name.length() >= wid)
472     Операция — out << "\n" << std::setw(static_cast<int>(wid)) << ""
473   Перебор — for(const char c : description)
474     Вызывает out.put(c)
475     Если (c == '\n')
476       Операция — out << std::setw(static_cast<int>(wid)) << ""
480 Операция — out << "\n"
481 Возвращает out
```

<a id="sym-761232"></a>

## pxr_CLI::CLI::detail::format_aliases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 484 · function

```
CLI11_INLINE std::ostream & pxr_CLI::CLI::detail::format_aliases(std::ostream & out,const std::vector<std::string> & aliases,std::size_t wid)
```

Границы Ctags · строки 484–499

```
485 Если (!aliases.empty())
486   Операция — out << std::setw(static_cast<int>(wid)) << "     aliases: "
487   Объявляет — bool front = true;
488   Перебор — for(const auto &alias : aliases)
489     Если (!front)
490       Операция — out << ", "
491     Иначе
492       Записывает в front значение false
494     Операция — out << detail::fix_newlines("              ", alias)
496   Операция — out << "\n"
498 Возвращает out
```

<a id="sym-761233"></a>

## pxr_CLI::CLI::detail::valid_name_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 501 · function

```
CLI11_INLINE bool pxr_CLI::CLI::detail::valid_name_string(const std::string & str)
```

AST · строки 501–510

```
502 Если (str.empty() || !valid_first_char(str[0]))
503   Возвращает false
505 Объявляет — auto e = str.end();
506 Цикл — for(auto c = str.begin() + 1; c != e; ++c)
507   Если (!valid_later_char(*c))
508     Возвращает false
509 Возвращает true
```

<a id="sym-761234"></a>

## pxr_CLI::CLI::detail::find_and_replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 512 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::detail::find_and_replace(std::string str,std::string from,std::string to)
```

Границы Ctags · строки 512–522

```
514 Объявляет — std::size_t start_pos = 0;
516 Цикл с условием — while((start_pos = str.find(from, start_pos)) != std::string::npos)
517   Вызывает str.replace(start_pos, from.length(), to)
518   Обновляет start_pos операцией += с to.length()
521 Возвращает str
```

<a id="sym-761235"></a>

## pxr_CLI::CLI::detail::remove_default_flag_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 524 · function

```
CLI11_INLINE void pxr_CLI::CLI::detail::remove_default_flag_values(std::string & flags)
```

AST · строки 524–535

```
525 Объявляет — auto loc = flags.find_first_of('{', 2);
526 Цикл с условием — while(loc != std::string::npos)
527   Объявляет — auto finish = flags.find_first_of("},", loc + 1);
528   Если ((finish != std::string::npos) && (flags[finish] == '}'))
529     Вызывает flags.erase(flags.begin() + static_cast<std::ptrdiff_t>(loc), flags.begin() + static_cast<std::ptrdiff_t>(finish) + 1)
532   Записывает в loc значение flags.find_first_of('{', loc + 1)
534 Вызывает flags.erase(std::remove(flags.begin(), flags.end(), '!'), flags.end())
```

<a id="sym-761236"></a>

## pxr_CLI::CLI::detail::find_member

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 538 · function

```
CLI11_INLINE std::ptrdiff_t pxr_CLI::CLI::detail::find_member(std::string name,const std::vector<std::string> names,bool ignore_case,bool ignore_underscore)
```

AST · строки 538–563

```
539 Объявляет — auto it = std::end(names);
540 Если (ignore_case)
541   Если (ignore_underscore)
542     Записывает в name значение detail::to_lower(detail::remove_underscore(name))
543     Записывает в it значение std::find_if(std::begin(names), std::end(names), [&name](std::string local_name) { return detail::to_lower(detail::remove_underscore(local_name)) == name; })
546   Иначе
547     Записывает в name значение detail::to_lower(name)
548     Записывает в it значение std::find_if(std::begin(names), std::end(names), [&name](std::string local_name) { return detail::to_lower(local_name) == name; })
553 Иначе
553   Если (ignore_underscore)
554     Записывает в name значение detail::remove_underscore(name)
555     Записывает в it значение std::find_if(std::begin(names), std::end(names), [&name](std::string local_name) { return detail::remove_underscore(local_name) == name; })
558   Иначе
559     Записывает в it значение std::find(std::begin(names), std::end(names), name)
562 Возвращает (it != std::end(names)) ? (it - std::begin(names)) : (-1)
```

<a id="sym-761237"></a>

## pxr_CLI::CLI::detail::find_member::__anon06fa16e40702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 543 · function

```
pxr_CLI::CLI::detail::find_member::__anon06fa16e40702(std::string local_name)
```

Лямбда AST · строки 543–545

```
543 Захват лямбды — [&name]
544 Возвращает detail::to_lower(detail::remove_underscore(local_name)) == name
```

<a id="sym-761238"></a>

## pxr_CLI::CLI::detail::find_member::__anon06fa16e40802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 548 · function

```
pxr_CLI::CLI::detail::find_member::__anon06fa16e40802(std::string local_name)
```

Лямбда AST · строки 548–550

```
548 Захват лямбды — [&name]
549 Возвращает detail::to_lower(local_name) == name
```

<a id="sym-761239"></a>

## pxr_CLI::CLI::detail::find_member::__anon06fa16e40902

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 555 · function

```
pxr_CLI::CLI::detail::find_member::__anon06fa16e40902(std::string local_name)
```

Лямбда AST · строки 555–557

```
555 Захват лямбды — [&name]
556 Возвращает detail::remove_underscore(local_name) == name
```

<a id="sym-761240"></a>

## pxr_CLI::CLI::detail::split_up

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 565 · function

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::split_up(std::string str,char delimiter)
```

Границы Ctags · строки 565–615

```
567 Объявляет — const std::string delims("\'\"`");
568 Объявляет — auto find_ws = [delimiter](char ch) { return (delimiter == '\0') ? std::isspace<char>(ch, std::locale()) : (ch == delimiter); };
571 Вызывает trim(str)
573 Объявляет — std::vector<std::string> output;
574 Объявляет — bool embeddedQuote = false;
575 Объявляет — char keyChar = ' ';
576 Цикл с условием — while(!str.empty())
577   Если (delims.find_first_of(str[0]) != std::string::npos)
578     Записывает в keyChar значение str[0]
579     Объявляет — auto end = str.find_first_of(keyChar, 1);
580     Цикл с условием — while((end != std::string::npos) && (str[end - 1] == '\\'))
581       Записывает в end значение str.find_first_of(keyChar, end + 1)
582       Записывает в embeddedQuote значение true
584     Если (end != std::string::npos)
585       Вызывает output.push_back(str.substr(1, end - 1))
586       Если (end + 2 < str.size())
587         Записывает в str значение str.substr(end + 2)
588       Иначе
589         Вызывает str.clear()
592     Иначе
593       Вызывает output.push_back(str.substr(1))
594       Записывает в str значение ""
596   Иначе
597     Объявляет — auto it = std::find_if(std::begin(str), std::end(str), find_ws);
598     Если (it != std::end(str))
599       Объявляет — std::string value = std::string(str.begin(), it);
600       Вызывает output.push_back(value)
601       Записывает в str значение std::string(it + 1, str.end())
602     Иначе
603       Вызывает output.push_back(str)
604       Записывает в str значение ""
608   Если (embeddedQuote)
609     Записывает в output.back() значение find_and_replace(output.back(), std::string("\\") + keyChar, std::string(1, keyChar))
610     Записывает в embeddedQuote значение false
612   Вызывает trim(str)
614 Возвращает output
```

<a id="sym-761241"></a>

## pxr_CLI::CLI::detail::split_up::__anon06fa16e40a02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 568 · function

```
pxr_CLI::CLI::detail::split_up::__anon06fa16e40a02(char ch)
```

Лямбда AST · строки 568–570

```
568 Захват лямбды — [delimiter]
569 Возвращает (delimiter == '\0') ? std::isspace<char>(ch, std::locale()) : (ch == delimiter)
```

<a id="sym-761242"></a>

## pxr_CLI::CLI::detail::escape_detect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 617 · function

```
CLI11_INLINE std::size_t pxr_CLI::CLI::detail::escape_detect(std::string & str,std::size_t offset)
```

Границы Ctags · строки 617–627

```
618 Объявляет — auto next = str[offset + 1];
619 Если ((next == '\"') || (next == '\'') || (next == '`'))
620   Объявляет — auto astart = str.find_last_of("-/ \"\'`", offset - 1);
621   Если (astart != std::string::npos)
622     Если (str[astart] == ((str[offset] == '=') ? '-' : '/'))
623       Записывает в str[offset] значение ' '
626 Возвращает offset + 1
```

<a id="sym-761243"></a>

## pxr_CLI::CLI::detail::add_quotes_if_needed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 629 · function

```
CLI11_INLINE std::string & pxr_CLI::CLI::detail::add_quotes_if_needed(std::string & str)
```

Границы Ctags · строки 629–638

```
630 Если ((str.front() != '"' && str.front() != '\'') || str.front() != str.back())
631   Объявляет — char quote = str.find('"') < str.find('\'') ? '\'' : '"';
632   Если (str.find(' ') != std::string::npos)
633     Вызывает str.insert(0, 1, quote)
634     Вызывает str.append(1, quote)
637 Возвращает str
```

<a id="sym-761244"></a>

## pxr_CLI::CLI::Error::get_exit_code

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 696 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Error::get_exit_code() const
```

AST · строки 696–696

```
696 Возвращает actual_exit_code
```

<a id="sym-761245"></a>

## pxr_CLI::CLI::Error::get_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 698 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Error::get_name() const
```

Границы Ctags · строки 698–698

```
698 Возвращает error_name
```

<a id="sym-761246"></a>

## pxr_CLI::CLI::Error::Error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 700 · function

```
pxr_CLI::CLI::Error::Error(std::string name,std::string msg,int exit_code=static_cast<int> (ExitCodes::BaseClass))
```

AST · строки 700–701

```
701 Инициализирует — : runtime_error(msg), actual_exit_code(exit_code), error_name(std::move(name))
701 Пустое тело функции.
```

<a id="sym-761247"></a>

## pxr_CLI::CLI::Error::Error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 703 · function

```
pxr_CLI::CLI::Error::Error(std::string name,std::string msg,ExitCodes exit_code)
```

AST · строки 703–703

```
703 Инициализирует — : Error(name, msg, static_cast<int>(exit_code))
703 Пустое тело функции.
```

<a id="sym-761248"></a>

## pxr_CLI::CLI::IncorrectConstruction::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 715 · function

```
pxr_CLI::CLI::IncorrectConstruction::CLI11_ERROR_DEF(ConstructionError,IncorrectConstruction)
```

Возвращает результат IncorrectConstruction с аргументами name + ": Flags cannot be positional". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 715–719

```
718 Возвращает IncorrectConstruction(name + ": Flags cannot be positional")
```

<a id="sym-761249"></a>

## pxr_CLI::CLI::IncorrectConstruction::Set0Opt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 720 · function

```
IncorrectConstruction pxr_CLI::CLI::IncorrectConstruction::Set0Opt(std::string name)
```

Возвращает результат IncorrectConstruction с аргументами name + ": Cannot set 0 expected, use a flag instead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–722

```
721 Возвращает IncorrectConstruction(name + ": Cannot set 0 expected, use a flag instead")
```

<a id="sym-761250"></a>

## pxr_CLI::CLI::IncorrectConstruction::SetFlag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 723 · function

```
IncorrectConstruction pxr_CLI::CLI::IncorrectConstruction::SetFlag(std::string name)
```

Возвращает результат IncorrectConstruction с аргументами name + ": Cannot set an expected number for flags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–725

```
724 Возвращает IncorrectConstruction(name + ": Cannot set an expected number for flags")
```

<a id="sym-761251"></a>

## pxr_CLI::CLI::IncorrectConstruction::ChangeNotVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 726 · function

```
IncorrectConstruction pxr_CLI::CLI::IncorrectConstruction::ChangeNotVector(std::string name)
```

Возвращает результат IncorrectConstruction с аргументами name + ": You can only change the expected arguments for vectors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–728

```
727 Возвращает IncorrectConstruction(name + ": You can only change the expected arguments for vectors")
```

<a id="sym-761252"></a>

## pxr_CLI::CLI::IncorrectConstruction::AfterMultiOpt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 729 · function

```
IncorrectConstruction pxr_CLI::CLI::IncorrectConstruction::AfterMultiOpt(std::string name)
```

Возвращает результат IncorrectConstruction с аргументами  name + ": You can't change expected arguments after you've changed the multi option policy!". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
730 Возвращает IncorrectConstruction( name + ": You can't change expected arguments after you've changed the multi option policy!")
```

<a id="sym-761253"></a>

## pxr_CLI::CLI::IncorrectConstruction::MissingOption

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 733 · function

```
IncorrectConstruction pxr_CLI::CLI::IncorrectConstruction::MissingOption(std::string name)
```

Возвращает результат IncorrectConstruction с аргументами "Option " + name + " is not defined". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–735

```
734 Возвращает IncorrectConstruction("Option " + name + " is not defined")
```

<a id="sym-761254"></a>

## pxr_CLI::CLI::IncorrectConstruction::MultiOptionPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 736 · function

```
IncorrectConstruction pxr_CLI::CLI::IncorrectConstruction::MultiOptionPolicy(std::string name)
```

Возвращает результат IncorrectConstruction с аргументами name + ": multi_option_policy only works for flags and exact value options". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–738

```
737 Возвращает IncorrectConstruction(name + ": multi_option_policy only works for flags and exact value options")
```

<a id="sym-761255"></a>

## pxr_CLI::CLI::BadNameString::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 743 · function

```
pxr_CLI::CLI::BadNameString::CLI11_ERROR_DEF(ConstructionError,BadNameString)
```

Возвращает результат BadNameString с аргументами "Invalid one char name: " + name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 743–745

```
745 Возвращает BadNameString("Invalid one char name: " + name)
```

<a id="sym-761256"></a>

## pxr_CLI::CLI::BadNameString::BadLongName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 746 · function

```
BadNameString pxr_CLI::CLI::BadNameString::BadLongName(std::string name)
```

Возвращает результат BadNameString с аргументами "Bad long name: " + name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–746

```
746 Возвращает BadNameString("Bad long name: " + name)
```

<a id="sym-761257"></a>

## pxr_CLI::CLI::BadNameString::DashesOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 747 · function

```
BadNameString pxr_CLI::CLI::BadNameString::DashesOnly(std::string name)
```

Возвращает результат BadNameString с аргументами "Must have a name, not just dashes: " + name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–749

```
748 Возвращает BadNameString("Must have a name, not just dashes: " + name)
```

<a id="sym-761258"></a>

## pxr_CLI::CLI::BadNameString::MultiPositionalNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 750 · function

```
BadNameString pxr_CLI::CLI::BadNameString::MultiPositionalNames(std::string name)
```

Возвращает результат BadNameString с аргументами "Only one positional name allowed, remove: " + name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–752

```
751 Возвращает BadNameString("Only one positional name allowed, remove: " + name)
```

<a id="sym-761259"></a>

## pxr_CLI::CLI::OptionAlreadyAdded::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 757 · function

```
pxr_CLI::CLI::OptionAlreadyAdded::CLI11_ERROR_DEF(ConstructionError,OptionAlreadyAdded)
```

Границы Ctags · строки 757–759

```
759 Пустое тело функции.
```

<a id="sym-761260"></a>

## pxr_CLI::CLI::OptionAlreadyAdded::Requires

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 760 · function

```
OptionAlreadyAdded pxr_CLI::CLI::OptionAlreadyAdded::Requires(std::string name,std::string other)
```

AST · строки 760–762

```
761 Возвращает {name + " requires " + other, ExitCodes::OptionAlreadyAdded}
```

<a id="sym-761261"></a>

## pxr_CLI::CLI::OptionAlreadyAdded::Excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 763 · function

```
OptionAlreadyAdded pxr_CLI::CLI::OptionAlreadyAdded::Excludes(std::string name,std::string other)
```

AST · строки 763–765

```
764 Возвращает {name + " excludes " + other, ExitCodes::OptionAlreadyAdded}
```

<a id="sym-761262"></a>

## pxr_CLI::CLI::Success::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 779 · function

```
pxr_CLI::CLI::Success::CLI11_ERROR_DEF(ParseError,Success)
```

Границы Ctags · строки 779–780

```
780 Пустое тело функции.
```

<a id="sym-761263"></a>

## pxr_CLI::CLI::CallForHelp::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 785 · function

```
pxr_CLI::CLI::CallForHelp::CLI11_ERROR_DEF(Success,CallForHelp)
```

Границы Ctags · строки 785–786

```
786 Пустое тело функции.
```

<a id="sym-761264"></a>

## pxr_CLI::CLI::CallForAllHelp::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 791 · function

```
pxr_CLI::CLI::CallForAllHelp::CLI11_ERROR_DEF(Success,CallForAllHelp)
```

Границы Ctags · строки 791–793

```
793 Пустое тело функции.
```

<a id="sym-761265"></a>

## pxr_CLI::CLI::CallForVersion::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 798 · function

```
pxr_CLI::CLI::CallForVersion::CLI11_ERROR_DEF(Success,CallForVersion)
```

Границы Ctags · строки 798–800

```
800 Пустое тело функции.
```

<a id="sym-761266"></a>

## pxr_CLI::CLI::RuntimeError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 805 · function

```
pxr_CLI::CLI::RuntimeError::CLI11_ERROR_DEF(ParseError,RuntimeError)
```

Границы Ctags · строки 805–806

```
806 Пустое тело функции.
```

<a id="sym-761267"></a>

## pxr_CLI::CLI::FileError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 811 · function

```
pxr_CLI::CLI::FileError::CLI11_ERROR_DEF(ParseError,FileError)
```

Границы Ctags · строки 811–813

```
813 Возвращает FileError(name + " was not readable (missing?)")
```

<a id="sym-761268"></a>

## pxr_CLI::CLI::ConversionError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 818 · function

```
pxr_CLI::CLI::ConversionError::CLI11_ERROR_DEF(ParseError,ConversionError)
```

Границы Ctags · строки 818–821

```
821 Пустое тело функции.
```

<a id="sym-761269"></a>

## pxr_CLI::CLI::ConversionError::ConversionError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 822 · function

```
pxr_CLI::CLI::ConversionError::ConversionError(std::string name,std::vector<std::string> results)
```

AST · строки 822–823

```
823 Инициализирует — : ConversionError("Could not convert: " + name + " = " + detail::join(results))
823 Пустое тело функции.
```

<a id="sym-761270"></a>

## pxr_CLI::CLI::ConversionError::TooManyInputsFlag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 824 · function

```
ConversionError pxr_CLI::CLI::ConversionError::TooManyInputsFlag(std::string name)
```

Возвращает результат ConversionError с аргументами name + ": too many inputs for a flag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–826

```
825 Возвращает ConversionError(name + ": too many inputs for a flag")
```

<a id="sym-761271"></a>

## pxr_CLI::CLI::ConversionError::TrueFalse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 827 · function

```
ConversionError pxr_CLI::CLI::ConversionError::TrueFalse(std::string name)
```

Возвращает результат ConversionError с аргументами name + ": Should be true/false or a number". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–829

```
828 Возвращает ConversionError(name + ": Should be true/false or a number")
```

<a id="sym-761272"></a>

## pxr_CLI::CLI::ValidationError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 834 · function

```
pxr_CLI::CLI::ValidationError::CLI11_ERROR_DEF(ParseError,ValidationError)
```

Границы Ctags · строки 834–836

```
836 Пустое тело функции.
```

<a id="sym-761273"></a>

## pxr_CLI::CLI::RequiredError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 841 · function

```
pxr_CLI::CLI::RequiredError::CLI11_ERROR_DEF(ParseError,RequiredError)
```

Границы Ctags · строки 841–842

```
842 Пустое тело функции.
```

<a id="sym-761274"></a>

## pxr_CLI::CLI::RequiredError::Subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 843 · function

```
RequiredError pxr_CLI::CLI::RequiredError::Subcommand(std::size_t min_subcom)
```

AST · строки 843–848

```
844 Если (min_subcom == 1)
845   Возвращает RequiredError("A subcommand")
847 Возвращает {"Requires at least " + std::to_string(min_subcom) + " subcommands", ExitCodes::RequiredError}
```

<a id="sym-761275"></a>

## pxr_CLI::CLI::RequiredError::Option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 850 · function

```
RequiredError pxr_CLI::CLI::RequiredError::Option(std::size_t min_option,std::size_t max_option,std::size_t used,const std::string & option_list)
```

AST · строки 850–871

```
851 Если ((min_option == 1) && (max_option == 1) && (used == 0))
852   Возвращает RequiredError("Exactly 1 option from [" + option_list + "]")
853 Если ((min_option == 1) && (max_option == 1) && (used > 1))
854   Возвращает {"Exactly 1 option from [" + option_list + "] is required and " + std::to_string(used) + " were given", ExitCodes::RequiredError}
858 Если ((min_option == 1) && (used == 0))
859   Возвращает RequiredError("At least 1 option from [" + option_list + "]")
860 Если (used < min_option)
861   Возвращает {"Requires at least " + std::to_string(min_option) + " options used and only " + std::to_string(used) + "were given from [" + option_list + "]", ExitCodes::RequiredError}
865 Если (max_option == 1)
866   Возвращает {"Requires at most 1 options be given from [" + option_list + "]", ExitCodes::RequiredError}
868 Возвращает {"Requires at most " + std::to_string(max_option) + " options be used and " + std::to_string(used) + "were given from [" + option_list + "]", ExitCodes::RequiredError}
```

<a id="sym-761276"></a>

## pxr_CLI::CLI::ArgumentMismatch::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 876 · function

```
pxr_CLI::CLI::ArgumentMismatch::CLI11_ERROR_DEF(ParseError,ArgumentMismatch)
```

Границы Ctags · строки 876–883

```
883 Пустое тело функции.
```

<a id="sym-761277"></a>

## pxr_CLI::CLI::ArgumentMismatch::AtLeast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 885 · function

```
ArgumentMismatch pxr_CLI::CLI::ArgumentMismatch::AtLeast(std::string name,int num,std::size_t received)
```

AST · строки 885–888

```
886 Возвращает ArgumentMismatch(name + ": At least " + std::to_string(num) + " required but received " + std::to_string(received))
```

<a id="sym-761278"></a>

## pxr_CLI::CLI::ArgumentMismatch::AtMost

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 889 · function

```
ArgumentMismatch pxr_CLI::CLI::ArgumentMismatch::AtMost(std::string name,int num,std::size_t received)
```

AST · строки 889–892

```
890 Возвращает ArgumentMismatch(name + ": At Most " + std::to_string(num) + " required but received " + std::to_string(received))
```

<a id="sym-761279"></a>

## pxr_CLI::CLI::ArgumentMismatch::TypedAtLeast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 893 · function

```
ArgumentMismatch pxr_CLI::CLI::ArgumentMismatch::TypedAtLeast(std::string name,int num,std::string type)
```

AST · строки 893–895

```
894 Возвращает ArgumentMismatch(name + ": " + std::to_string(num) + " required " + type + " missing")
```

<a id="sym-761280"></a>

## pxr_CLI::CLI::ArgumentMismatch::FlagOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 896 · function

```
ArgumentMismatch pxr_CLI::CLI::ArgumentMismatch::FlagOverride(std::string name)
```

Возвращает результат ArgumentMismatch с аргументами name + " was given a disallowed flag override". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–898

```
897 Возвращает ArgumentMismatch(name + " was given a disallowed flag override")
```

<a id="sym-761281"></a>

## pxr_CLI::CLI::ArgumentMismatch::PartialType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 899 · function

```
ArgumentMismatch pxr_CLI::CLI::ArgumentMismatch::PartialType(std::string name,int num,std::string type)
```

AST · строки 899–902

```
900 Возвращает ArgumentMismatch(name + ": " + type + " only partially specified: " + std::to_string(num) + " required for each element")
```

<a id="sym-761282"></a>

## pxr_CLI::CLI::RequiresError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 907 · function

```
pxr_CLI::CLI::RequiresError::CLI11_ERROR_DEF(ParseError,RequiresError)
```

Границы Ctags · строки 907–909

```
909 Пустое тело функции.
```

<a id="sym-761283"></a>

## pxr_CLI::CLI::ExcludesError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 914 · function

```
pxr_CLI::CLI::ExcludesError::CLI11_ERROR_DEF(ParseError,ExcludesError)
```

Границы Ctags · строки 914–916

```
916 Пустое тело функции.
```

<a id="sym-761284"></a>

## pxr_CLI::CLI::ExtrasError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 921 · function

```
pxr_CLI::CLI::ExtrasError::CLI11_ERROR_DEF(ParseError,ExtrasError)
```

Границы Ctags · строки 921–926

```
926 Пустое тело функции.
```

<a id="sym-761285"></a>

## pxr_CLI::CLI::ExtrasError::ExtrasError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 927 · function

```
pxr_CLI::CLI::ExtrasError::ExtrasError(const std::string & name,std::vector<std::string> args)
```

AST · строки 927–932

```
928 Инициализирует — : ExtrasError(name, (args.size() > 1 ? "The following arguments were not expected: " : "The following argument was not expected: ") + detail::rjoin(args, " "), ExitCodes::ExtrasError)
932 Пустое тело функции.
```

<a id="sym-761286"></a>

## pxr_CLI::CLI::ConfigError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 937 · function

```
pxr_CLI::CLI::ConfigError::CLI11_ERROR_DEF(ParseError,ConfigError)
```

Возвращает результат ConfigError с аргументами "INI was not able to parse " + item. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 937–939

```
939 Возвращает ConfigError("INI was not able to parse " + item)
```

<a id="sym-761287"></a>

## pxr_CLI::CLI::ConfigError::NotConfigurable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 940 · function

```
ConfigError pxr_CLI::CLI::ConfigError::NotConfigurable(std::string item)
```

Возвращает результат ConfigError с аргументами item + ": This option is not allowed in a configuration file". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–942

```
941 Возвращает ConfigError(item + ": This option is not allowed in a configuration file")
```

<a id="sym-761288"></a>

## pxr_CLI::CLI::InvalidError::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 947 · function

```
pxr_CLI::CLI::InvalidError::CLI11_ERROR_DEF(ParseError,InvalidError)
```

Границы Ctags · строки 947–950

```
949 Пустое тело функции.
```

<a id="sym-761289"></a>

## pxr_CLI::CLI::OptionNotFound::CLI11_ERROR_DEF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 964 · function

```
pxr_CLI::CLI::OptionNotFound::CLI11_ERROR_DEF(Error,OptionNotFound)
```

Границы Ctags · строки 964–965

```
965 Пустое тело функции.
```

<a id="sym-761290"></a>

## pxr_CLI::CLI::detail::pair_adaptor::first

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1055 · function

```
decltype(std::forward<Q> (pair_value)) pxr_CLI::CLI::detail::pair_adaptor::first(Q && pair_value)
```

AST · строки 1055–1057

```
1056 Возвращает std::forward<Q>(pair_value)
```

<a id="sym-761291"></a>

## pxr_CLI::CLI::detail::pair_adaptor::second

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1059 · function

```
decltype(std::forward<Q> (pair_value)) pxr_CLI::CLI::detail::pair_adaptor::second(Q && pair_value)
```

AST · строки 1059–1061

```
1060 Возвращает std::forward<Q>(pair_value)
```

<a id="sym-761292"></a>

## pxr_CLI::CLI::detail::pair_adaptor::first

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1076 · function

```
decltype(std::get<0> (std::forward<Q> (pair_value))) pxr_CLI::CLI::detail::pair_adaptor::first(Q && pair_value)
```

AST · строки 1076–1078

```
1077 Возвращает std::get<0>(std::forward<Q>(pair_value))
```

<a id="sym-761293"></a>

## pxr_CLI::CLI::detail::pair_adaptor::second

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1080 · function

```
decltype(std::get<1> (std::forward<Q> (pair_value))) pxr_CLI::CLI::detail::pair_adaptor::second(Q && pair_value)
```

AST · строки 1080–1082

```
1081 Возвращает std::get<1>(std::forward<Q>(pair_value))
```

<a id="sym-761294"></a>

## pxr_CLI::CLI::detail::is_direct_constructible::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1098 · prototype

```
decltype(TT{std::declval<CC>()} ,std::is_move_assignable<TT> ()) pxr_CLI::CLI::detail::is_direct_constructible::test(int,std::true_type)
```

Комментарий исходника

```
check for constructibility from a specific type and copy assignable used in the parse detection
```

<a id="sym-761295"></a>

## pxr_CLI::CLI::detail::is_direct_constructible::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1110 · prototype

```
std::false_type pxr_CLI::CLI::detail::is_direct_constructible::test(int,std::false_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-761296"></a>

## pxr_CLI::CLI::detail::is_direct_constructible::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1112 · prototype

```
std::false_type pxr_CLI::CLI::detail::is_direct_constructible::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-761297"></a>

## pxr_CLI::CLI::detail::is_ostreamable::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1126 · prototype

```
decltype(std::declval<SS &> ()<<std::declval<TT> (),std::true_type ()) pxr_CLI::CLI::detail::is_ostreamable::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-761298"></a>

## pxr_CLI::CLI::detail::is_ostreamable::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1128 · prototype

```
std::false_type pxr_CLI::CLI::detail::is_ostreamable::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-761299"></a>

## pxr_CLI::CLI::detail::is_istreamable::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1137 · prototype

```
decltype(std::declval<SS &> ()>> std::declval<TT &> (),std::true_type ()) pxr_CLI::CLI::detail::is_istreamable::test(int)
```

Комментарий исходника

```
Check for input streamability
```

<a id="sym-761300"></a>

## pxr_CLI::CLI::detail::is_istreamable::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1139 · prototype

```
std::false_type pxr_CLI::CLI::detail::is_istreamable::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-761301"></a>

## pxr_CLI::CLI::detail::is_complex::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1148 · prototype

```
decltype(std::declval<TT> ().real (),std::declval<TT> ().imag (),std::true_type ()) pxr_CLI::CLI::detail::is_complex::test(int)
```

Комментарий исходника

```
Check for complex
```

<a id="sym-761302"></a>

## pxr_CLI::CLI::detail::is_complex::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1150 · prototype

```
std::false_type pxr_CLI::CLI::detail::is_complex::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-761303"></a>

## pxr_CLI::CLI::detail::from_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1158 · function

```
bool pxr_CLI::CLI::detail::from_stream(const std::string & istring,T & obj)
```

AST · строки 1158–1163

```
1159 Объявляет — std::istringstream is;
1160 Вызывает is.str(istring)
1161 Операция — is >> obj
1162 Возвращает !is.fail() && !is.rdbuf()->in_avail()
```

<a id="sym-761304"></a>

## pxr_CLI::CLI::detail::from_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1166 · function

```
bool pxr_CLI::CLI::detail::from_stream(const std::string &,T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1166–1168

```
1167 Возвращает false
```

<a id="sym-761305"></a>

## pxr_CLI::CLI::detail::is_tuple_like::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1212 · prototype

```
decltype(std::tuple_size<typename std::decay<SS>::type>::value,std::true_type{}) pxr_CLI::CLI::detail::is_tuple_like::test(int)
```

Комментарий исходника

```
static auto test(int)
-> decltype(std::conditional<(std::tuple_size<SS>::value > 0), std::true_type, std::false_type>::type());
```

<a id="sym-761306"></a>

## pxr_CLI::CLI::detail::is_tuple_like::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1213 · prototype

```
std::false_type pxr_CLI::CLI::detail::is_tuple_like::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-761307"></a>

## pxr_CLI::CLI::detail::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1221 · function

```
decltype(std::forward<T> (value)) pxr_CLI::CLI::detail::to_string(T && value)
```

AST · строки 1221–1223

```
1222 Возвращает std::forward<T>(value)
```

<a id="sym-761308"></a>

## pxr_CLI::CLI::detail::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1229 · function

```
std::string pxr_CLI::CLI::detail::to_string(const T & value)
```

Возвращает результат std::string с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1231

```
1230 Возвращает std::string(value)
```

<a id="sym-761309"></a>

## pxr_CLI::CLI::detail::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1238 · function

```
std::string pxr_CLI::CLI::detail::to_string(T && value)
```

AST · строки 1238–1242

```
1239 Объявляет — std::stringstream stream;
1240 Операция — stream << value
1241 Возвращает stream.str()
```

<a id="sym-761310"></a>

## pxr_CLI::CLI::detail::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1249 · function

```
std::string pxr_CLI::CLI::detail::to_string(T &&)
```

AST · строки 1249–1251

```
1250 Возвращает {}
```

<a id="sym-761311"></a>

## pxr_CLI::CLI::detail::to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1258 · function

```
std::string pxr_CLI::CLI::detail::to_string(T && variable)
```

AST · строки 1258–1270

```
1259 Объявляет — auto cval = variable.begin();
1260 Объявляет — auto end = variable.end();
1261 Если (cval == end)
1262   Возвращает {"{}"}
1264 Объявляет — std::vector<std::string> defaults;
1265 Цикл с условием — while(cval != end)
1266   Вызывает defaults.emplace_back(CLI::detail::to_string(*cval))
1267   Операция — ++cval
1269 Возвращает {"[" + detail::join(defaults) + "]"}
```

<a id="sym-761312"></a>

## pxr_CLI::CLI::detail::checked_to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1277 · function

```
decltype(to_string (std::forward<T> (value))) pxr_CLI::CLI::detail::checked_to_string(T && value)
```

AST · строки 1277–1279

```
1278 Возвращает to_string(std::forward<T>(value))
```

<a id="sym-761313"></a>

## pxr_CLI::CLI::detail::checked_to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1286 · function

```
std::string pxr_CLI::CLI::detail::checked_to_string(T &&)
```

AST · строки 1286–1288

```
1287 Возвращает std::string{}
```

<a id="sym-761314"></a>

## pxr_CLI::CLI::detail::value_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1291 · function

```
std::string pxr_CLI::CLI::detail::value_string(const T & value)
```

Возвращает результат std::to_string с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1291–1293

```
1292 Возвращает std::to_string(value)
```

<a id="sym-761315"></a>

## pxr_CLI::CLI::detail::value_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1296 · function

```
std::string pxr_CLI::CLI::detail::value_string(const T & value)
```

AST · строки 1296–1298

```
1297 Возвращает std::to_string(static_cast<typename std::underlying_type<T>::type>(value))
```

<a id="sym-761316"></a>

## pxr_CLI::CLI::detail::value_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1302 · function

```
decltype(to_string (value)) pxr_CLI::CLI::detail::value_string(const T & value)
```

Возвращает результат to_string с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1304

```
1303 Возвращает to_string(value)
```

<a id="sym-761317"></a>

## pxr_CLI::CLI::detail::tuple_type_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1375 · function

```
std::enable_if<I==type_count_base<T>::value,int>::type pxr_CLI::CLI::detail::tuple_type_size()
```

AST · строки 1375–1377

```
1376 Возвращает 0
```

<a id="sym-761318"></a>

## pxr_CLI::CLI::detail::tuple_type_size_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1422 · function

```
std::enable_if<I==type_count_base<T>::value,int>::type pxr_CLI::CLI::detail::tuple_type_size_min()
```

AST · строки 1422–1424

```
1423 Возвращает 0
```

<a id="sym-761319"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1632 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1632–1634

```
1633 Возвращает "CHAR"
```

<a id="sym-761320"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1640 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1640–1642

```
1641 Возвращает "INT"
```

<a id="sym-761321"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1646 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1646–1648

```
1647 Возвращает "UINT"
```

<a id="sym-761322"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1655 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1655–1657

```
1656 Возвращает "FLOAT"
```

<a id="sym-761323"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1662 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1662–1664

```
1663 Возвращает "ENUM"
```

<a id="sym-761324"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1669 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1669–1671

```
1670 Возвращает "BOOLEAN"
```

<a id="sym-761325"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1676 · function

```
const char * pxr_CLI::CLI::detail::type_name()
```

AST · строки 1676–1678

```
1677 Возвращает "COMPLEX"
```

<a id="sym-761326"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1699 · prototype

```
std::string pxr_CLI::CLI::detail::type_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-761327"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1705 · function

```
std::string pxr_CLI::CLI::detail::type_name()
```

AST · строки 1705–1707

```
1706 Возвращает type_name<typename std::decay<typename std::tuple_element<0, T>::type>::type>()
```

<a id="sym-761328"></a>

## pxr_CLI::CLI::detail::tuple_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1711 · function

```
std::enable_if<I==type_count_base<T>::value,std::string>::type pxr_CLI::CLI::detail::tuple_name()
```

AST · строки 1711–1713

```
1712 Возвращает std::string{}
```

<a id="sym-761329"></a>

## pxr_CLI::CLI::detail::tuple_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1717 · function

```
std::enable_if<(I<type_count_base<T>::value),std::string>::type pxr_CLI::CLI::detail::tuple_name()
```

AST · строки 1717–1723

```
1718 Объявляет — auto str = std::string{type_name<typename std::decay<typename std::tuple_element<I, T>::type>::type>()} + ',' + tuple_name<T, I + 1>();
1720 Если (str.back() == ',')
1721   Вызывает str.pop_back()
1722 Возвращает str
```

<a id="sym-761330"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1729 · function

```
std::string pxr_CLI::CLI::detail::type_name()
```

AST · строки 1729–1733

```
1730 Объявляет — auto tname = std::string(1, '[') + tuple_name<T, 0>();
1731 Вызывает tname.push_back(']')
1732 Возвращает tname
```

<a id="sym-761331"></a>

## pxr_CLI::CLI::detail::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1740 · function

```
std::string pxr_CLI::CLI::detail::type_name()
```

AST · строки 1740–1742

```
1741 Возвращает type_name<typename T::value_type>()
```

<a id="sym-761332"></a>

## pxr_CLI::CLI::detail::integral_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1748 · function

```
bool pxr_CLI::CLI::detail::integral_conversion(const std::string & input,T & output)
```

AST · строки 1748–1765

```
1749 Если (input.empty())
1750   Возвращает false
1752 Объявляет — char *val = nullptr;
1753 Объявляет — std::uint64_t output_ll = std::strtoull(input.c_str(), &val, 0);
1754 Записывает в output значение static_cast<T>(output_ll)
1755 Если (val == (input.c_str() + input.size()) && static_cast<std::uint64_t>(output) == output_ll)
1756   Возвращает true
1758 Записывает в val значение nullptr
1759 Объявляет — std::int64_t output_sll = std::strtoll(input.c_str(), &val, 0);
1760 Если (val == (input.c_str() + input.size()))
1761   Записывает в output значение (output_sll < 0) ? static_cast<T>(0) : static_cast<T>(output_sll)
1762   Возвращает (static_cast<std::int64_t>(output) == output_sll)
1764 Возвращает false
```

<a id="sym-761333"></a>

## pxr_CLI::CLI::detail::integral_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1769 · function

```
bool pxr_CLI::CLI::detail::integral_conversion(const std::string & input,T & output)
```

AST · строки 1769–1785

```
1770 Если (input.empty())
1771   Возвращает false
1773 Объявляет — char *val = nullptr;
1774 Объявляет — std::int64_t output_ll = std::strtoll(input.c_str(), &val, 0);
1775 Записывает в output значение static_cast<T>(output_ll)
1776 Если (val == (input.c_str() + input.size()) && static_cast<std::int64_t>(output) == output_ll)
1777   Возвращает true
1779 Если (input == "true")
1781   Записывает в output значение static_cast<T>(1)
1782   Возвращает true
1784 Возвращает false
```

<a id="sym-761334"></a>

## pxr_CLI::CLI::detail::to_flag_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1788 · function

```
std::int64_t pxr_CLI::CLI::detail::to_flag_value(std::string val)
```

AST · строки 1788–1828

```
1789 Объявляет — static const std::string trueString("true");
1790 Объявляет — static const std::string falseString("false");
1791 Если (val == trueString)
1792   Возвращает 1
1794 Если (val == falseString)
1795   Возвращает -1
1797 Записывает в val значение detail::to_lower(val)
1798 Объявляет — std::int64_t ret = 0;
1799 Если (val.size() == 1)
1800   Если (val[0] >= '1' && val[0] <= '9')
1801     Возвращает (static_cast<std::int64_t>(val[0]) - '0')
1803   Выбор ветви — switch(val[0])
1804     Ветка '0'
1805     Ветка 'f'
1806     Ветка 'n'
1807     Ветка '-'
1808       Записывает в ret значение -1
1809       Выходит из ближайшего цикла или switch — break;
1810     Ветка 't'
1811     Ветка 'y'
1812     Ветка '+'
1813       Записывает в ret значение 1
1814       Выходит из ближайшего цикла или switch — break;
1815     Ветка default
1816       Выбрасывает исключение — throw std::invalid_argument("unrecognized character");
1818   Возвращает ret
1820 Если (val == trueString || val == "on" || val == "yes" || val == "enable")
1821   Записывает в ret значение 1
1822 Иначе
1822   Если (val == falseString || val == "off" || val == "no" || val == "disable")
1823     Записывает в ret значение -1
1824   Иначе
1825     Записывает в ret значение std::stoll(val)
1827 Возвращает ret
```

<a id="sym-761335"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1835 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

Возвращает результат integral_conversion с аргументами input, output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1835–1837

```
1836 Возвращает integral_conversion(input, output)
```

<a id="sym-761336"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1842 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1842–1848

```
1843 Если (input.size() == 1)
1844   Записывает в output значение static_cast<T>(input[0])
1845   Возвращает true
1847 Возвращает integral_conversion(input, output)
```

<a id="sym-761337"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1853 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1853–1866

```
1854 Защищённый блок — try
1855   Объявляет — auto out = to_flag_value(input);
1856   Записывает в output значение (out > 0)
1857   Возвращает true
1858   Обработчик исключения — catch(const std::invalid_argument &)
1859     Возвращает false
1860   Обработчик исключения — catch(const std::out_of_range &)
1863     Записывает в output значение (input[0] != '-')
1864     Возвращает true
```

<a id="sym-761338"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1871 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1871–1879

```
1872 Если (input.empty())
1873   Возвращает false
1875 Объявляет — char *val = nullptr;
1876 Объявляет — auto output_ld = std::strtold(input.c_str(), &val);
1877 Записывает в output значение static_cast<T>(output_ld)
1878 Возвращает val == (input.c_str() + input.size())
```

<a id="sym-761339"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1884 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1884–1911

```
1885 Операция — using XC = typename wrapped_type<T, double>::type;
1886 Объявляет — XC x{0.0}, y{0.0};
1887 Объявляет — auto str1 = input;
1888 Объявляет — bool worked = false;
1889 Объявляет — auto nloc = str1.find_last_of("+-");
1890 Если (nloc != std::string::npos && nloc > 0)
1891   Записывает в worked значение detail::lexical_cast(str1.substr(0, nloc), x)
1892   Записывает в str1 значение str1.substr(nloc)
1893   Если (str1.back() == 'i' || str1.back() == 'j')
1894     Вызывает str1.pop_back()
1895   Записывает в worked значение worked && detail::lexical_cast(str1, y)
1896 Иначе
1897   Если (str1.back() == 'i' || str1.back() == 'j')
1898     Вызывает str1.pop_back()
1899     Записывает в worked значение detail::lexical_cast(str1, y)
1900     Записывает в x значение XC{0}
1901   Иначе
1902     Записывает в worked значение detail::lexical_cast(str1, x)
1903     Записывает в y значение XC{0}
1906 Если (worked)
1907   Записывает в output значение T{x, y}
1908   Возвращает worked
1910 Возвращает from_stream(input, output)
```

<a id="sym-761340"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1916 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1916–1919

```
1917 Записывает в output значение input
1918 Возвращает true
```

<a id="sym-761341"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1925 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1925–1928

```
1926 Записывает в output значение T(input)
1927 Возвращает true
```

<a id="sym-761342"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1933 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1933–1940

```
1934 Объявляет — typename std::underlying_type<T>::type val;
1935 Если (!integral_conversion(input, val))
1936   Возвращает false
1938 Записывает в output значение static_cast<T>(val)
1939 Возвращает true
```

<a id="sym-761343"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1947 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1947–1954

```
1948 Объявляет — typename T::value_type val;
1949 Если (lexical_cast(input, val))
1950   Записывает в output значение val
1951   Возвращает true
1953 Возвращает from_stream(input, output)
```

<a id="sym-761344"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1960 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1960–1967

```
1961 Объявляет — typename T::value_type val;
1962 Если (lexical_cast(input, val))
1963   Записывает в output значение T{val}
1964   Возвращает true
1966 Возвращает from_stream(input, output)
```

<a id="sym-761345"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1973 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1973–1987

```
1974 Объявляет — int val = 0;
1975 Если (integral_conversion(input, val))
1976   Записывает в output значение T(val)
1977   Возвращает true
1980 Объявляет — double dval = 0.0;
1981 Если (lexical_cast(input, dval))
1982   Записывает в output значение T{dval}
1983   Возвращает true
1986 Возвращает from_stream(input, output)
```

<a id="sym-761346"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 1993 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 1993–2000

```
1994 Объявляет — int val = 0;
1995 Если (integral_conversion(input, val))
1996   Записывает в output значение T(val)
1997   Возвращает true
1999 Возвращает from_stream(input, output)
```

<a id="sym-761347"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2006 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 2006–2013

```
2007 Объявляет — double val = 0.0;
2008 Если (lexical_cast(input, val))
2009   Записывает в output значение T{val}
2010   Возвращает true
2012 Возвращает from_stream(input, output)
```

<a id="sym-761348"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2019 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 2019–2039

```
2020 Объявляет — int val = 0;
2021 Если (integral_conversion(input, val))
2022   Ветка препроцессора — #ifdef _MSC_VER
2023     Операция — #pragma warning(push)
2024     Операция — #pragma warning(disable : 4800)
2028   Записывает в output значение val
2029   Ветка препроцессора — #ifdef _MSC_VER
2030     Операция — #pragma warning(pop)
2032   Возвращает true
2037 Возвращает from_stream(input, output)
```

<a id="sym-761349"></a>

## pxr_CLI::CLI::detail::lexical_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2045 · function

```
bool pxr_CLI::CLI::detail::lexical_cast(const std::string & input,T & output)
```

AST · строки 2045–2050

```
2046 Операция — static_assert(is_istreamable<T>::value, "option object type must have a lexical cast overload or streaming input operator(>>) defined, if it " "is convertible from another type use the add_option<T, XC>(...) with XC being the known type");
2049 Возвращает from_stream(input, output)
```

<a id="sym-761350"></a>

## pxr_CLI::CLI::detail::lexical_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2060 · function

```
bool pxr_CLI::CLI::detail::lexical_assign(const std::string & input,AssignTo & output)
```

Возвращает результат lexical_cast с аргументами input, output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2060–2062

```
2061 Возвращает lexical_cast(input, output)
```

<a id="sym-761351"></a>

## pxr_CLI::CLI::detail::lexical_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2071 · function

```
bool pxr_CLI::CLI::detail::lexical_assign(const std::string & input,AssignTo & output)
```

AST · строки 2071–2078

```
2072 Если (input.empty())
2073   Записывает в output значение AssignTo{}
2074   Возвращает true
2077 Возвращает lexical_cast(input, output)
```

<a id="sym-761352"></a>

## pxr_CLI::CLI::detail::lexical_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2086 · function

```
bool pxr_CLI::CLI::detail::lexical_assign(const std::string & input,AssignTo & output)
```

AST · строки 2086–2093

```
2087 Если (input.empty())
2088   Объявляет — typename AssignTo::value_type emptyVal{};
2089   Записывает в output значение emptyVal
2090   Возвращает true
2092 Возвращает lexical_cast(input, output)
```

<a id="sym-761353"></a>

## pxr_CLI::CLI::detail::lexical_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2103 · function

```
bool pxr_CLI::CLI::detail::lexical_assign(const std::string & input,AssignTo & output)
```

AST · строки 2103–2114

```
2104 Если (input.empty())
2105   Записывает в output значение 0
2106   Возвращает true
2108 Объявляет — int val = 0;
2109 Если (lexical_cast(input, val))
2110   Записывает в output значение val
2111   Возвращает true
2113 Возвращает false
```

<a id="sym-761354"></a>

## pxr_CLI::CLI::detail::lexical_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2121 · function

```
bool pxr_CLI::CLI::detail::lexical_assign(const std::string & input,AssignTo & output)
```

AST · строки 2121–2128

```
2122 Объявляет — ConvertTo val{};
2123 Объявляет — bool parse_result = (!input.empty()) ? lexical_cast<ConvertTo>(input, val) : true;
2124 Если (parse_result)
2125   Записывает в output значение val
2127 Возвращает parse_result
```

<a id="sym-761355"></a>

## pxr_CLI::CLI::detail::lexical_assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2137 · function

```
bool pxr_CLI::CLI::detail::lexical_assign(const std::string & input,AssignTo & output)
```

AST · строки 2137–2144

```
2138 Объявляет — ConvertTo val{};
2139 Объявляет — bool parse_result = input.empty() ? true : lexical_cast<ConvertTo>(input, val);
2140 Если (parse_result)
2141   Записывает в output значение AssignTo(val)
2143 Возвращает parse_result
```

<a id="sym-761356"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2152 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2152–2154

```
2153 Возвращает lexical_assign<AssignTo, ConvertTo>(strings[0], output)
```

<a id="sym-761357"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2163 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2163–2175

```
2165 Объявляет — typename std::remove_const<typename std::tuple_element<0, ConvertTo>::type>::type v1;
2166 Объявляет — typename std::tuple_element<1, ConvertTo>::type v2;
2167 Объявляет — bool retval = lexical_assign<decltype(v1), decltype(v1)>(strings[0], v1);
2168 Если (strings.size() > 1)
2169   Записывает в retval значение retval && lexical_assign<decltype(v2), decltype(v2)>(strings[1], v2)
2171 Если (retval)
2172   Записывает в output значение AssignTo{v1, v2}
2174 Возвращает retval
```

<a id="sym-761358"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2183 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2183–2204

```
2184 Вызывает output.erase(output.begin(), output.end())
2185 Если (strings.size() == 1 && strings[0] == "{}")
2186   Возвращает true
2188 Объявляет — bool skip_remaining = false;
2189 Если (strings.size() == 2 && strings[0] == "{}" && is_separator(strings[1]))
2190   Записывает в skip_remaining значение true
2192 Перебор — for(const auto &elem : strings)
2193   Объявляет — typename AssignTo::value_type out;
2194   Объявляет — bool retval = lexical_assign<typename AssignTo::value_type, typename ConvertTo::value_type>(elem, out);
2195   Если (!retval)
2196     Возвращает false
2198   Вызывает output.insert(output.end(), std::move(out))
2199   Если (skip_remaining)
2200     Выходит из ближайшего цикла или switch — break;
2203 Возвращает (!output.empty())
```

<a id="sym-761359"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2208 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2208–2224

```
2210 Если (strings.size() >= 2 && !strings[1].empty())
2211   Операция — using XC2 = typename wrapped_type<ConvertTo, double>::type;
2212   Объявляет — XC2 x{0.0}, y{0.0};
2213   Объявляет — auto str1 = strings[1];
2214   Если (str1.back() == 'i' || str1.back() == 'j')
2215     Вызывает str1.pop_back()
2217   Объявляет — auto worked = detail::lexical_cast(strings[0], x) && detail::lexical_cast(str1, y);
2218   Если (worked)
2219     Записывает в output значение ConvertTo{x, y}
2221   Возвращает worked
2223 Возвращает lexical_assign<AssignTo, ConvertTo>(strings[0], output)
```

<a id="sym-761360"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2232 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2232–2242

```
2233 Объявляет — bool retval = true;
2234 Вызывает output.clear()
2235 Вызывает output.reserve(strings.size())
2236 Перебор — for(const auto &elem : strings)
2238   Вызывает output.emplace_back()
2239   Записывает в retval значение retval && lexical_assign<typename AssignTo::value_type, ConvertTo>(elem, output.back())
2241 Возвращает (!output.empty()) && retval
```

<a id="sym-761361"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2252 · prototype

```
bool pxr_CLI::CLI::detail::lexical_conversion(std::vector<std::string> strings,AssignTo & output)
```

[Разбор связанной реализации](symbols-0762.md#sym-761370)

<a id="sym-761362"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2262 · prototype

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-761363"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2271 · prototype

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-761364"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2281 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2281–2291

```
2283 Если (strings.size() > 1 || (!strings.empty() && !(strings.front().empty())))
2284   Объявляет — ConvertTo val;
2285   Объявляет — auto retval = lexical_conversion<ConvertTo, ConvertTo>(strings, val);
2286   Записывает в output значение AssignTo{val}
2287   Возвращает retval
2289 Записывает в output значение AssignTo{}
2290 Возвращает true
```

<a id="sym-761365"></a>

## pxr_CLI::CLI::detail::tuple_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2296 · function

```
std::enable_if<(I>=type_count_base<AssignTo>::value),bool>::type pxr_CLI::CLI::detail::tuple_conversion(const std::vector<std::string> &,AssignTo &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2296–2298

```
2297 Возвращает true
```

<a id="sym-761366"></a>

## pxr_CLI::CLI::detail::tuple_type_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2303 · function

```
std::enable_if<!is_mutable_container<ConvertTo>::value && type_count<ConvertTo>::value==1,bool>::type pxr_CLI::CLI::detail::tuple_type_conversion(std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2303–2307

```
2304 Объявляет — auto retval = lexical_assign<AssignTo, ConvertTo>(strings[0], output);
2305 Вызывает strings.erase(strings.begin())
2306 Возвращает retval
```

<a id="sym-761367"></a>

## pxr_CLI::CLI::detail::tuple_type_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2314 · function

```
pxr_CLI::CLI::detail::tuple_type_conversion(std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2314–2318

```
2315 Объявляет — auto retval = lexical_conversion<AssignTo, ConvertTo>(strings, output);
2316 Вызывает strings.erase(strings.begin(), strings.begin() + type_count<ConvertTo>::value)
2317 Возвращает retval
```

<a id="sym-761368"></a>

## pxr_CLI::CLI::detail::tuple_type_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2325 · function

```
std::enable_if<is_mutable_container<ConvertTo>::value||type_count<ConvertTo>::value!=type_count_min<ConvertTo>::value,bool>::type pxr_CLI::CLI::detail::tuple_type_conversion(std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2325–2341

```
2327 Объявляет — std::size_t index{subtype_count_min<ConvertTo>::value};
2328 Объявляет — const std::size_t mx_count{subtype_count<ConvertTo>::value};
2329 Объявляет — const std::size_t mx{(std::max)(mx_count, strings.size())};
2331 Цикл с условием — while(index < mx)
2332   Если (is_separator(strings[index]))
2333     Выходит из ближайшего цикла или switch — break;
2335   Операция — ++index
2337 Объявляет — bool retval = lexical_conversion<AssignTo, ConvertTo>( std::vector<std::string>(strings.begin(), strings.begin() + static_cast<std::ptrdiff_t>(index)), output);
2339 Вызывает strings.erase(strings.begin(), strings.begin() + static_cast<std::ptrdiff_t>(index) + 1)
2340 Возвращает retval
```

<a id="sym-761369"></a>

## pxr_CLI::CLI::detail::tuple_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2346 · function

```
std::enable_if<(I<type_count_base<AssignTo>::value),bool>::type pxr_CLI::CLI::detail::tuple_conversion(std::vector<std::string> strings,AssignTo & output)
```

AST · строки 2346–2356

```
2347 Объявляет — bool retval = true;
2348 Операция — using ConvertToElement = typename std:: conditional<is_tuple_like<ConvertTo>::value, typename std::tuple_element<I, ConvertTo>::type, ConvertTo>::type;
2350 Если (!strings.empty())
2351   Записывает в retval значение retval && tuple_type_conversion<typename std::tuple_element<I, AssignTo>::type, ConvertToElement>( strings, std::get<I>(output))
2354 Записывает в retval значение retval && tuple_conversion<AssignTo, ConvertTo, I + 1>(std::move(strings), output)
2355 Возвращает retval
```

<a id="sym-761370"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2364 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(std::vector<std::string> strings,AssignTo & output)
```

AST с фрагментами · строки 2364–2381

```
2365 Вызывает output.clear()
2366 Цикл с условием — while(!strings.empty())
2368   Объявляет — typename std::remove_const<typename std::tuple_element<0, typename ConvertTo::value_type>::type>::type v1;
2369   Объявляет — typename std::tuple_element<1, typename ConvertTo::value_type>::type v2;
2370   Объявляет — bool retval = tuple_type_conversion<decltype(v1), decltype(v1)>(strings, v1);
2371   Если (!strings.empty())
2372     Записывает в retval значение retval && tuple_type_conversion<decltype(v2), decltype(v2)>(strings, v2)
2374   Если (retval)
2375     Вызывает output.insert(output.end(), typename AssignTo::value_type{v1, v2})
2376   Иначе
2377     Возвращает false
2380 Возвращает (!output.empty())
```

<a id="sym-761371"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2390 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2390–2395

```
2391 Операция — static_assert( !is_tuple_like<ConvertTo>::value || type_count_base<AssignTo>::value == type_count_base<ConvertTo>::value, "if the conversion type is defined as a tuple it must be the same size as the type you are converting to");
2394 Возвращает tuple_conversion<AssignTo, ConvertTo, 0>(strings, output)
```

<a id="sym-761372"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2405 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2405–2433

```
2406 Объявляет — bool retval = true;
2407 Вызывает output.clear()
2408 Объявляет — std::vector<std::string> temp;
2409 Объявляет — std::size_t ii{0};
2410 Объявляет — std::size_t icount{0};
2411 Объявляет — std::size_t xcm{type_count<ConvertTo>::value};
2412 Объявляет — auto ii_max = strings.size();
2413 Цикл с условием — while(ii < ii_max)
2414   Вызывает temp.push_back(strings[ii])
2415   Операция — ++ii
2416   Операция — ++icount
2417   Если (icount == xcm || is_separator(temp.back()) || ii == ii_max)
2418     Если (static_cast<int>(xcm) > type_count_min<ConvertTo>::value && is_separator(temp.back()))
2419       Вызывает temp.pop_back()
2421     Объявляет — typename AssignTo::value_type temp_out;
2422     Записывает в retval значение retval && lexical_conversion<typename AssignTo::value_type, typename ConvertTo::value_type>(temp, temp_out)
2424     Вызывает temp.clear()
2425     Если (!retval)
2426       Возвращает false
2428     Вызывает output.insert(output.end(), std::move(temp_out))
2429     Записывает в icount значение 0
2432 Возвращает retval
```

<a id="sym-761373"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2441 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2441–2452

```
2442 Если (strings.empty() || strings.front().empty())
2443   Записывает в output значение ConvertTo{}
2444   Возвращает true
2446 Объявляет — typename ConvertTo::value_type val;
2447 Если (lexical_conversion<typename ConvertTo::value_type, typename ConvertTo::value_type>(strings, val))
2448   Записывает в output значение ConvertTo{val}
2449   Возвращает true
2451 Возвращает false
```

<a id="sym-761374"></a>

## pxr_CLI::CLI::detail::lexical_conversion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2460 · function

```
bool pxr_CLI::CLI::detail::lexical_conversion(const std::vector<std::string> & strings,AssignTo & output)
```

AST · строки 2460–2472

```
2461 Операция — using ConvertType = typename ConvertTo::value_type;
2462 Если (strings.empty() || strings.front().empty())
2463   Записывает в output значение ConvertType{}
2464   Возвращает true
2466 Объявляет — ConvertType val;
2467 Если (lexical_conversion<typename ConvertTo::value_type, typename ConvertTo::value_type>(strings, val))
2468   Записывает в output значение val
2469   Возвращает true
2471 Возвращает false
```

<a id="sym-761375"></a>

## pxr_CLI::CLI::detail::sum_string_vector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2475 · function

```
std::string pxr_CLI::CLI::detail::sum_string_vector(const std::vector<std::string> & values)
```

AST · строки 2475–2507

```
2476 Объявляет — double val{0.0};
2477 Объявляет — bool fail{false};
2478 Объявляет — std::string output;
2479 Перебор — for(const auto &arg : values)
2480   Объявляет — double tv{0.0};
2481   Объявляет — auto comp = detail::lexical_cast<double>(arg, tv);
2482   Если (!comp)
2483     Защищённый блок — try
2484       Записывает в tv значение static_cast<double>(detail::to_flag_value(arg))
2485       Обработчик исключения — catch(const std::exception &)
2486         Записывает в fail значение true
2487         Выходит из ближайшего цикла или switch — break;
2490   Обновляет val операцией += с tv
2492 Если (fail)
2493   Перебор — for(const auto &arg : values)
2494     Вызывает output.append(arg)
2496 Иначе
2497   Если (val <= static_cast<double>((std::numeric_limits<std::int64_t>::min)()) || val >= static_cast<double>((std::numeric_limits<std::int64_t>::max)()) || // NOLINTNEXTLINE(clang-diagnostic-float-equal,bugprone-narrowing-conversions) val == static_cast<std::int64_t>(val))
2501     Записывает в output значение detail::value_string(static_cast<int64_t>(val))
2502   Иначе
2503     Записывает в output значение detail::value_string(val)
2506 Возвращает output
```

<a id="sym-761376"></a>

## pxr_CLI::CLI::detail::split_short

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2516 · prototype

```
CLI11_INLINE bool pxr_CLI::CLI::detail::split_short(const std::string & current,std::string & name,std::string & rest)
```

[Разбор связанной реализации](symbols-0762.md#sym-761382)

Комментарий исходника

```
Returns false if not a short option. Otherwise, sets opt name and rest and returns true
```

<a id="sym-761377"></a>

## pxr_CLI::CLI::detail::split_long

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2519 · prototype

```
CLI11_INLINE bool pxr_CLI::CLI::detail::split_long(const std::string & current,std::string & name,std::string & value)
```

[Разбор связанной реализации](symbols-0762.md#sym-761383)

Комментарий исходника

```
Returns false if not a long option. Otherwise, sets opt name and other side of = and returns true
```

<a id="sym-761378"></a>

## pxr_CLI::CLI::detail::split_windows_style

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2522 · prototype

```
CLI11_INLINE bool pxr_CLI::CLI::detail::split_windows_style(const std::string & current,std::string & name,std::string & value)
```

[Разбор связанной реализации](symbols-0762.md#sym-761384)

Комментарий исходника

```
Returns false if not a windows style option. Otherwise, sets opt name and value and returns true
```

<a id="sym-761379"></a>

## pxr_CLI::CLI::detail::split_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2525 · prototype

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::split_names(std::string current)
```

[Разбор связанной реализации](symbols-0762.md#sym-761385)

Комментарий исходника

```
Splits a string into multiple long and short names
```

<a id="sym-761380"></a>

## pxr_CLI::CLI::detail::get_default_flag_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2528 · prototype

```
CLI11_INLINE std::vector<std::pair<std::string,std::string>> pxr_CLI::CLI::detail::get_default_flag_values(const std::string & str)
```

[Разбор связанной реализации](symbols-0762.md#sym-761386)

Комментарий исходника

```
extract default flag values either {def} or starting with a !
```

<a id="sym-761381"></a>

## pxr_CLI::CLI::detail::get_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2532 · prototype

```
CLI11_INLINE std::tuple<std::vector<std::string>,std::vector<std::string>,std::string> pxr_CLI::CLI::detail::get_names(const std::vector<std::string> & input)
```

[Разбор связанной реализации](symbols-0762.md#sym-761388)

<a id="sym-761382"></a>

## pxr_CLI::CLI::detail::split_short

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2540 · function

```
CLI11_INLINE bool pxr_CLI::CLI::detail::split_short(const std::string & current,std::string & name,std::string & rest)
```

AST · строки 2540–2547

```
2541 Если (current.size() > 1 && current[0] == '-' && valid_first_char(current[1]))
2542   Записывает в name значение current.substr(1, 1)
2543   Записывает в rest значение current.substr(2)
2544   Возвращает true
2546 Возвращает false
```

<a id="sym-761383"></a>

## pxr_CLI::CLI::detail::split_long

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2549 · function

```
CLI11_INLINE bool pxr_CLI::CLI::detail::split_long(const std::string & current,std::string & name,std::string & value)
```

AST · строки 2549–2562

```
2550 Если (current.size() > 2 && current.substr(0, 2) == "--" && valid_first_char(current[2]))
2551   Объявляет — auto loc = current.find_first_of('=');
2552   Если (loc != std::string::npos)
2553     Записывает в name значение current.substr(2, loc - 2)
2554     Записывает в value значение current.substr(loc + 1)
2555   Иначе
2556     Записывает в name значение current.substr(2)
2557     Записывает в value значение ""
2559   Возвращает true
2561 Возвращает false
```

<a id="sym-761384"></a>

## pxr_CLI::CLI::detail::split_windows_style

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2564 · function

```
CLI11_INLINE bool pxr_CLI::CLI::detail::split_windows_style(const std::string & current,std::string & name,std::string & value)
```

AST · строки 2564–2577

```
2565 Если (current.size() > 1 && current[0] == '/' && valid_first_char(current[1]))
2566   Объявляет — auto loc = current.find_first_of(':');
2567   Если (loc != std::string::npos)
2568     Записывает в name значение current.substr(1, loc - 1)
2569     Записывает в value значение current.substr(loc + 1)
2570   Иначе
2571     Записывает в name значение current.substr(1)
2572     Записывает в value значение ""
2574   Возвращает true
2576 Возвращает false
```

<a id="sym-761385"></a>

## pxr_CLI::CLI::detail::split_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2579 · function

```
CLI11_INLINE std::vector<std::string> pxr_CLI::CLI::detail::split_names(std::string current)
```

Границы Ctags · строки 2579–2588

```
2580 Объявляет — std::vector<std::string> output;
2581 Объявляет — std::size_t val = 0;
2582 Цикл с условием — while((val = current.find(',')) != std::string::npos)
2583   Вызывает output.push_back(trim_copy(current.substr(0, val)))
2584   Записывает в current значение current.substr(val + 1)
2586 Вызывает output.push_back(trim_copy(current))
2587 Возвращает output
```

<a id="sym-761386"></a>

## pxr_CLI::CLI::detail::get_default_flag_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2590 · function

```
CLI11_INLINE std::vector<std::pair<std::string,std::string>> pxr_CLI::CLI::detail::get_default_flag_values(const std::string & str)
```

Границы Ctags · строки 2590–2614

```
2591 Объявляет — std::vector<std::string> flags = split_names(str);
2592 Вызывает flags.erase(std::remove_if(flags.begin(), flags.end(), [](const std::string &name) { return ((name.empty()) || (!(((name.find_first_of('{') != std::string::npos) && (name.back() == '}')) || (name[0] == '!')))); }), flags.end())
2600 Объявляет — std::vector<std::pair<std::string, std::string>> output;
2601 Вызывает output.reserve(flags.size())
2602 Перебор — for(auto &flag : flags)
2603   Объявляет — auto def_start = flag.find_first_of('{');
2604   Объявляет — std::string defval = "false";
2605   Если ((def_start != std::string::npos) && (flag.back() == '}'))
2606     Записывает в defval значение flag.substr(def_start + 1)
2607     Вызывает defval.pop_back()
2608     Вызывает flag.erase(def_start, std::string::npos)
2610   Вызывает flag.erase(0, flag.find_first_not_of("-!"))
2611   Вызывает output.emplace_back(flag, defval)
2613 Возвращает output
```

<a id="sym-761387"></a>

## pxr_CLI::CLI::detail::get_default_flag_values::__anon06fa16e40b02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2594 · function

```
pxr_CLI::CLI::detail::get_default_flag_values::__anon06fa16e40b02(const std::string &name)
```

Лямбда AST · строки 2594–2598

```
2594 Захват лямбды — []
2595 Возвращает ((name.empty()) || (!(((name.find_first_of('{') != std::string::npos) && (name.back() == '}')) || (name[0] == '!'))))
```

<a id="sym-761388"></a>

## pxr_CLI::CLI::detail::get_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2617 · function

```
CLI11_INLINE std::tuple<std::vector<std::string>,std::vector<std::string>,std::string> pxr_CLI::CLI::detail::get_names(const std::vector<std::string> & input)
```

AST · строки 2617–2648

```
2619 Объявляет — std::vector<std::string> short_names;
2620 Объявляет — std::vector<std::string> long_names;
2621 Объявляет — std::string pos_name;
2623 Перебор — for(std::string name : input)
2624   Если (name.length() == 0)
2625     Переходит к следующей итерации — continue;
2627   Если (name.length() > 1 && name[0] == '-' && name[1] != '-')
2628     Если (name.length() == 2 && valid_first_char(name[1]))
2629       Вызывает short_names.emplace_back(1, name[1])
2630     Иначе
2631       Выбрасывает исключение — throw BadNameString::OneCharName(name);
2632   Иначе
2632     Если (name.length() > 2 && name.substr(0, 2) == "--")
2633       Записывает в name значение name.substr(2)
2634       Если (valid_name_string(name))
2635         Вызывает long_names.push_back(name)
2636       Иначе
2637         Выбрасывает исключение — throw BadNameString::BadLongName(name);
2638     Иначе
2638       Если (name == "-" || name == "--")
2639         Выбрасывает исключение — throw BadNameString::DashesOnly(name);
2640       Иначе
2641         Если (pos_name.length() > 0)
2642           Выбрасывает исключение — throw BadNameString::MultiPositionalNames(name);
2643         Записывает в pos_name значение name
2647 Возвращает std::make_tuple(short_names, long_names, pos_name)
```

<a id="sym-761389"></a>

## pxr_CLI::CLI::ConfigItem::fullname

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2668 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::ConfigItem::fullname() const
```

Границы Ctags · строки 2668–2672

```
2669 Объявляет — std::vector<std::string> tmp = parents;
2670 Вызывает tmp.emplace_back(name)
2671 Возвращает detail::join(tmp, ".")
```

<a id="sym-761390"></a>

## pxr_CLI::CLI::Config::to_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2682 · prototype

```
std::string pxr_CLI::CLI::Config::to_config(const App *,bool,bool,std::string) const
```

Явное объявление · строки 2682–2682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761391"></a>

## pxr_CLI::CLI::Config::from_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2685 · prototype

```
std::vector<ConfigItem> pxr_CLI::CLI::Config::from_config(std::istream &) const
```

Явное объявление · строки 2685–2685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761392"></a>

## pxr_CLI::CLI::Config::to_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2688 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Config::to_flag(const ConfigItem & item) const
```

Границы Ctags · строки 2688–2696

```
2689 Если (item.inputs.size() == 1)
2690   Возвращает item.inputs.at(0)
2692 Если (item.inputs.empty())
2693   Возвращает "{}"
2695 Выбрасывает исключение — throw ConversionError::TooManyInputsFlag(item.fullname());
```

<a id="sym-761393"></a>

## pxr_CLI::CLI::Config::from_file

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2699 · function

```
CLI11_NODISCARD std::vector<ConfigItem> pxr_CLI::CLI::Config::from_file(const std::string & name) const
```

Границы Ctags · строки 2699–2705

```
2700 Объявляет — std::ifstream input{name};
2701 Если (!input.good())
2702   Выбрасывает исключение — throw FileError::Missing(name);
2704 Возвращает from_config(input)
```

<a id="sym-761394"></a>

## pxr_CLI::CLI::Config::~Config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2708 · prototype

```
pxr_CLI::CLI::Config::~Config()
```

Явное объявление · строки 2708–2708

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761395"></a>

## pxr_CLI::CLI::ConfigBase::to_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2739 · prototype

```
std::string pxr_CLI::CLI::ConfigBase::to_config(const App *,bool default_also,bool write_description,std::string prefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761396"></a>

## pxr_CLI::CLI::ConfigBase::from_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2741 · prototype

```
std::vector<ConfigItem> pxr_CLI::CLI::ConfigBase::from_config(std::istream & input) const
```

[Разбор связанной реализации](symbols-0763.md#sym-762087)

<a id="sym-761397"></a>

## pxr_CLI::CLI::ConfigBase::comment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2743 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::comment(char cchar)
```

AST · строки 2743–2746

```
2744 Записывает в commentChar значение cchar
2745 Возвращает this
```

<a id="sym-761398"></a>

## pxr_CLI::CLI::ConfigBase::arrayBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2748 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::arrayBounds(char aStart,char aEnd)
```

AST · строки 2748–2752

```
2749 Записывает в arrayStart значение aStart
2750 Записывает в arrayEnd значение aEnd
2751 Возвращает this
```

<a id="sym-761399"></a>

## pxr_CLI::CLI::ConfigBase::arrayDelimiter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2754 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::arrayDelimiter(char aSep)
```

AST · строки 2754–2757

```
2755 Записывает в arraySeparator значение aSep
2756 Возвращает this
```

<a id="sym-761400"></a>

## pxr_CLI::CLI::ConfigBase::valueSeparator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2759 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::valueSeparator(char vSep)
```

AST · строки 2759–2762

```
2760 Записывает в valueDelimiter значение vSep
2761 Возвращает this
```

<a id="sym-761401"></a>

## pxr_CLI::CLI::ConfigBase::quoteCharacter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2764 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::quoteCharacter(char qString,char qChar)
```

AST · строки 2764–2768

```
2765 Записывает в stringQuote значение qString
2766 Записывает в characterQuote значение qChar
2767 Возвращает this
```

<a id="sym-761402"></a>

## pxr_CLI::CLI::ConfigBase::maxLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2770 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::maxLayers(uint8_t layers)
```

AST · строки 2770–2773

```
2771 Записывает в maximumLayers значение layers
2772 Возвращает this
```

<a id="sym-761403"></a>

## pxr_CLI::CLI::ConfigBase::parentSeparator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2775 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::parentSeparator(char sep)
```

AST · строки 2775–2778

```
2776 Записывает в parentSeparatorChar значение sep
2777 Возвращает this
```

<a id="sym-761404"></a>

## pxr_CLI::CLI::ConfigBase::sectionRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2780 · function

```
std::string & pxr_CLI::CLI::ConfigBase::sectionRef()
```

Границы Ctags · строки 2780–2780

```
2780 Возвращает configSection
```

<a id="sym-761405"></a>

## pxr_CLI::CLI::ConfigBase::section

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2782 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::ConfigBase::section() const
```

Границы Ctags · строки 2782–2782

```
2782 Возвращает configSection
```

<a id="sym-761406"></a>

## pxr_CLI::CLI::ConfigBase::section

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2784 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::section(const std::string & sectionName)
```

AST · строки 2784–2787

```
2785 Записывает в configSection значение sectionName
2786 Возвращает this
```

<a id="sym-761407"></a>

## pxr_CLI::CLI::ConfigBase::indexRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2790 · function

```
int16_t & pxr_CLI::CLI::ConfigBase::indexRef()
```

Границы Ctags · строки 2790–2790

```
2790 Возвращает configIndex
```

<a id="sym-761408"></a>

## pxr_CLI::CLI::ConfigBase::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2792 · function

```
CLI11_NODISCARD int16_t pxr_CLI::CLI::ConfigBase::index() const
```

AST · строки 2792–2792

```
2792 Возвращает configIndex
```

<a id="sym-761409"></a>

## pxr_CLI::CLI::ConfigBase::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2794 · function

```
ConfigBase * pxr_CLI::CLI::ConfigBase::index(int16_t sectionIndex)
```

AST · строки 2794–2797

```
2795 Записывает в configIndex значение sectionIndex
2796 Возвращает this
```

<a id="sym-761410"></a>

## pxr_CLI::CLI::ConfigINI::ConfigINI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2807 · function

```
pxr_CLI::CLI::ConfigINI::ConfigINI()
```

AST · строки 2807–2813

```
2808 Записывает в commentChar значение ';'
2809 Записывает в arrayStart значение '\0'
2810 Записывает в arrayEnd значение '\0'
2811 Записывает в arraySeparator значение ' '
2812 Записывает в valueDelimiter значение '='
```

<a id="sym-761411"></a>

## pxr_CLI::CLI::Validator::__anon06fa16e40c02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2833 · function

```
pxr_CLI::CLI::Validator::__anon06fa16e40c02()
```

Лямбда AST · строки 2833–2833

```
2833 Захват лямбды — []
2833 Возвращает std::string{}
```

<a id="sym-761412"></a>

## pxr_CLI::CLI::Validator::__anon06fa16e40d02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2837 · function

```
pxr_CLI::CLI::Validator::__anon06fa16e40d02(std::string &)
```

Лямбда AST · строки 2837–2837

```
2837 Захват лямбды — []
2837 Возвращает std::string{}
```

<a id="sym-761413"></a>

## pxr_CLI::CLI::Validator::__anon06fa16e40e02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2848 · function

```
pxr_CLI::CLI::Validator::__anon06fa16e40e02()
```

Лямбда AST · строки 2848–2848

```
2848 Захват лямбды — [validator_desc]
2848 Возвращает validator_desc
```

<a id="sym-761414"></a>

## pxr_CLI::CLI::Validator::Validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2847 · function

```
pxr_CLI::CLI::Validator::Validator(std::string validator_desc,std::function<std::string (std::string &)> func)
```

AST · строки 2847–2848

```
2848 Инициализирует — : desc_function_([validator_desc]() { return validator_desc; }), func_(std::move(func))
2848 Пустое тело функции.
```

<a id="sym-761415"></a>

## pxr_CLI::CLI::Validator::Validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2851 · prototype

```
pxr_CLI::CLI::Validator::Validator()
```

Явное объявление · строки 2851–2851

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761416"></a>

## pxr_CLI::CLI::Validator::__anon06fa16e40f02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2853 · function

```
pxr_CLI::CLI::Validator::__anon06fa16e40f02()
```

Лямбда AST · строки 2853–2853

```
2853 Захват лямбды — [validator_desc]
2853 Возвращает validator_desc
```

<a id="sym-761417"></a>

## pxr_CLI::CLI::Validator::Validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2853 · function

```
pxr_CLI::CLI::Validator::Validator(std::string validator_desc)
```

AST · строки 2853–2853

```
2853 Инициализирует — : desc_function_([validator_desc]() { return validator_desc; })
2853 Пустое тело функции.
```

<a id="sym-761418"></a>

## pxr_CLI::CLI::Validator::__anon06fa16e41002

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2856 · function

```
pxr_CLI::CLI::Validator::__anon06fa16e41002()
```

Лямбда AST · строки 2856–2856

```
2856 Захват лямбды — [validator_desc]
2856 Возвращает validator_desc
```

<a id="sym-761419"></a>

## pxr_CLI::CLI::Validator::Validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2855 · function

```
pxr_CLI::CLI::Validator::Validator(std::function<std::string (std::string &)> op,std::string validator_desc,std::string validator_name="")
```

AST · строки 2855–2857

```
2856 Инициализирует — : desc_function_([validator_desc]() { return validator_desc; }), func_(std::move(op)), name_(std::move(validator_name))
2857 Пустое тело функции.
```

<a id="sym-761420"></a>

## pxr_CLI::CLI::Validator::operation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2859 · function

```
Validator & pxr_CLI::CLI::Validator::operation(std::function<std::string (std::string &)> op)
```

Границы Ctags · строки 2859–2862

```
2860 Записывает в func_ значение std::move(op)
2861 Возвращает *this
```

<a id="sym-761421"></a>

## pxr_CLI::CLI::Validator::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2865 · prototype

```
std::string pxr_CLI::CLI::Validator::operator ()(std::string & str) const
```

Комментарий исходника

```
This is the required operator for a Validator - provided to help
users (CLI11 uses the member `func` directly)
```

<a id="sym-761422"></a>

## pxr_CLI::CLI::Validator::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2869 · function

```
std::string pxr_CLI::CLI::Validator::operator ()(const std::string & str) const
```

AST · строки 2869–2872

```
2870 Объявляет — std::string value = str;
2871 Возвращает (active_) ? func_(value) : std::string{}
```

<a id="sym-761423"></a>

## pxr_CLI::CLI::Validator::description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2875 · function

```
Validator & pxr_CLI::CLI::Validator::description(std::string validator_desc)
```

Границы Ctags · строки 2875–2878

```
2876 Записывает в desc_function_ значение [validator_desc]() { return validator_desc; }
2877 Возвращает *this
```

<a id="sym-761424"></a>

## pxr_CLI::CLI::Validator::description::__anon06fa16e41102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2876 · function

```
pxr_CLI::CLI::Validator::description::__anon06fa16e41102()
```

Лямбда AST · строки 2876–2876

```
2876 Захват лямбды — [validator_desc]
2876 Возвращает validator_desc
```

<a id="sym-761425"></a>

## pxr_CLI::CLI::Validator::description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2880 · prototype

```
CLI11_NODISCARD Validator pxr_CLI::CLI::Validator::description(std::string validator_desc) const
```

Комментарий исходника

```
Specify the type string
```

<a id="sym-761426"></a>

## pxr_CLI::CLI::Validator::get_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2883 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Validator::get_description() const
```

Границы Ctags · строки 2883–2888

```
2884 Если (active_)
2885   Возвращает desc_function_()
2887 Возвращает std::string{}
```

<a id="sym-761427"></a>

## pxr_CLI::CLI::Validator::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2890 · function

```
Validator & pxr_CLI::CLI::Validator::name(std::string validator_name)
```

Границы Ctags · строки 2890–2893

```
2891 Записывает в name_ значение std::move(validator_name)
2892 Возвращает *this
```

<a id="sym-761428"></a>

## pxr_CLI::CLI::Validator::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2895 · function

```
CLI11_NODISCARD Validator pxr_CLI::CLI::Validator::name(std::string validator_name) const
```

AST · строки 2895–2899

```
2896 Объявляет — Validator newval(*this);
2897 Записывает в newval.name_ значение std::move(validator_name)
2898 Возвращает newval
```

<a id="sym-761429"></a>

## pxr_CLI::CLI::Validator::get_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2901 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::Validator::get_name() const
```

Границы Ctags · строки 2901–2901

```
2901 Возвращает name_
```

<a id="sym-761430"></a>

## pxr_CLI::CLI::Validator::active

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2903 · function

```
Validator & pxr_CLI::CLI::Validator::active(bool active_val=true)
```

Границы Ctags · строки 2903–2906

```
2904 Записывает в active_ значение active_val
2905 Возвращает *this
```

<a id="sym-761431"></a>

## pxr_CLI::CLI::Validator::active

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2908 · function

```
CLI11_NODISCARD Validator pxr_CLI::CLI::Validator::active(bool active_val=true) const
```

AST · строки 2908–2912

```
2909 Объявляет — Validator newval(*this);
2910 Записывает в newval.active_ значение active_val
2911 Возвращает newval
```

<a id="sym-761432"></a>

## pxr_CLI::CLI::Validator::non_modifying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2915 · function

```
Validator & pxr_CLI::CLI::Validator::non_modifying(bool no_modify=true)
```

Границы Ctags · строки 2915–2918

```
2916 Записывает в non_modifying_ значение no_modify
2917 Возвращает *this
```

<a id="sym-761433"></a>

## pxr_CLI::CLI::Validator::application_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2920 · function

```
Validator & pxr_CLI::CLI::Validator::application_index(int app_index)
```

Границы Ctags · строки 2920–2923

```
2921 Записывает в application_index_ значение app_index
2922 Возвращает *this
```

<a id="sym-761434"></a>

## pxr_CLI::CLI::Validator::application_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2925 · function

```
CLI11_NODISCARD Validator pxr_CLI::CLI::Validator::application_index(int app_index) const
```

AST · строки 2925–2929

```
2926 Объявляет — Validator newval(*this);
2927 Записывает в newval.application_index_ значение app_index
2928 Возвращает newval
```

<a id="sym-761435"></a>

## pxr_CLI::CLI::Validator::get_application_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2931 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Validator::get_application_index() const
```

AST · строки 2931–2931

```
2931 Возвращает application_index_
```

<a id="sym-761436"></a>

## pxr_CLI::CLI::Validator::get_active

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2933 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Validator::get_active() const
```

AST · строки 2933–2933

```
2933 Возвращает active_
```

<a id="sym-761437"></a>

## pxr_CLI::CLI::Validator::get_modifying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2936 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Validator::get_modifying() const
```

Возвращает результат применения оператора ! к non_modifying_.

AST · строки 2936–2936

```
2936 Возвращает !non_modifying_
```

<a id="sym-761438"></a>

## pxr_CLI::CLI::Validator::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2940 · prototype

```
Validator pxr_CLI::CLI::Validator::operator &(const Validator & other) const
```

Комментарий исходника

```
Combining validators is a new validator. Type comes from left validator if function, otherwise only set if the
same.
```

<a id="sym-761439"></a>

## pxr_CLI::CLI::Validator::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2944 · prototype

```
Validator pxr_CLI::CLI::Validator::operator |(const Validator & other) const
```

Комментарий исходника

```
Combining validators is a new validator. Type comes from left validator if function, otherwise only set if the
same.
```

<a id="sym-761440"></a>

## pxr_CLI::CLI::Validator::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2947 · prototype

```
Validator pxr_CLI::CLI::Validator::operator !() const
```

Комментарий исходника

```
Create a validator that fails when a given validator succeeds
```

<a id="sym-761441"></a>

## pxr_CLI::CLI::Validator::_merge_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2950 · prototype

```
void pxr_CLI::CLI::Validator::_merge_description(const Validator & val1,const Validator & val2,const std::string & merger)
```

Реализация для этой записи пока не установлена.

<a id="sym-761442"></a>

## pxr_CLI::CLI::detail::check_path

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2966 · prototype

```
CLI11_INLINE path_type pxr_CLI::CLI::detail::check_path(const char * file)
```

[Разбор связанной реализации](symbols-0762.md#sym-761521)

Комментарий исходника

```
get the type of the path from a file name
```

<a id="sym-761443"></a>

## pxr_CLI::CLI::detail::ExistingFileValidator::ExistingFileValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2971 · prototype

```
pxr_CLI::CLI::detail::ExistingFileValidator::ExistingFileValidator()
```

Реализация для этой записи пока не установлена.

<a id="sym-761444"></a>

## pxr_CLI::CLI::detail::ExistingDirectoryValidator::ExistingDirectoryValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2977 · prototype

```
pxr_CLI::CLI::detail::ExistingDirectoryValidator::ExistingDirectoryValidator()
```

Реализация для этой записи пока не установлена.

<a id="sym-761445"></a>

## pxr_CLI::CLI::detail::ExistingPathValidator::ExistingPathValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2983 · prototype

```
pxr_CLI::CLI::detail::ExistingPathValidator::ExistingPathValidator()
```

Реализация для этой записи пока не установлена.

<a id="sym-761446"></a>

## pxr_CLI::CLI::detail::NonexistentPathValidator::NonexistentPathValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2989 · prototype

```
pxr_CLI::CLI::detail::NonexistentPathValidator::NonexistentPathValidator()
```

Реализация для этой записи пока не установлена.

<a id="sym-761447"></a>

## pxr_CLI::CLI::detail::IPV4Validator::IPV4Validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 2995 · prototype

```
pxr_CLI::CLI::detail::IPV4Validator::IPV4Validator()
```

Реализация для этой записи пока не установлена.

<a id="sym-761448"></a>

## pxr_CLI::CLI::TypeValidator::__anon06fa16e41202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3021 · function

```
pxr_CLI::CLI::TypeValidator::__anon06fa16e41202(std::string &input_string)
```

Лямбда AST · строки 3021–3027

```
3021 Захват лямбды — []
3022 Объявляет — auto val = DesiredType();
3023 Если (!detail::lexical_cast(input_string, val))
3024   Возвращает std::string("Failed parsing ") + input_string + " as a " + detail::type_name<DesiredType>()
3026 Возвращает std::string()
```

<a id="sym-761449"></a>

## pxr_CLI::CLI::TypeValidator::TypeValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3020 · function

```
pxr_CLI::CLI::TypeValidator::TypeValidator(const std::string & validator_name)
```

AST · строки 3020–3027

```
3021 Инициализирует — : Validator(validator_name, [](std::string &input_string) { auto val = DesiredType(); if(!detail::lexical_cast(input_string, val)) { return std::string("Failed parsing ") + input_string + " as a " + detail::type_name<DesiredType>(); } return std::string(); })
3027 Пустое тело функции.
```

<a id="sym-761450"></a>

## pxr_CLI::CLI::TypeValidator::TypeValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3028 · function

```
pxr_CLI::CLI::TypeValidator::TypeValidator()
```

AST · строки 3028–3028

```
3028 Инициализирует — : TypeValidator(detail::type_name<DesiredType>())
3028 Пустое тело функции.
```

<a id="sym-761451"></a>

## pxr_CLI::CLI::FileOnDefaultPath::FileOnDefaultPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3038 · prototype

```
pxr_CLI::CLI::FileOnDefaultPath::FileOnDefaultPath(std::string default_path,bool enableErrorReturn=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-761452"></a>

## pxr_CLI::CLI::Range::Range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3049 · function

```
pxr_CLI::CLI::Range::Range(T min_val,T max_val,const std::string & validator_name=std::string{})
```

AST · строки 3049–3067

```
3049 Инициализирует — : Validator(validator_name)
3050 Если (validator_name.empty())
3051   Объявляет — std::stringstream out;
3052   Операция — out << detail::type_name<T>() << " in [" << min_val << " - " << max_val << "]"
3053   Вызывает description(out.str())
3056 Записывает в func_ значение [min_val, max_val](std::string &input) { T val; bool converted = detail::lexical_cast(input, val); if((!converted) || (val < min_val || val > max_val)) { std::stringstream out; out << "Value " << input << " not in range ["; out << min_val << " - " << max_val << "]"; return out.str(); } return std::string{}; }
```

<a id="sym-761453"></a>

## pxr_CLI::CLI::Range::Range::__anon06fa16e41302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3056 · function

```
pxr_CLI::CLI::Range::Range::__anon06fa16e41302(std::string &input)
```

Лямбда AST · строки 3056–3066

```
3056 Захват лямбды — [min_val, max_val]
3057 Объявляет — T val;
3058 Объявляет — bool converted = detail::lexical_cast(input, val);
3059 Если ((!converted) || (val < min_val || val > max_val))
3060   Объявляет — std::stringstream out;
3061   Операция — out << "Value " << input << " not in range ["
3062   Операция — out << min_val << " - " << max_val << "]"
3063   Возвращает out.str()
3065 Возвращает std::string{}
```

<a id="sym-761454"></a>

## pxr_CLI::CLI::Range::Range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3071 · function

```
pxr_CLI::CLI::Range::Range(T max_val,const std::string & validator_name=std::string{})
```

AST · строки 3071–3072

```
3072 Инициализирует — : Range(static_cast<T>(0), max_val, validator_name)
3072 Пустое тело функции.
```

<a id="sym-761455"></a>

## pxr_CLI::CLI::Bound::Bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3088 · function

```
pxr_CLI::CLI::Bound::Bound(T min_val,T max_val)
```

AST · строки 3088–3106

```
3089 Объявляет — std::stringstream out;
3090 Операция — out << detail::type_name<T>() << " bounded to [" << min_val << " - " << max_val << "]"
3091 Вызывает description(out.str())
3093 Записывает в func_ значение [min_val, max_val](std::string &input) { T val; bool converted = detail::lexical_cast(input, val); if(!converted) { return std::string("Value ") + input + " could not be converted"; } if(val < min_val) input = detail::to_string(min_val); else if(val > max_val) input = detail::to_string(max_val); return std::string{}; }
```

<a id="sym-761456"></a>

## pxr_CLI::CLI::Bound::Bound::__anon06fa16e41402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3093 · function

```
pxr_CLI::CLI::Bound::Bound::__anon06fa16e41402(std::string &input)
```

Лямбда AST · строки 3093–3105

```
3093 Захват лямбды — [min_val, max_val]
3094 Объявляет — T val;
3095 Объявляет — bool converted = detail::lexical_cast(input, val);
3096 Если (!converted)
3097   Возвращает std::string("Value ") + input + " could not be converted"
3099 Если (val < min_val)
3100   Записывает в input значение detail::to_string(min_val)
3101 Иначе
3101   Если (val > max_val)
3102     Записывает в input значение detail::to_string(max_val)
3104 Возвращает std::string{}
```

<a id="sym-761457"></a>

## pxr_CLI::CLI::Bound::Bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3109 · function

```
pxr_CLI::CLI::Bound::Bound(T max_val)
```

AST · строки 3109–3109

```
3109 Инициализирует — : Bound(static_cast<T>(0), max_val)
3109 Пустое тело функции.
```

<a id="sym-761458"></a>

## pxr_CLI::CLI::detail::smart_deref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3115 · function

```
decltype(* value) pxr_CLI::CLI::detail::smart_deref(T value)
```

AST · строки 3115–3117

```
3116 Возвращает *value
```

<a id="sym-761459"></a>

## pxr_CLI::CLI::detail::smart_deref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3122 · function

```
std::remove_reference<T>::type & pxr_CLI::CLI::detail::smart_deref(T & value)
```

Границы Ctags · строки 3122–3124

```
3123 Возвращает value
```

<a id="sym-761460"></a>

## pxr_CLI::CLI::detail::generate_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3126 · function

```
std::string pxr_CLI::CLI::detail::generate_set(const T & set)
```

AST · строки 3126–3136

```
3127 Операция — using element_t = typename detail::element_type<T>::type;
3128 Операция — using iteration_type_t = typename detail::pair_adaptor<element_t>::value_type;
3129 Объявляет — std::string out(1, '{');
3130 Вызывает out.append(detail::join( detail::smart_deref(set), [](const iteration_type_t &v) { return detail::pair_adaptor<element_t>::first(v); }, ","))
3134 Вызывает out.push_back('}')
3135 Возвращает out
```

<a id="sym-761461"></a>

## pxr_CLI::CLI::detail::generate_set::__anon06fa16e41502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3132 · function

```
pxr_CLI::CLI::detail::generate_set::__anon06fa16e41502(const iteration_type_t &v)
```

Лямбда AST · строки 3132–3132

```
3132 Захват лямбды — []
3132 Возвращает detail::pair_adaptor<element_t>::first(v)
```

<a id="sym-761462"></a>

## pxr_CLI::CLI::detail::generate_map

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3139 · function

```
std::string pxr_CLI::CLI::detail::generate_map(const T & map,bool key_only=false)
```

AST · строки 3139–3157

```
3140 Операция — using element_t = typename detail::element_type<T>::type;
3141 Операция — using iteration_type_t = typename detail::pair_adaptor<element_t>::value_type;
3142 Объявляет — std::string out(1, '{');
3143 Вызывает out.append(detail::join( detail::smart_deref(map), [key_only](const iteration_type_t &v) { std::string res{detail::to_string(detail::pair_adaptor<element_t>::first(v))}; if(!key_only) { res.append("->"); res += detail::to_string(detail::pair_adaptor<element_t>::second(v)); } return res; }, ","))
3155 Вызывает out.push_back('}')
3156 Возвращает out
```

<a id="sym-761463"></a>

## pxr_CLI::CLI::detail::generate_map::__anon06fa16e41602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3145 · function

```
pxr_CLI::CLI::detail::generate_map::__anon06fa16e41602(const iteration_type_t &v)
```

Лямбда AST · строки 3145–3153

```
3145 Захват лямбды — [key_only]
3146 Объявляет — std::string res{detail::to_string(detail::pair_adaptor<element_t>::first(v))};
3148 Если (!key_only)
3149   Вызывает res.append("->")
3150   Обновляет res операцией += с detail::to_string(detail::pair_adaptor<element_t>::second(v))
3152 Возвращает res
```

<a id="sym-761464"></a>

## pxr_CLI::CLI::detail::has_find::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3161 · prototype

```
decltype(std::declval<CC> ().find (std::declval<VV> ()),std::true_type ()) pxr_CLI::CLI::detail::has_find::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-761465"></a>

## pxr_CLI::CLI::detail::has_find::test

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3162 · prototype

```
decltype(std::false_type ()) pxr_CLI::CLI::detail::has_find::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-761466"></a>

## pxr_CLI::CLI::detail::search

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3170 · function

```
std::pair<bool,decltype(std::begin (detail::smart_deref (set))) > pxr_CLI::CLI::detail::search(const T & set,const V & val)
```

AST · строки 3170–3177

```
3171 Операция — using element_t = typename detail::element_type<T>::type;
3172 Объявляет — auto &setref = detail::smart_deref(set);
3173 Объявляет — auto it = std::find_if(std::begin(setref), std::end(setref), [&val](decltype(*std::begin(setref)) v) { return (detail::pair_adaptor<element_t>::first(v) == val); });
3176 Возвращает {(it != std::end(setref)), it}
```

<a id="sym-761467"></a>

## pxr_CLI::CLI::detail::search::__anon06fa16e41702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3173 · function

```
pxr_CLI::CLI::detail::search::__anon06fa16e41702(decltype(*std::begin(setref)) v)
```

Лямбда AST · строки 3173–3175

```
3173 Захват лямбды — [&val]
3174 Возвращает (detail::pair_adaptor<element_t>::first(v) == val)
```

<a id="sym-761468"></a>

## pxr_CLI::CLI::detail::search

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3181 · function

```
std::pair<bool,decltype(std::begin (detail::smart_deref (set))) > pxr_CLI::CLI::detail::search(const T & set,const V & val)
```

AST · строки 3181–3185

```
3182 Объявляет — auto &setref = detail::smart_deref(set);
3183 Объявляет — auto it = setref.find(val);
3184 Возвращает {(it != std::end(setref)), it}
```

<a id="sym-761469"></a>

## pxr_CLI::CLI::detail::search

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3189 · function

```
std::pair<bool,decltype(std::begin (detail::smart_deref (set))) > pxr_CLI::CLI::detail::search(const T & set,const V & val,const std::function<V (V)> & filter_function)
```

AST · строки 3189–3205

```
3191 Операция — using element_t = typename detail::element_type<T>::type;
3193 Объявляет — auto res = search(set, val);
3194 Если ((res.first) || (!(filter_function)))
3195   Возвращает res
3198 Объявляет — auto &setref = detail::smart_deref(set);
3199 Объявляет — auto it = std::find_if(std::begin(setref), std::end(setref), [&](decltype(*std::begin(setref)) v) { V a{detail::pair_adaptor<element_t>::first(v)}; a = filter_function(a); return (a == val); });
3204 Возвращает {(it != std::end(setref)), it}
```

<a id="sym-761470"></a>

## pxr_CLI::CLI::detail::search::__anon06fa16e41802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3199 · function

```
pxr_CLI::CLI::detail::search::__anon06fa16e41802(decltype(*std::begin(setref)) v)
```

Лямбда AST · строки 3199–3203

```
3199 Захват лямбды — [&]
3200 Объявляет — V a{detail::pair_adaptor<element_t>::first(v)};
3201 Записывает в a значение filter_function(a)
3202 Возвращает (a == val)
```

<a id="sym-761471"></a>

## pxr_CLI::CLI::detail::overflowCheck

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3212 · function

```
std::enable_if<std::is_signed<T>::value,T>::type pxr_CLI::CLI::detail::overflowCheck(const T & a,const T & b)
```

AST · строки 3212–3217

```
3213 Если ((a > 0) == (b > 0))
3214   Возвращает ((std::numeric_limits<T>::max)() / (std::abs)(a) < (std::abs)(b))
3216 Возвращает ((std::numeric_limits<T>::min)() / (std::abs)(a) > -(std::abs)(b))
```

<a id="sym-761472"></a>

## pxr_CLI::CLI::detail::overflowCheck

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3220 · function

```
std::enable_if<!std::is_signed<T>::value,T>::type pxr_CLI::CLI::detail::overflowCheck(const T & a,const T & b)
```

AST · строки 3220–3222

```
3221 Возвращает ((std::numeric_limits<T>::max)() / a < b)
```

<a id="sym-761473"></a>

## pxr_CLI::CLI::detail::checked_multiply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3225 · function

```
std::enable_if<std::is_integral<T>::value,bool>::type pxr_CLI::CLI::detail::checked_multiply(T & a,T b)
```

AST · строки 3225–3238

```
3226 Если (a == 0 || b == 0 || a == 1 || b == 1)
3227   Обновляет a операцией *= с b
3228   Возвращает true
3230 Если (a == (std::numeric_limits<T>::min)() || b == (std::numeric_limits<T>::min)())
3231   Возвращает false
3233 Если (overflowCheck(a, b))
3234   Возвращает false
3236 Обновляет a операцией *= с b
3237 Возвращает true
```

<a id="sym-761474"></a>

## pxr_CLI::CLI::detail::checked_multiply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3242 · function

```
std::enable_if<std::is_floating_point<T>::value,bool>::type pxr_CLI::CLI::detail::checked_multiply(T & a,T b)
```

AST · строки 3242–3249

```
3243 Объявляет — T c = a * b;
3244 Если (std::isinf(c) && !std::isinf(a) && !std::isinf(b))
3245   Возвращает false
3247 Записывает в a значение c
3248 Возвращает true
```

<a id="sym-761475"></a>

## pxr_CLI::CLI::IsMember::IsMember

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3259 · function

```
pxr_CLI::CLI::IsMember::IsMember(std::initializer_list<T> values,Args &&...args)
```

AST · строки 3259–3260

```
3260 Инициализирует — : IsMember(std::vector<T>(values), std::forward<Args>(args)...)
3260 Пустое тело функции.
```

<a id="sym-761476"></a>

## pxr_CLI::CLI::IsMember::IsMember

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3263 · function

```
pxr_CLI::CLI::IsMember::IsMember(T && set)
```

AST · строки 3263–3263

```
3263 Инициализирует — : IsMember(std::forward<T>(set), nullptr)
3263 Пустое тело функции.
```

<a id="sym-761477"></a>

## pxr_CLI::CLI::IsMember::IsMember

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3267 · function

```
pxr_CLI::CLI::IsMember::IsMember(T set,F filter_function)
```

AST · строки 3267–3307

```
3271 Операция — using element_t = typename detail::element_type<T>::type;
3272 Операция — using item_t = typename detail::pair_adaptor<element_t>::first_type;
3274 Операция — using local_item_t = typename IsMemberType<item_t>::type;
3278 Объявляет — std::function<local_item_t(local_item_t)> filter_fn = filter_function;
3281 Записывает в desc_function_ значение [set]() { return detail::generate_set(detail::smart_deref(set)); }
3285 Записывает в func_ значение [set, filter_fn](std::string &input) { local_item_t b; if(!detail::lexical_cast(input, b)) { throw ValidationError(input); // name is added later } if(filter_fn) { b = filter_fn(b); } auto res = detail::search(set, b, filter_fn); if(res.first) { // Make sure the version in the input string is identical to the one in the set if(filter_fn) { input = detail::value_string(detail::pair_adaptor<element_t>::first(*(res.second))); } // Return empty error string (success) return std::string{}; } // If you reach this point, the result was not found return input + " not in " + detail::generate_set(detail::smart_deref(set)); }
```

<a id="sym-761478"></a>

## pxr_CLI::CLI::IsMember::IsMember::__anon06fa16e41902

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3281 · function

```
pxr_CLI::CLI::IsMember::IsMember::__anon06fa16e41902()
```

Лямбда AST · строки 3281–3281

```
3281 Захват лямбды — [set]
3281 Возвращает detail::generate_set(detail::smart_deref(set))
```

<a id="sym-761479"></a>

## pxr_CLI::CLI::IsMember::IsMember::__anon06fa16e41a02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3285 · function

```
pxr_CLI::CLI::IsMember::IsMember::__anon06fa16e41a02(std::string &input)
```

Лямбда AST · строки 3285–3306

```
3285 Захват лямбды — [set, filter_fn]
3286 Объявляет — local_item_t b;
3287 Если (!detail::lexical_cast(input, b))
3288   Выбрасывает исключение — throw ValidationError(input);
3290 Если (filter_fn)
3291   Записывает в b значение filter_fn(b)
3293 Объявляет — auto res = detail::search(set, b, filter_fn);
3294 Если (res.first)
3296   Если (filter_fn)
3297     Записывает в input значение detail::value_string(detail::pair_adaptor<element_t>::first(*(res.second)))
3301   Возвращает std::string{}
3305 Возвращает input + " not in " + detail::generate_set(detail::smart_deref(set))
```

<a id="sym-761480"></a>

## pxr_CLI::CLI::IsMember::__anon06fa16e41b02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3314 · function

```
pxr_CLI::CLI::IsMember::__anon06fa16e41b02(std::string a)
```

Лямбда AST · строки 3314–3314

```
3314 Захват лямбды — [filter_fn_1, filter_fn_2]
3314 Возвращает filter_fn_2(filter_fn_1(a))
```

<a id="sym-761481"></a>

## pxr_CLI::CLI::IsMember::IsMember

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3311 · function

```
pxr_CLI::CLI::IsMember::IsMember(T && set,filter_fn_t filter_fn_1,filter_fn_t filter_fn_2,Args &&...other)
```

AST · строки 3311–3315

```
3312 Инициализирует — : IsMember( std::forward<T>(set), [filter_fn_1, filter_fn_2](std::string a) { return filter_fn_2(filter_fn_1(a)); }, other...)
3315 Пустое тело функции.
```

<a id="sym-761482"></a>

## pxr_CLI::CLI::Transformer::Transformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3328 · function

```
pxr_CLI::CLI::Transformer::Transformer(std::initializer_list<std::pair<std::string,std::string>> values,Args &&...args)
```

AST · строки 3328–3329

```
3329 Инициализирует — : Transformer(TransformPairs<std::string>(values), std::forward<Args>(args)...)
3329 Пустое тело функции.
```

<a id="sym-761483"></a>

## pxr_CLI::CLI::Transformer::Transformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3332 · function

```
pxr_CLI::CLI::Transformer::Transformer(T && mapping)
```

AST · строки 3332–3332

```
3332 Инициализирует — : Transformer(std::forward<T>(mapping), nullptr)
3332 Пустое тело функции.
```

<a id="sym-761484"></a>

## pxr_CLI::CLI::Transformer::Transformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3336 · function

```
pxr_CLI::CLI::Transformer::Transformer(T mapping,F filter_function)
```

AST · строки 3336–3368

```
3338 Операция — static_assert(detail::pair_adaptor<typename detail::element_type<T>::type>::value, "mapping must produce value pairs");
3342 Операция — using element_t = typename detail::element_type<T>::type;
3343 Операция — using item_t = typename detail::pair_adaptor<element_t>::first_type;
3344 Операция — using local_item_t = typename IsMemberType<item_t>::type;
3348 Объявляет — std::function<local_item_t(local_item_t)> filter_fn = filter_function;
3351 Записывает в desc_function_ значение [mapping]() { return detail::generate_map(detail::smart_deref(mapping)); }
3353 Записывает в func_ значение [mapping, filter_fn](std::string &input) { local_item_t b; if(!detail::lexical_cast(input, b)) { return std::string(); // there is no possible way we can match anything in the mapping if we can't convert so just return } if(filter_fn) { b = filter_fn(b); } auto res = detail::search(mapping, b, filter_fn); if(res.first) { input = detail::value_string(detail::pair_adaptor<element_t>::second(*res.second)); } return std::string{}; }
```

<a id="sym-761485"></a>

## pxr_CLI::CLI::Transformer::Transformer::__anon06fa16e41c02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3351 · function

```
pxr_CLI::CLI::Transformer::Transformer::__anon06fa16e41c02()
```

Лямбда AST · строки 3351–3351

```
3351 Захват лямбды — [mapping]
3351 Возвращает detail::generate_map(detail::smart_deref(mapping))
```

<a id="sym-761486"></a>

## pxr_CLI::CLI::Transformer::Transformer::__anon06fa16e41d02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3353 · function

```
pxr_CLI::CLI::Transformer::Transformer::__anon06fa16e41d02(std::string &input)
```

Лямбда AST · строки 3353–3367

```
3353 Захват лямбды — [mapping, filter_fn]
3354 Объявляет — local_item_t b;
3355 Если (!detail::lexical_cast(input, b))
3356   Возвращает std::string()
3359 Если (filter_fn)
3360   Записывает в b значение filter_fn(b)
3362 Объявляет — auto res = detail::search(mapping, b, filter_fn);
3363 Если (res.first)
3364   Записывает в input значение detail::value_string(detail::pair_adaptor<element_t>::second(*res.second))
3366 Возвращает std::string{}
```

<a id="sym-761487"></a>

## pxr_CLI::CLI::Transformer::__anon06fa16e41e02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3375 · function

```
pxr_CLI::CLI::Transformer::__anon06fa16e41e02(std::string a)
```

Лямбда AST · строки 3375–3375

```
3375 Захват лямбды — [filter_fn_1, filter_fn_2]
3375 Возвращает filter_fn_2(filter_fn_1(a))
```

<a id="sym-761488"></a>

## pxr_CLI::CLI::Transformer::Transformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3372 · function

```
pxr_CLI::CLI::Transformer::Transformer(T && mapping,filter_fn_t filter_fn_1,filter_fn_t filter_fn_2,Args &&...other)
```

AST · строки 3372–3376

```
3373 Инициализирует — : Transformer( std::forward<T>(mapping), [filter_fn_1, filter_fn_2](std::string a) { return filter_fn_2(filter_fn_1(a)); }, other...)
3376 Пустое тело функции.
```

<a id="sym-761489"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3386 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer(std::initializer_list<std::pair<std::string,std::string>> values,Args &&...args)
```

AST · строки 3386–3387

```
3387 Инициализирует — : CheckedTransformer(TransformPairs<std::string>(values), std::forward<Args>(args)...)
3387 Пустое тело функции.
```

<a id="sym-761490"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3390 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer(T mapping)
```

AST · строки 3390–3390

```
3390 Инициализирует — : CheckedTransformer(std::move(mapping), nullptr)
3390 Пустое тело функции.
```

<a id="sym-761491"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3394 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer(T mapping,F filter_function)
```

AST · строки 3394–3444

```
3396 Операция — static_assert(detail::pair_adaptor<typename detail::element_type<T>::type>::value, "mapping must produce value pairs");
3400 Операция — using element_t = typename detail::element_type<T>::type;
3401 Операция — using item_t = typename detail::pair_adaptor<element_t>::first_type;
3402 Операция — using local_item_t = typename IsMemberType<item_t>::type;
3404 Операция — using iteration_type_t = typename detail::pair_adaptor<element_t>::value_type;
3407 Объявляет — std::function<local_item_t(local_item_t)> filter_fn = filter_function;
3409 Объявляет — auto tfunc = [mapping]() { std::string out("value in "); out += detail::generate_map(detail::smart_deref(mapping)) + " OR {"; out += detail::join( detail::smart_deref(mapping), [](const iteration_type_t &v) { return detail::to_string(detail::pair_adaptor<element_t>::second(v)); }, ","); out.push_back('}'); return out; };
3420 Записывает в desc_function_ значение tfunc
3422 Записывает в func_ значение [mapping, tfunc, filter_fn](std::string &input) { local_item_t b; bool converted = detail::lexical_cast(input, b); if(converted) { if(filter_fn) { b = filter_fn(b); } auto res = detail::search(mapping, b, filter_fn); if(res.first) { input = detail::value_string(detail::pair_adaptor<element_t>::second(*res.second)); return std::string{}; } } for(const auto &v : detail::smart_deref(mapping)) { auto output_string = detail::value_string(detail::pair_adaptor<element_t>::second(v)); if(output_string == input) { return std::string(); } } return "Check " + input + " " + tfunc() + " FAILED"; }
```

<a id="sym-761492"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer::__anon06fa16e41f02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3409 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer::__anon06fa16e41f02()
```

Лямбда AST · строки 3409–3418

```
3409 Захват лямбды — [mapping]
3410 Объявляет — std::string out("value in ");
3411 Обновляет out операцией += с detail::generate_map(detail::smart_deref(mapping)) + " OR {"
3412 Обновляет out операцией += с detail::join( detail::smart_deref(mapping), [](const iteration_type_t &v) { return detail::to_string(detail::pair_adaptor<element_t>::second(v)); }, ",")
3416 Вызывает out.push_back('}')
3417 Возвращает out
```

<a id="sym-761493"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer::__anon06fa16e41f02::__anon06fa16e42002

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3414 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer::__anon06fa16e41f02::__anon06fa16e42002(const iteration_type_t &v)
```

Лямбда AST · строки 3414–3414

```
3414 Захват лямбды — []
3414 Возвращает detail::to_string(detail::pair_adaptor<element_t>::second(v))
```

<a id="sym-761494"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer::__anon06fa16e42102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3422 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer::__anon06fa16e42102(std::string &input)
```

Лямбда AST · строки 3422–3443

```
3422 Захват лямбды — [mapping, tfunc, filter_fn]
3423 Объявляет — local_item_t b;
3424 Объявляет — bool converted = detail::lexical_cast(input, b);
3425 Если (converted)
3426   Если (filter_fn)
3427     Записывает в b значение filter_fn(b)
3429   Объявляет — auto res = detail::search(mapping, b, filter_fn);
3430   Если (res.first)
3431     Записывает в input значение detail::value_string(detail::pair_adaptor<element_t>::second(*res.second))
3432     Возвращает std::string{}
3435 Перебор — for(const auto &v : detail::smart_deref(mapping))
3436   Объявляет — auto output_string = detail::value_string(detail::pair_adaptor<element_t>::second(v));
3437   Если (output_string == input)
3438     Возвращает std::string()
3442 Возвращает "Check " + input + " " + tfunc() + " FAILED"
```

<a id="sym-761495"></a>

## pxr_CLI::CLI::CheckedTransformer::__anon06fa16e42202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3451 · function

```
pxr_CLI::CLI::CheckedTransformer::__anon06fa16e42202(std::string a)
```

Лямбда AST · строки 3451–3451

```
3451 Захват лямбды — [filter_fn_1, filter_fn_2]
3451 Возвращает filter_fn_2(filter_fn_1(a))
```

<a id="sym-761496"></a>

## pxr_CLI::CLI::CheckedTransformer::CheckedTransformer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3448 · function

```
pxr_CLI::CLI::CheckedTransformer::CheckedTransformer(T && mapping,filter_fn_t filter_fn_1,filter_fn_t filter_fn_2,Args &&...other)
```

AST · строки 3448–3452

```
3449 Инициализирует — : CheckedTransformer( std::forward<T>(mapping), [filter_fn_1, filter_fn_2](std::string a) { return filter_fn_2(filter_fn_1(a)); }, other...)
3452 Пустое тело функции.
```

<a id="sym-761497"></a>

## pxr_CLI::CLI::ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3456 · function

```
std::string pxr_CLI::CLI::ignore_case(std::string item)
```

Возвращает результат detail::to_lower с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3456–3456

```
3456 Возвращает detail::to_lower(item)
```

<a id="sym-761498"></a>

## pxr_CLI::CLI::ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3459 · function

```
std::string pxr_CLI::CLI::ignore_underscore(std::string item)
```

Возвращает результат detail::remove_underscore с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3459–3459

```
3459 Возвращает detail::remove_underscore(item)
```

<a id="sym-761499"></a>

## pxr_CLI::CLI::ignore_space

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3462 · function

```
std::string pxr_CLI::CLI::ignore_space(std::string item)
```

AST · строки 3462–3466

```
3463 Вызывает item.erase(std::remove(std::begin(item), std::end(item), ' '), std::end(item))
3464 Вызывает item.erase(std::remove(std::begin(item), std::end(item), '\t'), std::end(item))
3465 Возвращает item
```

<a id="sym-761500"></a>

## pxr_CLI::CLI::AsNumberWithUnit::AsNumberWithUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3494 · function

```
pxr_CLI::CLI::AsNumberWithUnit::AsNumberWithUnit(std::map<std::string,Number> mapping,Options opts=DEFAULT,const std::string & unit_name="UNIT")
```

AST · строки 3494–3563

```
3497 Вызывает description(generate_description<Number>(unit_name, opts))
3498 Вызывает validate_mapping(mapping, opts)
3501 Записывает в func_ значение [mapping, opts](std::string &input) -> std::string { Number num{}; detail::rtrim(input); if(input.empty()) { throw ValidationError("Input is empty"); } // Find split position between number and prefix auto unit_begin = input.end(); while(unit_begin > input.begin() && std::isalpha(*(unit_begin - 1), std::locale())) { --unit_begin; } std::string unit{unit_begin, input.end()}; input.resize(static_cast<std::size_t>(std::distance(input.begin(), unit_begin))); detail::trim(input); if(opts & UNIT_REQUIRED && unit.empty()) { throw ValidationError("Missing mandatory unit"); } if(opts & CASE_INSENSITIVE) { unit = detail::to_lower(unit); } if(unit.empty()) { if(!detail::lexical_cast(input, num)) { throw ValidationError(std::string("Value ") + input + " could not be converted to " + detail::type_name<Number>()); } // No need to modify input if no unit passed return {}; } // find corresponding factor auto it = mapping.find(unit); if(it == mapping.end()) { throw ValidationError(unit + " unit not recognized. " "Allowed values: " + detail::generate_map(mapping, true)); } if(!input.empty()) { bool converted = detail::lexical_cast(input, num); if(!converted) { throw ValidationError(std::string("Value ") + input + " could not be converted to " + detail::type_name<Number>()); } // perform safe multiplication bool ok = detail::checked_multiply(num, it->second); if(!ok) { throw ValidationError(detail::to_string(num) + " multiplied by " + unit + " factor would cause number overflow. Use smaller value."); } } else { num = static_cast<Number>(it->second); } input = detail::to_string(num); return {}; }
```

<a id="sym-761501"></a>

## pxr_CLI::CLI::AsNumberWithUnit::AsNumberWithUnit::__anon06fa16e42302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3501 · function

```
std::string pxr_CLI::CLI::AsNumberWithUnit::AsNumberWithUnit::__anon06fa16e42302(std::string &input)
```

Лямбда AST · строки 3501–3562

```
3501 Захват лямбды — [mapping, opts]
3502 Объявляет — Number num{};
3504 Вызывает detail::rtrim(input)
3505 Если (input.empty())
3506   Выбрасывает исключение — throw ValidationError("Input is empty");
3510 Объявляет — auto unit_begin = input.end();
3511 Цикл с условием — while(unit_begin > input.begin() && std::isalpha(*(unit_begin - 1), std::locale()))
3512   Операция — --unit_begin
3515 Объявляет — std::string unit{unit_begin, input.end()};
3516 Вызывает input.resize(static_cast<std::size_t>(std::distance(input.begin(), unit_begin)))
3517 Вызывает detail::trim(input)
3519 Если (opts & UNIT_REQUIRED && unit.empty())
3520   Выбрасывает исключение — throw ValidationError("Missing mandatory unit");
3522 Если (opts & CASE_INSENSITIVE)
3523   Записывает в unit значение detail::to_lower(unit)
3525 Если (unit.empty())
3526   Если (!detail::lexical_cast(input, num))
3527     Выбрасывает исключение — throw ValidationError(std::string("Value ") + input + " could not be converted to " + detail::type_name<Number>());
3531   Возвращает {}
3535 Объявляет — auto it = mapping.find(unit);
3536 Если (it == mapping.end())
3537   Выбрасывает исключение — throw ValidationError(unit + " unit not recognized. " "Allowed values: " + detail::generate_map(mapping, true));
3543 Если (!input.empty())
3544   Объявляет — bool converted = detail::lexical_cast(input, num);
3545   Если (!converted)
3546     Выбрасывает исключение — throw ValidationError(std::string("Value ") + input + " could not be converted to " + detail::type_name<Number>());
3550   Объявляет — bool ok = detail::checked_multiply(num, it->second);
3551   Если (!ok)
3552     Выбрасывает исключение — throw ValidationError(detail::to_string(num) + " multiplied by " + unit + " factor would cause number overflow. Use smaller value.");
3555 Иначе
3556   Записывает в num значение static_cast<Number>(it->second)
3559 Записывает в input значение detail::to_string(num)
3561 Возвращает {}
```

<a id="sym-761502"></a>

## pxr_CLI::CLI::AsNumberWithUnit::validate_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3568 · function

```
void pxr_CLI::CLI::AsNumberWithUnit::validate_mapping(std::map<std::string,Number> & mapping,Options opts)
```

AST · строки 3568–3591

```
3569 Перебор — for(auto &kv : mapping)
3570   Если (kv.first.empty())
3571     Выбрасывает исключение — throw ValidationError("Unit must not be empty.");
3573   Если (!detail::isalpha(kv.first))
3574     Выбрасывает исключение — throw ValidationError("Unit must contain only letters.");
3579 Если (opts & CASE_INSENSITIVE)
3580   Объявляет — std::map<std::string, Number> lower_mapping;
3581   Перебор — for(auto &kv : mapping)
3582     Объявляет — auto s = detail::to_lower(kv.first);
3583     Если (lower_mapping.count(s))
3584       Выбрасывает исключение — throw ValidationError(std::string("Several matching lowercase unit representations are found: ") + s);
3587     Записывает в lower_mapping[detail::to_lower(kv.first)] значение kv.second
3589   Записывает в mapping значение std::move(lower_mapping)
```

<a id="sym-761503"></a>

## pxr_CLI::CLI::AsNumberWithUnit::generate_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3594 · function

```
std::string pxr_CLI::CLI::AsNumberWithUnit::generate_description(const std::string & name,Options opts)
```

AST · строки 3594–3603

```
3595 Объявляет — std::stringstream out;
3596 Операция — out << detail::type_name<Number>() << ' '
3597 Если (opts & UNIT_REQUIRED)
3598   Операция — out << name
3599 Иначе
3600   Операция — out << '[' << name << ']'
3602 Возвращает out.str()
```

<a id="sym-761504"></a>

## pxr_CLI::CLI::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3606 · function

```
AsNumberWithUnit::Options pxr_CLI::CLI::operator |(const AsNumberWithUnit::Options & a,const AsNumberWithUnit::Options & b)
```

AST · строки 3606–3608

```
3607 Возвращает static_cast<AsNumberWithUnit::Options>(static_cast<int>(a) | static_cast<int>(b))
```

<a id="sym-761505"></a>

## pxr_CLI::CLI::AsSizeValue::AsSizeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3632 · prototype

```
pxr_CLI::CLI::AsSizeValue::AsSizeValue(bool kb_is_1000)
```

Комментарий исходника

```
If kb_is_1000 is true,
interpret 'kb', 'k' as 1000 and 'kib', 'ki' as 1024
(same applies to higher order units as well).
Otherwise, interpret all literals as factors of 1024.
The first option is formally correct, but
the second interpretation is more wide-spread
(see https://en.wikipedia.org/wiki/Binary_prefix).
```

<a id="sym-761506"></a>

## pxr_CLI::CLI::AsSizeValue::init_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3636 · prototype

```
std::map<std::string,result_t> pxr_CLI::CLI::AsSizeValue::init_mapping(bool kb_is_1000)
```

Комментарий исходника

```
Get <size unit, factor> mapping
```

<a id="sym-761507"></a>

## pxr_CLI::CLI::AsSizeValue::get_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3639 · prototype

```
std::map<std::string,result_t> pxr_CLI::CLI::AsSizeValue::get_mapping(bool kb_is_1000)
```

Комментарий исходника

```
Cache calculated mapping
```

<a id="sym-761508"></a>

## pxr_CLI::CLI::detail::split_program_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3647 · prototype

```
CLI11_INLINE std::pair<std::string,std::string> pxr_CLI::CLI::detail::split_program_name(std::string commandline)
```

[Разбор связанной реализации](symbols-0762.md#sym-761537)

Комментарий исходника

```
Split a string into a program name and command line arguments
the string is assumed to contain a file name followed by other arguments
the return value contains is a pair with the first argument containing the program name and the second
everything else.
```

<a id="sym-761509"></a>

## pxr_CLI::CLI::Validator::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3655 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Validator::operator ()(std::string & str) const
```

Границы Ctags · строки 3655–3666

```
3656 Объявляет — std::string retstring;
3657 Если (active_)
3658   Если (non_modifying_)
3659     Объявляет — std::string value = str;
3660     Записывает в retstring значение func_(value)
3661   Иначе
3662     Записывает в retstring значение func_(str)
3665 Возвращает retstring
```

<a id="sym-761510"></a>

## pxr_CLI::CLI::Validator::description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3668 · function

```
CLI11_NODISCARD CLI11_INLINE Validator pxr_CLI::CLI::Validator::description(std::string validator_desc) const
```

AST · строки 3668–3672

```
3669 Объявляет — Validator newval(*this);
3670 Записывает в newval.desc_function_ значение [validator_desc]() { return validator_desc; }
3671 Возвращает newval
```

<a id="sym-761511"></a>

## pxr_CLI::CLI::Validator::description::__anon06fa16e42402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3670 · function

```
pxr_CLI::CLI::Validator::description::__anon06fa16e42402()
```

Лямбда AST · строки 3670–3670

```
3670 Захват лямбды — [validator_desc]
3670 Возвращает validator_desc
```

<a id="sym-761512"></a>

## pxr_CLI::CLI::Validator::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3674 · function

```
CLI11_INLINE Validator pxr_CLI::CLI::Validator::operator &(const Validator & other) const
```

AST · строки 3674–3694

```
3675 Объявляет — Validator newval;
3677 Вызывает newval._merge_description(*this, other, " AND ")
3680 Объявляет — const std::function<std::string(std::string & filename)> &f1 = func_;
3681 Объявляет — const std::function<std::string(std::string & filename)> &f2 = other.func_;
3683 Записывает в newval.func_ значение [f1, f2](std::string &input) { std::string s1 = f1(input); std::string s2 = f2(input); if(!s1.empty() && !s2.empty()) return std::string("(") + s1 + ") AND (" + s2 + ")"; return s1 + s2; }
3691 Записывает в newval.active_ значение active_ && other.active_
3692 Записывает в newval.application_index_ значение application_index_
3693 Возвращает newval
```

<a id="sym-761513"></a>

## pxr_CLI::CLI::Validator::operator &::__anon06fa16e42502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3683 · function

```
pxr_CLI::CLI::Validator::operator &::__anon06fa16e42502(std::string &input)
```

Лямбда AST · строки 3683–3689

```
3683 Захват лямбды — [f1, f2]
3684 Объявляет — std::string s1 = f1(input);
3685 Объявляет — std::string s2 = f2(input);
3686 Если (!s1.empty() && !s2.empty())
3687   Возвращает std::string("(") + s1 + ") AND (" + s2 + ")"
3688 Возвращает s1 + s2
```

<a id="sym-761514"></a>

## pxr_CLI::CLI::Validator::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3696 · function

```
CLI11_INLINE Validator pxr_CLI::CLI::Validator::operator |(const Validator & other) const
```

AST · строки 3696–3716

```
3697 Объявляет — Validator newval;
3699 Вызывает newval._merge_description(*this, other, " OR ")
3702 Объявляет — const std::function<std::string(std::string &)> &f1 = func_;
3703 Объявляет — const std::function<std::string(std::string &)> &f2 = other.func_;
3705 Записывает в newval.func_ значение [f1, f2](std::string &input) { std::string s1 = f1(input); std::string s2 = f2(input); if(s1.empty() || s2.empty()) return std::string(); return std::string("(") + s1 + ") OR (" + s2 + ")"; }
3713 Записывает в newval.active_ значение active_ && other.active_
3714 Записывает в newval.application_index_ значение application_index_
3715 Возвращает newval
```

<a id="sym-761515"></a>

## pxr_CLI::CLI::Validator::operator |::__anon06fa16e42602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3705 · function

```
pxr_CLI::CLI::Validator::operator |::__anon06fa16e42602(std::string &input)
```

Лямбда AST · строки 3705–3712

```
3705 Захват лямбды — [f1, f2]
3706 Объявляет — std::string s1 = f1(input);
3707 Объявляет — std::string s2 = f2(input);
3708 Если (s1.empty() || s2.empty())
3709   Возвращает std::string()
3711 Возвращает std::string("(") + s1 + ") OR (" + s2 + ")"
```

<a id="sym-761516"></a>

## pxr_CLI::CLI::Validator::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3718 · function

```
CLI11_INLINE Validator pxr_CLI::CLI::Validator::operator !() const
```

AST · строки 3718–3738

```
3719 Объявляет — Validator newval;
3720 Объявляет — const std::function<std::string()> &dfunc1 = desc_function_;
3721 Записывает в newval.desc_function_ значение [dfunc1]() { auto str = dfunc1(); return (!str.empty()) ? std::string("NOT ") + str : std::string{}; }
3726 Объявляет — const std::function<std::string(std::string & res)> &f1 = func_;
3728 Записывает в newval.func_ значение [f1, dfunc1](std::string &test) -> std::string { std::string s1 = f1(test); if(s1.empty()) { return std::string("check ") + dfunc1() + " succeeded improperly"; } return std::string{}; }
3735 Записывает в newval.active_ значение active_
3736 Записывает в newval.application_index_ значение application_index_
3737 Возвращает newval
```

<a id="sym-761517"></a>

## pxr_CLI::CLI::Validator::operator !::__anon06fa16e42702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3721 · function

```
pxr_CLI::CLI::Validator::operator !::__anon06fa16e42702()
```

Лямбда AST · строки 3721–3724

```
3721 Захват лямбды — [dfunc1]
3722 Объявляет — auto str = dfunc1();
3723 Возвращает (!str.empty()) ? std::string("NOT ") + str : std::string{}
```

<a id="sym-761518"></a>

## pxr_CLI::CLI::Validator::operator !::__anon06fa16e42802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3728 · function

```
std::string pxr_CLI::CLI::Validator::operator !::__anon06fa16e42802(std::string &test)
```

Лямбда AST · строки 3728–3734

```
3728 Захват лямбды — [f1, dfunc1]
3729 Объявляет — std::string s1 = f1(test);
3730 Если (s1.empty())
3731   Возвращает std::string("check ") + dfunc1() + " succeeded improperly"
3733 Возвращает std::string{}
```

<a id="sym-761519"></a>

## pxr_CLI::CLI::Validator::_merge_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3741 · function

```
CLI11_INLINE void pxr_CLI::CLI::Validator::_merge_description(const Validator & val1,const Validator & val2,const std::string & merger)
```

AST · строки 3741–3754

```
3743 Объявляет — const std::function<std::string()> &dfunc1 = val1.desc_function_;
3744 Объявляет — const std::function<std::string()> &dfunc2 = val2.desc_function_;
3746 Записывает в desc_function_ значение [=]() { std::string f1 = dfunc1(); std::string f2 = dfunc2(); if((f1.empty()) || (f2.empty())) { return f1 + f2; } return std::string(1, '(') + f1 + ')' + merger + '(' + f2 + ')'; }
```

<a id="sym-761520"></a>

## pxr_CLI::CLI::Validator::_merge_description::__anon06fa16e42902

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3746 · function

```
pxr_CLI::CLI::Validator::_merge_description::__anon06fa16e42902()
```

Лямбда AST · строки 3746–3753

```
3746 Захват лямбды — [=]
3747 Объявляет — std::string f1 = dfunc1();
3748 Объявляет — std::string f2 = dfunc2();
3749 Если ((f1.empty()) || (f2.empty()))
3750   Возвращает f1 + f2
3752 Возвращает std::string(1, '(') + f1 + ')' + merger + '(' + f2 + ')'
```

<a id="sym-761521"></a>

## pxr_CLI::CLI::detail::check_path

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3759 · function

```
CLI11_INLINE path_type pxr_CLI::CLI::detail::check_path(const char * file)
```

AST · строки 3759–3781

```
3760 Объявляет — std::error_code ec;
3761 Объявляет — auto stat = std::filesystem::status(file, ec);
3762 Если (ec)
3763   Возвращает path_type::nonexistent
3765 Выбор ветви — switch(stat.type())
3766   Ветка std::filesystem::file_type::none
3767   Ветка std::filesystem::file_type::not_found
3768     Возвращает path_type::nonexistent
3769   Ветка std::filesystem::file_type::directory
3770     Возвращает path_type::directory
3771   Ветка std::filesystem::file_type::symlink
3772   Ветка std::filesystem::file_type::block
3773   Ветка std::filesystem::file_type::character
3774   Ветка std::filesystem::file_type::fifo
3775   Ветка std::filesystem::file_type::socket
3776   Ветка std::filesystem::file_type::regular
3777   Ветка std::filesystem::file_type::unknown
3778   Ветка default
3779     Возвращает path_type::file
```

<a id="sym-761522"></a>

## pxr_CLI::CLI::detail::ExistingFileValidator::ExistingFileValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3799 · function

```
CLI11_INLINE pxr_CLI::CLI::detail::ExistingFileValidator::ExistingFileValidator()
```

Границы Ctags · строки 3799–3810

```
3800 Записывает в func_ значение [](std::string &filename) { auto path_result = check_path(filename.c_str()); if(path_result == path_type::nonexistent) { return "File does not exist: " + filename; } if(path_result == path_type::directory) { return "File is actually a directory: " + filename; } return std::string(); }
```

<a id="sym-761523"></a>

## pxr_CLI::CLI::detail::ExistingFileValidator::ExistingFileValidator::__anon06fa16e42a02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3800 · function

```
pxr_CLI::CLI::detail::ExistingFileValidator::ExistingFileValidator::__anon06fa16e42a02(std::string &filename)
```

Лямбда AST · строки 3800–3809

```
3800 Захват лямбды — []
3801 Объявляет — auto path_result = check_path(filename.c_str());
3802 Если (path_result == path_type::nonexistent)
3803   Возвращает "File does not exist: " + filename
3805 Если (path_result == path_type::directory)
3806   Возвращает "File is actually a directory: " + filename
3808 Возвращает std::string()
```

<a id="sym-761524"></a>

## pxr_CLI::CLI::detail::ExistingDirectoryValidator::ExistingDirectoryValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3812 · function

```
CLI11_INLINE pxr_CLI::CLI::detail::ExistingDirectoryValidator::ExistingDirectoryValidator()
```

Границы Ctags · строки 3812–3823

```
3813 Записывает в func_ значение [](std::string &filename) { auto path_result = check_path(filename.c_str()); if(path_result == path_type::nonexistent) { return "Directory does not exist: " + filename; } if(path_result == path_type::file) { return "Directory is actually a file: " + filename; } return std::string(); }
```

<a id="sym-761525"></a>

## pxr_CLI::CLI::detail::ExistingDirectoryValidator::ExistingDirectoryValidator::__anon06fa16e42b02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3813 · function

```
pxr_CLI::CLI::detail::ExistingDirectoryValidator::ExistingDirectoryValidator::__anon06fa16e42b02(std::string &filename)
```

Лямбда AST · строки 3813–3822

```
3813 Захват лямбды — []
3814 Объявляет — auto path_result = check_path(filename.c_str());
3815 Если (path_result == path_type::nonexistent)
3816   Возвращает "Directory does not exist: " + filename
3818 Если (path_result == path_type::file)
3819   Возвращает "Directory is actually a file: " + filename
3821 Возвращает std::string()
```

<a id="sym-761526"></a>

## pxr_CLI::CLI::detail::ExistingPathValidator::ExistingPathValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3825 · function

```
CLI11_INLINE pxr_CLI::CLI::detail::ExistingPathValidator::ExistingPathValidator()
```

Границы Ctags · строки 3825–3833

```
3826 Записывает в func_ значение [](std::string &filename) { auto path_result = check_path(filename.c_str()); if(path_result == path_type::nonexistent) { return "Path does not exist: " + filename; } return std::string(); }
```

<a id="sym-761527"></a>

## pxr_CLI::CLI::detail::ExistingPathValidator::ExistingPathValidator::__anon06fa16e42c02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3826 · function

```
pxr_CLI::CLI::detail::ExistingPathValidator::ExistingPathValidator::__anon06fa16e42c02(std::string &filename)
```

Лямбда AST · строки 3826–3832

```
3826 Захват лямбды — []
3827 Объявляет — auto path_result = check_path(filename.c_str());
3828 Если (path_result == path_type::nonexistent)
3829   Возвращает "Path does not exist: " + filename
3831 Возвращает std::string()
```

<a id="sym-761528"></a>

## pxr_CLI::CLI::detail::NonexistentPathValidator::NonexistentPathValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3835 · function

```
CLI11_INLINE pxr_CLI::CLI::detail::NonexistentPathValidator::NonexistentPathValidator()
```

Границы Ctags · строки 3835–3843

```
3836 Записывает в func_ значение [](std::string &filename) { auto path_result = check_path(filename.c_str()); if(path_result != path_type::nonexistent) { return "Path already exists: " + filename; } return std::string(); }
```

<a id="sym-761529"></a>

## pxr_CLI::CLI::detail::NonexistentPathValidator::NonexistentPathValidator::__anon06fa16e42d02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3836 · function

```
pxr_CLI::CLI::detail::NonexistentPathValidator::NonexistentPathValidator::__anon06fa16e42d02(std::string &filename)
```

Лямбда AST · строки 3836–3842

```
3836 Захват лямбды — []
3837 Объявляет — auto path_result = check_path(filename.c_str());
3838 Если (path_result != path_type::nonexistent)
3839   Возвращает "Path already exists: " + filename
3841 Возвращает std::string()
```

<a id="sym-761530"></a>

## pxr_CLI::CLI::detail::IPV4Validator::IPV4Validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3845 · function

```
CLI11_INLINE pxr_CLI::CLI::detail::IPV4Validator::IPV4Validator()
```

Границы Ctags · строки 3845–3863

```
3846 Записывает в func_ значение [](std::string &ip_addr) { auto result = CLI::detail::split(ip_addr, '.'); if(result.size() != 4) { return std::string("Invalid IPV4 address must have four parts (") + ip_addr + ')'; } int num = 0; for(const auto &var : result) { bool retval = detail::lexical_cast(var, num); if(!retval) { return std::string("Failed parsing number (") + var + ')'; } if(num < 0 || num > 255) { return std::string("Each IP number must be between 0 and 255 ") + var; } } return std::string(); }
```

<a id="sym-761531"></a>

## pxr_CLI::CLI::detail::IPV4Validator::IPV4Validator::__anon06fa16e42e02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3846 · function

```
pxr_CLI::CLI::detail::IPV4Validator::IPV4Validator::__anon06fa16e42e02(std::string &ip_addr)
```

Лямбда AST · строки 3846–3862

```
3846 Захват лямбды — []
3847 Объявляет — auto result = CLI::detail::split(ip_addr, '.');
3848 Если (result.size() != 4)
3849   Возвращает std::string("Invalid IPV4 address must have four parts (") + ip_addr + ')'
3851 Объявляет — int num = 0;
3852 Перебор — for(const auto &var : result)
3853   Объявляет — bool retval = detail::lexical_cast(var, num);
3854   Если (!retval)
3855     Возвращает std::string("Failed parsing number (") + var + ')'
3857   Если (num < 0 || num > 255)
3858     Возвращает std::string("Each IP number must be between 0 and 255 ") + var
3861 Возвращает std::string()
```

<a id="sym-761532"></a>

## pxr_CLI::CLI::FileOnDefaultPath::FileOnDefaultPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3867 · function

```
CLI11_INLINE pxr_CLI::CLI::FileOnDefaultPath::FileOnDefaultPath(std::string default_path,bool enableErrorReturn)
```

Границы Ctags · строки 3867–3889

```
3869 Записывает в func_ значение [default_path, enableErrorReturn](std::string &filename) { auto path_result = detail::check_path(filename.c_str()); if(path_result == detail::path_type::nonexistent) { std::string test_file_path = default_path; if(default_path.back() != '/' && default_path.back() != '\\') { // Add folder separator test_file_path += '/'; } test_file_path.append(filename); path_result = detail::check_path(test_file_path.c_str()); if(path_result == detail::path_type::file) { filename = test_file_path; } else { if(enableErrorReturn) { return "File does not exist: " + filename; } } } return std::string{}; }
```

<a id="sym-761533"></a>

## pxr_CLI::CLI::FileOnDefaultPath::FileOnDefaultPath::__anon06fa16e42f02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3869 · function

```
pxr_CLI::CLI::FileOnDefaultPath::FileOnDefaultPath::__anon06fa16e42f02(std::string &filename)
```

Лямбда AST · строки 3869–3888

```
3869 Захват лямбды — [default_path, enableErrorReturn]
3870 Объявляет — auto path_result = detail::check_path(filename.c_str());
3871 Если (path_result == detail::path_type::nonexistent)
3872   Объявляет — std::string test_file_path = default_path;
3873   Если (default_path.back() != '/' && default_path.back() != '\\')
3875     Обновляет test_file_path операцией += с '/'
3877   Вызывает test_file_path.append(filename)
3878   Записывает в path_result значение detail::check_path(test_file_path.c_str())
3879   Если (path_result == detail::path_type::file)
3880     Записывает в filename значение test_file_path
3881   Иначе
3882     Если (enableErrorReturn)
3883       Возвращает "File does not exist: " + filename
3887 Возвращает std::string{}
```

<a id="sym-761534"></a>

## pxr_CLI::CLI::AsSizeValue::AsSizeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3891 · function

```
CLI11_INLINE pxr_CLI::CLI::AsSizeValue::AsSizeValue(bool kb_is_1000)
```

Границы Ctags · строки 3891–3897

```
3892 Если (kb_is_1000)
3893   Вызывает description("SIZE [b, kb(=1000b), kib(=1024b), ...]")
3894 Иначе
3895   Вызывает description("SIZE [b, kb(=1024b), ...]")
```

<a id="sym-761535"></a>

## pxr_CLI::CLI::AsSizeValue::init_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3899 · function

```
CLI11_INLINE std::map<std::string,AsSizeValue::result_t> pxr_CLI::CLI::AsSizeValue::init_mapping(bool kb_is_1000)
```

Границы Ctags · строки 3899–3915

```
3900 Объявляет — std::map<std::string, result_t> m;
3901 Объявляет — result_t k_factor = kb_is_1000 ? 1000 : 1024;
3902 Объявляет — result_t ki_factor = 1024;
3903 Объявляет — result_t k = 1;
3904 Объявляет — result_t ki = 1;
3905 Записывает в m["b"] значение 1
3906 Перебор — for(std::string p : {"k", "m", "g", "t", "p", "e"})
3907   Обновляет k операцией *= с k_factor
3908   Обновляет ki операцией *= с ki_factor
3909   Записывает в m[p] значение k
3910   Записывает в m[p + "b"] значение k
3911   Записывает в m[p + "i"] значение ki
3912   Записывает в m[p + "ib"] значение ki
3914 Возвращает m
```

<a id="sym-761536"></a>

## pxr_CLI::CLI::AsSizeValue::get_mapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3917 · function

```
CLI11_INLINE std::map<std::string,AsSizeValue::result_t> pxr_CLI::CLI::AsSizeValue::get_mapping(bool kb_is_1000)
```

Границы Ctags · строки 3917–3924

```
3918 Если (kb_is_1000)
3919   Объявляет — static auto m = init_mapping(true);
3920   Возвращает m
3922 Объявляет — static auto m = init_mapping(false);
3923 Возвращает m
```

<a id="sym-761537"></a>

## pxr_CLI::CLI::detail::split_program_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 3928 · function

```
CLI11_INLINE std::pair<std::string,std::string> pxr_CLI::CLI::detail::split_program_name(std::string commandline)
```

Границы Ctags · строки 3928–3971

```
3930 Объявляет — std::pair<std::string, std::string> vals;
3931 Вызывает trim(commandline)
3932 Объявляет — auto esp = commandline.find_first_of(' ', 1);
3933 Цикл с условием — while(detail::check_path(commandline.substr(0, esp).c_str()) != path_type::file)
3934   Записывает в esp значение commandline.find_first_of(' ', esp + 1)
3935   Если (esp == std::string::npos)
3938     Если (commandline[0] == '"' || commandline[0] == '\'' || commandline[0] == '`')
3939       Объявляет — bool embeddedQuote = false;
3940       Объявляет — auto keyChar = commandline[0];
3941       Объявляет — auto end = commandline.find_first_of(keyChar, 1);
3942       Цикл с условием — while((end != std::string::npos) && (commandline[end - 1] == '\\'))
3943         Записывает в end значение commandline.find_first_of(keyChar, end + 1)
3944         Записывает в embeddedQuote значение true
3946       Если (end != std::string::npos)
3947         Записывает в vals.first значение commandline.substr(1, end - 1)
3948         Записывает в esp значение end + 1
3949         Если (embeddedQuote)
3950           Записывает в vals.first значение find_and_replace(vals.first, std::string("\\") + keyChar, std::string(1, keyChar))
3952       Иначе
3953         Записывает в esp значение commandline.find_first_of(' ', 1)
3955     Иначе
3956       Записывает в esp значение commandline.find_first_of(' ', 1)
3959     Выходит из ближайшего цикла или switch — break;
3962 Если (vals.first.empty())
3963   Записывает в vals.first значение commandline.substr(0, esp)
3964   Вызывает rtrim(vals.first)
3968 Записывает в vals.second значение (esp < commandline.length() - 1) ? commandline.substr(esp + 1) : std::string{}
3969 Вызывает ltrim(vals.second)
3970 Возвращает vals
```

<a id="sym-761538"></a>

## pxr_CLI::CLI::FormatterBase::FormatterBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4014 · prototype

```
pxr_CLI::CLI::FormatterBase::FormatterBase()
```

Явное объявление · строки 4014–4014

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761539"></a>

## pxr_CLI::CLI::FormatterBase::FormatterBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4015 · prototype

```
pxr_CLI::CLI::FormatterBase::FormatterBase(const FormatterBase &)
```

Явное объявление · строки 4015–4015

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761540"></a>

## pxr_CLI::CLI::FormatterBase::FormatterBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4016 · prototype

```
pxr_CLI::CLI::FormatterBase::FormatterBase(FormatterBase &&)
```

Явное объявление · строки 4016–4016

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761541"></a>

## pxr_CLI::CLI::FormatterBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4017 · prototype

```
FormatterBase & pxr_CLI::CLI::FormatterBase::operator =(const FormatterBase &)
```

Явное объявление · строки 4017–4017

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-761542"></a>

## pxr_CLI::CLI::FormatterBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4018 · prototype

```
FormatterBase & pxr_CLI::CLI::FormatterBase::operator =(FormatterBase &&)
```

Явное объявление · строки 4018–4018

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-761543"></a>

## pxr_CLI::CLI::FormatterBase::~FormatterBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4021 · function

```
pxr_CLI::CLI::FormatterBase::~FormatterBase()
```

AST · строки 4021–4021

```
4021 Пустое тело функции.
```

<a id="sym-761544"></a>

## pxr_CLI::CLI::FormatterBase::make_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4024 · prototype

```
std::string pxr_CLI::CLI::FormatterBase::make_help(const App *,std::string,AppFormatMode) const
```

Явное объявление · строки 4024–4024

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-761545"></a>

## pxr_CLI::CLI::FormatterBase::label

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4031 · function

```
void pxr_CLI::CLI::FormatterBase::label(std::string key,std::string val)
```

AST · строки 4031–4031

```
4031 Записывает в labels_[key] значение val
```

<a id="sym-761546"></a>

## pxr_CLI::CLI::FormatterBase::column_width

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4034 · function

```
void pxr_CLI::CLI::FormatterBase::column_width(std::size_t val)
```

Выполняет присваивание column_width_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4034–4034

```
4034 Записывает в column_width_ значение val
```

<a id="sym-761547"></a>

## pxr_CLI::CLI::FormatterBase::get_label

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4041 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::FormatterBase::get_label(std::string key) const
```

Границы Ctags · строки 4041–4045

```
4042 Если (labels_.find(key) == labels_.end())
4043   Возвращает key
4044 Возвращает labels_.at(key)
```

<a id="sym-761548"></a>

## pxr_CLI::CLI::FormatterBase::get_column_width

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4048 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::FormatterBase::get_column_width() const
```

Границы Ctags · строки 4048–4048

```
4048 Возвращает column_width_
```

<a id="sym-761549"></a>

## pxr_CLI::CLI::FormatterLambda::FormatterLambda

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4062 · function

```
pxr_CLI::CLI::FormatterLambda::FormatterLambda(funct_t funct)
```

AST · строки 4062–4062

```
4062 Инициализирует — : lambda_(std::move(funct))
4062 Пустое тело функции.
```

<a id="sym-761550"></a>

## pxr_CLI::CLI::FormatterLambda::~FormatterLambda

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4065 · function

```
pxr_CLI::CLI::FormatterLambda::~FormatterLambda()
```

AST · строки 4065–4065

```
4065 Пустое тело функции.
```

<a id="sym-761551"></a>

## pxr_CLI::CLI::FormatterLambda::make_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4068 · function

```
std::string pxr_CLI::CLI::FormatterLambda::make_help(const App * app,std::string name,AppFormatMode mode) const
```

Возвращает результат lambda_ с аргументами app, name, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4068–4070

```
4069 Возвращает lambda_(app, name, mode)
```

<a id="sym-761552"></a>

## pxr_CLI::CLI::Formatter::Formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4077 · prototype

```
pxr_CLI::CLI::Formatter::Formatter()
```

Явное объявление · строки 4077–4077

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761553"></a>

## pxr_CLI::CLI::Formatter::Formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4078 · prototype

```
pxr_CLI::CLI::Formatter::Formatter(const Formatter &)
```

Явное объявление · строки 4078–4078

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761554"></a>

## pxr_CLI::CLI::Formatter::Formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4079 · prototype

```
pxr_CLI::CLI::Formatter::Formatter(Formatter &&)
```

Явное объявление · строки 4079–4079

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761555"></a>

## pxr_CLI::CLI::Formatter::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4080 · prototype

```
Formatter & pxr_CLI::CLI::Formatter::operator =(const Formatter &)
```

Явное объявление · строки 4080–4080

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-761556"></a>

## pxr_CLI::CLI::Formatter::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4081 · prototype

```
Formatter & pxr_CLI::CLI::Formatter::operator =(Formatter &&)
```

Явное объявление · строки 4081–4081

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-761557"></a>

## pxr_CLI::CLI::Formatter::make_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4089 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Formatter::make_group(std::string group,bool is_positional,std::vector<const Option * > opts) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761558"></a>

## pxr_CLI::CLI::Formatter::make_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4092 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_positionals(const App * app) const
```

Комментарий исходника

```
This prints out just the positionals "group"
```

<a id="sym-761559"></a>

## pxr_CLI::CLI::Formatter::make_groups

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4095 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_groups(const App * app,AppFormatMode mode) const
```

Комментарий исходника

```
This prints out all the groups of options
```

<a id="sym-761560"></a>

## pxr_CLI::CLI::Formatter::make_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4098 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_subcommands(const App * app,AppFormatMode mode) const
```

Комментарий исходника

```
This prints out all the subcommands
```

<a id="sym-761561"></a>

## pxr_CLI::CLI::Formatter::make_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4101 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_subcommand(const App * sub) const
```

Комментарий исходника

```
This prints out a subcommand
```

<a id="sym-761562"></a>

## pxr_CLI::CLI::Formatter::make_expanded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4104 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_expanded(const App * sub) const
```

Комментарий исходника

```
This prints out a subcommand in help-all
```

<a id="sym-761563"></a>

## pxr_CLI::CLI::Formatter::make_footer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4107 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_footer(const App * app) const
```

Комментарий исходника

```
This prints out all the groups of options
```

<a id="sym-761564"></a>

## pxr_CLI::CLI::Formatter::make_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4110 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_description(const App * app) const
```

Комментарий исходника

```
This displays the description line
```

<a id="sym-761565"></a>

## pxr_CLI::CLI::Formatter::make_usage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4113 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_usage(const App * app,std::string name) const
```

Комментарий исходника

```
This displays the usage line
```

<a id="sym-761566"></a>

## pxr_CLI::CLI::Formatter::make_help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4116 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_help(const App *,std::string,AppFormatMode) const
```

Комментарий исходника

```
This puts everything together
```

<a id="sym-761567"></a>

## pxr_CLI::CLI::Formatter::make_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4123 · function

```
std::string pxr_CLI::CLI::Formatter::make_option(const Option * opt,bool is_positional) const
```

AST · строки 4123–4128

```
4124 Объявляет — std::stringstream out;
4125 Вызывает detail::format_help( out, make_option_name(opt, is_positional) + make_option_opts(opt), make_option_desc(opt), column_width_)
4127 Возвращает out.str()
```

<a id="sym-761568"></a>

## pxr_CLI::CLI::Formatter::make_option_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4131 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_option_name(const Option *,bool) const
```

Комментарий исходника

```
@brief This is the name part of an option, Default: left column
```

<a id="sym-761569"></a>

## pxr_CLI::CLI::Formatter::make_option_opts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4134 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_option_opts(const Option *) const
```

Комментарий исходника

```
@brief This is the options part of the name, Default: combined into left column
```

<a id="sym-761570"></a>

## pxr_CLI::CLI::Formatter::make_option_desc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4137 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_option_desc(const Option *) const
```

Комментарий исходника

```
@brief This is the description. Default: Right column, on new line if left column too large
```

<a id="sym-761571"></a>

## pxr_CLI::CLI::Formatter::make_option_usage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4140 · prototype

```
std::string pxr_CLI::CLI::Formatter::make_option_usage(const Option * opt) const
```

Комментарий исходника

```
@brief This is used to print the name on the USAGE line
```

<a id="sym-761572"></a>

## pxr_CLI::CLI::OptionBase::copy_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4200 · prototype

```
void pxr_CLI::CLI::OptionBase::copy_to(T * other) const
```

[Разбор связанной реализации](symbols-0762.md#sym-761695)

Комментарий исходника

```
Copy the contents to another similar class (one based on OptionBase)
```

<a id="sym-761573"></a>

## pxr_CLI::CLI::OptionBase::group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4206 · function

```
CRTP * pxr_CLI::CLI::OptionBase::group(const std::string & name)
```

AST · строки 4206–4212

```
4207 Если (!detail::valid_alias_name_string(name))
4208   Выбрасывает исключение — throw IncorrectConstruction("Group names may not contain newlines or null characters");
4210 Записывает в group_ значение name
4211 Возвращает static_cast<CRTP *>(this)
```

<a id="sym-761574"></a>

## pxr_CLI::CLI::OptionBase::required

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4215 · function

```
CRTP * pxr_CLI::CLI::OptionBase::required(bool value=true)
```

AST · строки 4215–4218

```
4216 Записывает в required_ значение value
4217 Возвращает static_cast<CRTP *>(this)
```

<a id="sym-761575"></a>

## pxr_CLI::CLI::OptionBase::mandatory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4221 · function

```
CRTP * pxr_CLI::CLI::OptionBase::mandatory(bool value=true)
```

Возвращает результат required с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4221–4221

```
4221 Возвращает required(value)
```

<a id="sym-761576"></a>

## pxr_CLI::CLI::OptionBase::always_capture_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4223 · function

```
CRTP * pxr_CLI::CLI::OptionBase::always_capture_default(bool value=true)
```

AST · строки 4223–4226

```
4224 Записывает в always_capture_default_ значение value
4225 Возвращает static_cast<CRTP *>(this)
```

<a id="sym-761577"></a>

## pxr_CLI::CLI::OptionBase::get_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4231 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::OptionBase::get_group() const
```

Границы Ctags · строки 4231–4231

```
4231 Возвращает group_
```

<a id="sym-761578"></a>

## pxr_CLI::CLI::OptionBase::get_required

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4234 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::OptionBase::get_required() const
```

AST · строки 4234–4234

```
4234 Возвращает required_
```

<a id="sym-761579"></a>

## pxr_CLI::CLI::OptionBase::get_ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4237 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::OptionBase::get_ignore_case() const
```

AST · строки 4237–4237

```
4237 Возвращает ignore_case_
```

<a id="sym-761580"></a>

## pxr_CLI::CLI::OptionBase::get_ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4240 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::OptionBase::get_ignore_underscore() const
```

AST · строки 4240–4240

```
4240 Возвращает ignore_underscore_
```

<a id="sym-761581"></a>

## pxr_CLI::CLI::OptionBase::get_configurable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4243 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::OptionBase::get_configurable() const
```

AST · строки 4243–4243

```
4243 Возвращает configurable_
```

<a id="sym-761582"></a>

## pxr_CLI::CLI::OptionBase::get_disable_flag_override

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4246 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::OptionBase::get_disable_flag_override() const
```

AST · строки 4246–4246

```
4246 Возвращает disable_flag_override_
```

<a id="sym-761583"></a>

## pxr_CLI::CLI::OptionBase::get_delimiter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4249 · function

```
CLI11_NODISCARD char pxr_CLI::CLI::OptionBase::get_delimiter() const
```

AST · строки 4249–4249

```
4249 Возвращает delimiter_
```

<a id="sym-761584"></a>

## pxr_CLI::CLI::OptionBase::get_always_capture_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4252 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::OptionBase::get_always_capture_default() const
```

AST · строки 4252–4252

```
4252 Возвращает always_capture_default_
```

<a id="sym-761585"></a>

## pxr_CLI::CLI::OptionBase::get_multi_option_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4255 · function

```
CLI11_NODISCARD MultiOptionPolicy pxr_CLI::CLI::OptionBase::get_multi_option_policy() const
```

AST · строки 4255–4255

```
4255 Возвращает multi_option_policy_
```

<a id="sym-761586"></a>

## pxr_CLI::CLI::OptionBase::take_last

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4260 · function

```
CRTP * pxr_CLI::CLI::OptionBase::take_last()
```

AST · строки 4260–4264

```
4261 Объявляет — auto *self = static_cast<CRTP *>(this);
4262 Вызывает self->multi_option_policy(MultiOptionPolicy::TakeLast)
4263 Возвращает self
```

<a id="sym-761587"></a>

## pxr_CLI::CLI::OptionBase::take_first

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4267 · function

```
CRTP * pxr_CLI::CLI::OptionBase::take_first()
```

AST · строки 4267–4271

```
4268 Объявляет — auto *self = static_cast<CRTP *>(this);
4269 Вызывает self->multi_option_policy(MultiOptionPolicy::TakeFirst)
4270 Возвращает self
```

<a id="sym-761588"></a>

## pxr_CLI::CLI::OptionBase::take_all

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4274 · function

```
CRTP * pxr_CLI::CLI::OptionBase::take_all()
```

AST · строки 4274–4278

```
4275 Объявляет — auto self = static_cast<CRTP *>(this);
4276 Вызывает self->multi_option_policy(MultiOptionPolicy::TakeAll)
4277 Возвращает self
```

<a id="sym-761589"></a>

## pxr_CLI::CLI::OptionBase::join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4281 · function

```
CRTP * pxr_CLI::CLI::OptionBase::join()
```

AST · строки 4281–4285

```
4282 Объявляет — auto *self = static_cast<CRTP *>(this);
4283 Вызывает self->multi_option_policy(MultiOptionPolicy::Join)
4284 Возвращает self
```

<a id="sym-761590"></a>

## pxr_CLI::CLI::OptionBase::join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4288 · function

```
CRTP * pxr_CLI::CLI::OptionBase::join(char delim)
```

AST · строки 4288–4293

```
4289 Объявляет — auto self = static_cast<CRTP *>(this);
4290 Записывает в self->delimiter_ значение delim
4291 Вызывает self->multi_option_policy(MultiOptionPolicy::Join)
4292 Возвращает self
```

<a id="sym-761591"></a>

## pxr_CLI::CLI::OptionBase::configurable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4296 · function

```
CRTP * pxr_CLI::CLI::OptionBase::configurable(bool value=true)
```

AST · строки 4296–4299

```
4297 Записывает в configurable_ значение value
4298 Возвращает static_cast<CRTP *>(this)
```

<a id="sym-761592"></a>

## pxr_CLI::CLI::OptionBase::delimiter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4302 · function

```
CRTP * pxr_CLI::CLI::OptionBase::delimiter(char value='\0')
```

AST · строки 4302–4305

```
4303 Записывает в delimiter_ значение value
4304 Возвращает static_cast<CRTP *>(this)
```

<a id="sym-761593"></a>

## pxr_CLI::CLI::OptionDefaults::OptionDefaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4312 · prototype

```
pxr_CLI::CLI::OptionDefaults::OptionDefaults()
```

Явное объявление · строки 4312–4312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761594"></a>

## pxr_CLI::CLI::OptionDefaults::multi_option_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4317 · function

```
OptionDefaults * pxr_CLI::CLI::OptionDefaults::multi_option_policy(MultiOptionPolicy value=MultiOptionPolicy::Throw)
```

AST · строки 4317–4320

```
4318 Записывает в multi_option_policy_ значение value
4319 Возвращает this
```

<a id="sym-761595"></a>

## pxr_CLI::CLI::OptionDefaults::ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4323 · function

```
OptionDefaults * pxr_CLI::CLI::OptionDefaults::ignore_case(bool value=true)
```

AST · строки 4323–4326

```
4324 Записывает в ignore_case_ значение value
4325 Возвращает this
```

<a id="sym-761596"></a>

## pxr_CLI::CLI::OptionDefaults::ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4329 · function

```
OptionDefaults * pxr_CLI::CLI::OptionDefaults::ignore_underscore(bool value=true)
```

AST · строки 4329–4332

```
4330 Записывает в ignore_underscore_ значение value
4331 Возвращает this
```

<a id="sym-761597"></a>

## pxr_CLI::CLI::OptionDefaults::disable_flag_override

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4335 · function

```
OptionDefaults * pxr_CLI::CLI::OptionDefaults::disable_flag_override(bool value=true)
```

AST · строки 4335–4338

```
4336 Записывает в disable_flag_override_ значение value
4337 Возвращает this
```

<a id="sym-761598"></a>

## pxr_CLI::CLI::OptionDefaults::delimiter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4341 · function

```
OptionDefaults * pxr_CLI::CLI::OptionDefaults::delimiter(char value='\0')
```

AST · строки 4341–4344

```
4342 Записывает в delimiter_ значение value
4343 Возвращает this
```

<a id="sym-761599"></a>

## pxr_CLI::CLI::Option::__anon06fa16e43002

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4389 · function

```
pxr_CLI::CLI::Option::__anon06fa16e43002()
```

Лямбда AST · строки 4389–4389

```
4389 Захват лямбды — []
4389 Возвращает std::string()
```

<a id="sym-761600"></a>

## pxr_CLI::CLI::Option::Option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4460 · function

```
pxr_CLI::CLI::Option::Option(std::string option_name,std::string option_description,callback_t callback,App * parent)
```

AST · строки 4460–4463

```
4461 Инициализирует — : description_(std::move(option_description)), parent_(parent), callback_(std::move(callback))
4462 Записывает в std::tie(snames_, lnames_, pname_) значение detail::get_names(detail::split_names(option_name))
```

<a id="sym-761601"></a>

## pxr_CLI::CLI::Option::Option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4469 · prototype

```
pxr_CLI::CLI::Option::Option(const Option &)
```

Явное объявление · строки 4469–4469

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-761602"></a>

## pxr_CLI::CLI::Option::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4470 · prototype

```
Option & pxr_CLI::CLI::Option::operator =(const Option &)
```

Явное объявление · строки 4470–4470

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-761603"></a>

## pxr_CLI::CLI::Option::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4473 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::Option::count() const
```

Возвращает результат results_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4473–4473

```
4473 Возвращает results_.size()
```

<a id="sym-761604"></a>

## pxr_CLI::CLI::Option::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4476 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::empty() const
```

Возвращает результат results_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4476–4476

```
4476 Возвращает results_.empty()
```

<a id="sym-761605"></a>

## pxr_CLI::CLI::Option::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4479 · function

```
pxr_CLI::CLI::Option::operator bool() const
```

Границы Ctags · строки 4479–4479

```
4479 Возвращает !empty() || force_callback_
```

<a id="sym-761606"></a>

## pxr_CLI::CLI::Option::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4482 · function

```
void pxr_CLI::CLI::Option::clear()
```

AST · строки 4482–4485

```
4483 Вызывает results_.clear()
4484 Записывает в current_option_state_ значение option_state::parsing
```

<a id="sym-761607"></a>

## pxr_CLI::CLI::Option::expected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4492 · prototype

```
Option * pxr_CLI::CLI::Option::expected(int value)
```

Комментарий исходника

```
Set the number of expected arguments
```

<a id="sym-761608"></a>

## pxr_CLI::CLI::Option::expected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4495 · prototype

```
Option * pxr_CLI::CLI::Option::expected(int value_min,int value_max)
```

Комментарий исходника

```
Set the range of expected arguments
```

<a id="sym-761609"></a>

## pxr_CLI::CLI::Option::allow_extra_args

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4499 · function

```
Option * pxr_CLI::CLI::Option::allow_extra_args(bool value=true)
```

AST · строки 4499–4502

```
4500 Записывает в allow_extra_args_ значение value
4501 Возвращает this
```

<a id="sym-761610"></a>

## pxr_CLI::CLI::Option::get_allow_extra_args

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4504 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_allow_extra_args() const
```

AST · строки 4504–4504

```
4504 Возвращает allow_extra_args_
```

<a id="sym-761611"></a>

## pxr_CLI::CLI::Option::trigger_on_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4506 · function

```
Option * pxr_CLI::CLI::Option::trigger_on_parse(bool value=true)
```

AST · строки 4506–4509

```
4507 Записывает в trigger_on_result_ значение value
4508 Возвращает this
```

<a id="sym-761612"></a>

## pxr_CLI::CLI::Option::get_trigger_on_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4511 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_trigger_on_parse() const
```

AST · строки 4511–4511

```
4511 Возвращает trigger_on_result_
```

<a id="sym-761613"></a>

## pxr_CLI::CLI::Option::force_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4514 · function

```
Option * pxr_CLI::CLI::Option::force_callback(bool value=true)
```

AST · строки 4514–4517

```
4515 Записывает в force_callback_ значение value
4516 Возвращает this
```

<a id="sym-761614"></a>

## pxr_CLI::CLI::Option::get_force_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4519 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_force_callback() const
```

AST · строки 4519–4519

```
4519 Возвращает force_callback_
```

<a id="sym-761615"></a>

## pxr_CLI::CLI::Option::run_callback_for_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4523 · function

```
Option * pxr_CLI::CLI::Option::run_callback_for_default(bool value=true)
```

AST · строки 4523–4526

```
4524 Записывает в run_callback_for_default_ значение value
4525 Возвращает this
```

<a id="sym-761616"></a>

## pxr_CLI::CLI::Option::get_run_callback_for_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4528 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_run_callback_for_default() const
```

AST · строки 4528–4528

```
4528 Возвращает run_callback_for_default_
```

<a id="sym-761617"></a>

## pxr_CLI::CLI::Option::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4531 · prototype

```
Option * pxr_CLI::CLI::Option::check(Validator validator,const std::string & validator_name="")
```

Комментарий исходника

```
Adds a Validator with a built in type name
```

<a id="sym-761618"></a>

## pxr_CLI::CLI::Option::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4534 · prototype

```
Option * pxr_CLI::CLI::Option::check(std::function<std::string (const std::string &)> Validator,std::string Validator_description="",std::string Validator_name="")
```

Комментарий исходника

```
Adds a Validator. Takes a const string& and returns an error message (empty if conversion/check is okay).
```

<a id="sym-761619"></a>

## pxr_CLI::CLI::Option::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4539 · prototype

```
Option * pxr_CLI::CLI::Option::transform(Validator Validator,const std::string & Validator_name="")
```

Комментарий исходника

```
Adds a transforming Validator with a built in type name
```

<a id="sym-761620"></a>

## pxr_CLI::CLI::Option::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4542 · prototype

```
Option * pxr_CLI::CLI::Option::transform(const std::function<std::string (std::string)> & func,std::string transform_description="",std::string transform_name="")
```

Комментарий исходника

```
Adds a Validator-like function that can change result
```

<a id="sym-761621"></a>

## pxr_CLI::CLI::Option::each

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4547 · prototype

```
Option * pxr_CLI::CLI::Option::each(const std::function<void (std::string)> & func)
```

Комментарий исходника

```
Adds a user supplied function to run on each item passed in (communicate though lambda capture)
```

<a id="sym-761622"></a>

## pxr_CLI::CLI::Option::get_validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4550 · prototype

```
Validator * pxr_CLI::CLI::Option::get_validator(const std::string & Validator_name="")
```

Комментарий исходника

```
Get a named Validator
```

<a id="sym-761623"></a>

## pxr_CLI::CLI::Option::get_validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4553 · prototype

```
Validator * pxr_CLI::CLI::Option::get_validator(int index)
```

Комментарий исходника

```
Get a Validator by index NOTE: this may not be the order of definition
```

<a id="sym-761624"></a>

## pxr_CLI::CLI::Option::needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4556 · function

```
Option * pxr_CLI::CLI::Option::needs(Option * opt)
```

AST · строки 4556–4561

```
4557 Если (opt != this)
4558   Вызывает needs_.insert(opt)
4560 Возвращает this
```

<a id="sym-761625"></a>

## pxr_CLI::CLI::Option::needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4564 · function

```
Option * pxr_CLI::CLI::Option::needs(std::string opt_name)
```

AST · строки 4564–4570

```
4565 Объявляет — auto opt = static_cast<T *>(parent_)->get_option_no_throw(opt_name);
4566 Если (opt == nullptr)
4567   Выбрасывает исключение — throw IncorrectConstruction::MissingOption(opt_name);
4569 Возвращает needs(opt)
```

<a id="sym-761626"></a>

## pxr_CLI::CLI::Option::needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4573 · function

```
Option * pxr_CLI::CLI::Option::needs(A opt,B opt1,ARG...args)
```

AST · строки 4573–4576

```
4574 Вызывает needs(opt)
4575 Возвращает needs(opt1, args...)
```

<a id="sym-761627"></a>

## pxr_CLI::CLI::Option::remove_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4579 · prototype

```
bool pxr_CLI::CLI::Option::remove_needs(Option * opt)
```

Комментарий исходника

```
Remove needs link from an option. Returns true if the option really was in the needs list.
```

<a id="sym-761628"></a>

## pxr_CLI::CLI::Option::excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4582 · prototype

```
Option * pxr_CLI::CLI::Option::excludes(Option * opt)
```

Комментарий исходника

```
Sets excluded options
```

<a id="sym-761629"></a>

## pxr_CLI::CLI::Option::excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4585 · function

```
Option * pxr_CLI::CLI::Option::excludes(std::string opt_name)
```

AST · строки 4585–4591

```
4586 Объявляет — auto opt = static_cast<T *>(parent_)->get_option_no_throw(opt_name);
4587 Если (opt == nullptr)
4588   Выбрасывает исключение — throw IncorrectConstruction::MissingOption(opt_name);
4590 Возвращает excludes(opt)
```

<a id="sym-761630"></a>

## pxr_CLI::CLI::Option::excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4594 · function

```
Option * pxr_CLI::CLI::Option::excludes(A opt,B opt1,ARG...args)
```

AST · строки 4594–4597

```
4595 Вызывает excludes(opt)
4596 Возвращает excludes(opt1, args...)
```

<a id="sym-761631"></a>

## pxr_CLI::CLI::Option::remove_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4600 · prototype

```
bool pxr_CLI::CLI::Option::remove_excludes(Option * opt)
```

Комментарий исходника

```
Remove needs link from an option. Returns true if the option really was in the needs list.
```

<a id="sym-761632"></a>

## pxr_CLI::CLI::Option::envname

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4603 · function

```
Option * pxr_CLI::CLI::Option::envname(std::string name)
```

AST · строки 4603–4606

```
4604 Записывает в envname_ значение std::move(name)
4605 Возвращает this
```

<a id="sym-761633"></a>

## pxr_CLI::CLI::Option::ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4612 · prototype

```
Option * pxr_CLI::CLI::Option::ignore_case(bool value=true)
```

[Разбор связанной реализации](symbols-0762.md#sym-761711)

Комментарий исходника

```
Ignore case

The template hides the fact that we don't have the definition of App yet.
You are never expected to add an argument to the template here.
```

<a id="sym-761634"></a>

## pxr_CLI::CLI::Option::ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4618 · prototype

```
Option * pxr_CLI::CLI::Option::ignore_underscore(bool value=true)
```

[Разбор связанной реализации](symbols-0762.md#sym-761712)

Комментарий исходника

```
Ignore underscores in the option names

The template hides the fact that we don't have the definition of App yet.
You are never expected to add an argument to the template here.
```

<a id="sym-761635"></a>

## pxr_CLI::CLI::Option::multi_option_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4621 · prototype

```
Option * pxr_CLI::CLI::Option::multi_option_policy(MultiOptionPolicy value=MultiOptionPolicy::Throw)
```

Комментарий исходника

```
Take the last argument if given multiple times (or another policy)
```

<a id="sym-761636"></a>

## pxr_CLI::CLI::Option::disable_flag_override

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4624 · function

```
Option * pxr_CLI::CLI::Option::disable_flag_override(bool value=true)
```

AST · строки 4624–4627

```
4625 Записывает в disable_flag_override_ значение value
4626 Возвращает this
```

<a id="sym-761637"></a>

## pxr_CLI::CLI::Option::get_type_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4633 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_type_size() const
```

AST · строки 4633–4633

```
4633 Возвращает type_size_min_
```

<a id="sym-761638"></a>

## pxr_CLI::CLI::Option::get_type_size_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4636 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_type_size_min() const
```

AST · строки 4636–4636

```
4636 Возвращает type_size_min_
```

<a id="sym-761639"></a>

## pxr_CLI::CLI::Option::get_type_size_max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4638 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_type_size_max() const
```

AST · строки 4638–4638

```
4638 Возвращает type_size_max_
```

<a id="sym-761640"></a>

## pxr_CLI::CLI::Option::get_inject_separator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4641 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_inject_separator() const
```

AST · строки 4641–4641

```
4641 Возвращает inject_separator_
```

<a id="sym-761641"></a>

## pxr_CLI::CLI::Option::get_envname

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4644 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Option::get_envname() const
```

Границы Ctags · строки 4644–4644

```
4644 Возвращает envname_
```

<a id="sym-761642"></a>

## pxr_CLI::CLI::Option::get_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4647 · function

```
CLI11_NODISCARD std::set<Option * > pxr_CLI::CLI::Option::get_needs() const
```

Границы Ctags · строки 4647–4647

```
4647 Возвращает needs_
```

<a id="sym-761643"></a>

## pxr_CLI::CLI::Option::get_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4650 · function

```
CLI11_NODISCARD std::set<Option * > pxr_CLI::CLI::Option::get_excludes() const
```

Границы Ctags · строки 4650–4650

```
4650 Возвращает excludes_
```

<a id="sym-761644"></a>

## pxr_CLI::CLI::Option::get_default_str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4653 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Option::get_default_str() const
```

Границы Ctags · строки 4653–4653

```
4653 Возвращает default_str_
```

<a id="sym-761645"></a>

## pxr_CLI::CLI::Option::get_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4656 · function

```
CLI11_NODISCARD callback_t pxr_CLI::CLI::Option::get_callback() const
```

AST · строки 4656–4656

```
4656 Возвращает callback_
```

<a id="sym-761646"></a>

## pxr_CLI::CLI::Option::get_lnames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4659 · function

```
CLI11_NODISCARD const std::vector<std::string> & pxr_CLI::CLI::Option::get_lnames() const
```

AST · строки 4659–4659

```
4659 Возвращает lnames_
```

<a id="sym-761647"></a>

## pxr_CLI::CLI::Option::get_snames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4662 · function

```
CLI11_NODISCARD const std::vector<std::string> & pxr_CLI::CLI::Option::get_snames() const
```

AST · строки 4662–4662

```
4662 Возвращает snames_
```

<a id="sym-761648"></a>

## pxr_CLI::CLI::Option::get_fnames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4665 · function

```
CLI11_NODISCARD const std::vector<std::string> & pxr_CLI::CLI::Option::get_fnames() const
```

AST · строки 4665–4665

```
4665 Возвращает fnames_
```

<a id="sym-761649"></a>

## pxr_CLI::CLI::Option::get_single_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4667 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::Option::get_single_name() const
```

Границы Ctags · строки 4667–4678

```
4668 Если (!lnames_.empty())
4669   Возвращает lnames_[0]
4671 Если (!pname_.empty())
4672   Возвращает pname_
4674 Если (!snames_.empty())
4675   Возвращает snames_[0]
4677 Возвращает envname_
```

<a id="sym-761650"></a>

## pxr_CLI::CLI::Option::get_expected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4680 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_expected() const
```

AST · строки 4680–4680

```
4680 Возвращает expected_min_
```

<a id="sym-761651"></a>

## pxr_CLI::CLI::Option::get_expected_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4683 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_expected_min() const
```

AST · строки 4683–4683

```
4683 Возвращает expected_min_
```

<a id="sym-761652"></a>

## pxr_CLI::CLI::Option::get_expected_max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4685 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_expected_max() const
```

AST · строки 4685–4685

```
4685 Возвращает expected_max_
```

<a id="sym-761653"></a>

## pxr_CLI::CLI::Option::get_items_expected_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4688 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_items_expected_min() const
```

AST · строки 4688–4688

```
4688 Возвращает type_size_min_ * expected_min_
```

<a id="sym-761654"></a>

## pxr_CLI::CLI::Option::get_items_expected_max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4691 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_items_expected_max() const
```

AST · строки 4691–4694

```
4692 Объявляет — int t = type_size_max_;
4693 Возвращает detail::checked_multiply(t, expected_max_) ? t : detail::expected_max_vector_size
```

<a id="sym-761655"></a>

## pxr_CLI::CLI::Option::get_items_expected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4696 · function

```
CLI11_NODISCARD int pxr_CLI::CLI::Option::get_items_expected() const
```

Возвращает результат get_items_expected_min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4696–4696

```
4696 Возвращает get_items_expected_min()
```

<a id="sym-761656"></a>

## pxr_CLI::CLI::Option::get_positional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4699 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_positional() const
```

AST · строки 4699–4699

```
4699 Возвращает pname_.length() > 0
```

<a id="sym-761657"></a>

## pxr_CLI::CLI::Option::nonpositional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4702 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::nonpositional() const
```

AST · строки 4702–4702

```
4702 Возвращает (snames_.size() + lnames_.size()) > 0
```

<a id="sym-761658"></a>

## pxr_CLI::CLI::Option::has_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4705 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::has_description() const
```

AST · строки 4705–4705

```
4705 Возвращает description_.length() > 0
```

<a id="sym-761659"></a>

## pxr_CLI::CLI::Option::get_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4708 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::Option::get_description() const
```

Границы Ctags · строки 4708–4708

```
4708 Возвращает description_
```

<a id="sym-761660"></a>

## pxr_CLI::CLI::Option::description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4711 · function

```
Option * pxr_CLI::CLI::Option::description(std::string option_description)
```

AST · строки 4711–4714

```
4712 Записывает в description_ значение std::move(option_description)
4713 Возвращает this
```

<a id="sym-761661"></a>

## pxr_CLI::CLI::Option::option_text

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4716 · function

```
Option * pxr_CLI::CLI::Option::option_text(std::string text)
```

AST · строки 4716–4719

```
4717 Записывает в option_text_ значение std::move(text)
4718 Возвращает this
```

<a id="sym-761662"></a>

## pxr_CLI::CLI::Option::get_option_text

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4721 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::Option::get_option_text() const
```

Границы Ctags · строки 4721–4721

```
4721 Возвращает option_text_
```

<a id="sym-761663"></a>

## pxr_CLI::CLI::Option::get_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4731 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Option::get_name(bool positional=false,bool all_options=false) const
```

Комментарий исходника

```
\brief Gets a comma separated list of names.
Will include / prefer the positional name if positional is true.
If all_options is false, pick just the most descriptive name to show.
Use `get_name(true)` to get the positional name (replaces `get_pname`)
```

<a id="sym-761664"></a>

## pxr_CLI::CLI::Option::run_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4740 · prototype

```
void pxr_CLI::CLI::Option::run_callback()
```

Комментарий исходника

```
Process the callback
```

<a id="sym-761665"></a>

## pxr_CLI::CLI::Option::matching_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4743 · prototype

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::Option::matching_name(const Option & other) const
```

Комментарий исходника

```
If options share any of the same names, find it
```

<a id="sym-761666"></a>

## pxr_CLI::CLI::Option::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4746 · function

```
bool pxr_CLI::CLI::Option::operator ==(const Option & other) const
```

AST · строки 4746–4746

```
4746 Возвращает !matching_name(other).empty()
```

<a id="sym-761667"></a>

## pxr_CLI::CLI::Option::check_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4749 · prototype

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::check_name(const std::string & name) const
```

Комментарий исходника

```
Check a name. Requires "-" or "--" for short / long, supports positional name
```

<a id="sym-761668"></a>

## pxr_CLI::CLI::Option::check_sname

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4752 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::check_sname(std::string name) const
```

AST · строки 4752–4754

```
4753 Возвращает (detail::find_member(std::move(name), snames_, ignore_case_) >= 0)
```

<a id="sym-761669"></a>

## pxr_CLI::CLI::Option::check_lname

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4757 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::check_lname(std::string name) const
```

AST · строки 4757–4759

```
4758 Возвращает (detail::find_member(std::move(name), lnames_, ignore_case_, ignore_underscore_) >= 0)
```

<a id="sym-761670"></a>

## pxr_CLI::CLI::Option::check_fname

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4762 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::check_fname(std::string name) const
```

AST · строки 4762–4767

```
4763 Если (fnames_.empty())
4764   Возвращает false
4766 Возвращает (detail::find_member(std::move(name), fnames_, ignore_case_, ignore_underscore_) >= 0)
```

<a id="sym-761671"></a>

## pxr_CLI::CLI::Option::get_flag_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4771 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Option::get_flag_value(const std::string & name,std::string input_value) const
```

Комментарий исходника

```
Get the value that goes for a flag, nominally gets the default value but allows for overrides if not
disabled
```

<a id="sym-761672"></a>

## pxr_CLI::CLI::Option::add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4774 · prototype

```
Option * pxr_CLI::CLI::Option::add_result(std::string s)
```

Комментарий исходника

```
Puts a result at the end
```

<a id="sym-761673"></a>

## pxr_CLI::CLI::Option::add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4777 · prototype

```
Option * pxr_CLI::CLI::Option::add_result(std::string s,int & results_added)
```

Комментарий исходника

```
Puts a result at the end and get a count of the number of arguments actually added
```

<a id="sym-761674"></a>

## pxr_CLI::CLI::Option::add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4780 · prototype

```
Option * pxr_CLI::CLI::Option::add_result(std::vector<std::string> s)
```

Комментарий исходника

```
Puts a result at the end
```

<a id="sym-761675"></a>

## pxr_CLI::CLI::Option::results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4783 · function

```
CLI11_NODISCARD const results_t & pxr_CLI::CLI::Option::results() const
```

Границы Ctags · строки 4783–4783

```
4783 Возвращает results_
```

<a id="sym-761676"></a>

## pxr_CLI::CLI::Option::reduced_results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4786 · prototype

```
CLI11_NODISCARD results_t pxr_CLI::CLI::Option::reduced_results() const
```

Комментарий исходника

```
Get a copy of the results
```

<a id="sym-761677"></a>

## pxr_CLI::CLI::Option::results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4789 · function

```
void pxr_CLI::CLI::Option::results(T & output) const
```

AST · строки 4789–4817

```
4790 Объявляет — bool retval = false;
4791 Если (current_option_state_ >= option_state::reduced || (results_.size() == 1 && validators_.empty()))
4792   Объявляет — const results_t &res = (proc_results_.empty()) ? results_ : proc_results_;
4793   Записывает в retval значение detail::lexical_conversion<T, T>(res, output)
4794 Иначе
4795   Объявляет — results_t res;
4796   Если (results_.empty())
4797     Если (!default_str_.empty())
4799       Вызывает _add_result(std::string(default_str_), res)
4800       Вызывает _validate_results(res)
4801       Объявляет — results_t extra;
4802       Вызывает _reduce_results(extra, res)
4803       Если (!extra.empty())
4804         Записывает в res значение std::move(extra)
4806     Иначе
4807       Вызывает res.emplace_back()
4809   Иначе
4810     Записывает в res значение reduced_results()
4812   Записывает в retval значение detail::lexical_conversion<T, T>(res, output)
4814 Если (!retval)
4815   Выбрасывает исключение — throw ConversionError(get_name(), results_);
```

<a id="sym-761678"></a>

## pxr_CLI::CLI::Option::as

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4820 · function

```
CLI11_NODISCARD T pxr_CLI::CLI::Option::as() const
```

AST · строки 4820–4824

```
4821 Объявляет — T output;
4822 Вызывает results(output)
4823 Возвращает output
```

<a id="sym-761679"></a>

## pxr_CLI::CLI::Option::get_callback_run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4827 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::Option::get_callback_run() const
```

AST · строки 4827–4827

```
4827 Возвращает (current_option_state_ == option_state::callback_run)
```

<a id="sym-761680"></a>

## pxr_CLI::CLI::Option::type_name_fn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4834 · function

```
Option * pxr_CLI::CLI::Option::type_name_fn(std::function<std::string ()> typefun)
```

AST · строки 4834–4837

```
4835 Записывает в type_name_ значение std::move(typefun)
4836 Возвращает this
```

<a id="sym-761681"></a>

## pxr_CLI::CLI::Option::type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4840 · function

```
Option * pxr_CLI::CLI::Option::type_name(std::string typeval)
```

AST · строки 4840–4843

```
4841 Вызывает type_name_fn([typeval]() { return typeval; })
4842 Возвращает this
```

<a id="sym-761682"></a>

## pxr_CLI::CLI::Option::type_name::__anon06fa16e43102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4841 · function

```
pxr_CLI::CLI::Option::type_name::__anon06fa16e43102()
```

Лямбда AST · строки 4841–4841

```
4841 Захват лямбды — [typeval]
4841 Возвращает typeval
```

<a id="sym-761683"></a>

## pxr_CLI::CLI::Option::type_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4846 · prototype

```
Option * pxr_CLI::CLI::Option::type_size(int option_type_size)
```

Комментарий исходника

```
Set a custom option size
```

<a id="sym-761684"></a>

## pxr_CLI::CLI::Option::type_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4849 · prototype

```
Option * pxr_CLI::CLI::Option::type_size(int option_type_size_min,int option_type_size_max)
```

Комментарий исходника

```
Set a custom option type size range
```

<a id="sym-761685"></a>

## pxr_CLI::CLI::Option::inject_separator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4852 · function

```
void pxr_CLI::CLI::Option::inject_separator(bool value=true)
```

Выполняет присваивание inject_separator_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4852–4852

```
4852 Записывает в inject_separator_ значение value
```

<a id="sym-761686"></a>

## pxr_CLI::CLI::Option::default_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4855 · function

```
Option * pxr_CLI::CLI::Option::default_function(const std::function<std::string ()> & func)
```

AST · строки 4855–4858

```
4856 Записывает в default_function_ значение func
4857 Возвращает this
```

<a id="sym-761687"></a>

## pxr_CLI::CLI::Option::capture_default_str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4861 · function

```
Option * pxr_CLI::CLI::Option::capture_default_str()
```

AST · строки 4861–4866

```
4862 Если (default_function_)
4863   Записывает в default_str_ значение default_function_()
4865 Возвращает this
```

<a id="sym-761688"></a>

## pxr_CLI::CLI::Option::default_str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4869 · function

```
Option * pxr_CLI::CLI::Option::default_str(std::string val)
```

AST · строки 4869–4872

```
4870 Записывает в default_str_ значение std::move(val)
4871 Возвращает this
```

<a id="sym-761689"></a>

## pxr_CLI::CLI::Option::default_val

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4876 · function

```
Option * pxr_CLI::CLI::Option::default_val(const X & val)
```

AST · строки 4876–4900

```
4877 Объявляет — std::string val_str = detail::to_string(val);
4878 Объявляет — auto old_option_state = current_option_state_;
4879 Объявляет — results_t old_results{std::move(results_)};
4880 Вызывает results_.clear()
4881 Защищённый блок — try
4882   Вызывает add_result(val_str)
4884   Если (run_callback_for_default_ && !trigger_on_result_)
4885     Вызывает run_callback()
4886     Записывает в current_option_state_ значение option_state::parsing
4887   Иначе
4888     Вызывает _validate_results(results_)
4889     Записывает в current_option_state_ значение old_option_state
4891   Обработчик исключения — catch(const CLI::Error &)
4893     Записывает в results_ значение std::move(old_results)
4894     Записывает в current_option_state_ значение old_option_state
4895     Выбрасывает исключение — throw;
4897 Записывает в results_ значение std::move(old_results)
4898 Записывает в default_str_ значение std::move(val_str)
4899 Возвращает this
```

<a id="sym-761690"></a>

## pxr_CLI::CLI::Option::get_type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4903 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::Option::get_type_name() const
```

Комментарий исходника

```
Get the full typename for this option
```

<a id="sym-761691"></a>

## pxr_CLI::CLI::Option::_validate_results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4907 · prototype

```
void pxr_CLI::CLI::Option::_validate_results(results_t & res) const
```

Комментарий исходника

```
Run the results through the Validators
```

<a id="sym-761692"></a>

## pxr_CLI::CLI::Option::_reduce_results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4912 · prototype

```
void pxr_CLI::CLI::Option::_reduce_results(results_t & out,const results_t & original) const
```

Комментарий исходника

```
reduce the results in accordance with the MultiOptionPolicy
@param[out] out results are assigned to res if there if they are different
```

<a id="sym-761693"></a>

## pxr_CLI::CLI::Option::_validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4915 · prototype

```
std::string pxr_CLI::CLI::Option::_validate(std::string & result,int index) const
```

Комментарий исходника

```
Run a result through the Validators
```

<a id="sym-761694"></a>

## pxr_CLI::CLI::Option::_add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4918 · prototype

```
int pxr_CLI::CLI::Option::_add_result(std::string && result,std::vector<std::string> & res) const
```

Комментарий исходника

```
Add a single result to the result set, taking into account delimiters
```

<a id="sym-761695"></a>

## pxr_CLI::CLI::OptionBase::copy_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4924 · function

```
void pxr_CLI::CLI::OptionBase::copy_to(T * other) const
```

AST · строки 4924–4934

```
4925 Вызывает other->group(group_)
4926 Вызывает other->required(required_)
4927 Вызывает other->ignore_case(ignore_case_)
4928 Вызывает other->ignore_underscore(ignore_underscore_)
4929 Вызывает other->configurable(configurable_)
4930 Вызывает other->disable_flag_override(disable_flag_override_)
4931 Вызывает other->delimiter(delimiter_)
4932 Вызывает other->always_capture_default(always_capture_default_)
4933 Вызывает other->multi_option_policy(multi_option_policy_)
```

<a id="sym-761696"></a>

## pxr_CLI::CLI::Option::expected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4936 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::expected(int value)
```

AST · строки 4936–4955

```
4937 Если (value < 0)
4938   Записывает в expected_min_ значение -value
4939   Если (expected_max_ < expected_min_)
4940     Записывает в expected_max_ значение expected_min_
4942   Записывает в allow_extra_args_ значение true
4943   Записывает в flag_like_ значение false
4944 Иначе
4944   Если (value == detail::expected_max_vector_size)
4945     Записывает в expected_min_ значение 1
4946     Записывает в expected_max_ значение detail::expected_max_vector_size
4947     Записывает в allow_extra_args_ значение true
4948     Записывает в flag_like_ значение false
4949   Иначе
4950     Записывает в expected_min_ значение value
4951     Записывает в expected_max_ значение value
4952     Записывает в flag_like_ значение (expected_min_ == 0)
4954 Возвращает this
```

<a id="sym-761697"></a>

## pxr_CLI::CLI::Option::expected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4957 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::expected(int value_min,int value_max)
```

AST · строки 4957–4974

```
4958 Если (value_min < 0)
4959   Записывает в value_min значение -value_min
4962 Если (value_max < 0)
4963   Записывает в value_max значение detail::expected_max_vector_size
4965 Если (value_max < value_min)
4966   Записывает в expected_min_ значение value_max
4967   Записывает в expected_max_ значение value_min
4968 Иначе
4969   Записывает в expected_max_ значение value_max
4970   Записывает в expected_min_ значение value_min
4973 Возвращает this
```

<a id="sym-761698"></a>

## pxr_CLI::CLI::Option::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4976 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::check(Validator validator,const std::string & validator_name)
```

AST · строки 4976–4982

```
4977 Вызывает validator.non_modifying()
4978 Вызывает validators_.push_back(std::move(validator))
4979 Если (!validator_name.empty())
4980   Вызывает validators_.back().name(validator_name)
4981 Возвращает this
```

<a id="sym-761699"></a>

## pxr_CLI::CLI::Option::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4984 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::check(std::function<std::string (const std::string &)> Validator,std::string Validator_description,std::string Validator_name)
```

AST · строки 4984–4990

```
4987 Вызывает validators_.emplace_back(Validator, std::move(Validator_description), std::move(Validator_name))
4988 Вызывает validators_.back().non_modifying()
4989 Возвращает this
```

<a id="sym-761700"></a>

## pxr_CLI::CLI::Option::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4992 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::transform(Validator Validator,const std::string & Validator_name)
```

AST · строки 4992–4997

```
4993 Вызывает validators_.insert(validators_.begin(), std::move(Validator))
4994 Если (!Validator_name.empty())
4995   Вызывает validators_.front().name(Validator_name)
4996 Возвращает this
```

<a id="sym-761701"></a>

## pxr_CLI::CLI::Option::transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 4999 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::transform(const std::function<std::string (std::string)> & func,std::string transform_description,std::string transform_name)
```

AST · строки 4999–5012

```
5002 Вызывает validators_.insert(validators_.begin(), Validator( [func](std::string &val) { val = func(val); return std::string{}; }, std::move(transform_description), std::move(transform_name)))
5011 Возвращает this
```

<a id="sym-761702"></a>

## pxr_CLI::CLI::Option::transform::__anon06fa16e43202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5004 · function

```
pxr_CLI::CLI::Option::transform::__anon06fa16e43202(std::string &val)
```

Лямбда AST · строки 5004–5007

```
5004 Захват лямбды — [func]
5005 Записывает в val значение func(val)
5006 Возвращает std::string{}
```

<a id="sym-761703"></a>

## pxr_CLI::CLI::Option::each

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5014 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::each(const std::function<void (std::string)> & func)
```

AST · строки 5014–5022

```
5015 Вызывает validators_.emplace_back( [func](std::string &inout) { func(inout); return std::string{}; }, std::string{})
5021 Возвращает this
```

<a id="sym-761704"></a>

## pxr_CLI::CLI::Option::each::__anon06fa16e43302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5016 · function

```
pxr_CLI::CLI::Option::each::__anon06fa16e43302(std::string &inout)
```

Лямбда AST · строки 5016–5019

```
5016 Захват лямбды — [func]
5017 Вызывает func(inout)
5018 Возвращает std::string{}
```

<a id="sym-761705"></a>

## pxr_CLI::CLI::Option::each::__anon06fa16e43402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5020 · function

```
pxr_CLI::CLI::Option::each::__anon06fa16e43402(std::string &inout)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-761705)

<a id="sym-761706"></a>

## pxr_CLI::CLI::Option::get_validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5024 · function

```
CLI11_INLINE Validator * pxr_CLI::CLI::Option::get_validator(const std::string & Validator_name)
```

AST · строки 5024–5034

```
5025 Перебор — for(auto &Validator : validators_)
5026   Если (Validator_name == Validator.get_name())
5027     Возвращает &Validator
5030 Если ((Validator_name.empty()) && (!validators_.empty()))
5031   Возвращает &(validators_.front())
5033 Выбрасывает исключение — throw OptionNotFound(std::string{"Validator "} + Validator_name + " Not Found");
```

<a id="sym-761707"></a>

## pxr_CLI::CLI::Option::get_validator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5036 · function

```
CLI11_INLINE Validator * pxr_CLI::CLI::Option::get_validator(int index)
```

AST · строки 5036–5042

```
5038 Если (index >= 0 && index < static_cast<int>(validators_.size()))
5039   Возвращает &(validators_[static_cast<decltype(validators_)::size_type>(index)])
5041 Выбрасывает исключение — throw OptionNotFound("Validator index is not valid");
```

<a id="sym-761708"></a>

## pxr_CLI::CLI::Option::remove_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5044 · function

```
CLI11_INLINE bool pxr_CLI::CLI::Option::remove_needs(Option * opt)
```

AST · строки 5044–5052

```
5045 Объявляет — auto iterator = std::find(std::begin(needs_), std::end(needs_), opt);
5047 Если (iterator == std::end(needs_))
5048   Возвращает false
5050 Вызывает needs_.erase(iterator)
5051 Возвращает true
```

<a id="sym-761709"></a>

## pxr_CLI::CLI::Option::excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5054 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::excludes(Option * opt)
```

AST · строки 5054–5067

```
5055 Если (opt == this)
5056   Выбрасывает исключение — throw(IncorrectConstruction("and option cannot exclude itself"));
5058 Вызывает excludes_.insert(opt)
5061 Вызывает opt->excludes_.insert(this)
5066 Возвращает this
```

<a id="sym-761710"></a>

## pxr_CLI::CLI::Option::remove_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5069 · function

```
CLI11_INLINE bool pxr_CLI::CLI::Option::remove_excludes(Option * opt)
```

AST · строки 5069–5077

```
5070 Объявляет — auto iterator = std::find(std::begin(excludes_), std::end(excludes_), opt);
5072 Если (iterator == std::end(excludes_))
5073   Возвращает false
5075 Вызывает excludes_.erase(iterator)
5076 Возвращает true
```

<a id="sym-761711"></a>

## pxr_CLI::CLI::Option::ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5079 · function

```
Option * pxr_CLI::CLI::Option::ignore_case(bool value)
```

AST · строки 5079–5097

```
5080 Если (!ignore_case_ && value)
5081   Записывает в ignore_case_ значение value
5082   Объявляет — auto *parent = static_cast<T *>(parent_);
5083   Перебор — for(const Option_p &opt : parent->options_)
5084     Если (opt.get() == this)
5085       Переходит к следующей итерации — continue;
5087     Объявляет — const auto &omatch = opt->matching_name(*this);
5088     Если (!omatch.empty())
5089       Записывает в ignore_case_ значение false
5090       Выбрасывает исключение — throw OptionAlreadyAdded("adding ignore case caused a name conflict with " + omatch);
5093 Иначе
5094   Записывает в ignore_case_ значение value
5096 Возвращает this
```

<a id="sym-761712"></a>

## pxr_CLI::CLI::Option::ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5099 · function

```
Option * pxr_CLI::CLI::Option::ignore_underscore(bool value)
```

AST · строки 5099–5118

```
5101 Если (!ignore_underscore_ && value)
5102   Записывает в ignore_underscore_ значение value
5103   Объявляет — auto *parent = static_cast<T *>(parent_);
5104   Перебор — for(const Option_p &opt : parent->options_)
5105     Если (opt.get() == this)
5106       Переходит к следующей итерации — continue;
5108     Объявляет — const auto &omatch = opt->matching_name(*this);
5109     Если (!omatch.empty())
5110       Записывает в ignore_underscore_ значение false
5111       Выбрасывает исключение — throw OptionAlreadyAdded("adding ignore underscore caused a name conflict with " + omatch);
5114 Иначе
5115   Записывает в ignore_underscore_ значение value
5117 Возвращает this
```

<a id="sym-761713"></a>

## pxr_CLI::CLI::Option::multi_option_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5120 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::multi_option_policy(MultiOptionPolicy value)
```

AST · строки 5120–5131

```
5121 Если (value != multi_option_policy_)
5122   Если (multi_option_policy_ == MultiOptionPolicy::Throw && expected_max_ == detail::expected_max_vector_size && expected_min_ > 1)
5125     Записывает в expected_max_ значение expected_min_
5127   Записывает в multi_option_policy_ значение value
5128   Записывает в current_option_state_ значение option_state::parsing
5130 Возвращает this
```

<a id="sym-761714"></a>

## pxr_CLI::CLI::Option::get_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5133 · function

```
CLI11_NODISCARD CLI11_INLINE std::string pxr_CLI::CLI::Option::get_name(bool positional,bool all_options) const
```

Границы Ctags · строки 5133–5184

```
5134 Если (get_group().empty())
5135   Возвращает {}
5137 Если (all_options)
5139   Объявляет — std::vector<std::string> name_list;
5142   Если ((positional && (!pname_.empty())) || (snames_.empty() && lnames_.empty()))
5143     Вызывает name_list.push_back(pname_)
5145   Если ((get_items_expected() == 0) && (!fnames_.empty()))
5146     Перебор — for(const std::string &sname : snames_)
5147       Вызывает name_list.push_back("-" + sname)
5148       Если (check_fname(sname))
5149         Обновляет name_list.back() операцией += с "{" + get_flag_value(sname, "") + "}"
5153     Перебор — for(const std::string &lname : lnames_)
5154       Вызывает name_list.push_back("--" + lname)
5155       Если (check_fname(lname))
5156         Обновляет name_list.back() операцией += с "{" + get_flag_value(lname, "") + "}"
5159   Иначе
5160     Перебор — for(const std::string &sname : snames_)
5161       Вызывает name_list.push_back("-" + sname)
5163     Перебор — for(const std::string &lname : lnames_)
5164       Вызывает name_list.push_back("--" + lname)
5167   Возвращает detail::join(name_list)
5171 Если (positional)
5172   Возвращает pname_
5175 Если (!lnames_.empty())
5176   Возвращает std::string(2, '-') + lnames_[0]
5179 Если (!snames_.empty())
5180   Возвращает std::string(1, '-') + snames_[0]
5183 Возвращает pname_
```

<a id="sym-761715"></a>

## pxr_CLI::CLI::Option::run_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5186 · function

```
CLI11_INLINE void pxr_CLI::CLI::Option::run_callback()
```

AST · строки 5186–5210

```
5187 Если (force_callback_ && results_.empty())
5188   Вызывает add_result(default_str_)
5190 Если (current_option_state_ == option_state::parsing)
5191   Вызывает _validate_results(results_)
5192   Записывает в current_option_state_ значение option_state::validated
5195 Если (current_option_state_ < option_state::reduced)
5196   Вызывает _reduce_results(proc_results_, results_)
5197   Записывает в current_option_state_ значение option_state::reduced
5199 Если (current_option_state_ >= option_state::reduced)
5200   Записывает в current_option_state_ значение option_state::callback_run
5201   Если (!(callback_))
5202     Завершает вызов без значения
5204   Объявляет — const results_t &send_results = proc_results_.empty() ? results_ : proc_results_;
5205   Объявляет — bool local_result = callback_(send_results);
5207   Если (!local_result)
5208     Выбрасывает исключение — throw ConversionError(get_name(), results_);
```

<a id="sym-761716"></a>

## pxr_CLI::CLI::Option::matching_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5212 · function

```
CLI11_NODISCARD CLI11_INLINE const std::string & pxr_CLI::CLI::Option::matching_name(const Option & other) const
```

Границы Ctags · строки 5212–5231

```
5213 Объявляет — static const std::string estring;
5214 Перебор — for(const std::string &sname : snames_)
5215   Если (other.check_sname(sname))
5216     Возвращает sname
5217 Перебор — for(const std::string &lname : lnames_)
5218   Если (other.check_lname(lname))
5219     Возвращает lname
5221 Если (ignore_case_ || ignore_underscore_)
5223   Перебор — for(const std::string &sname : other.snames_)
5224     Если (check_sname(sname))
5225       Возвращает sname
5226   Перебор — for(const std::string &lname : other.lnames_)
5227     Если (check_lname(lname))
5228       Возвращает lname
5230 Возвращает estring
```

<a id="sym-761717"></a>

## pxr_CLI::CLI::Option::check_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5233 · function

```
CLI11_NODISCARD CLI11_INLINE bool pxr_CLI::CLI::Option::check_name(const std::string & name) const
```

AST · строки 5233–5260

```
5235 Если (name.length() > 2 && name[0] == '-' && name[1] == '-')
5236   Возвращает check_lname(name.substr(2))
5237 Если (name.length() > 1 && name.front() == '-')
5238   Возвращает check_sname(name.substr(1))
5239 Если (!pname_.empty())
5240   Объявляет — std::string local_pname = pname_;
5241   Объявляет — std::string local_name = name;
5242   Если (ignore_underscore_)
5243     Записывает в local_pname значение detail::remove_underscore(local_pname)
5244     Записывает в local_name значение detail::remove_underscore(local_name)
5246   Если (ignore_case_)
5247     Записывает в local_pname значение detail::to_lower(local_pname)
5248     Записывает в local_name значение detail::to_lower(local_name)
5250   Если (local_name == local_pname)
5251     Возвращает true
5255 Если (!envname_.empty())
5257   Возвращает (name == envname_)
5259 Возвращает false
```

<a id="sym-761718"></a>

## pxr_CLI::CLI::Option::get_flag_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5262 · function

```
CLI11_NODISCARD CLI11_INLINE std::string pxr_CLI::CLI::Option::get_flag_value(const std::string & name,std::string input_value) const
```

Границы Ctags · строки 5262–5303

```
5264 Объявляет — static const std::string trueString{"true"};
5265 Объявляет — static const std::string falseString{"false"};
5266 Объявляет — static const std::string emptyString{"{}"};
5268 Если (disable_flag_override_)
5269   Если (!((input_value.empty()) || (input_value == emptyString)))
5270     Объявляет — auto default_ind = detail::find_member(name, fnames_, ignore_case_, ignore_underscore_);
5271     Если (default_ind >= 0)
5273       Если (default_flag_values_[static_cast<std::size_t>(default_ind)].second != input_value)
5274         Выбрасывает исключение — throw(ArgumentMismatch::FlagOverride(name));
5276     Иначе
5277       Если (input_value != trueString)
5278         Выбрасывает исключение — throw(ArgumentMismatch::FlagOverride(name));
5283 Объявляет — auto ind = detail::find_member(name, fnames_, ignore_case_, ignore_underscore_);
5284 Если ((input_value.empty()) || (input_value == emptyString))
5285   Если (flag_like_)
5286     Возвращает (ind < 0) ? trueString : default_flag_values_[static_cast<std::size_t>(ind)].second
5288   Возвращает (ind < 0) ? default_str_ : default_flag_values_[static_cast<std::size_t>(ind)].second
5290 Если (ind < 0)
5291   Возвращает input_value
5293 Если (default_flag_values_[static_cast<std::size_t>(ind)].second == falseString)
5294   Защищённый блок — try
5295     Объявляет — auto val = detail::to_flag_value(input_value);
5296     Возвращает (val == 1) ? falseString : (val == (-1) ? trueString : std::to_string(-val))
5297     Обработчик исключения — catch(const std::invalid_argument &)
5298       Возвращает input_value
5300 Иначе
5301   Возвращает input_value
```

<a id="sym-761719"></a>

## pxr_CLI::CLI::Option::add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5305 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::add_result(std::string s)
```

AST · строки 5305–5309

```
5306 Вызывает _add_result(std::move(s), results_)
5307 Записывает в current_option_state_ значение option_state::parsing
5308 Возвращает this
```

<a id="sym-761720"></a>

## pxr_CLI::CLI::Option::add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5311 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::add_result(std::string s,int & results_added)
```

AST · строки 5311–5315

```
5312 Записывает в results_added значение _add_result(std::move(s), results_)
5313 Записывает в current_option_state_ значение option_state::parsing
5314 Возвращает this
```

<a id="sym-761721"></a>

## pxr_CLI::CLI::Option::add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5317 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::add_result(std::vector<std::string> s)
```

AST · строки 5317–5323

```
5318 Записывает в current_option_state_ значение option_state::parsing
5319 Перебор — for(auto &str : s)
5320   Вызывает _add_result(std::move(str), results_)
5322 Возвращает this
```

<a id="sym-761722"></a>

## pxr_CLI::CLI::Option::reduced_results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5325 · function

```
CLI11_NODISCARD CLI11_INLINE results_t pxr_CLI::CLI::Option::reduced_results() const
```

AST · строки 5325–5341

```
5326 Объявляет — results_t res = proc_results_.empty() ? results_ : proc_results_;
5327 Если (current_option_state_ < option_state::reduced)
5328   Если (current_option_state_ == option_state::parsing)
5329     Записывает в res значение results_
5330     Вызывает _validate_results(res)
5332   Если (!res.empty())
5333     Объявляет — results_t extra;
5334     Вызывает _reduce_results(extra, res)
5335     Если (!extra.empty())
5336       Записывает в res значение std::move(extra)
5340 Возвращает res
```

<a id="sym-761723"></a>

## pxr_CLI::CLI::Option::type_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5343 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::type_size(int option_type_size)
```

AST · строки 5343–5360

```
5344 Если (option_type_size < 0)
5346   Записывает в type_size_max_ значение -option_type_size
5347   Записывает в type_size_min_ значение -option_type_size
5348   Записывает в expected_max_ значение detail::expected_max_vector_size
5349 Иначе
5350   Записывает в type_size_max_ значение option_type_size
5351   Если (type_size_max_ < detail::expected_max_vector_size)
5352     Записывает в type_size_min_ значение option_type_size
5353   Иначе
5354     Записывает в inject_separator_ значение true
5356   Если (type_size_max_ == 0)
5357     Записывает в required_ значение false
5359 Возвращает this
```

<a id="sym-761724"></a>

## pxr_CLI::CLI::Option::type_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5362 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::Option::type_size(int option_type_size_min,int option_type_size_max)
```

AST · строки 5362–5384

```
5363 Если (option_type_size_min < 0 || option_type_size_max < 0)
5365   Записывает в expected_max_ значение detail::expected_max_vector_size
5366   Записывает в option_type_size_min значение (std::abs)(option_type_size_min)
5367   Записывает в option_type_size_max значение (std::abs)(option_type_size_max)
5370 Если (option_type_size_min > option_type_size_max)
5371   Записывает в type_size_max_ значение option_type_size_min
5372   Записывает в type_size_min_ значение option_type_size_max
5373 Иначе
5374   Записывает в type_size_min_ значение option_type_size_min
5375   Записывает в type_size_max_ значение option_type_size_max
5377 Если (type_size_max_ == 0)
5378   Записывает в required_ значение false
5380 Если (type_size_max_ >= detail::expected_max_vector_size)
5381   Записывает в inject_separator_ значение true
5383 Возвращает this
```

<a id="sym-761725"></a>

## pxr_CLI::CLI::Option::get_type_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5386 · function

```
CLI11_NODISCARD CLI11_INLINE std::string pxr_CLI::CLI::Option::get_type_name() const
```

Границы Ctags · строки 5386–5397

```
5387 Объявляет — std::string full_type_name = type_name_();
5388 Если (!validators_.empty())
5389   Перебор — for(const auto &Validator : validators_)
5390     Объявляет — std::string vtype = Validator.get_description();
5391     Если (!vtype.empty())
5392       Обновляет full_type_name операцией += с ":" + vtype
5396 Возвращает full_type_name
```

<a id="sym-761726"></a>

## pxr_CLI::CLI::Option::_validate_results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5399 · function

```
CLI11_INLINE void pxr_CLI::CLI::Option::_validate_results(results_t & res) const
```

AST · строки 5399–5435

```
5401 Если (!validators_.empty())
5402   Если (type_size_max_ > 1)
5403     Объявляет — int index = 0;
5404     Если (get_items_expected_max() < static_cast<int>(res.size()) && multi_option_policy_ == CLI::MultiOptionPolicy::TakeLast)
5407       Записывает в index значение get_items_expected_max() - static_cast<int>(res.size())
5410     Перебор — for(std::string &result : res)
5411       Если (detail::is_separator(result) && type_size_max_ != type_size_min_ && index >= 0)
5412         Записывает в index значение 0
5413         Переходит к следующей итерации — continue;
5415       Объявляет — auto err_msg = _validate(result, (index >= 0) ? (index % type_size_max_) : index);
5416       Если (!err_msg.empty())
5417         Выбрасывает исключение — throw ValidationError(get_name(), err_msg);
5418       Операция — ++index
5420   Иначе
5421     Объявляет — int index = 0;
5422     Если (expected_max_ < static_cast<int>(res.size()) && multi_option_policy_ == CLI::MultiOptionPolicy::TakeLast)
5425       Записывает в index значение expected_max_ - static_cast<int>(res.size())
5427     Перебор — for(std::string &result : res)
5428       Объявляет — auto err_msg = _validate(result, index);
5429       Операция — ++index
5430       Если (!err_msg.empty())
5431         Выбрасывает исключение — throw ValidationError(get_name(), err_msg);
```

<a id="sym-761727"></a>

## pxr_CLI::CLI::Option::_reduce_results

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5437 · function

```
CLI11_INLINE void pxr_CLI::CLI::Option::_reduce_results(results_t & out,const results_t & original) const
```

AST · строки 5437–5499

```
5442 Вызывает out.clear()
5444 Выбор ветви — switch(multi_option_policy_)
5445   Ветка MultiOptionPolicy::TakeAll
5446     Выходит из ближайшего цикла или switch — break;
5447   Ветка MultiOptionPolicy::TakeLast
5449     Объявляет — std::size_t trim_size = std::min<std::size_t>( static_cast<std::size_t>(std::max<int>(get_items_expected_max(), 1)), original.size());
5451     Если (original.size() != trim_size)
5452       Вызывает out.assign(original.end() - static_cast<results_t::difference_type>(trim_size), original.end())
5454     Выходит из ближайшего цикла или switch — break;
5455   Ветка MultiOptionPolicy::TakeFirst
5456     Объявляет — std::size_t trim_size = std::min<std::size_t>( static_cast<std::size_t>(std::max<int>(get_items_expected_max(), 1)), original.size());
5458     Если (original.size() != trim_size)
5459       Вызывает out.assign(original.begin(), original.begin() + static_cast<results_t::difference_type>(trim_size))
5461     Выходит из ближайшего цикла или switch — break;
5462   Ветка MultiOptionPolicy::Join
5463     Если (results_.size() > 1)
5464       Вызывает out.push_back(detail::join(original, std::string(1, (delimiter_ == '\0') ? '\n' : delimiter_)))
5466     Выходит из ближайшего цикла или switch — break;
5467   Ветка MultiOptionPolicy::Sum
5468     Вызывает out.push_back(detail::sum_string_vector(original))
5469     Выходит из ближайшего цикла или switch — break;
5470   Ветка MultiOptionPolicy::Throw
5471   Ветка default
5472     Объявляет — auto num_min = static_cast<std::size_t>(get_items_expected_min());
5473     Объявляет — auto num_max = static_cast<std::size_t>(get_items_expected_max());
5474     Если (num_min == 0)
5475       Записывает в num_min значение 1
5477     Если (num_max == 0)
5478       Записывает в num_max значение 1
5480     Если (original.size() < num_min)
5481       Выбрасывает исключение — throw ArgumentMismatch::AtLeast(get_name(), static_cast<int>(num_min), original.size());
5483     Если (original.size() > num_max)
5484       Выбрасывает исключение — throw ArgumentMismatch::AtMost(get_name(), static_cast<int>(num_max), original.size());
5486     Выходит из ближайшего цикла или switch — break;
5491 Если (out.empty())
5492   Если (original.size() == 1 && original[0] == "{}" && get_items_expected_min() > 0)
5493     Вызывает out.push_back("{}")
5494     Вызывает out.push_back("%%")
5496 Иначе
5496   Если (out.size() == 1 && out[0] == "{}" && get_items_expected_min() > 0)
5497     Вызывает out.push_back("%%")
```

<a id="sym-761728"></a>

## pxr_CLI::CLI::Option::_validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5501 · function

```
CLI11_INLINE std::string pxr_CLI::CLI::Option::_validate(std::string & result,int index) const
```

Границы Ctags · строки 5501–5521

```
5502 Объявляет — std::string err_msg;
5503 Если (result.empty() && expected_min_ == 0)
5505   Возвращает err_msg
5507 Перебор — for(const auto &vali : validators_)
5508   Объявляет — auto v = vali.get_application_index();
5509   Если (v == -1 || v == index)
5510     Защищённый блок — try
5511       Записывает в err_msg значение vali(result)
5512       Обработчик исключения — catch(const ValidationError &err)
5513         Записывает в err_msg значение err.what()
5515     Если (!err_msg.empty())
5516       Выходит из ближайшего цикла или switch — break;
5520 Возвращает err_msg
```

<a id="sym-761729"></a>

## pxr_CLI::CLI::Option::_add_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5523 · function

```
CLI11_INLINE int pxr_CLI::CLI::Option::_add_result(std::string && result,std::vector<std::string> & res) const
```

AST · строки 5523–5553

```
5524 Объявляет — int result_count = 0;
5525 Если (allow_extra_args_ && !result.empty() && result.front() == '[' && result.back() == ']')
5527   Вызывает result.pop_back()
5529   Перебор — for(auto &var : CLI::detail::split(result.substr(1), ','))
5530     Если (!var.empty())
5531       Обновляет result_count операцией += с _add_result(std::move(var), res)
5534   Возвращает result_count
5536 Если (delimiter_ == '\0')
5537   Вызывает res.push_back(std::move(result))
5538   Операция — ++result_count
5539 Иначе
5540   Если ((result.find_first_of(delimiter_) != std::string::npos))
5541     Перебор — for(const auto &var : CLI::detail::split(result, delimiter_))
5542       Если (!var.empty())
5543         Вызывает res.push_back(var)
5544         Операция — ++result_count
5547   Иначе
5548     Вызывает res.push_back(std::move(result))
5549     Операция — ++result_count
5552 Возвращает result_count
```

<a id="sym-761730"></a>

## pxr_CLI::CLI::FailureMessage::simple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5572 · prototype

```
std::string pxr_CLI::CLI::FailureMessage::simple(const App * app,const Error & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-761731"></a>

## pxr_CLI::CLI::FailureMessage::help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5573 · prototype

```
std::string pxr_CLI::CLI::FailureMessage::help(const App * app,const Error & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-761732"></a>

## pxr_CLI::CLI::detail::default_flag_modifiers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5588 · function

```
Option * pxr_CLI::CLI::detail::default_flag_modifiers(Option * opt)
```

Возвращает результат opt->always_capture_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5588–5590

```
5589 Возвращает opt->always_capture_default()
```

<a id="sym-761733"></a>

## pxr_CLI::CLI::detail::default_flag_modifiers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5594 · function

```
Option * pxr_CLI::CLI::detail::default_flag_modifiers(Option * opt)
```

AST · строки 5594–5596

```
5595 Возвращает opt->multi_option_policy(MultiOptionPolicy::Sum)->default_str("0")->force_callback()
```

<a id="sym-761734"></a>

## pxr_CLI::CLI::App::App

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5805 · prototype

```
pxr_CLI::CLI::App::App(std::string app_description,std::string app_name,App * parent)
```

Комментарий исходника

```
Special private constructor for subcommand
```

<a id="sym-761735"></a>

## pxr_CLI::CLI::App::App

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5812 · function

```
pxr_CLI::CLI::App::App(std::string app_description="",std::string app_name="")
```

AST · строки 5812–5815

```
5813 Инициализирует — : App(app_description, app_name, nullptr)
5814 Вызывает set_help_flag("-h,--help", "Print this help message and exit")
```

<a id="sym-761736"></a>

## pxr_CLI::CLI::App::App

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5817 · prototype

```
pxr_CLI::CLI::App::App(const App &)
```

Явное объявление · строки 5817–5817

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-761737"></a>

## pxr_CLI::CLI::App::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5818 · prototype

```
App & pxr_CLI::CLI::App::operator =(const App &)
```

Явное объявление · строки 5818–5818

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-761738"></a>

## pxr_CLI::CLI::App::~App

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5821 · prototype

```
pxr_CLI::CLI::App::~App()
```

Явное объявление · строки 5821–5821

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-761739"></a>

## pxr_CLI::CLI::App::callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5829 · function

```
App * pxr_CLI::CLI::App::callback(std::function<void ()> app_callback)
```

AST · строки 5829–5836

```
5830 Если (immediate_callback_)
5831   Записывает в parse_complete_callback_ значение std::move(app_callback)
5832 Иначе
5833   Записывает в final_callback_ значение std::move(app_callback)
5835 Возвращает this
```

<a id="sym-761740"></a>

## pxr_CLI::CLI::App::final_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5840 · function

```
App * pxr_CLI::CLI::App::final_callback(std::function<void ()> app_callback)
```

AST · строки 5840–5843

```
5841 Записывает в final_callback_ значение std::move(app_callback)
5842 Возвращает this
```

<a id="sym-761741"></a>

## pxr_CLI::CLI::App::parse_complete_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5847 · function

```
App * pxr_CLI::CLI::App::parse_complete_callback(std::function<void ()> pc_callback)
```

AST · строки 5847–5850

```
5848 Записывает в parse_complete_callback_ значение std::move(pc_callback)
5849 Возвращает this
```

<a id="sym-761742"></a>

## pxr_CLI::CLI::App::preparse_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5854 · function

```
App * pxr_CLI::CLI::App::preparse_callback(std::function<void (std::size_t)> pp_callback)
```

AST · строки 5854–5857

```
5855 Записывает в pre_parse_callback_ значение std::move(pp_callback)
5856 Возвращает this
```

<a id="sym-761743"></a>

## pxr_CLI::CLI::App::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5860 · prototype

```
App * pxr_CLI::CLI::App::name(std::string app_name="")
```

Комментарий исходника

```
Set a name for the app (empty will use parser to set the name)
```

<a id="sym-761744"></a>

## pxr_CLI::CLI::App::alias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5863 · prototype

```
App * pxr_CLI::CLI::App::alias(std::string app_name)
```

Комментарий исходника

```
Set an alias for the app
```

<a id="sym-761745"></a>

## pxr_CLI::CLI::App::allow_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5866 · function

```
App * pxr_CLI::CLI::App::allow_extras(bool allow=true)
```

AST · строки 5866–5869

```
5867 Записывает в allow_extras_ значение allow
5868 Возвращает this
```

<a id="sym-761746"></a>

## pxr_CLI::CLI::App::required

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5872 · function

```
App * pxr_CLI::CLI::App::required(bool require=true)
```

AST · строки 5872–5875

```
5873 Записывает в required_ значение require
5874 Возвращает this
```

<a id="sym-761747"></a>

## pxr_CLI::CLI::App::disabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5878 · function

```
App * pxr_CLI::CLI::App::disabled(bool disable=true)
```

AST · строки 5878–5881

```
5879 Записывает в disabled_ значение disable
5880 Возвращает this
```

<a id="sym-761748"></a>

## pxr_CLI::CLI::App::silent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5884 · function

```
App * pxr_CLI::CLI::App::silent(bool silence=true)
```

AST · строки 5884–5887

```
5885 Записывает в silent_ значение silence
5886 Возвращает this
```

<a id="sym-761749"></a>

## pxr_CLI::CLI::App::disabled_by_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5890 · function

```
App * pxr_CLI::CLI::App::disabled_by_default(bool disable=true)
```

AST · строки 5890–5897

```
5891 Если (disable)
5892   Записывает в default_startup значение startup_mode::disabled
5893 Иначе
5894   Записывает в default_startup значение (default_startup == startup_mode::enabled) ? startup_mode::enabled : startup_mode::stable
5896 Возвращает this
```

<a id="sym-761750"></a>

## pxr_CLI::CLI::App::enabled_by_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5901 · function

```
App * pxr_CLI::CLI::App::enabled_by_default(bool enable=true)
```

AST · строки 5901–5909

```
5902 Если (enable)
5903   Записывает в default_startup значение startup_mode::enabled
5904 Иначе
5905   Записывает в default_startup значение (default_startup == startup_mode::disabled) ? startup_mode::disabled : startup_mode::stable
5908 Возвращает this
```

<a id="sym-761751"></a>

## pxr_CLI::CLI::App::immediate_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5912 · prototype

```
App * pxr_CLI::CLI::App::immediate_callback(bool immediate=true)
```

Комментарий исходника

```
Set the subcommand callback to be executed immediately on subcommand completion
```

<a id="sym-761752"></a>

## pxr_CLI::CLI::App::validate_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5915 · function

```
App * pxr_CLI::CLI::App::validate_positionals(bool validate=true)
```

AST · строки 5915–5918

```
5916 Записывает в validate_positionals_ значение validate
5917 Возвращает this
```

<a id="sym-761753"></a>

## pxr_CLI::CLI::App::validate_optional_arguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5921 · function

```
App * pxr_CLI::CLI::App::validate_optional_arguments(bool validate=true)
```

AST · строки 5921–5924

```
5922 Записывает в validate_optional_arguments_ значение validate
5923 Возвращает this
```

<a id="sym-761754"></a>

## pxr_CLI::CLI::App::allow_config_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5927 · function

```
App * pxr_CLI::CLI::App::allow_config_extras(bool allow=true)
```

AST · строки 5927–5935

```
5928 Если (allow)
5929   Записывает в allow_config_extras_ значение config_extras_mode::capture
5930   Записывает в allow_extras_ значение true
5931 Иначе
5932   Записывает в allow_config_extras_ значение config_extras_mode::error
5934 Возвращает this
```

<a id="sym-761755"></a>

## pxr_CLI::CLI::App::allow_config_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5938 · function

```
App * pxr_CLI::CLI::App::allow_config_extras(config_extras_mode mode)
```

AST · строки 5938–5941

```
5939 Записывает в allow_config_extras_ значение mode
5940 Возвращает this
```

<a id="sym-761756"></a>

## pxr_CLI::CLI::App::prefix_command

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5944 · function

```
App * pxr_CLI::CLI::App::prefix_command(bool allow=true)
```

AST · строки 5944–5947

```
5945 Записывает в prefix_command_ значение allow
5946 Возвращает this
```

<a id="sym-761757"></a>

## pxr_CLI::CLI::App::ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5950 · prototype

```
App * pxr_CLI::CLI::App::ignore_case(bool value=true)
```

Комментарий исходника

```
Ignore case. Subcommands inherit value.
```

<a id="sym-761758"></a>

## pxr_CLI::CLI::App::allow_windows_style_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5954 · function

```
App * pxr_CLI::CLI::App::allow_windows_style_options(bool value=true)
```

AST · строки 5954–5957

```
5955 Записывает в allow_windows_style_options_ значение value
5956 Возвращает this
```

<a id="sym-761759"></a>

## pxr_CLI::CLI::App::positionals_at_end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5960 · function

```
App * pxr_CLI::CLI::App::positionals_at_end(bool value=true)
```

AST · строки 5960–5963

```
5961 Записывает в positionals_at_end_ значение value
5962 Возвращает this
```

<a id="sym-761760"></a>

## pxr_CLI::CLI::App::configurable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5966 · function

```
App * pxr_CLI::CLI::App::configurable(bool value=true)
```

AST · строки 5966–5969

```
5967 Записывает в configurable_ значение value
5968 Возвращает this
```

<a id="sym-761761"></a>

## pxr_CLI::CLI::App::ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5972 · prototype

```
App * pxr_CLI::CLI::App::ignore_underscore(bool value=true)
```

Комментарий исходника

```
Ignore underscore. Subcommands inherit value.
```

<a id="sym-761762"></a>

## pxr_CLI::CLI::App::formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5975 · function

```
App * pxr_CLI::CLI::App::formatter(std::shared_ptr<FormatterBase> fmt)
```

AST · строки 5975–5978

```
5976 Записывает в formatter_ значение fmt
5977 Возвращает this
```

<a id="sym-761763"></a>

## pxr_CLI::CLI::App::formatter_fn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5981 · function

```
App * pxr_CLI::CLI::App::formatter_fn(std::function<std::string (const App *,std::string,AppFormatMode)> fmt)
```

AST · строки 5981–5984

```
5982 Записывает в formatter_ значение std::make_shared<FormatterLambda>(fmt)
5983 Возвращает this
```

<a id="sym-761764"></a>

## pxr_CLI::CLI::App::config_formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5987 · function

```
App * pxr_CLI::CLI::App::config_formatter(std::shared_ptr<Config> fmt)
```

AST · строки 5987–5990

```
5988 Записывает в config_formatter_ значение fmt
5989 Возвращает this
```

<a id="sym-761765"></a>

## pxr_CLI::CLI::App::parsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5993 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::parsed() const
```

Результат определяет оператор > для левого операнда parsed_ и правого операнда 0.

AST · строки 5993–5993

```
5993 Возвращает parsed_ > 0
```

<a id="sym-761766"></a>

## pxr_CLI::CLI::App::option_defaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 5996 · function

```
OptionDefaults * pxr_CLI::CLI::App::option_defaults()
```

Применяет унарный оператор & к option_defaults_ и возвращает результат.

AST · строки 5996–5996

```
5996 Возвращает &option_defaults_
```

<a id="sym-761767"></a>

## pxr_CLI::CLI::App::add_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6016 · prototype

```
Option * pxr_CLI::CLI::App::add_option(std::string option_name,callback_t option_callback,std::string option_description="",bool defaulted=false,std::function<std::string ()> func={})
```

Комментарий исходника

```
Add an option, will automatically understand the type for common types.

To use, create a variable with the expected type, and pass it in after the name.
After start is called, you can use count to see if the value was passed, and
the value will be initialized properly. Numbers, vectors, and strings are supported.

->required(), ->default, and the validators are options,
The positional options take an optional number of arguments.

For example,

std::string filename;
program.add_option("filename", filename, "description of filename");
```

<a id="sym-761768"></a>

## pxr_CLI::CLI::App::add_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6026 · function

```
Option * pxr_CLI::CLI::App::add_option(std::string option_name,AssignTo & variable,std::string option_description="")
```

AST · строки 6026–6046

```
6030 Объявляет — auto fun = [&variable](const CLI::results_t &res) { // comment for spacing return detail::lexical_conversion<AssignTo, ConvertTo>(res, variable); };
6034 Объявляет — Option *opt = add_option(option_name, fun, option_description, false, [&variable]() { return CLI::detail::checked_to_string<AssignTo, ConvertTo>(variable); });
6037 Вызывает opt->type_name(detail::type_name<ConvertTo>())
6040 Объявляет — auto Tcount = detail::type_count<AssignTo>::value;
6041 Объявляет — auto XCcount = detail::type_count<ConvertTo>::value;
6042 Вызывает opt->type_size(detail::type_count_min<ConvertTo>::value, (std::max)(Tcount, XCcount))
6043 Вызывает opt->expected(detail::expected_count<ConvertTo>::value)
6044 Вызывает opt->run_callback_for_default()
6045 Возвращает opt
```

<a id="sym-761769"></a>

## pxr_CLI::CLI::App::add_option::__anon06fa16e43502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6030 · function

```
pxr_CLI::CLI::App::add_option::__anon06fa16e43502(const CLI::results_t &res)
```

Лямбда AST · строки 6030–6032

```
6030 Захват лямбды — [&variable]
6031 Возвращает detail::lexical_conversion<AssignTo, ConvertTo>(res, variable)
```

<a id="sym-761770"></a>

## pxr_CLI::CLI::App::add_option::__anon06fa16e43602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6034 · function

```
pxr_CLI::CLI::App::add_option::__anon06fa16e43602()
```

Лямбда AST · строки 6034–6036

```
6034 Захват лямбды — [&variable]
6035 Возвращает CLI::detail::checked_to_string<AssignTo, ConvertTo>(variable)
```

<a id="sym-761771"></a>

## pxr_CLI::CLI::App::add_option_no_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6050 · function

```
Option * pxr_CLI::CLI::App::add_option_no_stream(std::string option_name,AssignTo & variable,std::string option_description="")
```

AST · строки 6050–6064

```
6054 Объявляет — auto fun = [&variable](const CLI::results_t &res) { // comment for spacing return detail::lexical_conversion<AssignTo, AssignTo>(res, variable); };
6058 Объявляет — Option *opt = add_option(option_name, fun, option_description, false, []() { return std::string{}; });
6059 Вызывает opt->type_name(detail::type_name<AssignTo>())
6060 Вызывает opt->type_size(detail::type_count_min<AssignTo>::value, detail::type_count<AssignTo>::value)
6061 Вызывает opt->expected(detail::expected_count<AssignTo>::value)
6062 Вызывает opt->run_callback_for_default()
6063 Возвращает opt
```

<a id="sym-761772"></a>

## pxr_CLI::CLI::App::add_option_no_stream::__anon06fa16e43702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6054 · function

```
pxr_CLI::CLI::App::add_option_no_stream::__anon06fa16e43702(const CLI::results_t &res)
```

Лямбда AST · строки 6054–6056

```
6054 Захват лямбды — [&variable]
6055 Возвращает detail::lexical_conversion<AssignTo, AssignTo>(res, variable)
```

<a id="sym-761773"></a>

## pxr_CLI::CLI::App::add_option_no_stream::__anon06fa16e43802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6058 · function

```
pxr_CLI::CLI::App::add_option_no_stream::__anon06fa16e43802()
```

Лямбда AST · строки 6058–6058

```
6058 Захват лямбды — []
6058 Возвращает std::string{}
```

<a id="sym-761774"></a>

## pxr_CLI::CLI::App::add_option_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6068 · function

```
Option * pxr_CLI::CLI::App::add_option_function(std::string option_name,const std::function<void (const ArgType &)> & func,std::string option_description="")
```

AST · строки 6068–6086

```
6072 Объявляет — auto fun = [func](const CLI::results_t &res) { ArgType variable; bool result = detail::lexical_conversion<ArgType, ArgType>(res, variable); if(result) { func(variable); } return result; };
6081 Объявляет — Option *opt = add_option(option_name, std::move(fun), option_description, false);
6082 Вызывает opt->type_name(detail::type_name<ArgType>())
6083 Вызывает opt->type_size(detail::type_count_min<ArgType>::value, detail::type_count<ArgType>::value)
6084 Вызывает opt->expected(detail::expected_count<ArgType>::value)
6085 Возвращает opt
```

<a id="sym-761775"></a>

## pxr_CLI::CLI::App::add_option_function::__anon06fa16e43902

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6072 · function

```
pxr_CLI::CLI::App::add_option_function::__anon06fa16e43902(const CLI::results_t &res)
```

Лямбда AST · строки 6072–6079

```
6072 Захват лямбды — [func]
6073 Объявляет — ArgType variable;
6074 Объявляет — bool result = detail::lexical_conversion<ArgType, ArgType>(res, variable);
6075 Если (result)
6076   Вызывает func(variable)
6078 Возвращает result
```

<a id="sym-761776"></a>

## pxr_CLI::CLI::App::add_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6089 · function

```
Option * pxr_CLI::CLI::App::add_option(std::string option_name)
```

Возвращает результат add_option с аргументами option_name, CLI::callback_t{}, std::string{}, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6089–6091

```
6090 Возвращает add_option(option_name, CLI::callback_t{}, std::string{}, false)
```

<a id="sym-761777"></a>

## pxr_CLI::CLI::App::add_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6097 · function

```
Option * pxr_CLI::CLI::App::add_option(std::string option_name,T & option_description)
```

AST · строки 6097–6099

```
6098 Возвращает add_option(option_name, CLI::callback_t(), option_description, false)
```

<a id="sym-761778"></a>

## pxr_CLI::CLI::App::set_help_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6102 · prototype

```
Option * pxr_CLI::CLI::App::set_help_flag(std::string flag_name="",const std::string & help_description="")
```

Комментарий исходника

```
Set a help flag, replace the existing one if present
```

<a id="sym-761779"></a>

## pxr_CLI::CLI::App::set_help_all_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6105 · prototype

```
Option * pxr_CLI::CLI::App::set_help_all_flag(std::string help_name="",const std::string & help_description="")
```

Комментарий исходника

```
Set a help all flag, replaced the existing one if present
```

<a id="sym-761780"></a>

## pxr_CLI::CLI::App::set_version_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6108 · prototype

```
Option * pxr_CLI::CLI::App::set_version_flag(std::string flag_name="",const std::string & versionString="",const std::string & version_help="Display program version information and exit")
```

Комментарий исходника

```
Set a version flag and version display string, replace the existing one if present
```

<a id="sym-761781"></a>

## pxr_CLI::CLI::App::set_version_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6113 · prototype

```
Option * pxr_CLI::CLI::App::set_version_flag(std::string flag_name,std::function<std::string ()> vfunc,const std::string & version_help="Display program version information and exit")
```

Комментарий исходника

```
Generate the version string through a callback function
```

<a id="sym-761782"></a>

## pxr_CLI::CLI::App::_add_flag_internal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6119 · prototype

```
Option * pxr_CLI::CLI::App::_add_flag_internal(std::string flag_name,CLI::callback_t fun,std::string flag_description)
```

Комментарий исходника

```
Internal function for adding a flag
```

<a id="sym-761783"></a>

## pxr_CLI::CLI::App::add_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6123 · function

```
Option * pxr_CLI::CLI::App::add_flag(std::string flag_name)
```

AST · строки 6123–6123

```
6123 Возвращает _add_flag_internal(flag_name, CLI::callback_t(), std::string{})
```

<a id="sym-761784"></a>

## pxr_CLI::CLI::App::add_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6131 · function

```
Option * pxr_CLI::CLI::App::add_flag(std::string flag_name,T & flag_description)
```

AST · строки 6131–6133

```
6132 Возвращает _add_flag_internal(flag_name, CLI::callback_t(), flag_description)
```

<a id="sym-761785"></a>

## pxr_CLI::CLI::App::add_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6141 · function

```
Option * pxr_CLI::CLI::App::add_flag(std::string flag_name,T & flag_result,std::string flag_description="")
```

AST · строки 6141–6150

```
6145 Объявляет — CLI::callback_t fun = [&flag_result](const CLI::results_t &res) { return CLI::detail::lexical_cast(res[0], flag_result); };
6148 Объявляет — auto *opt = _add_flag_internal(flag_name, std::move(fun), std::move(flag_description));
6149 Возвращает detail::default_flag_modifiers<T>(opt)
```

<a id="sym-761786"></a>

## pxr_CLI::CLI::App::add_flag::__anon06fa16e43a02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6145 · function

```
pxr_CLI::CLI::App::add_flag::__anon06fa16e43a02(const CLI::results_t &res)
```

Лямбда AST · строки 6145–6147

```
6145 Захват лямбды — [&flag_result]
6146 Возвращает CLI::detail::lexical_cast(res[0], flag_result)
```

<a id="sym-761787"></a>

## pxr_CLI::CLI::App::add_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6156 · function

```
Option * pxr_CLI::CLI::App::add_flag(std::string flag_name,std::vector<T> & flag_results,std::string flag_description="")
```

AST · строки 6156–6170

```
6159 Объявляет — CLI::callback_t fun = [&flag_results](const CLI::results_t &res) { bool retval = true; for(const auto &elem : res) { flag_results.emplace_back(); retval &= detail::lexical_cast(elem, flag_results.back()); } return retval; };
6167 Возвращает _add_flag_internal(flag_name, std::move(fun), std::move(flag_description)) ->multi_option_policy(MultiOptionPolicy::TakeAll) ->run_callback_for_default()
```

<a id="sym-761788"></a>

## pxr_CLI::CLI::App::add_flag::__anon06fa16e43b02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6159 · function

```
pxr_CLI::CLI::App::add_flag::__anon06fa16e43b02(const CLI::results_t &res)
```

Лямбда AST · строки 6159–6166

```
6159 Захват лямбды — [&flag_results]
6160 Объявляет — bool retval = true;
6161 Перебор — for(const auto &elem : res)
6162   Вызывает flag_results.emplace_back()
6163   Обновляет retval операцией &= с detail::lexical_cast(elem, flag_results.back())
6165 Возвращает retval
```

<a id="sym-761789"></a>

## pxr_CLI::CLI::App::add_flag_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6173 · prototype

```
Option * pxr_CLI::CLI::App::add_flag_callback(std::string flag_name,std::function<void (void)> function,std::string flag_description="")
```

Комментарий исходника

```
Add option for callback that is triggered with a true flag and takes no arguments
```

<a id="sym-761790"></a>

## pxr_CLI::CLI::App::add_flag_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6178 · prototype

```
Option * pxr_CLI::CLI::App::add_flag_function(std::string flag_name,std::function<void (std::int64_t)> function,std::string flag_description="")
```

Комментарий исходника

```
Add option for callback with an integer value
```

<a id="sym-761791"></a>

## pxr_CLI::CLI::App::add_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6184 · function

```
Option * pxr_CLI::CLI::App::add_flag(std::string flag_name,std::function<void (std::int64_t)> function,std::string flag_description="")
```

AST · строки 6184–6188

```
6187 Возвращает add_flag_function(std::move(flag_name), std::move(function), std::move(flag_description))
```

<a id="sym-761792"></a>

## pxr_CLI::CLI::App::set_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6192 · prototype

```
Option * pxr_CLI::CLI::App::set_config(std::string option_name="",std::string default_filename="",const std::string & help_message="Read an ini file",bool config_required=false)
```

Комментарий исходника

```
Set a configuration ini file option, or clear it if no name passed
```

<a id="sym-761793"></a>

## pxr_CLI::CLI::App::remove_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6198 · prototype

```
bool pxr_CLI::CLI::App::remove_option(Option * opt)
```

Комментарий исходника

```
Removes an option from the App. Takes an option pointer. Returns true if found and removed.
```

<a id="sym-761794"></a>

## pxr_CLI::CLI::App::add_option_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6202 · function

```
T * pxr_CLI::CLI::App::add_option_group(std::string group_name,std::string group_description="")
```

AST · строки 6202–6212

```
6203 Если (!detail::valid_alias_name_string(group_name))
6204   Выбрасывает исключение — throw IncorrectConstruction("option group names may not contain newlines or null characters");
6206 Объявляет — auto option_group = std::make_shared<T>(std::move(group_description), group_name, this);
6207 Объявляет — auto *ptr = option_group.get();
6209 Объявляет — App_p app_ptr = std::dynamic_pointer_cast<App>(option_group);
6210 Вызывает add_subcommand(std::move(app_ptr))
6211 Возвращает ptr
```

<a id="sym-761795"></a>

## pxr_CLI::CLI::App::add_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6219 · prototype

```
App * pxr_CLI::CLI::App::add_subcommand(std::string subcommand_name="",std::string subcommand_description="")
```

Комментарий исходника

```
Add a subcommand. Inherits INHERITABLE and OptionDefaults, and help flag
```

<a id="sym-761796"></a>

## pxr_CLI::CLI::App::add_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6222 · prototype

```
App * pxr_CLI::CLI::App::add_subcommand(CLI::App_p subcom)
```

Комментарий исходника

```
Add a previously created app as a subcommand
```

<a id="sym-761797"></a>

## pxr_CLI::CLI::App::remove_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6225 · prototype

```
bool pxr_CLI::CLI::App::remove_subcommand(App * subcom)
```

Комментарий исходника

```
Removes a subcommand from the App. Takes a subcommand pointer. Returns true if found and removed.
```

<a id="sym-761798"></a>

## pxr_CLI::CLI::App::get_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6229 · prototype

```
App * pxr_CLI::CLI::App::get_subcommand(const App * subcom) const
```

Комментарий исходника

```
Check to see if a subcommand is part of this command (doesn't have to be in command line)
returns the first subcommand if passed a nullptr
```

<a id="sym-761799"></a>

## pxr_CLI::CLI::App::get_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6232 · prototype

```
CLI11_NODISCARD App * pxr_CLI::CLI::App::get_subcommand(std::string subcom) const
```

Комментарий исходника

```
Check to see if a subcommand is part of this command (text version)
```

<a id="sym-761800"></a>

## pxr_CLI::CLI::App::get_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6235 · prototype

```
CLI11_NODISCARD App * pxr_CLI::CLI::App::get_subcommand(int index=0) const
```

Комментарий исходника

```
Get a pointer to subcommand by index
```

<a id="sym-761801"></a>

## pxr_CLI::CLI::App::get_subcommand_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6238 · prototype

```
CLI::App_p pxr_CLI::CLI::App::get_subcommand_ptr(App * subcom) const
```

Комментарий исходника

```
Check to see if a subcommand is part of this command and get a shared_ptr to it
```

<a id="sym-761802"></a>

## pxr_CLI::CLI::App::get_subcommand_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6241 · prototype

```
CLI11_NODISCARD CLI::App_p pxr_CLI::CLI::App::get_subcommand_ptr(std::string subcom) const
```

Комментарий исходника

```
Check to see if a subcommand is part of this command (text version)
```

<a id="sym-761803"></a>

## pxr_CLI::CLI::App::get_subcommand_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6244 · prototype

```
CLI11_NODISCARD CLI::App_p pxr_CLI::CLI::App::get_subcommand_ptr(int index=0) const
```

Комментарий исходника

```
Get an owning pointer to subcommand by index
```

<a id="sym-761804"></a>

## pxr_CLI::CLI::App::get_option_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6247 · prototype

```
CLI11_NODISCARD App * pxr_CLI::CLI::App::get_option_group(std::string group_name) const
```

Комментарий исходника

```
Check to see if an option group is part of this App
```

<a id="sym-761805"></a>

## pxr_CLI::CLI::App::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6252 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::count() const
```

Границы Ctags · строки 6252–6252

```
6252 Возвращает parsed_
```

<a id="sym-761806"></a>

## pxr_CLI::CLI::App::count_all

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6256 · prototype

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::count_all() const
```

Комментарий исходника

```
Get a count of all the arguments processed in options and subcommands, this excludes arguments which were
treated as extras.
```

<a id="sym-761807"></a>

## pxr_CLI::CLI::App::group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6259 · function

```
App * pxr_CLI::CLI::App::group(std::string group_name)
```

AST · строки 6259–6262

```
6260 Записывает в group_ значение group_name
6261 Возвращает this
```

<a id="sym-761808"></a>

## pxr_CLI::CLI::App::require_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6265 · function

```
App * pxr_CLI::CLI::App::require_subcommand()
```

AST · строки 6265–6269

```
6266 Записывает в require_subcommand_min_ значение 1
6267 Записывает в require_subcommand_max_ значение 0
6268 Возвращает this
```

<a id="sym-761809"></a>

## pxr_CLI::CLI::App::require_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6274 · function

```
App * pxr_CLI::CLI::App::require_subcommand(int value)
```

AST · строки 6274–6283

```
6275 Если (value < 0)
6276   Записывает в require_subcommand_min_ значение 0
6277   Записывает в require_subcommand_max_ значение static_cast<std::size_t>(-value)
6278 Иначе
6279   Записывает в require_subcommand_min_ значение static_cast<std::size_t>(value)
6280   Записывает в require_subcommand_max_ значение static_cast<std::size_t>(value)
6282 Возвращает this
```

<a id="sym-761810"></a>

## pxr_CLI::CLI::App::require_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6287 · function

```
App * pxr_CLI::CLI::App::require_subcommand(std::size_t min,std::size_t max)
```

AST · строки 6287–6291

```
6288 Записывает в require_subcommand_min_ значение min
6289 Записывает в require_subcommand_max_ значение max
6290 Возвращает this
```

<a id="sym-761811"></a>

## pxr_CLI::CLI::App::require_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6294 · function

```
App * pxr_CLI::CLI::App::require_option()
```

AST · строки 6294–6298

```
6295 Записывает в require_option_min_ значение 1
6296 Записывает в require_option_max_ значение 0
6297 Возвращает this
```

<a id="sym-761812"></a>

## pxr_CLI::CLI::App::require_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6303 · function

```
App * pxr_CLI::CLI::App::require_option(int value)
```

AST · строки 6303–6312

```
6304 Если (value < 0)
6305   Записывает в require_option_min_ значение 0
6306   Записывает в require_option_max_ значение static_cast<std::size_t>(-value)
6307 Иначе
6308   Записывает в require_option_min_ значение static_cast<std::size_t>(value)
6309   Записывает в require_option_max_ значение static_cast<std::size_t>(value)
6311 Возвращает this
```

<a id="sym-761813"></a>

## pxr_CLI::CLI::App::require_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6316 · function

```
App * pxr_CLI::CLI::App::require_option(std::size_t min,std::size_t max)
```

AST · строки 6316–6320

```
6317 Записывает в require_option_min_ значение min
6318 Записывает в require_option_max_ значение max
6319 Возвращает this
```

<a id="sym-761814"></a>

## pxr_CLI::CLI::App::fallthrough

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6324 · function

```
App * pxr_CLI::CLI::App::fallthrough(bool value=true)
```

AST · строки 6324–6327

```
6325 Записывает в fallthrough_ значение value
6326 Возвращает this
```

<a id="sym-761815"></a>

## pxr_CLI::CLI::App::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6331 · function

```
pxr_CLI::CLI::App::operator bool() const
```

Результат определяет оператор > для левого операнда parsed_ и правого операнда 0.

Границы Ctags · строки 6331–6331

```
6331 Возвращает parsed_ > 0
```

<a id="sym-761816"></a>

## pxr_CLI::CLI::App::pre_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6340 · function

```
void pxr_CLI::CLI::App::pre_callback()
```

AST · строки 6340–6340

```
6340 Пустое тело функции.
```

<a id="sym-761817"></a>

## pxr_CLI::CLI::App::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6347 · prototype

```
void pxr_CLI::CLI::App::clear()
```

Комментарий исходника

```
@}
@name Parsing
@{

Reset the parsed data
```

<a id="sym-761818"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6351 · prototype

```
void pxr_CLI::CLI::App::parse(int argc,const char * const * argv)
```

Комментарий исходника

```
Parses the command line - throws errors.
This must be called after the options are in but before the rest of the program.
```

<a id="sym-761819"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6357 · prototype

```
void pxr_CLI::CLI::App::parse(std::string commandline,bool program_name_included=false)
```

Комментарий исходника

```
Parse a single string as if it contained command line arguments.
This function splits the string into arguments then calls parse(std::vector<std::string> &)
the function takes an optional boolean argument specifying if the programName is included in the string to
process
```

<a id="sym-761820"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6361 · prototype

```
void pxr_CLI::CLI::App::parse(std::vector<std::string> & args)
```

Комментарий исходника

```
The real work is done here. Expects a reversed vector.
Changes the vector to the remaining options.
```

<a id="sym-761821"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6364 · prototype

```
void pxr_CLI::CLI::App::parse(std::vector<std::string> && args)
```

Комментарий исходника

```
The real work is done here. Expects a reversed vector.
```

<a id="sym-761822"></a>

## pxr_CLI::CLI::App::parse_from_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6366 · prototype

```
void pxr_CLI::CLI::App::parse_from_stream(std::istream & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-761823"></a>

## pxr_CLI::CLI::App::failure_message

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6369 · function

```
void pxr_CLI::CLI::App::failure_message(std::function<std::string (const App *,const Error & e)> function)
```

Выполняет присваивание failure_message_ из function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6369–6371

```
6370 Записывает в failure_message_ значение function
```

<a id="sym-761824"></a>

## pxr_CLI::CLI::App::exit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6374 · prototype

```
int pxr_CLI::CLI::App::exit(const Error & e,std::ostream & out=std::cout,std::ostream & err=std::cerr) const
```

Комментарий исходника

```
Print a nice error message and return the exit code
```

<a id="sym-761825"></a>

## pxr_CLI::CLI::App::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6381 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::count(std::string option_name) const
```

Границы Ctags · строки 6381–6381

```
6381 Возвращает get_option(option_name)->count()
```

<a id="sym-761826"></a>

## pxr_CLI::CLI::App::get_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6385 · function

```
CLI11_NODISCARD std::vector<App * > pxr_CLI::CLI::App::get_subcommands() const
```

Границы Ctags · строки 6385–6385

```
6385 Возвращает parsed_subcommands_
```

<a id="sym-761827"></a>

## pxr_CLI::CLI::App::get_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6389 · prototype

```
std::vector<const App * > pxr_CLI::CLI::App::get_subcommands(const std::function<bool (const App *)> & filter) const
```

Комментарий исходника

```
Get a filtered subcommand pointer list from the original definition list. An empty function will provide all
subcommands (const)
```

<a id="sym-761828"></a>

## pxr_CLI::CLI::App::get_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6393 · prototype

```
std::vector<App * > pxr_CLI::CLI::App::get_subcommands(const std::function<bool (App *)> & filter)
```

Комментарий исходника

```
Get a filtered subcommand pointer list from the original definition list. An empty function will provide all
subcommands
```

<a id="sym-761829"></a>

## pxr_CLI::CLI::App::got_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6396 · function

```
bool pxr_CLI::CLI::App::got_subcommand(const App * subcom) const
```

AST · строки 6396–6399

```
6398 Возвращает get_subcommand(subcom)->parsed_ > 0
```

<a id="sym-761830"></a>

## pxr_CLI::CLI::App::got_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6402 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::got_subcommand(std::string subcommand_name) const
```

AST · строки 6402–6404

```
6403 Возвращает get_subcommand(subcommand_name)->parsed_ > 0
```

<a id="sym-761831"></a>

## pxr_CLI::CLI::App::excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6407 · function

```
App * pxr_CLI::CLI::App::excludes(Option * opt)
```

AST · строки 6407–6413

```
6408 Если (opt == nullptr)
6409   Выбрасывает исключение — throw OptionNotFound("nullptr passed");
6411 Вызывает exclude_options_.insert(opt)
6412 Возвращает this
```

<a id="sym-761832"></a>

## pxr_CLI::CLI::App::excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6416 · function

```
App * pxr_CLI::CLI::App::excludes(App * app)
```

AST · строки 6416–6429

```
6417 Если (app == nullptr)
6418   Выбрасывает исключение — throw OptionNotFound("nullptr passed");
6420 Если (app == this)
6421   Выбрасывает исключение — throw OptionNotFound("cannot self reference in needs");
6423 Объявляет — auto res = exclude_subcommands_.insert(app);
6425 Если (res.second)
6426   Вызывает app->exclude_subcommands_.insert(this)
6428 Возвращает this
```

<a id="sym-761833"></a>

## pxr_CLI::CLI::App::needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6431 · function

```
App * pxr_CLI::CLI::App::needs(Option * opt)
```

AST · строки 6431–6437

```
6432 Если (opt == nullptr)
6433   Выбрасывает исключение — throw OptionNotFound("nullptr passed");
6435 Вызывает need_options_.insert(opt)
6436 Возвращает this
```

<a id="sym-761834"></a>

## pxr_CLI::CLI::App::needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6439 · function

```
App * pxr_CLI::CLI::App::needs(App * app)
```

AST · строки 6439–6448

```
6440 Если (app == nullptr)
6441   Выбрасывает исключение — throw OptionNotFound("nullptr passed");
6443 Если (app == this)
6444   Выбрасывает исключение — throw OptionNotFound("cannot self reference in needs");
6446 Вызывает need_subcommands_.insert(app)
6447 Возвращает this
```

<a id="sym-761835"></a>

## pxr_CLI::CLI::App::remove_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6451 · prototype

```
bool pxr_CLI::CLI::App::remove_excludes(Option * opt)
```

Комментарий исходника

```
Removes an option from the excludes list of this subcommand
```

<a id="sym-761836"></a>

## pxr_CLI::CLI::App::remove_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6454 · prototype

```
bool pxr_CLI::CLI::App::remove_excludes(App * app)
```

Комментарий исходника

```
Removes a subcommand from the excludes list of this subcommand
```

<a id="sym-761837"></a>

## pxr_CLI::CLI::App::remove_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6457 · prototype

```
bool pxr_CLI::CLI::App::remove_needs(Option * opt)
```

Комментарий исходника

```
Removes an option from the needs list of this subcommand
```

<a id="sym-761838"></a>

## pxr_CLI::CLI::App::remove_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6460 · prototype

```
bool pxr_CLI::CLI::App::remove_needs(App * app)
```

Комментарий исходника

```
Removes a subcommand from the needs list of this subcommand
```

<a id="sym-761839"></a>

## pxr_CLI::CLI::App::footer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6466 · function

```
App * pxr_CLI::CLI::App::footer(std::string footer_string)
```

AST · строки 6466–6469

```
6467 Записывает в footer_ значение std::move(footer_string)
6468 Возвращает this
```

<a id="sym-761840"></a>

## pxr_CLI::CLI::App::footer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6471 · function

```
App * pxr_CLI::CLI::App::footer(std::function<std::string ()> footer_function)
```

AST · строки 6471–6474

```
6472 Записывает в footer_callback_ значение std::move(footer_function)
6473 Возвращает this
```

<a id="sym-761841"></a>

## pxr_CLI::CLI::App::config_to_str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6477 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::App::config_to_str(bool default_also=false,bool write_description=false) const
```

Возвращает результат config_formatter_->to_config с аргументами this, default_also, write_description, "". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6477–6479

```
6478 Возвращает config_formatter_->to_config(this, default_also, write_description, "")
```

<a id="sym-761842"></a>

## pxr_CLI::CLI::App::help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6483 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::App::help(std::string prev="",AppFormatMode mode=AppFormatMode::Normal) const
```

Комментарий исходника

```
Makes a help message, using the currently configured formatter
Will only do one subcommand at a time
```

<a id="sym-761843"></a>

## pxr_CLI::CLI::App::version

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6486 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::App::version() const
```

Комментарий исходника

```
Displays a version string
```

<a id="sym-761844"></a>

## pxr_CLI::CLI::App::get_formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6492 · function

```
CLI11_NODISCARD std::shared_ptr<FormatterBase> pxr_CLI::CLI::App::get_formatter() const
```

Границы Ctags · строки 6492–6492

```
6492 Возвращает formatter_
```

<a id="sym-761845"></a>

## pxr_CLI::CLI::App::get_config_formatter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6495 · function

```
CLI11_NODISCARD std::shared_ptr<Config> pxr_CLI::CLI::App::get_config_formatter() const
```

Границы Ctags · строки 6495–6495

```
6495 Возвращает config_formatter_
```

<a id="sym-761846"></a>

## pxr_CLI::CLI::App::get_config_formatter_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6498 · function

```
CLI11_NODISCARD std::shared_ptr<ConfigBase> pxr_CLI::CLI::App::get_config_formatter_base() const
```

Границы Ctags · строки 6498–6505

```
6500 Ветка препроцессора — #if CLI11_USE_STATIC_RTTI == 0
6501   Возвращает std::dynamic_pointer_cast<ConfigBase>(config_formatter_)
6502   Ветка препроцессора — #else
6503     Возвращает std::static_pointer_cast<ConfigBase>(config_formatter_)
```

<a id="sym-761847"></a>

## pxr_CLI::CLI::App::get_description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6508 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::App::get_description() const
```

Границы Ctags · строки 6508–6508

```
6508 Возвращает description_
```

<a id="sym-761848"></a>

## pxr_CLI::CLI::App::description

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6511 · function

```
App * pxr_CLI::CLI::App::description(std::string app_description)
```

AST · строки 6511–6514

```
6512 Записывает в description_ значение std::move(app_description)
6513 Возвращает this
```

<a id="sym-761849"></a>

## pxr_CLI::CLI::App::get_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6517 · prototype

```
std::vector<const Option * > pxr_CLI::CLI::App::get_options(const std::function<bool (const Option *)> filter={}) const
```

Комментарий исходника

```
Get the list of options (user facing function, so returns raw pointers), has optional filter function
```

<a id="sym-761850"></a>

## pxr_CLI::CLI::App::get_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6520 · prototype

```
std::vector<Option * > pxr_CLI::CLI::App::get_options(const std::function<bool (Option *)> filter={})
```

Комментарий исходника

```
Non-const version of the above
```

<a id="sym-761851"></a>

## pxr_CLI::CLI::App::get_option_no_throw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6523 · prototype

```
Option * pxr_CLI::CLI::App::get_option_no_throw(std::string option_name)
```

Комментарий исходника

```
Get an option by name (noexcept non-const version)
```

<a id="sym-761852"></a>

## pxr_CLI::CLI::App::get_option_no_throw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6526 · prototype

```
CLI11_NODISCARD const Option * pxr_CLI::CLI::App::get_option_no_throw(std::string option_name) const
```

Комментарий исходника

```
Get an option by name (noexcept const version)
```

<a id="sym-761853"></a>

## pxr_CLI::CLI::App::get_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6529 · function

```
CLI11_NODISCARD const Option * pxr_CLI::CLI::App::get_option(std::string option_name) const
```

AST · строки 6529–6535

```
6530 Объявляет — const auto *opt = get_option_no_throw(option_name);
6531 Если (opt == nullptr)
6532   Выбрасывает исключение — throw OptionNotFound(option_name);
6534 Возвращает opt
```

<a id="sym-761854"></a>

## pxr_CLI::CLI::App::get_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6538 · function

```
Option * pxr_CLI::CLI::App::get_option(std::string option_name)
```

AST · строки 6538–6544

```
6539 Объявляет — auto *opt = get_option_no_throw(option_name);
6540 Если (opt == nullptr)
6541   Выбрасывает исключение — throw OptionNotFound(option_name);
6543 Возвращает opt
```

<a id="sym-761855"></a>

## pxr_CLI::CLI::App::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6547 · function

```
const Option * pxr_CLI::CLI::App::operator [](const std::string & option_name) const
```

Возвращает результат get_option с аргументами option_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6547–6547

```
6547 Возвращает get_option(option_name)
```

<a id="sym-761856"></a>

## pxr_CLI::CLI::App::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6550 · function

```
const Option * pxr_CLI::CLI::App::operator [](const char * option_name) const
```

Возвращает результат get_option с аргументами option_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6550–6550

```
6550 Возвращает get_option(option_name)
```

<a id="sym-761857"></a>

## pxr_CLI::CLI::App::get_ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6553 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_ignore_case() const
```

AST · строки 6553–6553

```
6553 Возвращает ignore_case_
```

<a id="sym-761858"></a>

## pxr_CLI::CLI::App::get_ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6556 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_ignore_underscore() const
```

AST · строки 6556–6556

```
6556 Возвращает ignore_underscore_
```

<a id="sym-761859"></a>

## pxr_CLI::CLI::App::get_fallthrough

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6559 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_fallthrough() const
```

AST · строки 6559–6559

```
6559 Возвращает fallthrough_
```

<a id="sym-761860"></a>

## pxr_CLI::CLI::App::get_allow_windows_style_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6562 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_allow_windows_style_options() const
```

AST · строки 6562–6562

```
6562 Возвращает allow_windows_style_options_
```

<a id="sym-761861"></a>

## pxr_CLI::CLI::App::get_positionals_at_end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6565 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_positionals_at_end() const
```

AST · строки 6565–6565

```
6565 Возвращает positionals_at_end_
```

<a id="sym-761862"></a>

## pxr_CLI::CLI::App::get_configurable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6568 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_configurable() const
```

AST · строки 6568–6568

```
6568 Возвращает configurable_
```

<a id="sym-761863"></a>

## pxr_CLI::CLI::App::get_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6571 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::App::get_group() const
```

Границы Ctags · строки 6571–6571

```
6571 Возвращает group_
```

<a id="sym-761864"></a>

## pxr_CLI::CLI::App::get_footer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6574 · function

```
CLI11_NODISCARD std::string pxr_CLI::CLI::App::get_footer() const
```

Границы Ctags · строки 6574–6576

```
6575 Возвращает (footer_callback_) ? footer_callback_() + '\n' + footer_ : footer_
```

<a id="sym-761865"></a>

## pxr_CLI::CLI::App::get_require_subcommand_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6579 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::get_require_subcommand_min() const
```

Границы Ctags · строки 6579–6579

```
6579 Возвращает require_subcommand_min_
```

<a id="sym-761866"></a>

## pxr_CLI::CLI::App::get_require_subcommand_max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6582 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::get_require_subcommand_max() const
```

Границы Ctags · строки 6582–6582

```
6582 Возвращает require_subcommand_max_
```

<a id="sym-761867"></a>

## pxr_CLI::CLI::App::get_require_option_min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6585 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::get_require_option_min() const
```

Границы Ctags · строки 6585–6585

```
6585 Возвращает require_option_min_
```

<a id="sym-761868"></a>

## pxr_CLI::CLI::App::get_require_option_max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6588 · function

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::get_require_option_max() const
```

Границы Ctags · строки 6588–6588

```
6588 Возвращает require_option_max_
```

<a id="sym-761869"></a>

## pxr_CLI::CLI::App::get_prefix_command

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6591 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_prefix_command() const
```

AST · строки 6591–6591

```
6591 Возвращает prefix_command_
```

<a id="sym-761870"></a>

## pxr_CLI::CLI::App::get_allow_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6594 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_allow_extras() const
```

AST · строки 6594–6594

```
6594 Возвращает allow_extras_
```

<a id="sym-761871"></a>

## pxr_CLI::CLI::App::get_required

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6597 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_required() const
```

AST · строки 6597–6597

```
6597 Возвращает required_
```

<a id="sym-761872"></a>

## pxr_CLI::CLI::App::get_disabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6600 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_disabled() const
```

AST · строки 6600–6600

```
6600 Возвращает disabled_
```

<a id="sym-761873"></a>

## pxr_CLI::CLI::App::get_silent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6603 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_silent() const
```

AST · строки 6603–6603

```
6603 Возвращает silent_
```

<a id="sym-761874"></a>

## pxr_CLI::CLI::App::get_immediate_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6606 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_immediate_callback() const
```

AST · строки 6606–6606

```
6606 Возвращает immediate_callback_
```

<a id="sym-761875"></a>

## pxr_CLI::CLI::App::get_disabled_by_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6609 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_disabled_by_default() const
```

AST · строки 6609–6609

```
6609 Возвращает (default_startup == startup_mode::disabled)
```

<a id="sym-761876"></a>

## pxr_CLI::CLI::App::get_enabled_by_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6612 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_enabled_by_default() const
```

AST · строки 6612–6612

```
6612 Возвращает (default_startup == startup_mode::enabled)
```

<a id="sym-761877"></a>

## pxr_CLI::CLI::App::get_validate_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6614 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_validate_positionals() const
```

AST · строки 6614–6614

```
6614 Возвращает validate_positionals_
```

<a id="sym-761878"></a>

## pxr_CLI::CLI::App::get_validate_optional_arguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6616 · function

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::get_validate_optional_arguments() const
```

AST · строки 6616–6616

```
6616 Возвращает validate_optional_arguments_
```

<a id="sym-761879"></a>

## pxr_CLI::CLI::App::get_allow_config_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6619 · function

```
CLI11_NODISCARD config_extras_mode pxr_CLI::CLI::App::get_allow_config_extras() const
```

AST · строки 6619–6619

```
6619 Возвращает allow_config_extras_
```

<a id="sym-761880"></a>

## pxr_CLI::CLI::App::get_help_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6622 · function

```
Option * pxr_CLI::CLI::App::get_help_ptr()
```

AST · строки 6622–6622

```
6622 Возвращает help_ptr_
```

<a id="sym-761881"></a>

## pxr_CLI::CLI::App::get_help_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6625 · function

```
CLI11_NODISCARD const Option * pxr_CLI::CLI::App::get_help_ptr() const
```

AST · строки 6625–6625

```
6625 Возвращает help_ptr_
```

<a id="sym-761882"></a>

## pxr_CLI::CLI::App::get_help_all_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6628 · function

```
CLI11_NODISCARD const Option * pxr_CLI::CLI::App::get_help_all_ptr() const
```

AST · строки 6628–6628

```
6628 Возвращает help_all_ptr_
```

<a id="sym-761883"></a>

## pxr_CLI::CLI::App::get_config_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6631 · function

```
Option * pxr_CLI::CLI::App::get_config_ptr()
```

AST · строки 6631–6631

```
6631 Возвращает config_ptr_
```

<a id="sym-761884"></a>

## pxr_CLI::CLI::App::get_config_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6634 · function

```
CLI11_NODISCARD const Option * pxr_CLI::CLI::App::get_config_ptr() const
```

AST · строки 6634–6634

```
6634 Возвращает config_ptr_
```

<a id="sym-761885"></a>

## pxr_CLI::CLI::App::get_version_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6637 · function

```
Option * pxr_CLI::CLI::App::get_version_ptr()
```

AST · строки 6637–6637

```
6637 Возвращает version_ptr_
```

<a id="sym-761886"></a>

## pxr_CLI::CLI::App::get_version_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6640 · function

```
CLI11_NODISCARD const Option * pxr_CLI::CLI::App::get_version_ptr() const
```

AST · строки 6640–6640

```
6640 Возвращает version_ptr_
```

<a id="sym-761887"></a>

## pxr_CLI::CLI::App::get_parent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6643 · function

```
App * pxr_CLI::CLI::App::get_parent()
```

AST · строки 6643–6643

```
6643 Возвращает parent_
```

<a id="sym-761888"></a>

## pxr_CLI::CLI::App::get_parent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6646 · function

```
CLI11_NODISCARD const App * pxr_CLI::CLI::App::get_parent() const
```

AST · строки 6646–6646

```
6646 Возвращает parent_
```

<a id="sym-761889"></a>

## pxr_CLI::CLI::App::get_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6649 · function

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::App::get_name() const
```

Границы Ctags · строки 6649–6649

```
6649 Возвращает name_
```

<a id="sym-761890"></a>

## pxr_CLI::CLI::App::get_aliases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6652 · function

```
CLI11_NODISCARD const std::vector<std::string> & pxr_CLI::CLI::App::get_aliases() const
```

AST · строки 6652–6652

```
6652 Возвращает aliases_
```

<a id="sym-761891"></a>

## pxr_CLI::CLI::App::clear_aliases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6655 · function

```
App * pxr_CLI::CLI::App::clear_aliases()
```

AST · строки 6655–6658

```
6656 Вызывает aliases_.clear()
6657 Возвращает this
```

<a id="sym-761892"></a>

## pxr_CLI::CLI::App::get_display_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6661 · prototype

```
CLI11_NODISCARD std::string pxr_CLI::CLI::App::get_display_name(bool with_aliases=false) const
```

Комментарий исходника

```
Get a display name for an app
```

<a id="sym-761893"></a>

## pxr_CLI::CLI::App::check_name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6664 · prototype

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::check_name(std::string name_to_check) const
```

Комментарий исходника

```
Check the name, case insensitive and underscore insensitive if set
```

<a id="sym-761894"></a>

## pxr_CLI::CLI::App::get_groups

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6667 · prototype

```
CLI11_NODISCARD std::vector<std::string> pxr_CLI::CLI::App::get_groups() const
```

Комментарий исходника

```
Get the groups available directly from this option (in order)
```

<a id="sym-761895"></a>

## pxr_CLI::CLI::App::parse_order

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6670 · function

```
CLI11_NODISCARD const std::vector<Option * > & pxr_CLI::CLI::App::parse_order() const
```

AST · строки 6670–6670

```
6670 Возвращает parse_order_
```

<a id="sym-761896"></a>

## pxr_CLI::CLI::App::remaining

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6673 · prototype

```
CLI11_NODISCARD std::vector<std::string> pxr_CLI::CLI::App::remaining(bool recurse=false) const
```

Комментарий исходника

```
This returns the missing options from the current subcommand
```

<a id="sym-761897"></a>

## pxr_CLI::CLI::App::remaining_for_passthrough

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6676 · prototype

```
CLI11_NODISCARD std::vector<std::string> pxr_CLI::CLI::App::remaining_for_passthrough(bool recurse=false) const
```

Комментарий исходника

```
This returns the missing options in a form ready for processing by another command line program
```

<a id="sym-761898"></a>

## pxr_CLI::CLI::App::remaining_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6679 · prototype

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::remaining_size(bool recurse=false) const
```

Комментарий исходника

```
This returns the number of remaining options, minus the -- separator
```

<a id="sym-761899"></a>

## pxr_CLI::CLI::App::_validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6688 · prototype

```
void pxr_CLI::CLI::App::_validate() const
```

Комментарий исходника

```
Check the options to make sure there are no conflicts.

Currently checks to see if multiple positionals exist with unlimited args and checks if the min and max options
are feasible
```

<a id="sym-761900"></a>

## pxr_CLI::CLI::App::_configure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6693 · prototype

```
void pxr_CLI::CLI::App::_configure()
```

Комментарий исходника

```
configure subcommands to enable parsing through the current object
set the correct fallthrough and prefix for nameless subcommands and manage the automatic enable or disable
makes sure parent is set correctly
```

<a id="sym-761901"></a>

## pxr_CLI::CLI::App::run_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6696 · prototype

```
void pxr_CLI::CLI::App::run_callback(bool final_mode=false,bool suppress_final_callback=false)
```

Комментарий исходника

```
Internal function to run (App) callback, bottom up
```

<a id="sym-761902"></a>

## pxr_CLI::CLI::App::_valid_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6699 · prototype

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::_valid_subcommand(const std::string & current,bool ignore_used=true) const
```

Комментарий исходника

```
Check to see if a subcommand is valid. Give up immediately if subcommand max has been reached.
```

<a id="sym-761903"></a>

## pxr_CLI::CLI::App::_recognize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6702 · prototype

```
CLI11_NODISCARD detail::Classifier pxr_CLI::CLI::App::_recognize(const std::string & current,bool ignore_used_subcommands=true) const
```

Комментарий исходника

```
Selects a Classifier enum based on the type of the current argument
```

<a id="sym-761904"></a>

## pxr_CLI::CLI::App::_process_config_file

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6708 · prototype

```
void pxr_CLI::CLI::App::_process_config_file()
```

Комментарий исходника

```
Read and process a configuration file (main app only)
```

<a id="sym-761905"></a>

## pxr_CLI::CLI::App::_process_env

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6711 · prototype

```
void pxr_CLI::CLI::App::_process_env()
```

Комментарий исходника

```
Get envname options if not yet passed. Runs on *all* subcommands.
```

<a id="sym-761906"></a>

## pxr_CLI::CLI::App::_process_callbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6714 · prototype

```
void pxr_CLI::CLI::App::_process_callbacks()
```

Комментарий исходника

```
Process callbacks. Runs on *all* subcommands.
```

<a id="sym-761907"></a>

## pxr_CLI::CLI::App::_process_help_flags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6719 · prototype

```
void pxr_CLI::CLI::App::_process_help_flags(bool trigger_help=false,bool trigger_all_help=false) const
```

Комментарий исходника

```
Run help flag processing if any are found.

The flags allow recursive calls to remember if there was a help flag on a parent.
```

<a id="sym-761908"></a>

## pxr_CLI::CLI::App::_process_requirements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6722 · prototype

```
void pxr_CLI::CLI::App::_process_requirements()
```

Комментарий исходника

```
Verify required options and cross requirements. Subcommands too (only if selected).
```

<a id="sym-761909"></a>

## pxr_CLI::CLI::App::_process

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6725 · prototype

```
void pxr_CLI::CLI::App::_process()
```

Комментарий исходника

```
Process callbacks and such.
```

<a id="sym-761910"></a>

## pxr_CLI::CLI::App::_process_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6728 · prototype

```
void pxr_CLI::CLI::App::_process_extras()
```

Комментарий исходника

```
Throw an error if anything is left over and should not be.
```

<a id="sym-761911"></a>

## pxr_CLI::CLI::App::_process_extras

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6732 · prototype

```
void pxr_CLI::CLI::App::_process_extras(std::vector<std::string> & args)
```

Комментарий исходника

```
Throw an error if anything is left over and should not be.
Modifies the args to fill in the missing items before throwing.
```

<a id="sym-761912"></a>

## pxr_CLI::CLI::App::increment_parsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6735 · prototype

```
void pxr_CLI::CLI::App::increment_parsed()
```

Комментарий исходника

```
Internal function to recursively increment the parsed counter on the current app as well unnamed subcommands
```

<a id="sym-761913"></a>

## pxr_CLI::CLI::App::_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6738 · prototype

```
void pxr_CLI::CLI::App::_parse(std::vector<std::string> & args)
```

Комментарий исходника

```
Internal parse function
```

<a id="sym-761914"></a>

## pxr_CLI::CLI::App::_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6741 · prototype

```
void pxr_CLI::CLI::App::_parse(std::vector<std::string> && args)
```

Комментарий исходника

```
Internal parse function
```

<a id="sym-761915"></a>

## pxr_CLI::CLI::App::_parse_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6744 · prototype

```
void pxr_CLI::CLI::App::_parse_stream(std::istream & input)
```

Комментарий исходника

```
Internal function to parse a stream
```

<a id="sym-761916"></a>

## pxr_CLI::CLI::App::_parse_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6750 · prototype

```
void pxr_CLI::CLI::App::_parse_config(const std::vector<ConfigItem> & args)
```

Комментарий исходника

```
Parse one config param, return false if not found in any subcommand, remove if it is

If this has more than one dot.separated.name, go into the subcommand matching it
Returns true if it managed to find the option, if false you'll need to remove the arg manually.
```

<a id="sym-761917"></a>

## pxr_CLI::CLI::App::_parse_single_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6753 · prototype

```
bool pxr_CLI::CLI::App::_parse_single_config(const ConfigItem & item,std::size_t level=0)
```

Комментарий исходника

```
Fill in a single config option
```

<a id="sym-761918"></a>

## pxr_CLI::CLI::App::_parse_single

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6757 · prototype

```
bool pxr_CLI::CLI::App::_parse_single(std::vector<std::string> & args,bool & positional_only)
```

Комментарий исходника

```
Parse "one" argument (some may eat more than one), delegate to parent if fails, add to missing if missing
from main return false if the parse has failed and needs to return to parent
```

<a id="sym-761919"></a>

## pxr_CLI::CLI::App::_count_remaining_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6760 · prototype

```
CLI11_NODISCARD std::size_t pxr_CLI::CLI::App::_count_remaining_positionals(bool required_only=false) const
```

Комментарий исходника

```
Count the required remaining positional arguments
```

<a id="sym-761920"></a>

## pxr_CLI::CLI::App::_has_remaining_positionals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6763 · prototype

```
CLI11_NODISCARD bool pxr_CLI::CLI::App::_has_remaining_positionals() const
```

Комментарий исходника

```
Count the required remaining positional arguments
```

<a id="sym-761921"></a>

## pxr_CLI::CLI::App::_parse_positional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6768 · prototype

```
bool pxr_CLI::CLI::App::_parse_positional(std::vector<std::string> & args,bool haltOnSubcommand)
```

Комментарий исходника

```
Parse a positional, go up the tree to check
@param haltOnSubcommand if set to true the operation will not process subcommands merely return false
Return true if the positional was used false otherwise
```

<a id="sym-761922"></a>

## pxr_CLI::CLI::App::_find_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6773 · prototype

```
CLI11_NODISCARD App * pxr_CLI::CLI::App::_find_subcommand(const std::string & subc_name,bool ignore_disabled,bool ignore_used) const
```

Реализация для этой записи пока не установлена.

<a id="sym-761923"></a>

## pxr_CLI::CLI::App::_parse_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6779 · prototype

```
bool pxr_CLI::CLI::App::_parse_subcommand(std::vector<std::string> & args)
```

Комментарий исходника

```
Parse a subcommand, modify args and continue

Unlike the others, this one will always allow fallthrough
return true if the subcommand was processed false otherwise
```

<a id="sym-761924"></a>

## pxr_CLI::CLI::App::_parse_arg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6783 · prototype

```
bool pxr_CLI::CLI::App::_parse_arg(std::vector<std::string> & args,detail::Classifier current_type)
```

Комментарий исходника

```
Parse a short (false) or long (true) argument, must be at the top of the list
return true if the argument was processed or false if nothing was done
```

<a id="sym-761925"></a>

## pxr_CLI::CLI::App::_trigger_pre_parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6786 · prototype

```
void pxr_CLI::CLI::App::_trigger_pre_parse(std::size_t remaining_args)
```

Комментарий исходника

```
Trigger the pre_parse callback if needed
```

<a id="sym-761926"></a>

## pxr_CLI::CLI::App::_get_fallthrough_parent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6789 · prototype

```
App * pxr_CLI::CLI::App::_get_fallthrough_parent()
```

Комментарий исходника

```
Get the appropriate parent to fallthrough to which is the first one that has a name or the main app
```

<a id="sym-761927"></a>

## pxr_CLI::CLI::App::_compare_subcommand_names

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6792 · prototype

```
CLI11_NODISCARD const std::string & pxr_CLI::CLI::App::_compare_subcommand_names(const App & subcom,const App & base) const
```

Комментарий исходника

```
Helper function to run through all possible comparisons of subcommand names to check there is no overlap
```

<a id="sym-761928"></a>

## pxr_CLI::CLI::App::_move_to_missing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6795 · prototype

```
void pxr_CLI::CLI::App::_move_to_missing(detail::Classifier val_type,const std::string & val)
```

Комментарий исходника

```
Helper function to place extra values in the most appropriate position
```

<a id="sym-761929"></a>

## pxr_CLI::CLI::App::_move_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6799 · prototype

```
void pxr_CLI::CLI::App::_move_option(Option * opt,App * app)
```

Комментарий исходника

```
function that could be used by subclasses of App to shift options around into subcommands
```

<a id="sym-761930"></a>

## pxr_CLI::CLI::Option_group::Option_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6805 · function

```
pxr_CLI::CLI::Option_group::Option_group(std::string group_description,std::string group_name,App * parent)
```

AST · строки 6805–6809

```
6806 Инициализирует — : App(std::move(group_description), "", parent)
6807 Вызывает group(group_name)
```

<a id="sym-761931"></a>

## pxr_CLI::CLI::Option_group::add_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6812 · function

```
Option * pxr_CLI::CLI::Option_group::add_option(Option * opt)
```

AST · строки 6812–6818

```
6813 Если (get_parent() == nullptr)
6814   Выбрасывает исключение — throw OptionNotFound("Unable to locate the specified option");
6816 Вызывает get_parent()->_move_option(opt, this)
6817 Возвращает opt
```

<a id="sym-761932"></a>

## pxr_CLI::CLI::Option_group::add_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6820 · function

```
void pxr_CLI::CLI::Option_group::add_options(Option * opt)
```

Передаёт управление add_option с аргументами opt. Сам вызов записан как отдельная инструкция.

AST · строки 6820–6820

```
6820 Вызывает add_option(opt)
```

<a id="sym-761933"></a>

## pxr_CLI::CLI::Option_group::add_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6822 · function

```
void pxr_CLI::CLI::Option_group::add_options(Option * opt,Args...args)
```

AST · строки 6822–6825

```
6823 Вызывает add_option(opt)
6824 Вызывает add_options(args...)
```

<a id="sym-761934"></a>

## pxr_CLI::CLI::Option_group::add_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6828 · function

```
App * pxr_CLI::CLI::Option_group::add_subcommand(App * subcom)
```

AST · строки 6828–6833

```
6829 Объявляет — App_p subc = subcom->get_parent()->get_subcommand_ptr(subcom);
6830 Вызывает subc->get_parent()->remove_subcommand(subcom)
6831 Вызывает add_subcommand(std::move(subc))
6832 Возвращает subcom
```

<a id="sym-761935"></a>

## pxr_CLI::CLI::TriggerOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6837 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOn(App * trigger_app,App * app_to_enable)
```

[Разбор связанной реализации](symbols-0763.md#sym-762058)

Комментарий исходника

```
Helper function to enable one option group/subcommand when another is used
```

<a id="sym-761936"></a>

## pxr_CLI::CLI::TriggerOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6840 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOn(App * trigger_app,std::vector<App * > apps_to_enable)
```

[Разбор связанной реализации](symbols-0763.md#sym-762060)

Комментарий исходника

```
Helper function to enable one option group/subcommand when another is used
```

<a id="sym-761937"></a>

## pxr_CLI::CLI::TriggerOff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6843 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOff(App * trigger_app,App * app_to_enable)
```

[Разбор связанной реализации](symbols-0763.md#sym-762062)

Комментарий исходника

```
Helper function to disable one option group/subcommand when another is used
```

<a id="sym-761938"></a>

## pxr_CLI::CLI::TriggerOff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6846 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::TriggerOff(App * trigger_app,std::vector<App * > apps_to_enable)
```

[Разбор связанной реализации](symbols-0763.md#sym-762064)

Комментарий исходника

```
Helper function to disable one option group/subcommand when another is used
```

<a id="sym-761939"></a>

## pxr_CLI::CLI::deprecate_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6849 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::deprecate_option(Option * opt,const std::string & replacement="")
```

[Разбор связанной реализации](symbols-0763.md#sym-762066)

Комментарий исходника

```
Helper function to mark an option as deprecated
```

<a id="sym-761940"></a>

## pxr_CLI::CLI::deprecate_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6852 · function

```
void pxr_CLI::CLI::deprecate_option(App * app,const std::string & option_name,const std::string & replacement="")
```

AST · строки 6852–6855

```
6853 Объявляет — auto *opt = app->get_option(option_name);
6854 Вызывает deprecate_option(opt, replacement)
```

<a id="sym-761941"></a>

## pxr_CLI::CLI::deprecate_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6858 · function

```
void pxr_CLI::CLI::deprecate_option(App & app,const std::string & option_name,const std::string & replacement="")
```

AST · строки 6858–6861

```
6859 Объявляет — auto *opt = app.get_option(option_name);
6860 Вызывает deprecate_option(opt, replacement)
```

<a id="sym-761942"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6864 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App * app,Option * opt)
```

[Разбор связанной реализации](symbols-0763.md#sym-762068)

Комментарий исходника

```
Helper function to mark an option as retired
```

<a id="sym-761943"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6867 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App & app,Option * opt)
```

[Разбор связанной реализации](symbols-0763.md#sym-762070)

Комментарий исходника

```
Helper function to mark an option as retired
```

<a id="sym-761944"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6870 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App * app,const std::string & option_name)
```

[Разбор связанной реализации](symbols-0763.md#sym-762071)

Комментарий исходника

```
Helper function to mark an option as retired
```

<a id="sym-761945"></a>

## pxr_CLI::CLI::retire_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6873 · prototype

```
CLI11_INLINE void pxr_CLI::CLI::retire_option(App & app,const std::string & option_name)
```

[Разбор связанной реализации](symbols-0763.md#sym-762073)

Комментарий исходника

```
Helper function to mark an option as retired
```

<a id="sym-761946"></a>

## pxr_CLI::CLI::FailureMessage::simple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6878 · prototype

```
CLI11_INLINE std::string pxr_CLI::CLI::FailureMessage::simple(const App * app,const Error & e)
```

[Разбор связанной реализации](symbols-0763.md#sym-762074)

Комментарий исходника

```
Printout a clean, simple message on error (the default in CLI11 1.5+)
```

<a id="sym-761947"></a>

## pxr_CLI::CLI::FailureMessage::help

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6881 · prototype

```
CLI11_INLINE std::string pxr_CLI::CLI::FailureMessage::help(const App * app,const Error & e)
```

[Разбор связанной реализации](symbols-0763.md#sym-762075)

Комментарий исходника

```
Printout the full help string on error (if this fn is set, the old default for CLI11)
```

<a id="sym-761948"></a>

## pxr_CLI::CLI::detail::AppFriend::parse_arg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6891 · function

```
decltype(auto) pxr_CLI::CLI::detail::AppFriend::parse_arg(App * app,Args &&...args)
```

AST · строки 6891–6893

```
6892 Возвращает app->_parse_arg(std::forward<Args>(args)...)
```

<a id="sym-761949"></a>

## pxr_CLI::CLI::detail::AppFriend::parse_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6896 · function

```
decltype(auto) pxr_CLI::CLI::detail::AppFriend::parse_subcommand(App * app,Args &&...args)
```

AST · строки 6896–6898

```
6897 Возвращает app->_parse_subcommand(std::forward<Args>(args)...)
```

<a id="sym-761950"></a>

## pxr_CLI::CLI::detail::AppFriend::get_fallthrough_parent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6915 · function

```
App * pxr_CLI::CLI::detail::AppFriend::get_fallthrough_parent(App * app)
```

Возвращает результат app->_get_fallthrough_parent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6915–6915

```
6915 Возвращает app->_get_fallthrough_parent()
```

<a id="sym-761951"></a>

## pxr_CLI::CLI::App::App

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6922 · function

```
CLI11_INLINE pxr_CLI::CLI::App::App(std::string app_description,std::string app_name,App * parent)
```

Границы Ctags · строки 6922–6953

```
6925 Если (parent_ != nullptr)
6926   Если (parent_->help_ptr_ != nullptr)
6927     Вызывает set_help_flag(parent_->help_ptr_->get_name(false, true), parent_->help_ptr_->get_description())
6928   Если (parent_->help_all_ptr_ != nullptr)
6929     Вызывает set_help_all_flag(parent_->help_all_ptr_->get_name(false, true), parent_->help_all_ptr_->get_description())
6932   Записывает в option_defaults_ значение parent_->option_defaults_
6935   Записывает в failure_message_ значение parent_->failure_message_
6936   Записывает в allow_extras_ значение parent_->allow_extras_
6937   Записывает в allow_config_extras_ значение parent_->allow_config_extras_
6938   Записывает в prefix_command_ значение parent_->prefix_command_
6939   Записывает в immediate_callback_ значение parent_->immediate_callback_
6940   Записывает в ignore_case_ значение parent_->ignore_case_
6941   Записывает в ignore_underscore_ значение parent_->ignore_underscore_
6942   Записывает в fallthrough_ значение parent_->fallthrough_
6943   Записывает в validate_positionals_ значение parent_->validate_positionals_
6944   Записывает в validate_optional_arguments_ значение parent_->validate_optional_arguments_
6945   Записывает в configurable_ значение parent_->configurable_
6946   Записывает в allow_windows_style_options_ значение parent_->allow_windows_style_options_
6947   Записывает в group_ значение parent_->group_
6948   Записывает в footer_ значение parent_->footer_
6949   Записывает в formatter_ значение parent_->formatter_
6950   Записывает в config_formatter_ значение parent_->config_formatter_
6951   Записывает в require_subcommand_max_ значение parent_->require_subcommand_max_
```

<a id="sym-761952"></a>

## pxr_CLI::CLI::App::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6955 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::name(std::string app_name)
```

AST · строки 6955–6970

```
6957 Если (parent_ != nullptr)
6958   Объявляет — auto oname = name_;
6959   Записывает в name_ значение app_name
6960   Объявляет — const auto &res = _compare_subcommand_names(*this, *_get_fallthrough_parent());
6961   Если (!res.empty())
6962     Записывает в name_ значение oname
6963     Выбрасывает исключение — throw(OptionAlreadyAdded(app_name + " conflicts with existing subcommand names"));
6965 Иначе
6966   Записывает в name_ значение app_name
6968 Записывает в has_automatic_name_ значение false
6969 Возвращает this
```

<a id="sym-761953"></a>

## pxr_CLI::CLI::App::alias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6972 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::alias(std::string app_name)
```

AST · строки 6972–6988

```
6973 Если (app_name.empty() || !detail::valid_alias_name_string(app_name))
6974   Выбрасывает исключение — throw IncorrectConstruction("Aliases may not be empty or contain newlines or null characters");
6976 Если (parent_ != nullptr)
6977   Вызывает aliases_.push_back(app_name)
6978   Объявляет — const auto &res = _compare_subcommand_names(*this, *_get_fallthrough_parent());
6979   Если (!res.empty())
6980     Вызывает aliases_.pop_back()
6981     Выбрасывает исключение — throw(OptionAlreadyAdded("alias already matches an existing subcommand: " + app_name));
6983 Иначе
6984   Вызывает aliases_.push_back(app_name)
6987 Возвращает this
```

<a id="sym-761954"></a>

## pxr_CLI::CLI::App::immediate_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 6990 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::immediate_callback(bool immediate)
```

AST · строки 6990–7000

```
6991 Записывает в immediate_callback_ значение immediate
6992 Если (immediate_callback_)
6993   Если (final_callback_ && !(parse_complete_callback_))
6994     Вызывает std::swap(final_callback_, parse_complete_callback_)
6996 Иначе
6996   Если (!(final_callback_) && parse_complete_callback_)
6997     Вызывает std::swap(final_callback_, parse_complete_callback_)
6999 Возвращает this
```

<a id="sym-761955"></a>

## pxr_CLI::CLI::App::ignore_case

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7002 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::ignore_case(bool value)
```

AST · строки 7002–7014

```
7003 Если (value && !ignore_case_)
7004   Записывает в ignore_case_ значение true
7005   Объявляет — auto *p = (parent_ != nullptr) ? _get_fallthrough_parent() : this;
7006   Объявляет — const auto &match = _compare_subcommand_names(*this, *p);
7007   Если (!match.empty())
7008     Записывает в ignore_case_ значение false
7009     Выбрасывает исключение — throw OptionAlreadyAdded("ignore case would cause subcommand name conflicts: " + match);
7012 Записывает в ignore_case_ значение value
7013 Возвращает this
```

<a id="sym-761956"></a>

## pxr_CLI::CLI::App::ignore_underscore

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7016 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::ignore_underscore(bool value)
```

AST · строки 7016–7028

```
7017 Если (value && !ignore_underscore_)
7018   Записывает в ignore_underscore_ значение true
7019   Объявляет — auto *p = (parent_ != nullptr) ? _get_fallthrough_parent() : this;
7020   Объявляет — const auto &match = _compare_subcommand_names(*this, *p);
7021   Если (!match.empty())
7022     Записывает в ignore_underscore_ значение false
7023     Выбрасывает исключение — throw OptionAlreadyAdded("ignore underscore would cause subcommand name conflicts: " + match);
7026 Записывает в ignore_underscore_ значение value
7027 Возвращает this
```

<a id="sym-761957"></a>

## pxr_CLI::CLI::App::add_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7030 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::add_option(std::string option_name,callback_t option_callback,std::string option_description,bool defaulted,std::function<std::string ()> func)
```

AST · строки 7030–7068

```
7035 Объявляет — Option myopt{option_name, option_description, option_callback, this};
7037 Если (std::find_if(std::begin(options_), std::end(options_), [&myopt](const Option_p &v) { return *v == myopt; }) == std::end(options_))
7039   Вызывает options_.emplace_back()
7040   Объявляет — Option_p &option = options_.back();
7041   Вызывает option.reset(new Option(option_name, option_description, option_callback, this))
7044   Вызывает option->default_function(func)
7047   Если (defaulted)
7048     Вызывает option->capture_default_str()
7051   Вызывает option_defaults_.copy_to(option.get())
7054   Если (!defaulted && option->get_always_capture_default())
7055     Вызывает option->capture_default_str()
7057   Возвращает option.get()
7060 Перебор — for(auto &opt : options_)
7061   Объявляет — const auto &matchname = opt->matching_name(myopt);
7062   Если (!matchname.empty())
7063     Выбрасывает исключение — throw(OptionAlreadyAdded("added option matched existing option name: " + matchname));
7067 Выбрасывает исключение — throw(OptionAlreadyAdded("added option matched existing option name"));
```

<a id="sym-761958"></a>

## pxr_CLI::CLI::App::add_option::__anon06fa16e43c02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7037 · function

```
pxr_CLI::CLI::App::add_option::__anon06fa16e43c02(const Option_p &v)
```

Лямбда AST · строки 7037–7037

```
7037 Захват лямбды — [&myopt]
7037 Возвращает *v == myopt
```

<a id="sym-761959"></a>

## pxr_CLI::CLI::App::set_help_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7070 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::set_help_flag(std::string flag_name,const std::string & help_description)
```

AST · строки 7070–7084

```
7072 Если (help_ptr_ != nullptr)
7073   Вызывает remove_option(help_ptr_)
7074   Записывает в help_ptr_ значение nullptr
7078 Если (!flag_name.empty())
7079   Записывает в help_ptr_ значение add_flag(flag_name, help_description)
7080   Вызывает help_ptr_->configurable(false)
7083 Возвращает help_ptr_
```

<a id="sym-761960"></a>

## pxr_CLI::CLI::App::set_help_all_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7086 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::set_help_all_flag(std::string help_name,const std::string & help_description)
```

AST · строки 7086–7100

```
7088 Если (help_all_ptr_ != nullptr)
7089   Вызывает remove_option(help_all_ptr_)
7090   Записывает в help_all_ptr_ значение nullptr
7094 Если (!help_name.empty())
7095   Записывает в help_all_ptr_ значение add_flag(help_name, help_description)
7096   Вызывает help_all_ptr_->configurable(false)
7099 Возвращает help_all_ptr_
```

<a id="sym-761961"></a>

## pxr_CLI::CLI::App::set_version_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7103 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::set_version_flag(std::string flag_name,const std::string & versionString,const std::string & version_help)
```

AST · строки 7103–7118

```
7105 Если (version_ptr_ != nullptr)
7106   Вызывает remove_option(version_ptr_)
7107   Записывает в version_ptr_ значение nullptr
7111 Если (!flag_name.empty())
7112   Записывает в version_ptr_ значение add_flag_callback( flag_name, [versionString]() { throw(CLI::CallForVersion(versionString, 0)); }, version_help)
7114   Вызывает version_ptr_->configurable(false)
7117 Возвращает version_ptr_
```

<a id="sym-761962"></a>

## pxr_CLI::CLI::App::set_version_flag::__anon06fa16e43d02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7113 · function

```
pxr_CLI::CLI::App::set_version_flag::__anon06fa16e43d02()
```

Лямбда AST · строки 7113–7113

```
7113 Захват лямбды — [versionString]
7113 Выбрасывает исключение — throw(CLI::CallForVersion(versionString, 0));
```

<a id="sym-761963"></a>

## pxr_CLI::CLI::App::set_version_flag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7121 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::set_version_flag(std::string flag_name,std::function<std::string ()> vfunc,const std::string & version_help)
```

AST · строки 7121–7135

```
7122 Если (version_ptr_ != nullptr)
7123   Вызывает remove_option(version_ptr_)
7124   Записывает в version_ptr_ значение nullptr
7128 Если (!flag_name.empty())
7129   Записывает в version_ptr_ значение add_flag_callback( flag_name, [vfunc]() { throw(CLI::CallForVersion(vfunc(), 0)); }, version_help)
7131   Вызывает version_ptr_->configurable(false)
7134 Возвращает version_ptr_
```

<a id="sym-761964"></a>

## pxr_CLI::CLI::App::set_version_flag::__anon06fa16e43e02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7130 · function

```
pxr_CLI::CLI::App::set_version_flag::__anon06fa16e43e02()
```

Лямбда AST · строки 7130–7130

```
7130 Захват лямбды — [vfunc]
7130 Выбрасывает исключение — throw(CLI::CallForVersion(vfunc(), 0));
```

<a id="sym-761965"></a>

## pxr_CLI::CLI::App::_add_flag_internal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7137 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::_add_flag_internal(std::string flag_name,CLI::callback_t fun,std::string flag_description)
```

AST · строки 7137–7160

```
7138 Объявляет — Option *opt = nullptr;
7139 Если (detail::has_default_flag_values(flag_name))
7141   Объявляет — auto flag_defaults = detail::get_default_flag_values(flag_name);
7142   Вызывает detail::remove_default_flag_values(flag_name)
7143   Записывает в opt значение add_option(std::move(flag_name), std::move(fun), std::move(flag_description), false)
7144   Перебор — for(const auto &fname : flag_defaults)
7145     Вызывает opt->fnames_.push_back(fname.first)
7146   Записывает в opt->default_flag_values_ значение std::move(flag_defaults)
7147 Иначе
7148   Записывает в opt значение add_option(std::move(flag_name), std::move(fun), std::move(flag_description), false)
7151 Если (opt->get_positional())
7152   Объявляет — auto pos_name = opt->get_name(true);
7153   Вызывает remove_option(opt)
7154   Выбрасывает исключение — throw IncorrectConstruction::PositionalFlag(pos_name);
7156 Вызывает opt->multi_option_policy(MultiOptionPolicy::TakeLast)
7157 Вызывает opt->expected(0)
7158 Вызывает opt->required(false)
7159 Возвращает opt
```

<a id="sym-761966"></a>

## pxr_CLI::CLI::App::add_flag_callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7162 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::add_flag_callback(std::string flag_name,std::function<void (void)> function,std::string flag_description)
```

AST · строки 7162–7175

```
7166 Объявляет — CLI::callback_t fun = [function](const CLI::results_t &res) { bool trigger{false}; auto result = CLI::detail::lexical_cast(res[0], trigger); if(result && trigger) { function(); } return result; };
7174 Возвращает _add_flag_internal(flag_name, std::move(fun), std::move(flag_description))
```

<a id="sym-761967"></a>

## pxr_CLI::CLI::App::add_flag_callback::__anon06fa16e43f02

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7166 · function

```
pxr_CLI::CLI::App::add_flag_callback::__anon06fa16e43f02(const CLI::results_t &res)
```

Лямбда AST · строки 7166–7173

```
7166 Захват лямбды — [function]
7167 Объявляет — bool trigger{false};
7168 Объявляет — auto result = CLI::detail::lexical_cast(res[0], trigger);
7169 Если (result && trigger)
7170   Вызывает function()
7172 Возвращает result
```

<a id="sym-761968"></a>

## pxr_CLI::CLI::App::add_flag_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7178 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::add_flag_function(std::string flag_name,std::function<void (std::int64_t)> function,std::string flag_description)
```

AST · строки 7178–7190

```
7182 Объявляет — CLI::callback_t fun = [function](const CLI::results_t &res) { std::int64_t flag_count{0}; CLI::detail::lexical_cast(res[0], flag_count); function(flag_count); return true; };
7188 Возвращает _add_flag_internal(flag_name, std::move(fun), std::move(flag_description)) ->multi_option_policy(MultiOptionPolicy::Sum)
```

<a id="sym-761969"></a>

## pxr_CLI::CLI::App::add_flag_function::__anon06fa16e44002

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7182 · function

```
pxr_CLI::CLI::App::add_flag_function::__anon06fa16e44002(const CLI::results_t &res)
```

Лямбда AST · строки 7182–7187

```
7182 Захват лямбды — [function]
7183 Объявляет — std::int64_t flag_count{0};
7184 Вызывает CLI::detail::lexical_cast(res[0], flag_count)
7185 Вызывает function(flag_count)
7186 Возвращает true
```

<a id="sym-761970"></a>

## pxr_CLI::CLI::App::set_config

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7192 · function

```
CLI11_INLINE Option * pxr_CLI::CLI::App::set_config(std::string option_name,std::string default_filename,const std::string & help_message,bool config_required)
```

AST · строки 7192–7216

```
7198 Если (config_ptr_ != nullptr)
7199   Вызывает remove_option(config_ptr_)
7200   Записывает в config_ptr_ значение nullptr
7204 Если (!option_name.empty())
7205   Записывает в config_ptr_ значение add_option(option_name, help_message)
7206   Если (config_required)
7207     Вызывает config_ptr_->required()
7209   Если (!default_filename.empty())
7210     Вызывает config_ptr_->default_str(std::move(default_filename))
7212   Вызывает config_ptr_->configurable(false)
7215 Возвращает config_ptr_
```

<a id="sym-761971"></a>

## pxr_CLI::CLI::App::remove_option

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7218 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::remove_option(Option * opt)
```

AST · строки 7218–7237

```
7220 Перебор — for(Option_p &op : options_)
7221   Вызывает op->remove_needs(opt)
7222   Вызывает op->remove_excludes(opt)
7225 Если (help_ptr_ == opt)
7226   Записывает в help_ptr_ значение nullptr
7227 Если (help_all_ptr_ == opt)
7228   Записывает в help_all_ptr_ значение nullptr
7230 Объявляет — auto iterator = std::find_if(std::begin(options_), std::end(options_), [opt](const Option_p &v) { return v.get() == opt; });
7232 Если (iterator != std::end(options_))
7233   Вызывает options_.erase(iterator)
7234   Возвращает true
7236 Возвращает false
```

<a id="sym-761972"></a>

## pxr_CLI::CLI::App::remove_option::__anon06fa16e44102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7231 · function

```
pxr_CLI::CLI::App::remove_option::__anon06fa16e44102(const Option_p &v)
```

Лямбда AST · строки 7231–7231

```
7231 Захват лямбды — [opt]
7231 Возвращает v.get() == opt
```

<a id="sym-761973"></a>

## pxr_CLI::CLI::App::add_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7239 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::add_subcommand(std::string subcommand_name,std::string subcommand_description)
```

AST · строки 7239–7254

```
7240 Если (!subcommand_name.empty() && !detail::valid_name_string(subcommand_name))
7241   Если (!detail::valid_first_char(subcommand_name[0]))
7242     Выбрасывает исключение — throw IncorrectConstruction("Subcommand name starts with invalid character, '!' and '-' are not allowed");
7244   Перебор — for(auto c : subcommand_name)
7245     Если (!detail::valid_later_char(c))
7246       Выбрасывает исключение — throw IncorrectConstruction(std::string("Subcommand name contains invalid character ('") + c + "'), all characters are allowed except" "'=',':','{','}', and ' '");
7252 Объявляет — CLI::App_p subcom = std::shared_ptr<App>(new App(std::move(subcommand_description), subcommand_name, this));
7253 Возвращает add_subcommand(std::move(subcom))
```

<a id="sym-761974"></a>

## pxr_CLI::CLI::App::add_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7256 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::add_subcommand(CLI::App_p subcom)
```

AST · строки 7256–7267

```
7257 Если (!subcom)
7258   Выбрасывает исключение — throw IncorrectConstruction("passed App is not valid");
7259 Объявляет — auto *ckapp = (name_.empty() && parent_ != nullptr) ? _get_fallthrough_parent() : this;
7260 Объявляет — const auto &mstrg = _compare_subcommand_names(*subcom, *ckapp);
7261 Если (!mstrg.empty())
7262   Выбрасывает исключение — throw(OptionAlreadyAdded("subcommand name or alias matches existing subcommand: " + mstrg));
7264 Записывает в subcom->parent_ значение this
7265 Вызывает subcommands_.push_back(std::move(subcom))
7266 Возвращает subcommands_.back().get()
```

<a id="sym-761975"></a>

## pxr_CLI::CLI::App::remove_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7269 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::remove_subcommand(App * subcom)
```

AST · строки 7269–7283

```
7271 Перебор — for(App_p &sub : subcommands_)
7272   Вызывает sub->remove_excludes(subcom)
7273   Вызывает sub->remove_needs(subcom)
7276 Объявляет — auto iterator = std::find_if( std::begin(subcommands_), std::end(subcommands_), [subcom](const App_p &v) { return v.get() == subcom; });
7278 Если (iterator != std::end(subcommands_))
7279   Вызывает subcommands_.erase(iterator)
7280   Возвращает true
7282 Возвращает false
```

<a id="sym-761976"></a>

## pxr_CLI::CLI::App::remove_subcommand::__anon06fa16e44202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7277 · function

```
pxr_CLI::CLI::App::remove_subcommand::__anon06fa16e44202(const App_p &v)
```

Лямбда AST · строки 7277–7277

```
7277 Захват лямбды — [subcom]
7277 Возвращает v.get() == subcom
```

<a id="sym-761977"></a>

## pxr_CLI::CLI::App::get_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7285 · function

```
CLI11_INLINE App * pxr_CLI::CLI::App::get_subcommand(const App * subcom) const
```

AST · строки 7285–7292

```
7286 Если (subcom == nullptr)
7287   Выбрасывает исключение — throw OptionNotFound("nullptr passed");
7288 Перебор — for(const App_p &subcomptr : subcommands_)
7289   Если (subcomptr.get() == subcom)
7290     Возвращает subcomptr.get()
7291 Выбрасывает исключение — throw OptionNotFound(subcom->get_name());
```

<a id="sym-761978"></a>

## pxr_CLI::CLI::App::get_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7294 · function

```
CLI11_NODISCARD CLI11_INLINE App * pxr_CLI::CLI::App::get_subcommand(std::string subcom) const
```

AST · строки 7294–7299

```
7295 Объявляет — auto *subc = _find_subcommand(subcom, false, false);
7296 Если (subc == nullptr)
7297   Выбрасывает исключение — throw OptionNotFound(subcom);
7298 Возвращает subc
```

<a id="sym-761979"></a>

## pxr_CLI::CLI::App::get_subcommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7301 · function

```
CLI11_NODISCARD CLI11_INLINE App * pxr_CLI::CLI::App::get_subcommand(int index) const
```

AST · строки 7301–7308

```
7302 Если (index >= 0)
7303   Объявляет — auto uindex = static_cast<unsigned>(index);
7304   Если (uindex < subcommands_.size())
7305     Возвращает subcommands_[uindex].get()
7307 Выбрасывает исключение — throw OptionNotFound(std::to_string(index));
```

<a id="sym-761980"></a>

## pxr_CLI::CLI::App::get_subcommand_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7310 · function

```
CLI11_INLINE CLI::App_p pxr_CLI::CLI::App::get_subcommand_ptr(App * subcom) const
```

Границы Ctags · строки 7310–7317

```
7311 Если (subcom == nullptr)
7312   Выбрасывает исключение — throw OptionNotFound("nullptr passed");
7313 Перебор — for(const App_p &subcomptr : subcommands_)
7314   Если (subcomptr.get() == subcom)
7315     Возвращает subcomptr
7316 Выбрасывает исключение — throw OptionNotFound(subcom->get_name());
```

<a id="sym-761981"></a>

## pxr_CLI::CLI::App::get_subcommand_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7319 · function

```
CLI11_NODISCARD CLI11_INLINE CLI::App_p pxr_CLI::CLI::App::get_subcommand_ptr(std::string subcom) const
```

Границы Ctags · строки 7319–7324

```
7320 Перебор — for(const App_p &subcomptr : subcommands_)
7321   Если (subcomptr->check_name(subcom))
7322     Возвращает subcomptr
7323 Выбрасывает исключение — throw OptionNotFound(subcom);
```

<a id="sym-761982"></a>

## pxr_CLI::CLI::App::get_subcommand_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7326 · function

```
CLI11_NODISCARD CLI11_INLINE CLI::App_p pxr_CLI::CLI::App::get_subcommand_ptr(int index) const
```

Границы Ctags · строки 7326–7333

```
7327 Если (index >= 0)
7328   Объявляет — auto uindex = static_cast<unsigned>(index);
7329   Если (uindex < subcommands_.size())
7330     Возвращает subcommands_[uindex]
7332 Выбрасывает исключение — throw OptionNotFound(std::to_string(index));
```

<a id="sym-761983"></a>

## pxr_CLI::CLI::App::get_option_group

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7335 · function

```
CLI11_NODISCARD CLI11_INLINE CLI::App * pxr_CLI::CLI::App::get_option_group(std::string group_name) const
```

AST · строки 7335–7342

```
7336 Перебор — for(const App_p &app : subcommands_)
7337   Если (app->name_.empty() && app->group_ == group_name)
7338     Возвращает app.get()
7341 Выбрасывает исключение — throw OptionNotFound(group_name);
```

<a id="sym-761984"></a>

## pxr_CLI::CLI::App::count_all

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7344 · function

```
CLI11_NODISCARD CLI11_INLINE std::size_t pxr_CLI::CLI::App::count_all() const
```

Границы Ctags · строки 7344–7356

```
7345 Объявляет — std::size_t cnt{0};
7346 Перебор — for(const auto &opt : options_)
7347   Обновляет cnt операцией += с opt->count()
7349 Перебор — for(const auto &sub : subcommands_)
7350   Обновляет cnt операцией += с sub->count_all()
7352 Если (!get_name().empty())
7353   Обновляет cnt операцией += с parsed_
7355 Возвращает cnt
```

<a id="sym-761985"></a>

## pxr_CLI::CLI::App::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7358 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::clear()
```

AST · строки 7358–7371

```
7360 Записывает в parsed_ значение 0
7361 Записывает в pre_parse_called_ значение false
7363 Вызывает missing_.clear()
7364 Вызывает parsed_subcommands_.clear()
7365 Перебор — for(const Option_p &opt : options_)
7366   Вызывает opt->clear()
7368 Перебор — for(const App_p &subc : subcommands_)
7369   Вызывает subc->clear()
```

<a id="sym-761986"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7373 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::parse(int argc,const char * const * argv)
```

AST · строки 7373–7385

```
7375 Если (name_.empty() || has_automatic_name_)
7376   Записывает в has_automatic_name_ значение true
7377   Записывает в name_ значение argv[0]
7380 Объявляет — std::vector<std::string> args;
7381 Вызывает args.reserve(static_cast<std::size_t>(argc) - 1U)
7382 Цикл — for(auto i = static_cast<std::size_t>(argc) - 1U; i > 0U; --i)
7383   Вызывает args.emplace_back(argv[i])
7384 Вызывает parse(std::move(args))
```

<a id="sym-761987"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7387 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::parse(std::string commandline,bool program_name_included)
```

AST · строки 7387–7412

```
7389 Если (program_name_included)
7390   Объявляет — auto nstr = detail::split_program_name(commandline);
7391   Если ((name_.empty()) || (has_automatic_name_))
7392     Записывает в has_automatic_name_ значение true
7393     Записывает в name_ значение nstr.first
7395   Записывает в commandline значение std::move(nstr.second)
7396 Иначе
7397   Вызывает detail::trim(commandline)
7400 Если (!commandline.empty())
7401   Записывает в commandline значение detail::find_and_modify(commandline, "=", detail::escape_detect)
7402   Если (allow_windows_style_options_)
7403     Записывает в commandline значение detail::find_and_modify(commandline, ":", detail::escape_detect)
7406 Объявляет — auto args = detail::split_up(std::move(commandline));
7408 Вызывает args.erase(std::remove(args.begin(), args.end(), std::string{}), args.end())
7409 Вызывает std::reverse(args.begin(), args.end())
7411 Вызывает parse(std::move(args))
```

<a id="sym-761988"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7414 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::parse(std::vector<std::string> & args)
```

AST · строки 7414–7431

```
7416 Если (parsed_ > 0)
7417   Вызывает clear()
7422 Записывает в parsed_ значение 1
7423 Вызывает _validate()
7424 Вызывает _configure()
7426 Записывает в parent_ значение nullptr
7427 Записывает в parsed_ значение 0
7429 Вызывает _parse(args)
7430 Вызывает run_callback()
```

<a id="sym-761989"></a>

## pxr_CLI::CLI::App::parse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7433 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::parse(std::vector<std::string> && args)
```

AST · строки 7433–7450

```
7435 Если (parsed_ > 0)
7436   Вызывает clear()
7441 Записывает в parsed_ значение 1
7442 Вызывает _validate()
7443 Вызывает _configure()
7445 Записывает в parent_ значение nullptr
7446 Записывает в parsed_ значение 0
7448 Вызывает _parse(std::move(args))
7449 Вызывает run_callback()
```

<a id="sym-761990"></a>

## pxr_CLI::CLI::App::parse_from_stream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7452 · function

```
CLI11_INLINE void pxr_CLI::CLI::App::parse_from_stream(std::istream & input)
```

AST · строки 7452–7461

```
7453 Если (parsed_ == 0)
7454   Вызывает _validate()
7455   Вызывает _configure()
7459 Вызывает _parse_stream(input)
7460 Вызывает run_callback()
```

<a id="sym-761991"></a>

## pxr_CLI::CLI::App::exit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7463 · function

```
CLI11_INLINE int pxr_CLI::CLI::App::exit(const Error & e,std::ostream & out,std::ostream & err) const
```

AST · строки 7463–7490

```
7466 Если (e.get_name() == "RuntimeError")
7467   Возвращает e.get_exit_code()
7469 Если (e.get_name() == "CallForHelp")
7470   Операция — out << help()
7471   Возвращает e.get_exit_code()
7474 Если (e.get_name() == "CallForAllHelp")
7475   Операция — out << help("", AppFormatMode::All)
7476   Возвращает e.get_exit_code()
7479 Если (e.get_name() == "CallForVersion")
7480   Операция — out << e.what() << std::endl
7481   Возвращает e.get_exit_code()
7484 Если (e.get_exit_code() != static_cast<int>(ExitCodes::Success))
7485   Если (failure_message_)
7486     Операция — err << failure_message_(this, e) << std::flush
7489 Возвращает e.get_exit_code()
```

<a id="sym-761992"></a>

## pxr_CLI::CLI::App::get_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7492 · function

```
CLI11_INLINE std::vector<const App * > pxr_CLI::CLI::App::get_subcommands(const std::function<bool (const App *)> & filter) const
```

Границы Ctags · строки 7492–7505

```
7493 Объявляет — std::vector<const App *> subcomms(subcommands_.size());
7494 Вызывает std::transform( std::begin(subcommands_), std::end(subcommands_), std::begin(subcomms), [](const App_p &v) { return v.get(); })
7497 Если (filter)
7498   Вызывает subcomms.erase(std::remove_if(std::begin(subcomms), std::end(subcomms), [&filter](const App *app) { return !filter(app); }), std::end(subcomms))
7504 Возвращает subcomms
```

<a id="sym-761993"></a>

## pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7495 · function

```
pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44302(const App_p &v)
```

Лямбда AST · строки 7495–7495

```
7495 Захват лямбды — []
7495 Возвращает v.get()
```

<a id="sym-761994"></a>

## pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7500 · function

```
pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44402(const App *app)
```

Лямбда AST · строки 7500–7500

```
7500 Захват лямбды — [&filter]
7500 Возвращает !filter(app)
```

<a id="sym-761995"></a>

## pxr_CLI::CLI::App::get_subcommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7507 · function

```
CLI11_INLINE std::vector<App * > pxr_CLI::CLI::App::get_subcommands(const std::function<bool (App *)> & filter)
```

Границы Ctags · строки 7507–7519

```
7508 Объявляет — std::vector<App *> subcomms(subcommands_.size());
7509 Вызывает std::transform( std::begin(subcommands_), std::end(subcommands_), std::begin(subcomms), [](const App_p &v) { return v.get(); })
7512 Если (filter)
7513   Вызывает subcomms.erase( std::remove_if(std::begin(subcomms), std::end(subcomms), [&filter](App *app) { return !filter(app); }), std::end(subcomms))
7518 Возвращает subcomms
```

<a id="sym-761996"></a>

## pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7510 · function

```
pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44502(const App_p &v)
```

Лямбда AST · строки 7510–7510

```
7510 Захват лямбды — []
7510 Возвращает v.get()
```

<a id="sym-761997"></a>

## pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7514 · function

```
pxr_CLI::CLI::App::get_subcommands::__anon06fa16e44602(App *app)
```

Лямбда AST · строки 7514–7514

```
7514 Захват лямбды — [&filter]
7514 Возвращает !filter(app)
```

<a id="sym-761998"></a>

## pxr_CLI::CLI::App::remove_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7521 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::remove_excludes(Option * opt)
```

AST · строки 7521–7528

```
7522 Объявляет — auto iterator = std::find(std::begin(exclude_options_), std::end(exclude_options_), opt);
7523 Если (iterator == std::end(exclude_options_))
7524   Возвращает false
7526 Вызывает exclude_options_.erase(iterator)
7527 Возвращает true
```

<a id="sym-761999"></a>

## pxr_CLI::CLI::App::remove_excludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7530 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::remove_excludes(App * app)
```

AST · строки 7530–7539

```
7531 Объявляет — auto iterator = std::find(std::begin(exclude_subcommands_), std::end(exclude_subcommands_), app);
7532 Если (iterator == std::end(exclude_subcommands_))
7533   Возвращает false
7535 Объявляет — auto *other_app = *iterator;
7536 Вызывает exclude_subcommands_.erase(iterator)
7537 Вызывает other_app->remove_excludes(this)
7538 Возвращает true
```

<a id="sym-762000"></a>

## pxr_CLI::CLI::App::remove_needs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/tf/pxrCLI11/CLI11.h, строка 7541 · function

```
CLI11_INLINE bool pxr_CLI::CLI::App::remove_needs(Option * opt)
```

AST · строки 7541–7548

```
7542 Объявляет — auto iterator = std::find(std::begin(need_options_), std::end(need_options_), opt);
7543 Если (iterator == std::end(need_options_))
7544   Возвращает false
7546 Вызывает need_options_.erase(iterator)
7547 Возвращает true
```

