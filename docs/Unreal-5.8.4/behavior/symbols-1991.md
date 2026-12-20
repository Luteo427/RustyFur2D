# Записи 1990001–1991000

[По модулям](README.md) · [Предыдущий том](symbols-1990.md) · [Следующий том](symbols-1992.md)

<a id="sym-1990001"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 263 · function

```
base::RepeatingCallback::RepeatingCallback(internal::DoNothingCallbackTag::WithSignature<RunType>)
```

AST · строки 263–265

```
265 Инициализирует — : RepeatingCallback(internal::DoNothingCallbackTag())
265 Пустое тело функции.
```

<a id="sym-1990002"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 266 · function

```
RepeatingCallback & base::RepeatingCallback::operator =(internal::DoNothingCallbackTag::WithSignature<RunType>)
```

Границы Ctags · строки 266–270

```
268 Записывает в *this значение internal::DoNothingCallbackTag()
269 Возвращает *this
```

<a id="sym-1990003"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 274 · function

```
base::RepeatingCallback::RepeatingCallback(internal::DoNothingCallbackTag::WithBoundArguments<BoundArgs...> tag)
```

AST · строки 274–277

```
276 Инициализирует — : RepeatingCallback( internal::ToDoNothingCallback<false, R, Args...>(std::move(tag)))
277 Пустое тело функции.
```

<a id="sym-1990004"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 279 · function

```
RepeatingCallback & base::RepeatingCallback::operator =(internal::DoNothingCallbackTag::WithBoundArguments<BoundArgs...> tag)
```

Границы Ctags · строки 279–283

```
281 Записывает в *this значение internal::ToDoNothingCallback<false, R, Args...>(std::move(tag))
282 Возвращает this
```

<a id="sym-1990005"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 285 · function

```
base::RepeatingCallback::RepeatingCallback(internal::BindStateBase * bind_state)
```

AST · строки 285–286

```
286 Инициализирует — : internal::CallbackBaseCopyable(bind_state)
286 Пустое тело функции.
```

<a id="sym-1990006"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 289 · prototype

```
base::RepeatingCallback::RepeatingCallback(const RepeatingCallback &)
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990007"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 290 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(const RepeatingCallback &)
```

Явное объявление · строки 290–290

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1990008"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 291 · prototype

```
base::RepeatingCallback::RepeatingCallback(RepeatingCallback &&)
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990009"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 292 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(RepeatingCallback &&)
```

Явное объявление · строки 292–292

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1990010"></a>

## base::RepeatingCallback::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 294 · function

```
bool base::RepeatingCallback::operator ==(const RepeatingCallback & other) const
```

Возвращает результат EqualsInternal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–296

```
295 Возвращает EqualsInternal(other)
```

<a id="sym-1990011"></a>

## base::RepeatingCallback::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 298 · function

```
bool base::RepeatingCallback::operator !=(const RepeatingCallback & other) const
```

AST · строки 298–300

```
299 Возвращает !operator==(other)
```

<a id="sym-1990012"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 302 · function

```
R base::RepeatingCallback::Run(Args...args) const
```

AST · строки 302–310

```
305 Объявляет — auto bind_state_protector = this->bind_state_;
307 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(this->polymorphic_invoke());
309 Возвращает f(this->bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1990013"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 312 · function

```
R base::RepeatingCallback::Run(Args...args)
```

AST · строки 312–321

```
317 Объявляет — RepeatingCallback cb = std::move(*this);
318 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
320 Возвращает f(std::move(cb).bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1990014"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 336 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then) const
```

AST · строки 336–344

```
338 Вызывает CHECK(then)
339 Возвращает BindRepeating( internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), *this, std::move(then))
```

<a id="sym-1990015"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 347 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 347–355

```
349 Вызывает CHECK(then)
350 Возвращает BindRepeating( internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1990016"></a>

## base::RepeatingCallback::operator FunctionRef<Signature>

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 359 · function

```
base::RepeatingCallback::operator FunctionRef<Signature>()
```

Границы Ctags · строки 359–364

```
360 Операция — static_assert( AlwaysFalse<Signature>, "need to convert a base::RepeatingCallback to base::FunctionRef? " "Please bring up this use case on #cxx (Slack) or cxx@chromium.org.");
```

<a id="sym-1990017"></a>

## base::RepeatingCallback::operator FunctionRef<Signature>

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 368 · function

```
base::RepeatingCallback::operator FunctionRef<Signature>()
```

Границы Ctags · строки 368–374

```
369 Операция — static_assert( AlwaysFalse<Signature>, "using base::BindRepeating() is not necessary with base::FunctionRef; " "is it possible to use a capturing lambda directly? If not, please " "bring up this use case on #cxx (Slack) or cxx@chromium.org.");
```

<a id="sym-1990018"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 73 · function

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(OnceCallback<void (Args...)> callback,bool ignore_extra_runs)
```

AST · строки 73–77

```
75 Инициализирует — : callback_(std::move(callback)), ignore_extra_runs_(ignore_extra_runs)
76 Вызывает DCHECK(callback_)
```

<a id="sym-1990019"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 78 · prototype

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(const OnceCallbackHolder &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990020"></a>

## base::internal::OnceCallbackHolder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 79 · prototype

```
OnceCallbackHolder & base::internal::OnceCallbackHolder::operator =(const OnceCallbackHolder &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990021"></a>

## base::internal::OnceCallbackHolder::Run

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 81 · function

```
void base::internal::OnceCallbackHolder::Run(Args...args)
```

AST · строки 81–90

```
82 Если (subtle::NoBarrier_AtomicExchange(&has_run_, 1))
83   Операция — CHECK(ignore_extra_runs_) << "Both OnceCallbacks returned by " "base::SplitOnceCallback() were run. " "At most one of the pair should be run."
86   Завершает вызов без значения
88 Вызывает DCHECK(callback_)
89 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1990022"></a>

## base::SplitOnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 105 · function

```
std::pair<OnceCallback<void (Args...)>,OnceCallback<void (Args...)>> base::SplitOnceCallback(OnceCallback<void (Args...)> callback)
```

AST · строки 105–116

```
106 Если (!callback)
108   Возвращает std::make_pair(OnceCallback<void(Args...)>(), OnceCallback<void(Args...)>())
111 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
112 Объявляет — auto wrapped_once = base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/false));
115 Возвращает std::make_pair(wrapped_once, wrapped_once)
```

<a id="sym-1990023"></a>

## base::IgnoreArgs

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 122 · function

```
RepeatingCallback<void (Args...)> base::IgnoreArgs(RepeatingClosure closure)
```

AST · строки 122–125

```
123 Возвращает closure ? BindRepeating([](Args...) {}).Then(std::move(closure)) : RepeatingCallback<void(Args...)>()
```

<a id="sym-1990024"></a>

## base::IgnoreArgs::__anonffce84460102

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 123 · function

```
base::IgnoreArgs::__anonffce84460102(Args...)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Пустое тело функции.
```

<a id="sym-1990025"></a>

## base::IgnoreArgs

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 131 · function

```
OnceCallback<void (Args...)> base::IgnoreArgs(OnceClosure closure)
```

AST · строки 131–134

```
132 Возвращает closure ? BindOnce([](Args...) {}).Then(std::move(closure)) : OnceCallback<void(Args...)>()
```

<a id="sym-1990026"></a>

## base::IgnoreArgs::__anonffce84460202

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 132 · function

```
base::IgnoreArgs::__anonffce84460202(Args...)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — []
132 Пустое тело функции.
```

<a id="sym-1990027"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 142 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner()
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается ScopedClosureRunner(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990028"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 143 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990029"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 144 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(ScopedClosureRunner && other)
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается ScopedClosureRunner(ScopedClosureRunner&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990030"></a>

## base::ScopedClosureRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 149 · prototype

```
ScopedClosureRunner & base::ScopedClosureRunner::operator =(ScopedClosureRunner && other)
```

Комментарий исходника

```
Runs the current closure if it's set, then replaces it with the closure
from |other|. This is akin to how unique_ptr frees the contained pointer in
its move assignment operator. If you need to explicitly avoid running any
current closure, use ReplaceClosure().
```

<a id="sym-1990031"></a>

## base::ScopedClosureRunner::~ScopedClosureRunner

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 150 · prototype

```
base::ScopedClosureRunner::~ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990032"></a>

## base::ScopedClosureRunner::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 152 · function

```
base::ScopedClosureRunner::operator bool() const
```

Границы Ctags · строки 152–152

```
152 Возвращает !!closure_
```

<a id="sym-1990033"></a>

## base::ScopedClosureRunner::RunAndReset

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 155 · prototype

```
void base::ScopedClosureRunner::RunAndReset()
```

Комментарий исходника

```
Calls the current closure and resets it, so it wont be called again.
```

<a id="sym-1990034"></a>

## base::ScopedClosureRunner::ReplaceClosure

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 158 · prototype

```
void base::ScopedClosureRunner::ReplaceClosure(OnceClosure closure)
```

Комментарий исходника

```
Replaces closure with the new one releasing the old one without calling it.
```

<a id="sym-1990035"></a>

## base::ScopedClosureRunner::Release

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 161 · prototype

```
OnceClosure base::ScopedClosureRunner::Release()
```

Комментарий исходника

```
Releases the Closure without calling.
```

<a id="sym-1990036"></a>

## base::NullCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 170 · function

```
auto base::NullCallback()
```

Возвращает результат internal::NullCallbackTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает internal::NullCallbackTag()
```

<a id="sym-1990037"></a>

## base::DoNothing

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 177 · function

```
auto base::DoNothing()
```

Возвращает результат internal::DoNothingCallbackTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает internal::DoNothingCallbackTag()
```

<a id="sym-1990038"></a>

## base::NullCallbackAs

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 191 · function

```
auto base::NullCallbackAs()
```

AST · строки 191–193

```
192 Возвращает internal::NullCallbackTag::WithSignature<Signature>()
```

<a id="sym-1990039"></a>

## base::DoNothingAs

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 196 · function

```
auto base::DoNothingAs()
```

AST · строки 196–198

```
197 Возвращает internal::DoNothingCallbackTag::WithSignature<Signature>()
```

<a id="sym-1990040"></a>

## base::DoNothingWithBoundArgs

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 209 · function

```
auto base::DoNothingWithBoundArgs(Args &&...args)
```

AST · строки 209–212

```
210 Возвращает internal::DoNothingCallbackTag::WithBoundArguments( std::forward<Args>(args)...)
```

<a id="sym-1990041"></a>

## base::DeletePointer

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_helpers.h, строка 218 · function

```
void base::DeletePointer(T * obj)
```

AST · строки 218–220

```
219 Операция — delete obj
```

<a id="sym-1990042"></a>

## base::internal::BindStateBaseRefCountTraits::Destruct

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 37 · prototype

```
void base::internal::BindStateBaseRefCountTraits::Destruct(const BindStateBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990043"></a>

## base::internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 56 · prototype

```
base::internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE()
```

[Одноимённые определения макроса](macros.md#macro-1730)

<a id="sym-1990044"></a>

## base::internal::BindStateBase::BindStateBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 65 · prototype

```
base::internal::BindStateBase::BindStateBase(const BindStateBase &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990045"></a>

## base::internal::BindStateBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 66 · prototype

```
BindStateBase & base::internal::BindStateBase::operator =(const BindStateBase &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990046"></a>

## base::internal::BindStateBase::BindStateBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 69 · prototype

```
base::internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *))
```

Вхождение вызова · строки 69–70

```
69 В теле другой функции вызывается BindStateBase(InvokeFuncStorage polymorphic_invoke, void (*destructor)(const BindStateBase*)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990047"></a>

## base::internal::BindStateBase::BindStateBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 71 · prototype

```
base::internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *),bool (* query_cancellation_traits)(const BindStateBase *,CancellationQueryMode mode))
```

Реализация для этой записи пока не установлена.

<a id="sym-1990048"></a>

## base::internal::BindStateBase::~BindStateBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 76 · prototype

```
base::internal::BindStateBase::~BindStateBase()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990049"></a>

## base::internal::BindStateBase::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 89 · function

```
bool base::internal::BindStateBase::IsCancelled() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, IS_CANCELLED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает query_cancellation_traits_(this, IS_CANCELLED)
```

<a id="sym-1990050"></a>

## base::internal::BindStateBase::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 93 · function

```
bool base::internal::BindStateBase::MaybeValid() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, MAYBE_VALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает query_cancellation_traits_(this, MAYBE_VALID)
```

<a id="sym-1990051"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 115 · prototype

```
base::internal::CallbackBase::CallbackBase(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990052"></a>

## base::internal::CallbackBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 116 · prototype

```
CallbackBase & base::internal::CallbackBase::operator =(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990053"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 118 · prototype

```
base::internal::CallbackBase::CallbackBase(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990054"></a>

## base::internal::CallbackBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 119 · prototype

```
CallbackBase & base::internal::CallbackBase::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990055"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 121 · prototype

```
base::internal::CallbackBase::CallbackBase(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990056"></a>

## base::internal::CallbackBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 122 · prototype

```
CallbackBase & base::internal::CallbackBase::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990057"></a>

## base::internal::CallbackBase::is_null

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 125 · function

```
bool base::internal::CallbackBase::is_null() const
```

Возвращает результат применения оператора ! к bind_state_.

AST · строки 125–125

```
125 Возвращает !bind_state_
```

<a id="sym-1990058"></a>

## base::internal::CallbackBase::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 126 · function

```
base::internal::CallbackBase::operator bool() const
```

Границы Ctags · строки 126–126

```
126 Возвращает !is_null()
```

<a id="sym-1990059"></a>

## base::internal::CallbackBase::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 132 · prototype

```
bool base::internal::CallbackBase::IsCancelled() const
```

Комментарий исходника

```
Returns true if the callback invocation will be nop due to an cancellation.
It's invalid to call this on uninitialized callback.

Must be called on the Callback's destination sequence.
```

<a id="sym-1990060"></a>

## base::internal::CallbackBase::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 138 · prototype

```
bool base::internal::CallbackBase::MaybeValid() const
```

Комментарий исходника

```
If this returns false, the callback invocation will be a nop due to a
cancellation. This may(!) still return true, even on a cancelled callback.

This function is thread-safe.
```

<a id="sym-1990061"></a>

## base::internal::CallbackBase::Reset

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 141 · prototype

```
REINITIALIZES_AFTER_MOVE void base::internal::CallbackBase::Reset()
```

Комментарий исходника

```
Returns the Callback into an uninitialized state.
```

<a id="sym-1990062"></a>

## base::internal::CallbackBase::EqualsInternal

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 153 · prototype

```
bool base::internal::CallbackBase::EqualsInternal(const CallbackBase & other) const
```

Комментарий исходника

```
Returns true if this callback equals |other|. |other| may be null.
```

<a id="sym-1990063"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 155 · prototype

```
base::internal::CallbackBase::CallbackBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990064"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 159 · prototype

```
base::internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

[Разбор связанной реализации](symbols-1991.md#sym-1990069)

Комментарий исходника

```
Allow initializing of |bind_state_| via the constructor to avoid default
initialization of the scoped_refptr.
```

<a id="sym-1990065"></a>

## base::internal::CallbackBase::polymorphic_invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 161 · function

```
InvokeFuncStorage base::internal::CallbackBase::polymorphic_invoke() const
```

AST · строки 161–163

```
162 Возвращает bind_state_->polymorphic_invoke_
```

<a id="sym-1990066"></a>

## base::internal::CallbackBase::~CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 168 · prototype

```
base::internal::CallbackBase::~CallbackBase()
```

Комментарий исходника

```
Force the destructor to be instantiated inside this translation unit so
that our subclasses will not get inlined versions.  Avoids more template
bloat.
```

<a id="sym-1990067"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 173 · prototype

```
base::internal::CallbackBase::CallbackBase()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990068"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 174 · prototype

```
base::internal::CallbackBase::CallbackBase(CallbackBase &&)
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990069"></a>

## base::internal::CallbackBase::CallbackBase

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 175 · function

```
base::internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

AST · строки 175–176

```
176 Инициализирует — : bind_state_(AdoptRef(bind_state))
176 Пустое тело функции.
```

<a id="sym-1990070"></a>

## base::internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 181 · prototype

```
base::internal::CallbackBaseCopyable::CallbackBaseCopyable(const CallbackBaseCopyable & c)
```

Вхождение вызова · строки 181–181

```
181 В теле другой функции вызывается CallbackBaseCopyable(const CallbackBaseCopyable& c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990071"></a>

## base::internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 182 · prototype

```
base::internal::CallbackBaseCopyable::CallbackBaseCopyable(CallbackBaseCopyable && c)
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990072"></a>

## base::internal::CallbackBaseCopyable::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 183 · prototype

```
CallbackBaseCopyable & base::internal::CallbackBaseCopyable::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990073"></a>

## base::internal::CallbackBaseCopyable::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 184 · prototype

```
CallbackBaseCopyable & base::internal::CallbackBaseCopyable::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990074"></a>

## base::internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 187 · prototype

```
base::internal::CallbackBaseCopyable::CallbackBaseCopyable()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990075"></a>

## base::internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 188 · function

```
base::internal::CallbackBaseCopyable::CallbackBaseCopyable(BindStateBase * bind_state)
```

AST · строки 188–189

```
189 Инициализирует — : CallbackBase(bind_state)
189 Пустое тело функции.
```

<a id="sym-1990076"></a>

## base::internal::CallbackBaseCopyable::~CallbackBaseCopyable

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 190 · prototype

```
base::internal::CallbackBaseCopyable::~CallbackBaseCopyable()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990077"></a>

## base::internal::ThenHelper::CreateTrampoline

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 210 · function

```
auto base::internal::ThenHelper::CreateTrampoline()
```

AST · строки 210–216

```
211 Возвращает [](OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...); return std::move(c2).Run(); }
```

<a id="sym-1990078"></a>

## base::internal::ThenHelper::CreateTrampoline::__anon475971f00102

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 212 · function

```
base::internal::ThenHelper::CreateTrampoline::__anon475971f00102(OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — []
213 Вызывает std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)
214 Возвращает std::move(c2).Run()
```

<a id="sym-1990079"></a>

## base::internal::ThenHelper::CreateTrampoline

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 238 · function

```
auto base::internal::ThenHelper::CreateTrampoline()
```

AST · строки 238–244

```
239 Возвращает [](OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { return std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)); }
```

<a id="sym-1990080"></a>

## base::internal::ThenHelper::CreateTrampoline::__anon475971f00202

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_internal.h, строка 240 · function

```
base::internal::ThenHelper::CreateTrampoline::__anon475971f00202(OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — []
241 Возвращает std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...))
```

<a id="sym-1990081"></a>

## base::internal::DoNothingCallbackTag::WithBoundArguments::WithBoundArguments

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback_tags.h, строка 27 · function

```
base::internal::DoNothingCallbackTag::WithBoundArguments::WithBoundArguments(BoundArgs...args)
```

AST · строки 27–28

```
28 Инициализирует — : bound_args(std::forward<BoundArgs>(args)...)
28 Пустое тело функции.
```

<a id="sym-1990082"></a>

## base::FunctionRef::FunctionRef

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 79 · function

```
base::FunctionRef::FunctionRef(const Functor & functor ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 79–80

```
80 Инициализирует — : wrapped_func_ref_(functor)
80 Пустое тело функции.
```

<a id="sym-1990083"></a>

## base::FunctionRef::FunctionRef

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 83 · prototype

```
base::FunctionRef::FunctionRef()
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990084"></a>

## base::FunctionRef::FunctionRef

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 85 · prototype

```
base::FunctionRef::FunctionRef(const FunctionRef &)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990085"></a>

## base::FunctionRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 87 · prototype

```
FunctionRef & base::FunctionRef::operator =(const FunctionRef &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990086"></a>

## base::FunctionRef::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 89 · function

```
R base::FunctionRef::operator ()(Args...args) const
```

AST · строки 89–91

```
90 Возвращает wrapped_func_ref_(std::forward<Args>(args)...)
```

<a id="sym-1990087"></a>

## base::FunctionRef::ToAbsl

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 93 · function

```
absl::FunctionRef<R (Args...)> base::FunctionRef::ToAbsl() const
```

AST · строки 93–93

```
93 Возвращает wrapped_func_ref_
```

<a id="sym-1990088"></a>

## base::FunctionRef::operator absl::FunctionRef<Signature>

Source/ThirdParty/WebRTC/5414/Include/base/functional/function_ref.h, строка 98 · prototype

```
base::FunctionRef::operator absl::FunctionRef<Signature>()
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990089"></a>

## base::identity::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/functional/identity.h, строка 19 · function

```
T && base::identity::operator ()(T && t) const
```

Границы Ctags · строки 19–21

```
20 Возвращает std::forward<T>(t)
```

<a id="sym-1990090"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 63 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,T1 && t1,Args &&...args)
```

AST · строки 63–65

```
64 Возвращает (std::forward<T1>(t1).*f)(std::forward<Args>(args)...)
```

<a id="sym-1990091"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 75 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,T1 && t1,Args &&...args)
```

AST · строки 75–77

```
76 Возвращает (t1.get().*f)(std::forward<Args>(args)...)
```

<a id="sym-1990092"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 88 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,T1 && t1,Args &&...args)
```

AST · строки 88–90

```
89 Возвращает ((*std::forward<T1>(t1)).*f)(std::forward<Args>(args)...)
```

<a id="sym-1990093"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 99 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,T1 && t1)
```

AST · строки 99–101

```
100 Возвращает std::forward<T1>(t1).*f
```

<a id="sym-1990094"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 110 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,T1 && t1)
```

AST · строки 110–112

```
111 Возвращает t1.get().*f
```

<a id="sym-1990095"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 122 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,T1 && t1)
```

AST · строки 122–124

```
123 Возвращает (*std::forward<T1>(t1)).*f
```

<a id="sym-1990096"></a>

## base::internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 131 · function

```
decltype(auto) base::internal::InvokeImpl(F && f,Args &&...args)
```

AST · строки 131–133

```
132 Возвращает std::forward<F>(f)(std::forward<Args>(args)...)
```

<a id="sym-1990097"></a>

## base::invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/invoke.h, строка 146 · function

```
decltype(auto) base::invoke(F && f,Args &&...args)
```

AST · строки 146–148

```
147 Возвращает internal::InvokeImpl(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-1990098"></a>

## base::internal::NotFnImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/functional/not_fn.h, строка 22 · function

```
decltype(auto) base::internal::NotFnImpl::operator ()(Args &&...args)
```

AST · строки 22–24

```
23 Возвращает !base::invoke(f, std::forward<Args>(args)...)
```

<a id="sym-1990099"></a>

## base::internal::NotFnImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/functional/not_fn.h, строка 27 · function

```
decltype(auto) base::internal::NotFnImpl::operator ()(Args &&...args) const
```

AST · строки 27–29

```
28 Возвращает !base::invoke(f, std::forward<Args>(args)...)
```

<a id="sym-1990100"></a>

## base::internal::NotFnImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/functional/not_fn.h, строка 32 · function

```
decltype(auto) base::internal::NotFnImpl::operator ()(Args &&...args)
```

AST · строки 32–34

```
33 Возвращает !base::invoke(std::move(f), std::forward<Args>(args)...)
```

<a id="sym-1990101"></a>

## base::internal::NotFnImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/functional/not_fn.h, строка 37 · function

```
decltype(auto) base::internal::NotFnImpl::operator ()(Args &&...args) const
```

AST · строки 37–39

```
38 Возвращает !base::invoke(std::move(f), std::forward<Args>(args)...)
```

<a id="sym-1990102"></a>

## base::not_fn

Source/ThirdParty/WebRTC/5414/Include/base/functional/not_fn.h, строка 50 · function

```
internal::NotFnImpl<std::decay_t<F>> base::not_fn(F && f)
```

AST · строки 50–52

```
51 Возвращает {std::forward<F>(f)}
```

<a id="sym-1990103"></a>

## base::Overloaded

Source/ThirdParty/WebRTC/5414/Include/base/functional/overloaded.h, строка 47 · prototype

```
base::Overloaded(Callables...)
```

Комментарий исходника

```
Uses template argument deduction so that the `Overloaded` struct can be used
without specifying its template argument. This allows anonymous lambdas
passed into the `Overloaded` constructor.
```

<a id="sym-1990104"></a>

## base::GenerateGUID

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 27 · prototype

```
BASE_EXPORT std::string base::GenerateGUID()
```

Комментарий исходника

```
DEPRECATED, use GUID::GenerateRandomV4() instead.
```

<a id="sym-1990105"></a>

## base::IsValidGUID

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 30 · prototype

```
BASE_EXPORT bool base::IsValidGUID(StringPiece input)
```

Комментарий исходника

```
DEPRECATED, use GUID::ParseCaseInsensitive() and GUID::is_valid() instead.
```

<a id="sym-1990106"></a>

## base::IsValidGUID

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 31 · prototype

```
BASE_EXPORT bool base::IsValidGUID(StringPiece16 input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990107"></a>

## base::IsValidGUIDOutputString

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 34 · prototype

```
BASE_EXPORT bool base::IsValidGUIDOutputString(StringPiece input)
```

Комментарий исходника

```
DEPRECATED, use GUID::ParseLowercase() and GUID::is_valid() instead.
```

<a id="sym-1990108"></a>

## base::RandomDataToGUIDString

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 37 · prototype

```
BASE_EXPORT std::string base::RandomDataToGUIDString(const uint64_t bytes[2])
```

Комментарий исходника

```
For unit testing purposes only.  Do not use outside of tests.
```

<a id="sym-1990109"></a>

## base::GUID::GenerateRandomV4

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 51 · prototype

```
GUID base::GUID::GenerateRandomV4()
```

Комментарий исходника

```
Generate a 128-bit random GUID in the form of version 4. see RFC 4122,
section 4.4. The format of GUID version 4 must be
xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx, where y is one of [8, 9, a, b]. The
hexadecimal values "a" through "f" are output as lower case characters.
A cryptographically secure random source will be used, but consider using
UnguessableToken for greater type-safety if GUID format is unnecessary.
```

<a id="sym-1990110"></a>

## base::GUID::FormatRandomDataAsV4

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 62 · prototype

```
GUID base::GUID::FormatRandomDataAsV4(base::span<const uint8_t,kGuidV4InputLength> input,base::PassKey<content::FileSystemAccessManagerImpl> pass_key)
```

Комментарий исходника

```
Formats a sequence of 16 random bytes as a GUID in the form of version 4.
`input` must:
- have been randomly generated (e.g. created from an UnguessableToken), and
- be of length 16 (this is checked at compile-time).
Despite taking 128 bits of randomness, certain bits will always be
masked over to adhere to the V4 GUID format.
Useful in cases where an opaque identifier that is generated from stable
inputs needs to be formatted as a V4 GUID. Currently only exposed to the
File System Access API to return a V4 GUID for the getUniqueId() method.
```

<a id="sym-1990111"></a>

## base::GUID::FormatRandomDataAsV4ForTesting

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 65 · prototype

```
GUID base::GUID::FormatRandomDataAsV4ForTesting(base::span<const uint8_t,kGuidV4InputLength> input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990112"></a>

## base::GUID::ParseCaseInsensitive

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 71 · prototype

```
GUID base::GUID::ParseCaseInsensitive(StringPiece input)
```

Комментарий исходника

```
Returns a valid GUID if the input string conforms to the GUID format, and
an invalid GUID otherwise. Note that this does NOT check if the hexadecimal
values "a" through "f" are in lower case characters.
```

<a id="sym-1990113"></a>

## base::GUID::ParseCaseInsensitive

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 72 · prototype

```
GUID base::GUID::ParseCaseInsensitive(StringPiece16 input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990114"></a>

## base::GUID::ParseLowercase

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 76 · prototype

```
GUID base::GUID::ParseLowercase(StringPiece input)
```

Комментарий исходника

```
Similar to ParseCaseInsensitive(), but all hexadecimal values "a" through
"f" must be lower case characters.
```

<a id="sym-1990115"></a>

## base::GUID::ParseLowercase

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 77 · prototype

```
GUID base::GUID::ParseLowercase(StringPiece16 input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990116"></a>

## base::GUID::GUID

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 80 · prototype

```
base::GUID::GUID()
```

Комментарий исходника

```
Constructs an invalid GUID.
```

<a id="sym-1990117"></a>

## base::GUID::GUID

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 82 · prototype

```
base::GUID::GUID(const GUID & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990118"></a>

## base::GUID::operator =

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 83 · prototype

```
GUID & base::GUID::operator =(const GUID & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990119"></a>

## base::GUID::GUID

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 84 · prototype

```
base::GUID::GUID(GUID && other)
```

Вхождение вызова · строки 84–84

```
84 В теле другой функции вызывается GUID(GUID&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990120"></a>

## base::GUID::operator =

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 85 · prototype

```
GUID & base::GUID::operator =(GUID && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990121"></a>

## base::GUID::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 87 · function

```
bool base::GUID::is_valid() const
```

AST · строки 87–87

```
87 Возвращает !lowercase_.empty()
```

<a id="sym-1990122"></a>

## base::GUID::AsLowercaseString

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 97 · prototype

```
const std::string & base::GUID::AsLowercaseString() const
```

Комментарий исходника

```
Returns the GUID in a lowercase string format if it is valid, and an empty
string otherwise. The returned value is guaranteed to be parsed by
ParseLowercase().

NOTE: While AsLowercaseString() is currently a trivial getter, callers
should not treat it as such. When the internal type of base::GUID changes,
this will be a non-trivial converter. See the TODO above `lowercase_` for
more context.
```

<a id="sym-1990123"></a>

## base::GUID::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 100 · prototype

```
bool base::GUID::operator ==(const GUID & other) const
```

Комментарий исходника

```
Invalid GUIDs are equal.
```

<a id="sym-1990124"></a>

## base::GUID::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 101 · prototype

```
bool base::GUID::operator !=(const GUID & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990125"></a>

## base::GUID::operator <

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 102 · prototype

```
bool base::GUID::operator <(const GUID & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990126"></a>

## base::GUID::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 103 · prototype

```
bool base::GUID::operator <=(const GUID & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990127"></a>

## base::GUID::operator >

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 104 · prototype

```
bool base::GUID::operator >(const GUID & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990128"></a>

## base::GUID::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 105 · prototype

```
bool base::GUID::operator >=(const GUID & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990129"></a>

## base::GUID::FormatRandomDataAsV4Impl

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 108 · prototype

```
GUID base::GUID::FormatRandomDataAsV4Impl(base::span<const uint8_t,kGuidV4InputLength> input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990130"></a>

## base::GUIDHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 123 · function

```
size_t base::GUIDHash::operator ()(const GUID & guid) const
```

AST · строки 123–127

```
126 Возвращает FastHash(guid.AsLowercaseString())
```

<a id="sym-1990131"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/guid.h, строка 131 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const GUID & guid)
```

Комментарий исходника

```
Stream operator so GUID objects can be used in logging statements.
```

<a id="sym-1990132"></a>

## base::Hash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 28 · prototype

```
BASE_EXPORT uint32_t base::Hash(const void * data,size_t length)
```

Комментарий исходника

```
Deprecated: Computes a hash of a memory buffer, use FastHash() instead.
If you need to persist a change on disk or between computers, use
PersistentHash().
TODO(https://crbug.com/1025358): Migrate client code to new hash function.
```

<a id="sym-1990133"></a>

## base::Hash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 29 · prototype

```
BASE_EXPORT uint32_t base::Hash(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990134"></a>

## base::Hash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 30 · prototype

```
BASE_EXPORT uint32_t base::Hash(const std::u16string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990135"></a>

## base::FastHash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 38 · prototype

```
BASE_EXPORT size_t base::FastHash(base::span<const uint8_t> data)
```

Комментарий исходника

```
Really *fast* and high quality hash.
Recommended hash function for general use, we pick the best performant
hash for each build target.
It is prone to be updated whenever a newer/faster hash function is
publicly available.
May changed without warning, do not expect stability of outputs.
```

<a id="sym-1990136"></a>

## base::FastHash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 39 · function

```
size_t base::FastHash(StringPiece str)
```

AST · строки 39–41

```
40 Возвращает FastHash(as_bytes(make_span(str)))
```

<a id="sym-1990137"></a>

## base::PersistentHash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 49 · prototype

```
BASE_EXPORT uint32_t base::PersistentHash(base::span<const uint8_t> data)
```

Комментарий исходника

```
Computes a hash of a memory buffer. This hash function must not change so
that code can use the hashed values for persistent storage purposes or
sending across the network. If a new persistent hash function is desired, a
new version will have to be added in addition.

WARNING: This hash function should not be used for any cryptographic purpose.
```

<a id="sym-1990138"></a>

## base::PersistentHash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 50 · prototype

```
BASE_EXPORT uint32_t base::PersistentHash(const void * data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990139"></a>

## base::PersistentHash

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 51 · prototype

```
BASE_EXPORT uint32_t base::PersistentHash(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990140"></a>

## base::HashInts32

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 54 · prototype

```
BASE_EXPORT size_t base::HashInts32(uint32_t value1,uint32_t value2)
```

Комментарий исходника

```
Hash pairs of 32-bit or 64-bit numbers.
```

<a id="sym-1990141"></a>

## base::HashInts64

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 55 · prototype

```
BASE_EXPORT size_t base::HashInts64(uint64_t value1,uint64_t value2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-1991.md#sym-1990142) · [строка 84](symbols-2000.md#sym-1999630)

<a id="sym-1990142"></a>

## base::HashInts

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 58 · function

```
size_t base::HashInts(T1 value1,T2 value2)
```

AST · строки 58–66

```
61 Если (sizeof(T1) > sizeof(uint32_t) || (sizeof(T2) > sizeof(uint32_t)))
62   Возвращает HashInts64(value1, value2)
64 Возвращает HashInts32(static_cast<uint32_t>(value1), static_cast<uint32_t>(value2))
```

<a id="sym-1990143"></a>

## base::IntPairHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/hash/hash.h, строка 77 · function

```
size_t base::IntPairHash::operator ()(std::pair<Type1,Type2> value) const
```

Возвращает результат HashInts с аргументами value.first, value.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает HashInts(value.first, value.second)
```

<a id="sym-1990144"></a>

## base::legacy::CityHash64

Source/ThirdParty/WebRTC/5414/Include/base/hash/legacy_hash.h, строка 18 · prototype

```
BASE_EXPORT uint64_t base::legacy::CityHash64(base::span<const uint8_t> data)
```

Комментарий исходника

```
Implementation is fixed at CityHash v1.0.3.
Unchanging forever: yes
```

<a id="sym-1990145"></a>

## base::legacy::CityHash64WithSeed

Source/ThirdParty/WebRTC/5414/Include/base/hash/legacy_hash.h, строка 19 · prototype

```
BASE_EXPORT uint64_t base::legacy::CityHash64WithSeed(base::span<const uint8_t> data,uint64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990146"></a>

## base::MD5Init

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5.h, строка 47 · prototype

```
BASE_EXPORT void base::MD5Init(MD5Context * context)
```

Комментарий исходника

```
Initializes the given MD5 context structure for subsequent calls to
MD5Update().
```

<a id="sym-1990147"></a>

## base::MD5Update

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5.h, строка 52 · prototype

```
BASE_EXPORT void base::MD5Update(MD5Context * context,const StringPiece & data)
```

Комментарий исходника

```
For the given buffer of |data| as a StringPiece, updates the given MD5
context with the sum of the data. You can call this any number of times
during the computation, except that MD5Init() must have been called first.
```

<a id="sym-1990148"></a>

## base::MD5Final

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5.h, строка 55 · prototype

```
BASE_EXPORT void base::MD5Final(MD5Digest * digest,MD5Context * context)
```

Комментарий исходника

```
Finalizes the MD5 operation and fills the buffer with the digest.
```

<a id="sym-1990149"></a>

## base::MD5DigestToBase16

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5.h, строка 58 · prototype

```
BASE_EXPORT std::string base::MD5DigestToBase16(const MD5Digest & digest)
```

Комментарий исходника

```
Converts a digest into human-readable hexadecimal.
```

<a id="sym-1990150"></a>

## base::MD5Sum

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5.h, строка 62 · prototype

```
BASE_EXPORT void base::MD5Sum(const void * data,size_t length,MD5Digest * digest)
```

Комментарий исходника

```
Computes the MD5 sum of the given data buffer with the given length.
The given 'digest' structure will be filled with the result data.
```

<a id="sym-1990151"></a>

## base::MD5String

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5.h, строка 65 · prototype

```
BASE_EXPORT std::string base::MD5String(const StringPiece & str)
```

Комментарий исходника

```
Returns the MD5 (in hexadecimal) of a string.
```

<a id="sym-1990152"></a>

## base::MD5Hash64Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr.h, строка 20 · prototype

```
uint64_t base::MD5Hash64Constexpr(const char * string)
```

[Разбор связанной реализации](symbols-1991.md#sym-1990173)

Комментарий исходника

```
Calculates the first 32/64 bits of the MD5 digest of the provided data,
returned as a uint32_t/uint64_t. When passing |string| with no explicit
length the terminating null will not be processed. This abstracts away
endianness so that the integer will read as the first 4 or 8 bytes of the
MD5 sum, ensuring that the following outputs are equivalent for
convenience:

printf("%08x\n", MD5Hash32Constexpr("foo"));
```

<a id="sym-1990153"></a>

## base::MD5Hash64Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr.h, строка 21 · prototype

```
uint64_t base::MD5Hash64Constexpr(const char * data,uint32_t length)
```

[Разбор связанной реализации](symbols-1991.md#sym-1990174)

<a id="sym-1990154"></a>

## base::MD5Hash32Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr.h, строка 22 · prototype

```
uint32_t base::MD5Hash32Constexpr(const char * string)
```

[Разбор связанной реализации](symbols-1991.md#sym-1990175)

<a id="sym-1990155"></a>

## base::MD5Hash32Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr.h, строка 23 · prototype

```
uint32_t base::MD5Hash32Constexpr(const char * data,uint32_t length)
```

[Разбор связанной реализации](symbols-1991.md#sym-1990176)

<a id="sym-1990156"></a>

## base::internal::MD5CE::GetPaddedMessageLength

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 64 · function

```
uint32_t base::internal::MD5CE::GetPaddedMessageLength(const uint32_t n)
```

AST · строки 64–66

```
65 Возвращает (((n + 1 + 8) + 63) / 64) * 64
```

<a id="sym-1990157"></a>

## base::internal::MD5CE::ExtractByte

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 70 · function

```
uint8_t base::internal::MD5CE::ExtractByte(const uint64_t value,const uint32_t i)
```

AST · строки 70–73

```
71 Вызывает DCHECK_LT(i, 8u)
72 Возвращает static_cast<uint8_t>((value >> (i * 8)) & 0xff)
```

<a id="sym-1990158"></a>

## base::internal::MD5CE::GetPaddedMessageByte

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 76 · function

```
uint8_t base::internal::MD5CE::GetPaddedMessageByte(const char * data,const uint32_t n,const uint32_t m,const uint32_t i)
```

AST · строки 76–96

```
80 Вызывает DCHECK_LT(i, m)
81 Вызывает DCHECK_LT(n, m)
82 Вызывает DCHECK_EQ(m % 64, 0u)
83 Если (i < n)
85   Возвращает static_cast<uint8_t>(data[i])
86 Иначе
86   Если (i == n)
88     Возвращает 0x80
89   Иначе
89     Если (i >= m - 8)
91       Возвращает ExtractByte(n * 8, i - (m - 8))
92     Иначе
94       Возвращает 0
```

<a id="sym-1990159"></a>

## base::internal::MD5CE::GetPaddedMessageWord

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 101 · function

```
uint32_t base::internal::MD5CE::GetPaddedMessageWord(const char * data,const uint32_t n,const uint32_t m,const uint32_t i)
```

AST · строки 101–116

```
105 Вызывает DCHECK_EQ(i % 4, 0u)
106 Вызывает DCHECK_LT(i, m)
107 Вызывает DCHECK_LT(n, m)
108 Вызывает DCHECK_EQ(m % 64, 0u)
109 Возвращает static_cast<uint32_t>(GetPaddedMessageByte(data, n, m, i)) | static_cast<uint32_t>((GetPaddedMessageByte(data, n, m, i + 1)) << 8) | static_cast<uint32_t>((GetPaddedMessageByte(data, n, m, i + 2)) << 16) | static_cast<uint32_t>((GetPaddedMessageByte(data, n, m, i + 3)) << 24)
```

<a id="sym-1990160"></a>

## base::internal::MD5CE::GetRoundData

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 120 · function

```
RoundData base::internal::MD5CE::GetRoundData(const char * data,const uint32_t n,const uint32_t m,const uint32_t i)
```

AST · строки 120–144

```
124 Вызывает DCHECK_EQ(i % 64, 0u)
125 Вызывает DCHECK_LT(i, m)
126 Вызывает DCHECK_LT(n, m)
127 Вызывает DCHECK_EQ(m % 64, 0u)
128 Возвращает RoundData{{GetPaddedMessageWord(data, n, m, i), GetPaddedMessageWord(data, n, m, i + 4), GetPaddedMessageWord(data, n, m, i + 8), GetPaddedMessageWord(data, n, m, i + 12), GetPaddedMessageWord(data, n, m, i + 16), GetPaddedMessageWord(data, n, m, i + 20), GetPaddedMessageWord(data, n, m, i + 24), GetPaddedMessageWord(data, n, m, i + 28), GetPaddedMessageWord(data, n, m, i + 32), GetPaddedMessageWord(data, n, m, i + 36), GetPaddedMessageWord(data, n, m, i + 40), GetPaddedMessageWord(data, n, m, i + 44), GetPaddedMessageWord(data, n, m, i + 48), GetPaddedMessageWord(data, n, m, i + 52), GetPaddedMessageWord(data, n, m, i + 56), GetPaddedMessageWord(data, n, m, i + 60)}}
```

<a id="sym-1990161"></a>

## base::internal::MD5CE::CalcF

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 150 · function

```
uint32_t base::internal::MD5CE::CalcF(const uint32_t i,const uint32_t b,const uint32_t c,const uint32_t d)
```

AST · строки 150–164

```
154 Вызывает DCHECK_LT(i, 64u)
155 Если (i < 16)
156   Возвращает d ^ (b & (c ^ d))
157 Иначе
157   Если (i < 32)
158     Возвращает c ^ (d & (b ^ c))
159   Иначе
159     Если (i < 48)
160       Возвращает b ^ c ^ d
161     Иначе
162       Возвращает c ^ (b | (~d))
```

<a id="sym-1990162"></a>

## base::internal::MD5CE::CalcF

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 165 · function

```
uint32_t base::internal::MD5CE::CalcF(const uint32_t i,const IntermediateData & intermediate)
```

Возвращает результат CalcF с аргументами i, intermediate.b, intermediate.c, intermediate.d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает CalcF(i, intermediate.b, intermediate.c, intermediate.d)
```

<a id="sym-1990163"></a>

## base::internal::MD5CE::CalcG

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 171 · function

```
uint32_t base::internal::MD5CE::CalcG(const uint32_t i)
```

AST · строки 171–182

```
172 Вызывает DCHECK_LT(i, 64u)
173 Если (i < 16)
174   Возвращает i
175 Иначе
175   Если (i < 32)
176     Возвращает (5 * i + 1) % 16
177   Иначе
177     Если (i < 48)
178       Возвращает (3 * i + 5) % 16
179     Иначе
180       Возвращает (7 * i) % 16
```

<a id="sym-1990164"></a>

## base::internal::MD5CE::GetShift

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 185 · function

```
uint32_t base::internal::MD5CE::GetShift(const uint32_t i)
```

AST · строки 185–188

```
186 Вызывает DCHECK_LT(i, 64u)
187 Возвращает kShifts[(i / 16) * 4 + (i % 4)]
```

<a id="sym-1990165"></a>

## base::internal::MD5CE::LeftRotate

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 191 · function

```
uint32_t base::internal::MD5CE::LeftRotate(const uint32_t value,const uint32_t bits)
```

AST · строки 191–195

```
193 Вызывает DCHECK_LT(bits, 32u)
194 Возвращает (value << bits) | (value >> (32 - bits))
```

<a id="sym-1990166"></a>

## base::internal::MD5CE::ApplyStep

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 198 · function

```
IntermediateData base::internal::MD5CE::ApplyStep(const uint32_t i,const RoundData & data,const IntermediateData & intermediate)
```

AST · строки 198–212

```
202 Вызывает DCHECK_LT(i, 64u)
203 Объявляет — const uint32_t g = CalcG(i);
204 Вызывает DCHECK_LT(g, 16u)
205 Объявляет — const uint32_t f = CalcF(i, intermediate) + intermediate.a + kConstants[i] + data[g];
207 Объявляет — const uint32_t s = GetShift(i);
208 Возвращает IntermediateData{/* a */ intermediate.d, /* b */ intermediate.b + LeftRotate(f, s), /* c */ intermediate.b, /* d */ intermediate.c}
```

<a id="sym-1990167"></a>

## base::internal::MD5CE::Add

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 215 · function

```
IntermediateData base::internal::MD5CE::Add(const IntermediateData & intermediate1,const IntermediateData & intermediate2)
```

AST · строки 215–220

```
217 Возвращает IntermediateData{ intermediate1.a + intermediate2.a, intermediate1.b + intermediate2.b, intermediate1.c + intermediate2.c, intermediate1.d + intermediate2.d}
```

<a id="sym-1990168"></a>

## base::internal::MD5CE::ProcessMessage

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 223 · function

```
IntermediateData base::internal::MD5CE::ProcessMessage(const char * message,const uint32_t n)
```

AST · строки 223–235

```
225 Объявляет — const uint32_t m = GetPaddedMessageLength(n);
226 Объявляет — IntermediateData intermediate0 = kInitialIntermediateData;
227 Цикл — for (uint32_t offset = 0; offset < m; offset += 64)
228   Объявляет — RoundData data = GetRoundData(message, n, m, offset);
229   Объявляет — IntermediateData intermediate1 = intermediate0;
230   Цикл — for (uint32_t i = 0; i < 64; ++i)
231     Записывает в intermediate1 значение ApplyStep(i, data, intermediate1)
232   Записывает в intermediate0 значение Add(intermediate0, intermediate1)
234 Возвращает intermediate0
```

<a id="sym-1990169"></a>

## base::internal::MD5CE::StringLength

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 240 · function

```
uint32_t base::internal::MD5CE::StringLength(const char * string)
```

AST · строки 240–249

```
241 Объявляет — const char* end = string;
242 Цикл с условием — while (*end != 0)
243   Операция — ++end
245 Вызывает DCHECK(end >= string)
246 Вызывает DCHECK(static_cast<std::ptrdiff_t>(static_cast<uint32_t>(end - string)) == (end - string))
248 Возвращает static_cast<uint32_t>(end - string)
```

<a id="sym-1990170"></a>

## base::internal::MD5CE::SwapEndian

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 251 · function

```
uint32_t base::internal::MD5CE::SwapEndian(uint32_t a)
```

AST · строки 251–254

```
252 Возвращает ((a & 0xff) << 24) | (((a >> 8) & 0xff) << 16) | (((a >> 16) & 0xff) << 8) | ((a >> 24) & 0xff)
```

<a id="sym-1990171"></a>

## base::internal::MD5CE::Hash64

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 259 · function

```
uint64_t base::internal::MD5CE::Hash64(const char * data,uint32_t n)
```

AST · строки 259–263

```
260 Объявляет — IntermediateData intermediate = ProcessMessage(data, n);
261 Возвращает (static_cast<uint64_t>(SwapEndian(intermediate.a)) << 32) | static_cast<uint64_t>(SwapEndian(intermediate.b))
```

<a id="sym-1990172"></a>

## base::internal::MD5CE::Hash32

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 265 · function

```
uint32_t base::internal::MD5CE::Hash32(const char * data,uint32_t n)
```

AST · строки 265–268

```
266 Объявляет — IntermediateData intermediate = ProcessMessage(data, n);
267 Возвращает SwapEndian(intermediate.a)
```

<a id="sym-1990173"></a>

## base::MD5Hash64Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 275 · function

```
uint64_t base::MD5Hash64Constexpr(const char * string)
```

AST · строки 275–277

```
276 Возвращает internal::MD5CE::Hash64(string, internal::MD5CE::StringLength(string))
```

<a id="sym-1990174"></a>

## base::MD5Hash64Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 279 · function

```
uint64_t base::MD5Hash64Constexpr(const char * string,uint32_t length)
```

Возвращает результат internal::MD5CE::Hash64 с аргументами string, length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает internal::MD5CE::Hash64(string, length)
```

<a id="sym-1990175"></a>

## base::MD5Hash32Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 283 · function

```
uint32_t base::MD5Hash32Constexpr(const char * string)
```

AST · строки 283–285

```
284 Возвращает internal::MD5CE::Hash32(string, internal::MD5CE::StringLength(string))
```

<a id="sym-1990176"></a>

## base::MD5Hash32Constexpr

Source/ThirdParty/WebRTC/5414/Include/base/hash/md5_constexpr_internal.h, строка 287 · function

```
uint32_t base::MD5Hash32Constexpr(const char * string,uint32_t length)
```

Возвращает результат internal::MD5CE::Hash32 с аргументами string, length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–289

```
288 Возвращает internal::MD5CE::Hash32(string, length)
```

<a id="sym-1990177"></a>

## base::SHA1HashSpan

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1.h, строка 32 · prototype

```
BASE_EXPORT SHA1Digest base::SHA1HashSpan(span<const uint8_t> data)
```

Комментарий исходника

```
These functions perform SHA-1 operations.
Computes the SHA-1 hash of the input |data| and returns the full hash.
```

<a id="sym-1990178"></a>

## base::SHA1HashString

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1.h, строка 35 · prototype

```
BASE_EXPORT std::string base::SHA1HashString(StringPiece str)
```

Комментарий исходника

```
Computes the SHA-1 hash of the input string |str| and returns the full
hash.
```

<a id="sym-1990179"></a>

## base::SHA1HashBytes

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1.h, строка 38 · prototype

```
BASE_EXPORT void base::SHA1HashBytes(const unsigned char * data,size_t len,unsigned char * hash)
```

Комментарий исходника

```
Computes the SHA-1 hash of the |len| bytes in |data| and puts the hash
in |hash|. |hash| must be kSHA1Length bytes long.
```

<a id="sym-1990180"></a>

## base::SHA1Init

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1.h, строка 43 · prototype

```
BASE_EXPORT void base::SHA1Init(SHA1Context & context)
```

Комментарий исходника

```
These functions allow streaming SHA-1 operations.
```

<a id="sym-1990181"></a>

## base::SHA1Update

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1.h, строка 44 · prototype

```
BASE_EXPORT void base::SHA1Update(const StringPiece data,SHA1Context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990182"></a>

## base::SHA1Final

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1.h, строка 45 · prototype

```
BASE_EXPORT void base::SHA1Final(SHA1Context & context,SHA1Digest & digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990183"></a>

## base::SHA1Context::Init

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1_nacl.h, строка 16 · prototype

```
void base::SHA1Context::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990184"></a>

## base::SHA1Context::Update

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1_nacl.h, строка 17 · prototype

```
void base::SHA1Context::Update(const void * data,size_t nbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990185"></a>

## base::SHA1Context::Final

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1_nacl.h, строка 18 · prototype

```
void base::SHA1Context::Final()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990186"></a>

## base::SHA1Context::GetDigest

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1_nacl.h, строка 19 · prototype

```
const unsigned char * base::SHA1Context::GetDigest() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990187"></a>

## base::SHA1Context::Pad

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1_nacl.h, строка 22 · prototype

```
void base::SHA1Context::Pad()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990188"></a>

## base::SHA1Context::Process

Source/ThirdParty/WebRTC/5414/Include/base/hash/sha1_nacl.h, строка 23 · prototype

```
void base::SHA1Context::Process()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990189"></a>

## base::i18n::BreakIterator::BreakIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 99 · prototype

```
base::i18n::BreakIterator::BreakIterator(const StringPiece16 & str,BreakType break_type)
```

Комментарий исходника

```
Requires |str| to live as long as the BreakIterator does.
```

<a id="sym-1990190"></a>

## base::i18n::BreakIterator::BreakIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 104 · prototype

```
base::i18n::BreakIterator::BreakIterator(const StringPiece16 & str,const std::u16string & rules)
```

Комментарий исходника

```
Make a rule-based iterator. BreakType == RULE_BASED is implied.
TODO(andrewhayden): This signature could easily be misinterpreted as
"(const std::u16string& str, const std::u16string& locale)". We should do
something better.
```

<a id="sym-1990191"></a>

## base::i18n::BreakIterator::BreakIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 106 · prototype

```
base::i18n::BreakIterator::BreakIterator(const BreakIterator &)
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990192"></a>

## base::i18n::BreakIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 107 · prototype

```
BreakIterator & base::i18n::BreakIterator::operator =(const BreakIterator &)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990193"></a>

## base::i18n::BreakIterator::~BreakIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 109 · prototype

```
base::i18n::BreakIterator::~BreakIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990194"></a>

## base::i18n::BreakIterator::Init

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 113 · prototype

```
bool base::i18n::BreakIterator::Init()
```

Комментарий исходника

```
Init() must be called before any of the iterators are valid.
Returns false if ICU failed to initialize.
```

<a id="sym-1990195"></a>

## base::i18n::BreakIterator::Advance

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 119 · prototype

```
bool base::i18n::BreakIterator::Advance()
```

Комментарий исходника

```
Advance to the next break.  Returns false if we've run past the end of
the string.  (Note that the very last "break" is after the final
character in the string, and when we advance to that position it's the
last time Advance() returns true.)
```

<a id="sym-1990196"></a>

## base::i18n::BreakIterator::SetText

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 124 · prototype

```
bool base::i18n::BreakIterator::SetText(const char16_t * text,const size_t length)
```

Комментарий исходника

```
Updates the text used by the iterator, resetting the iterator as if
if Init() had been called again. Any old state is lost. Returns true
unless there is an error setting the text.
```

<a id="sym-1990197"></a>

## base::i18n::BreakIterator::IsWord

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 130 · prototype

```
bool base::i18n::BreakIterator::IsWord() const
```

Комментарий исходника

```
Under BREAK_WORD mode, returns true if the break we just hit is the
end of a word. (Otherwise, the break iterator just skipped over e.g.
whitespace or punctuation.)  Under BREAK_LINE and BREAK_NEWLINE modes,
this distinction doesn't apply and it always returns false.
```

<a id="sym-1990198"></a>

## base::i18n::BreakIterator::GetWordBreakStatus

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 144 · prototype

```
BreakIterator::WordBreakStatus base::i18n::BreakIterator::GetWordBreakStatus() const
```

Комментарий исходника

```
Under BREAK_WORD mode:
- Returns IS_SKIPPABLE_WORD if non-word characters, such as punctuation or
spaces, are found.
- Returns IS_WORD_BREAK if the break we just hit is the end of a sequence
of word characters.
Under RULE_BASED mode:
- Returns IS_SKIPPABLE_WORD if characters outside the rules' character set
or non-word characters, such as punctuation or spaces, are found.
- Returns IS_WORD_BREAK if the break we just hit is the end of a sequence
of word characters that are in the rules' character set.
Not under BREAK_WORD or RULE_BASED mode:
- Returns IS_LINE_OR_CHAR_BREAK.
```

<a id="sym-1990199"></a>

## base::i18n::BreakIterator::IsEndOfWord

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 149 · prototype

```
bool base::i18n::BreakIterator::IsEndOfWord(size_t position) const
```

Комментарий исходника

```
Under BREAK_WORD mode, returns true if |position| is at the end of word or
at the start of word. It always returns false under modes that are not
BREAK_WORD or RULE_BASED.
```

<a id="sym-1990200"></a>

## base::i18n::BreakIterator::IsStartOfWord

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 150 · prototype

```
bool base::i18n::BreakIterator::IsStartOfWord(size_t position) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990201"></a>

## base::i18n::BreakIterator::IsSentenceBoundary

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 155 · prototype

```
bool base::i18n::BreakIterator::IsSentenceBoundary(size_t position) const
```

Комментарий исходника

```
Under BREAK_SENTENCE mode, returns true if |position| is at a sentence
boundary. It always returns false under modes that are not BREAK_SENTENCE
or RULE_BASED.
```

<a id="sym-1990202"></a>

## base::i18n::BreakIterator::IsGraphemeBoundary

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 159 · prototype

```
bool base::i18n::BreakIterator::IsGraphemeBoundary(size_t position) const
```

Комментарий исходника

```
Under BREAK_CHARACTER mode, returns whether |position| is a Unicode
grapheme boundary.
```

<a id="sym-1990203"></a>

## base::i18n::BreakIterator::GetString

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 164 · prototype

```
std::u16string base::i18n::BreakIterator::GetString() const
```

Комментарий исходника

```
Returns the string between prev() and pos().
Advance() must have been called successfully at least once for pos() to
have advanced to somewhere useful.
```

<a id="sym-1990204"></a>

## base::i18n::BreakIterator::GetStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 166 · prototype

```
StringPiece16 base::i18n::BreakIterator::GetStringPiece() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990205"></a>

## base::i18n::BreakIterator::prev

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 169 · function

```
size_t base::i18n::BreakIterator::prev() const
```

AST · строки 169–169

```
169 Возвращает prev_
```

<a id="sym-1990206"></a>

## base::i18n::BreakIterator::pos

Source/ThirdParty/WebRTC/5414/Include/base/i18n/break_iterator.h, строка 173 · function

```
size_t base::i18n::BreakIterator::pos() const
```

AST · строки 173–173

```
173 Возвращает pos_
```

<a id="sym-1990207"></a>

## base::i18n::ToLower

Source/ThirdParty/WebRTC/5414/Include/base/i18n/case_conversion.h, строка 36 · prototype

```
BASE_I18N_EXPORT std::u16string base::i18n::ToLower(StringPiece16 string)
```

Комментарий исходника

```
Returns the lower case equivalent of string. Uses ICU's current locale.
```

<a id="sym-1990208"></a>

## base::i18n::ToUpper

Source/ThirdParty/WebRTC/5414/Include/base/i18n/case_conversion.h, строка 39 · prototype

```
BASE_I18N_EXPORT std::u16string base::i18n::ToUpper(StringPiece16 string)
```

Комментарий исходника

```
Returns the upper case equivalent of string. Uses ICU's current locale.
```

<a id="sym-1990209"></a>

## base::i18n::FoldCase

Source/ThirdParty/WebRTC/5414/Include/base/i18n/case_conversion.h, строка 44 · prototype

```
BASE_I18N_EXPORT std::u16string base::i18n::FoldCase(StringPiece16 string)
```

Комментарий исходника

```
Convert the given string to a canonical case, independent of the current
locale. For ASCII the canonical form is lower case.
See http://unicode.org/faq/casemap_charprop.html#2
```

<a id="sym-1990210"></a>

## base::i18n::UTF8CharIterator::UTF8CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 26 · prototype

```
base::i18n::UTF8CharIterator::UTF8CharIterator(StringPiece str)
```

Комментарий исходника

```
Requires |str| to live as long as the UTF8CharIterator does.
```

<a id="sym-1990211"></a>

## base::i18n::UTF8CharIterator::UTF8CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 27 · prototype

```
base::i18n::UTF8CharIterator::UTF8CharIterator(const UTF8CharIterator &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990212"></a>

## base::i18n::UTF8CharIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 28 · prototype

```
UTF8CharIterator & base::i18n::UTF8CharIterator::operator =(const UTF8CharIterator &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990213"></a>

## base::i18n::UTF8CharIterator::~UTF8CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 29 · prototype

```
base::i18n::UTF8CharIterator::~UTF8CharIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990214"></a>

## base::i18n::UTF8CharIterator::array_pos

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 33 · function

```
size_t base::i18n::UTF8CharIterator::array_pos() const
```

AST · строки 33–33

```
33 Возвращает array_pos_
```

<a id="sym-1990215"></a>

## base::i18n::UTF8CharIterator::char_pos

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 37 · function

```
size_t base::i18n::UTF8CharIterator::char_pos() const
```

AST · строки 37–37

```
37 Возвращает char_pos_
```

<a id="sym-1990216"></a>

## base::i18n::UTF8CharIterator::get

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 40 · function

```
int32_t base::i18n::UTF8CharIterator::get() const
```

AST · строки 40–40

```
40 Возвращает char_
```

<a id="sym-1990217"></a>

## base::i18n::UTF8CharIterator::end

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 43 · function

```
bool base::i18n::UTF8CharIterator::end() const
```

AST · строки 43–43

```
43 Возвращает array_pos_ == str_.length()
```

<a id="sym-1990218"></a>

## base::i18n::UTF8CharIterator::Advance

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 47 · prototype

```
bool base::i18n::UTF8CharIterator::Advance()
```

Комментарий исходника

```
Advance to the next actual character.  Returns false if we're at the
end of the string.
```

<a id="sym-1990219"></a>

## base::i18n::UTF16CharIterator::UTF16CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 69 · prototype

```
base::i18n::UTF16CharIterator::UTF16CharIterator(StringPiece16 str)
```

Комментарий исходника

```
Requires |str| to live as long as the UTF16CharIterator does.
```

<a id="sym-1990220"></a>

## base::i18n::UTF16CharIterator::UTF16CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 70 · prototype

```
base::i18n::UTF16CharIterator::UTF16CharIterator(UTF16CharIterator && to_move)
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается UTF16CharIterator(UTF16CharIterator&& to_move). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990221"></a>

## base::i18n::UTF16CharIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 71 · prototype

```
UTF16CharIterator & base::i18n::UTF16CharIterator::operator =(UTF16CharIterator && to_move)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990222"></a>

## base::i18n::UTF16CharIterator::UTF16CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 73 · prototype

```
base::i18n::UTF16CharIterator::UTF16CharIterator(const UTF16CharIterator &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990223"></a>

## base::i18n::UTF16CharIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 74 · prototype

```
UTF16CharIterator base::i18n::UTF16CharIterator::operator =(const UTF16CharIterator &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990224"></a>

## base::i18n::UTF16CharIterator::~UTF16CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 76 · prototype

```
base::i18n::UTF16CharIterator::~UTF16CharIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990225"></a>

## base::i18n::UTF16CharIterator::LowerBound

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 81 · prototype

```
UTF16CharIterator base::i18n::UTF16CharIterator::LowerBound(StringPiece16 str,size_t array_index)
```

Комментарий исходника

```
Returns an iterator starting on the unicode character at offset
|array_index| into the string, or the previous array offset if
|array_index| is the second half of a surrogate pair.
```

<a id="sym-1990226"></a>

## base::i18n::UTF16CharIterator::UpperBound

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 86 · prototype

```
UTF16CharIterator base::i18n::UTF16CharIterator::UpperBound(StringPiece16 str,size_t array_index)
```

Комментарий исходника

```
Returns an iterator starting on the unicode character at offset
|array_index| into the string, or the next offset if |array_index| is the
second half of a surrogate pair.
```

<a id="sym-1990227"></a>

## base::i18n::UTF16CharIterator::array_pos

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 90 · function

```
size_t base::i18n::UTF16CharIterator::array_pos() const
```

AST · строки 90–90

```
90 Возвращает array_pos_
```

<a id="sym-1990228"></a>

## base::i18n::UTF16CharIterator::char_offset

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 95 · function

```
int32_t base::i18n::UTF16CharIterator::char_offset() const
```

AST · строки 95–95

```
95 Возвращает char_offset_
```

<a id="sym-1990229"></a>

## base::i18n::UTF16CharIterator::get

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 98 · function

```
int32_t base::i18n::UTF16CharIterator::get() const
```

AST · строки 98–98

```
98 Возвращает char_
```

<a id="sym-1990230"></a>

## base::i18n::UTF16CharIterator::NextCodePoint

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 104 · prototype

```
int32_t base::i18n::UTF16CharIterator::NextCodePoint() const
```

Комментарий исходника

```
Returns the code point (i.e. the full Unicode character, not half of a
surrogate pair) following the current one. Should not be called if end() is
true. If the current code point is the last one in the string, returns
zero.
```

<a id="sym-1990231"></a>

## base::i18n::UTF16CharIterator::PreviousCodePoint

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 109 · prototype

```
int32_t base::i18n::UTF16CharIterator::PreviousCodePoint() const
```

Комментарий исходника

```
Returns the code point (i.e. the full Unicode character, not half of a
surrogate pair) preceding the current one. Should not be called if start()
is true.
```

<a id="sym-1990232"></a>

## base::i18n::UTF16CharIterator::start

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 112 · function

```
bool base::i18n::UTF16CharIterator::start() const
```

Результат определяет оператор == для левого операнда array_pos_ и правого операнда 0.

AST · строки 112–112

```
112 Возвращает array_pos_ == 0
```

<a id="sym-1990233"></a>

## base::i18n::UTF16CharIterator::end

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 115 · function

```
bool base::i18n::UTF16CharIterator::end() const
```

AST · строки 115–115

```
115 Возвращает array_pos_ == str_.length()
```

<a id="sym-1990234"></a>

## base::i18n::UTF16CharIterator::Advance

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 119 · prototype

```
bool base::i18n::UTF16CharIterator::Advance()
```

Комментарий исходника

```
Advances to the next actual character.  Returns false if we're at the
end of the string.
```

<a id="sym-1990235"></a>

## base::i18n::UTF16CharIterator::Rewind

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 123 · prototype

```
bool base::i18n::UTF16CharIterator::Rewind()
```

Комментарий исходника

```
Moves to the previous actual character. Returns false if we're at the start
of the string.
```

<a id="sym-1990236"></a>

## base::i18n::UTF16CharIterator::UTF16CharIterator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 126 · prototype

```
base::i18n::UTF16CharIterator::UTF16CharIterator(base::StringPiece16 str,size_t initial_pos)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается UTF16CharIterator(base::StringPiece16 str, size_t initial_pos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990237"></a>

## base::i18n::UTF16CharIterator::ReadChar

Source/ThirdParty/WebRTC/5414/Include/base/i18n/char_iterator.h, строка 130 · prototype

```
void base::i18n::UTF16CharIterator::ReadChar()
```

Комментарий исходника

```
Fills in the current character we found and advances to the next
character, updating all flags as necessary.
```

<a id="sym-1990238"></a>

## base::GetCanonicalEncodingNameByAliasName

Source/ThirdParty/WebRTC/5414/Include/base/i18n/character_encoding.h, строка 15 · prototype

```
BASE_I18N_EXPORT std::string base::GetCanonicalEncodingNameByAliasName(const std::string & alias_name)
```

Комментарий исходника

```
Return canonical encoding name according to the encoding alias name.
```

<a id="sym-1990239"></a>

## base::DetectEncoding

Source/ThirdParty/WebRTC/5414/Include/base/i18n/encoding_detection.h, строка 16 · prototype

```
BASE_I18N_EXPORT bool base::DetectEncoding(const std::string & text,std::string * encoding)
```

Комментарий исходника

```
Detect encoding of |text| and put the name of encoding in |encoding|.
Returns true on success.
```

<a id="sym-1990240"></a>

## base::i18n::IsFilenameLegal

Source/ThirdParty/WebRTC/5414/Include/base/i18n/file_util_icu.h, строка 20 · prototype

```
BASE_I18N_EXPORT bool base::i18n::IsFilenameLegal(const std::u16string & file_name)
```

Комментарий исходника

```
Returns true if file_name does not have any illegal character. The input
param has the same restriction as that for ReplaceIllegalCharacters.
```

<a id="sym-1990241"></a>

## base::i18n::ReplaceIllegalCharactersInPath

Source/ThirdParty/WebRTC/5414/Include/base/i18n/file_util_icu.h, строка 48 · prototype

```
BASE_I18N_EXPORT void base::i18n::ReplaceIllegalCharactersInPath(FilePath::StringType * file_name,char replace_char)
```

Комментарий исходника

```
Replaces characters in |file_name| that are illegal for file names with
|replace_char|. |file_name| must not be a full or relative path, but just the
file name component (since slashes are considered illegal). Any leading or
trailing whitespace or periods in |file_name| is also replaced with the
|replace_char|, unless |replace_char| itself is a whitespace or period, in
which case they are trimmed.

Example:
"bad:file*name?.txt" will be turned into "bad_file_name_.txt" when
|replace_char| is '_'.

If |replace_char| is a whitespace or period and |file_name| contains no legal
characters, the result will be enclosed by '_'s.
If |replace_char| is a whitespace or period and |file_name| contains no legal
characters except a file extension, the result will have '_' prepended.

Warning: Do not use this function as the sole means of sanitizing a filename.
While the resulting filename itself would be legal, it doesn't necessarily
mean that the file will behave safely. On Windows, certain reserved names
refer to devices rather than files (E.g. LPT1), and some filenames could be
interpreted as shell namespace extensions (E.g. Foo.{<GUID>}).

On Windows, Chrome OS and Mac, the file system encoding is already known and
parsed as UTF-8 and UTF-16 accordingly.
On Linux, the file name will be parsed as UTF8.
TODO(asanka): Move full filename sanitization logic here.
```

<a id="sym-1990242"></a>

## base::i18n::LocaleAwareCompareFilenames

Source/ThirdParty/WebRTC/5414/Include/base/i18n/file_util_icu.h, строка 55 · prototype

```
BASE_I18N_EXPORT bool base::i18n::LocaleAwareCompareFilenames(const FilePath & a,const FilePath & b)
```

Комментарий исходника

```
Compares two filenames using the current locale information. This can be
used to sort directory listings. It behaves like "operator<" for use in
std::sort.
```

<a id="sym-1990243"></a>

## base::i18n::NormalizeFileNameEncoding

Source/ThirdParty/WebRTC/5414/Include/base/i18n/file_util_icu.h, строка 60 · prototype

```
BASE_I18N_EXPORT void base::i18n::NormalizeFileNameEncoding(FilePath * file_name)
```

Комментарий исходника

```
Calculates the canonical file-system representation of |file_name| base name.
Modifies |file_name| in place. No-op if not on ChromeOS.
```

<a id="sym-1990244"></a>

## base::i18n::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 23 · prototype

```
BASE_I18N_EXPORT base::i18n::BASE_DECLARE_FEATURE(kLacrosMergeIcuDataFile)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Enable merging of icudtl.dat in Lacros.
```

<a id="sym-1990245"></a>

## base::i18n::IcuMergeableDataFile::IcuMergeableDataFile

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 37 · prototype

```
base::i18n::IcuMergeableDataFile::IcuMergeableDataFile()
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается IcuMergeableDataFile(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990246"></a>

## base::i18n::IcuMergeableDataFile::~IcuMergeableDataFile

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 38 · prototype

```
base::i18n::IcuMergeableDataFile::~IcuMergeableDataFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990247"></a>

## base::i18n::IcuMergeableDataFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 41 · prototype

```
bool base::i18n::IcuMergeableDataFile::Initialize(File lacros_file,MemoryMappedFile::Region region)
```

Комментарий исходника

```
The following APIs are designed to be consistent with MemoryMappedFile.
```

<a id="sym-1990248"></a>

## base::i18n::IcuMergeableDataFile::data

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 42 · prototype

```
const uint8_t * base::i18n::IcuMergeableDataFile::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990249"></a>

## base::i18n::IcuMergeableDataFile::MergeWithAshVersion

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 48 · prototype

```
bool base::i18n::IcuMergeableDataFile::MergeWithAshVersion(const FilePath & icudtl_ash_path)
```

Комментарий исходника

```
Attempt merging with Ash's icudtl.dat.
Return `true` if successful or in case of non-critical failure.
Return `false` in case of critical failure (mmap will need to be called
again).
```

<a id="sym-1990250"></a>

## base::i18n::IcuMergeableDataFile::used_cached_hashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 51 · function

```
bool base::i18n::IcuMergeableDataFile::used_cached_hashes() const
```

AST · строки 51–51

```
51 Возвращает used_cached_hashes_
```

<a id="sym-1990251"></a>

## base::i18n::IcuMergeableDataFile::Hashes::Hashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 58 · prototype

```
base::i18n::IcuMergeableDataFile::Hashes::Hashes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990252"></a>

## base::i18n::IcuMergeableDataFile::Hashes::Hashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 59 · prototype

```
base::i18n::IcuMergeableDataFile::Hashes::Hashes(HashToOffsetMap ash,std::vector<HashType> lacros)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990253"></a>

## base::i18n::IcuMergeableDataFile::Hashes::Hashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 60 · prototype

```
base::i18n::IcuMergeableDataFile::Hashes::Hashes(Hashes && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990254"></a>

## base::i18n::IcuMergeableDataFile::Hashes::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 61 · prototype

```
Hashes & base::i18n::IcuMergeableDataFile::Hashes::operator =(Hashes && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990255"></a>

## base::i18n::IcuMergeableDataFile::Hashes::~Hashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 62 · prototype

```
base::i18n::IcuMergeableDataFile::Hashes::~Hashes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990256"></a>

## base::i18n::IcuMergeableDataFile::MmapLacrosFile

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 74 · prototype

```
bool base::i18n::IcuMergeableDataFile::MmapLacrosFile(bool remap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990257"></a>

## base::i18n::IcuMergeableDataFile::FindOverlap

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 76 · prototype

```
Slice base::i18n::IcuMergeableDataFile::FindOverlap(const AshMemoryMappedFile & ash_file,const Hashes & hashes,size_t lacros_offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990258"></a>

## base::i18n::IcuMergeableDataFile::MergeArea

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 80 · prototype

```
bool base::i18n::IcuMergeableDataFile::MergeArea(const AshMemoryMappedFile & ash_file,const Slice & ash_overlap,size_t lacros_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990259"></a>

## base::i18n::IcuMergeableDataFile::CountEqualPages

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 88 · prototype

```
size_t base::i18n::IcuMergeableDataFile::CountEqualPages(const AshMemoryMappedFile & ash_file,const uint8_t * ash_page,const uint8_t * lacros_page) const
```

Комментарий исходника

```
Count the number of equal pages (if any), starting at the given Ash and
Lacros offsets. `ash_page` and `lacros_page` are pages with the same
hash, so they likely represent the beginning of an overlapping area
in their respective `icudtl.dat` file.
```

<a id="sym-1990260"></a>

## base::i18n::IcuMergeableDataFile::CalculateHashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 92 · prototype

```
Hashes base::i18n::IcuMergeableDataFile::CalculateHashes(const AshMemoryMappedFile & ash_file,const FilePath & ash_file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990261"></a>

## base::i18n::IcuMergeableDataFile::MaybeLoadCachedHashes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 99 · prototype

```
bool base::i18n::IcuMergeableDataFile::MaybeLoadCachedHashes(const AshMemoryMappedFile & ash_file,const FilePath & ash_file_path,Hashes & hashes)
```

Комментарий исходника

```
Try loading pre-computed hashes from `icudtl.dat.hash` files.
Return `true` if successful, `false` otherwise.
`hashes` will contain the pre-computed hashes if successful,
will be left untouched otherwise.
```

<a id="sym-1990262"></a>

## base::i18n::IcuMergeableDataFile::GetLacrosFilePath

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_mergeable_data_file.h, строка 105 · prototype

```
FilePath base::i18n::IcuMergeableDataFile::GetLacrosFilePath()
```

Комментарий исходника

```
Get Lacros's `icudtl.dat` path from its file descriptor.
Necessary because `File` objects don't keep track of the file path.
```

<a id="sym-1990263"></a>

## base::OnStringConversionError::OnStringConversionError

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_string_conversions.h, строка 34 · prototype

```
base::OnStringConversionError::OnStringConversionError()
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990264"></a>

## base::UTF16ToCodepage

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_string_conversions.h, строка 40 · prototype

```
BASE_I18N_EXPORT bool base::UTF16ToCodepage(base::StringPiece16 utf16,const char * codepage_name,OnStringConversionError::Type on_error,std::string * encoded)
```

Комментарий исходника

```
Converts between UTF-16 strings and the encoding specified.  If the
encoding doesn't exist or the encoding fails (when on_error is FAIL),
returns false.
```

<a id="sym-1990265"></a>

## base::CodepageToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_string_conversions.h, строка 44 · prototype

```
BASE_I18N_EXPORT bool base::CodepageToUTF16(base::StringPiece encoded,const char * codepage_name,OnStringConversionError::Type on_error,std::u16string * utf16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990266"></a>

## base::ConvertToUtf8AndNormalize

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_string_conversions.h, строка 51 · prototype

```
BASE_I18N_EXPORT bool base::ConvertToUtf8AndNormalize(base::StringPiece text,const std::string & charset,std::string * result)
```

Комментарий исходника

```
Converts from any codepage to UTF-8 and ensures the resulting UTF-8 is
normalized.
```

<a id="sym-1990267"></a>

## base::i18n::InitializeICU

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_util.h, строка 27 · prototype

```
BASE_I18N_EXPORT bool base::i18n::InitializeICU()
```

Комментарий исходника

```
Call this function to load ICU's data tables for the current process.  This
function should be called before ICU is used.
```

<a id="sym-1990268"></a>

## base::i18n::GetIcuDataFileHandle

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_util.h, строка 44 · prototype

```
BASE_I18N_EXPORT PlatformFile base::i18n::GetIcuDataFileHandle(MemoryMappedFile::Region * out_region)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990269"></a>

## base::i18n::InitializeICUWithFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_util.h, строка 48 · prototype

```
BASE_I18N_EXPORT bool base::i18n::InitializeICUWithFileDescriptor(PlatformFile data_fd,const MemoryMappedFile::Region & data_region)
```

Комментарий исходника

```
Loads ICU data file from file descriptor passed by browser process to
initialize ICU in render processes.
```

<a id="sym-1990270"></a>

## base::i18n::ResetGlobalsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_util.h, строка 52 · prototype

```
BASE_I18N_EXPORT void base::i18n::ResetGlobalsForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990271"></a>

## base::i18n::SetIcuTimeZoneDataDirForTesting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_util.h, строка 56 · prototype

```
BASE_I18N_EXPORT void base::i18n::SetIcuTimeZoneDataDirForTesting(const char * dir)
```

Комментарий исходника

```
Overrides the directory used by ICU for external time zone data.
```

<a id="sym-1990272"></a>

## base::i18n::AllowMultipleInitializeCallsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/icu_util.h, строка 61 · prototype

```
BASE_I18N_EXPORT void base::i18n::AllowMultipleInitializeCallsForTesting()
```

Комментарий исходника

```
In a test binary, initialize functions might be called twice.
```

<a id="sym-1990273"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 33 · prototype

```
base::i18n::internal::MessageArg::MessageArg(const char * s)
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается MessageArg(const char* s). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990274"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 34 · prototype

```
base::i18n::internal::MessageArg::MessageArg(StringPiece s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990275"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 35 · prototype

```
base::i18n::internal::MessageArg::MessageArg(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990276"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 36 · prototype

```
base::i18n::internal::MessageArg::MessageArg(const std::u16string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990277"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 37 · prototype

```
base::i18n::internal::MessageArg::MessageArg(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990278"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 38 · prototype

```
base::i18n::internal::MessageArg::MessageArg(int64_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990279"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 39 · prototype

```
base::i18n::internal::MessageArg::MessageArg(double d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990280"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 40 · prototype

```
base::i18n::internal::MessageArg::MessageArg(const Time & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990281"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 42 · prototype

```
base::i18n::internal::MessageArg::MessageArg(const MessageArg &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990282"></a>

## base::i18n::internal::MessageArg::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 43 · prototype

```
MessageArg & base::i18n::internal::MessageArg::operator =(const MessageArg &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990283"></a>

## base::i18n::internal::MessageArg::~MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 45 · prototype

```
base::i18n::internal::MessageArg::~MessageArg()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990284"></a>

## base::i18n::internal::MessageArg::MessageArg

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 49 · prototype

```
base::i18n::internal::MessageArg::MessageArg()
```

Вхождение вызова · строки 49–49

```
49 В теле другой функции вызывается MessageArg(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990285"></a>

## base::i18n::internal::MessageArg::has_value

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 51 · prototype

```
bool base::i18n::internal::MessageArg::has_value(int * count) const
```

Комментарий исходника

```
Tests if this argument has a value, and if so increments *count.
```

<a id="sym-1990286"></a>

## base::i18n::MessageFormatter::MessageFormatter

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 94 · prototype

```
base::i18n::MessageFormatter::MessageFormatter()
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990287"></a>

## base::i18n::MessageFormatter::MessageFormatter

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 95 · prototype

```
base::i18n::MessageFormatter::MessageFormatter(const MessageFormatter &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990288"></a>

## base::i18n::MessageFormatter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 96 · prototype

```
MessageFormatter & base::i18n::MessageFormatter::operator =(const MessageFormatter &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990289"></a>

## base::i18n::MessageFormatter::FormatWithNamedArgs

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 98 · prototype

```
std::u16string base::i18n::MessageFormatter::FormatWithNamedArgs(StringPiece16 msg,StringPiece name0=StringPiece (),const internal::MessageArg & arg0=internal::MessageArg (),StringPiece name1=StringPiece (),const internal::MessageArg & arg1=internal::MessageArg (),StringPiece name2=StringPiece (),const internal::MessageArg & arg2=internal::MessageArg (),StringPiece name3=StringPiece (),const internal::MessageArg & arg3=internal::MessageArg (),StringPiece name4=StringPiece (),const internal::MessageArg & arg4=internal::MessageArg (),StringPiece name5=StringPiece (),const internal::MessageArg & arg5=internal::MessageArg (),StringPiece name6=StringPiece (),const internal::MessageArg & arg6=internal::MessageArg ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1990290"></a>

## base::i18n::MessageFormatter::FormatWithNumberedArgs

Source/ThirdParty/WebRTC/5414/Include/base/i18n/message_formatter.h, строка 115 · prototype

```
std::u16string base::i18n::MessageFormatter::FormatWithNumberedArgs(StringPiece16 msg,const internal::MessageArg & arg0=internal::MessageArg (),const internal::MessageArg & arg1=internal::MessageArg (),const internal::MessageArg & arg2=internal::MessageArg (),const internal::MessageArg & arg3=internal::MessageArg (),const internal::MessageArg & arg4=internal::MessageArg (),const internal::MessageArg & arg5=internal::MessageArg (),const internal::MessageArg & arg6=internal::MessageArg ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1990291"></a>

## base::FormatNumber

Source/ThirdParty/WebRTC/5414/Include/base/i18n/number_formatting.h, строка 18 · prototype

```
BASE_I18N_EXPORT std::u16string base::FormatNumber(int64_t number)
```

Комментарий исходника

```
Return a number formatted with separators in the user's locale.
Ex: FormatNumber(1234567) => "1,234,567" in English, "1.234.567" in German
```

<a id="sym-1990292"></a>

## base::FormatDouble

Source/ThirdParty/WebRTC/5414/Include/base/i18n/number_formatting.h, строка 23 · prototype

```
BASE_I18N_EXPORT std::u16string base::FormatDouble(double number,int fractional_digits)
```

Комментарий исходника

```
Return a number formatted with separators in the user's locale.
Ex: FormatDouble(1234567.8, 1)
=> "1,234,567.8" in English, "1.234.567,8" in German
```

<a id="sym-1990293"></a>

## base::FormatPercent

Source/ThirdParty/WebRTC/5414/Include/base/i18n/number_formatting.h, строка 28 · prototype

```
BASE_I18N_EXPORT std::u16string base::FormatPercent(int number)
```

Комментарий исходника

```
Return a percentage formatted with space and symbol in the user's locale.
Ex: FormatPercent(12) => "12%" in English, "12 %" in Romanian
```

<a id="sym-1990294"></a>

## base::ResetFormattersForTesting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/number_formatting.h, строка 32 · prototype

```
BASE_I18N_EXPORT void base::ResetFormattersForTesting()
```

Комментарий исходника

```
Causes cached formatters to be discarded and recreated. Only useful for
testing.
```

<a id="sym-1990295"></a>

## base::i18n::GetConfiguredLocale

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 38 · prototype

```
BASE_I18N_EXPORT std::string base::i18n::GetConfiguredLocale()
```

Комментарий исходника

```
Get the locale that the currently running process has been configured to use.
The return value is of the form language[-country] (e.g., en-US) where the
language is the 2 or 3 letter code from ISO-639.
```

<a id="sym-1990296"></a>

## base::i18n::GetCanonicalLocale

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 41 · prototype

```
BASE_I18N_EXPORT std::string base::i18n::GetCanonicalLocale(const std::string & locale)
```

Комментарий исходника

```
Canonicalize a string (eg. a POSIX locale string) to a Chrome locale name.
```

<a id="sym-1990297"></a>

## base::i18n::SetICUDefaultLocale

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 50 · prototype

```
BASE_I18N_EXPORT void base::i18n::SetICUDefaultLocale(const std::string & locale_string)
```

Комментарий исходника

```
Sets the default locale of ICU.
Once the application locale of Chrome in GetApplicationLocale is determined,
the default locale of ICU need to be changed to match the application locale
so that ICU functions work correctly in a locale-dependent manner.
This is handy in that we don't have to call GetApplicationLocale()
everytime we call locale-dependent ICU APIs as long as we make sure
that this is called before any locale-dependent API is called.
```

<a id="sym-1990298"></a>

## base::i18n::IsRTL

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 53 · prototype

```
BASE_I18N_EXPORT bool base::i18n::IsRTL()
```

Комментарий исходника

```
Returns true if the application text direction is right-to-left.
```

<a id="sym-1990299"></a>

## base::i18n::SetRTLForTesting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 56 · prototype

```
BASE_I18N_EXPORT void base::i18n::SetRTLForTesting(bool rtl)
```

Комментарий исходника

```
A test utility function to set the application default text direction.
```

<a id="sym-1990300"></a>

## base::i18n::ICUIsRTL

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 62 · prototype

```
BASE_I18N_EXPORT bool base::i18n::ICUIsRTL()
```

Комментарий исходника

```
Returns whether the text direction for the default ICU locale is RTL.  This
assumes that SetICUDefaultLocale has been called to set the default locale to
the UI locale of Chrome.
NOTE: Generally, you should call IsRTL() instead of this.
```

<a id="sym-1990301"></a>

## base::i18n::GetForcedTextDirection

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 66 · prototype

```
BASE_I18N_EXPORT TextDirection base::i18n::GetForcedTextDirection()
```

Комментарий исходника

```
Gets the explicitly forced text direction for debugging. If no forcing is
applied, returns UNKNOWN_DIRECTION.
```

<a id="sym-1990302"></a>

## base::i18n::GetTextDirectionForLocaleInStartUp

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 72 · prototype

```
BASE_I18N_EXPORT TextDirection base::i18n::GetTextDirectionForLocaleInStartUp(const char * locale_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990303"></a>

## base::i18n::GetTextDirectionForLocale

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 75 · prototype

```
BASE_I18N_EXPORT TextDirection base::i18n::GetTextDirectionForLocale(const char * locale_name)
```

Комментарий исходника

```
Returns the text direction for |locale_name|.
```

<a id="sym-1990304"></a>

## base::i18n::GetFirstStrongCharacterDirection

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 85 · prototype

```
BASE_I18N_EXPORT TextDirection base::i18n::GetFirstStrongCharacterDirection(const std::u16string & text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990305"></a>

## base::i18n::GetLastStrongCharacterDirection

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 87 · prototype

```
BASE_I18N_EXPORT TextDirection base::i18n::GetLastStrongCharacterDirection(const std::u16string & text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990306"></a>

## base::i18n::GetStringDirection

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 95 · prototype

```
BASE_I18N_EXPORT TextDirection base::i18n::GetStringDirection(const std::u16string & text)
```

Комментарий исходника

```
Given the string in |text|, returns LEFT_TO_RIGHT or RIGHT_TO_LEFT if all the
strong directionality characters in the string are of the same
directionality. It returns UNKNOWN_DIRECTION if the string contains a mix of
LTR and RTL strong directionality characters. Defaults to LEFT_TO_RIGHT if
the string does not contain directionality characters. Please refer to
http://unicode.org/reports/tr9/ for more information.
```

<a id="sym-1990307"></a>

## base::i18n::AdjustStringForLocaleDirection

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 119 · prototype

```
BASE_I18N_EXPORT bool base::i18n::AdjustStringForLocaleDirection(std::u16string * text)
```

Комментарий исходника

```
Given the string in |text|, this function modifies the string in place with
the appropriate Unicode formatting marks that mark the string direction
(either left-to-right or right-to-left). The function checks both the current
locale and the contents of the string in order to determine the direction of
the returned string. The function returns true if the string in |text| was
properly adjusted.

Certain LTR strings are not rendered correctly when the context is RTL. For
example, the string "Foo!" will appear as "!Foo" if it is rendered as is in
an RTL context. Calling this function will make sure the returned localized
string is always treated as a right-to-left string. This is done by
inserting certain Unicode formatting marks into the returned string.

** Notes about the Windows version of this function:
TODO(idana) bug 6806: this function adjusts the string in question only
if the current locale is right-to-left. The function does not take care of
the opposite case (an RTL string displayed in an LTR context) since
adjusting the string involves inserting Unicode formatting characters that
Windows does not handle well unless right-to-left language support is
installed. Since the English version of Windows doesn't have right-to-left
language support installed by default, inserting the direction Unicode mark
results in Windows displaying squares.
```

<a id="sym-1990308"></a>

## base::i18n::UnadjustStringForLocaleDirection

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 122 · prototype

```
BASE_I18N_EXPORT bool base::i18n::UnadjustStringForLocaleDirection(std::u16string * text)
```

Комментарий исходника

```
Undoes the actions of the above function (AdjustStringForLocaleDirection).
```

<a id="sym-1990309"></a>

## base::i18n::EnsureTerminatedDirectionalFormatting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 127 · prototype

```
BASE_I18N_EXPORT void base::i18n::EnsureTerminatedDirectionalFormatting(std::u16string * text)
```

Комментарий исходника

```
Ensures |text| contains no unterminated directional formatting characters, by
appending the appropriate pop-directional-formatting characters to the end of
|text|.
```

<a id="sym-1990310"></a>

## base::i18n::SanitizeUserSuppliedString

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 132 · prototype

```
BASE_I18N_EXPORT void base::i18n::SanitizeUserSuppliedString(std::u16string * text)
```

Комментарий исходника

```
Sanitizes the |text| by terminating any directional override/embedding
characters and then adjusting the string for locale direction.
```

<a id="sym-1990311"></a>

## base::i18n::StringContainsStrongRTLChars

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 137 · prototype

```
BASE_I18N_EXPORT bool base::i18n::StringContainsStrongRTLChars(const std::u16string & text)
```

Комментарий исходника

```
Returns true if the string contains at least one character with strong right
to left directionality; that is, a character with either R or AL Unicode
BiDi character type.
```

<a id="sym-1990312"></a>

## base::i18n::WrapStringWithLTRFormatting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 142 · prototype

```
BASE_I18N_EXPORT void base::i18n::WrapStringWithLTRFormatting(std::u16string * text)
```

Комментарий исходника

```
Wraps a string with an LRE-PDF pair which essentialy marks the string as a
Left-To-Right string. Doing this is useful in order to make sure LTR
strings are rendered properly in an RTL context.
```

<a id="sym-1990313"></a>

## base::i18n::WrapStringWithRTLFormatting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 147 · prototype

```
BASE_I18N_EXPORT void base::i18n::WrapStringWithRTLFormatting(std::u16string * text)
```

Комментарий исходника

```
Wraps a string with an RLE-PDF pair which essentialy marks the string as a
Right-To-Left string. Doing this is useful in order to make sure RTL
strings are rendered properly in an LTR context.
```

<a id="sym-1990314"></a>

## base::i18n::WrapPathWithLTRFormatting

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 151 · prototype

```
BASE_I18N_EXPORT void base::i18n::WrapPathWithLTRFormatting(const FilePath & path,std::u16string * rtl_safe_path)
```

Комментарий исходника

```
Wraps file path to get it to display correctly in RTL UI. All filepaths
should be passed through this function before display in UI for RTL locales.
```

<a id="sym-1990315"></a>

## base::i18n::GetDisplayStringInLTRDirectionality

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 157 · prototype

```
BASE_I18N_EXPORT std::u16string base::i18n::GetDisplayStringInLTRDirectionality(const std::u16string & text)
```

Комментарий исходника

```
Return the string in |text| wrapped with LRE (Left-To-Right Embedding) and
PDF (Pop Directional Formatting) marks, if needed for UI display purposes.
```

<a id="sym-1990316"></a>

## base::i18n::StripWrappingBidiControlCharacters

Source/ThirdParty/WebRTC/5414/Include/base/i18n/rtl.h, строка 165 · prototype

```
BASE_I18N_EXPORT std::u16string base::i18n::StripWrappingBidiControlCharacters(const std::u16string & text)
```

Комментарий исходника

```
Strip the beginning (U+202A..U+202B, U+202D..U+202E) and/or ending (U+202C)
explicit bidi control characters from |text|, if there are any. Otherwise,
return the text itself. Explicit bidi control characters display and have
semantic effect. They can be deleted so they might not always appear in a
pair.
```

<a id="sym-1990317"></a>

## base::StreamingUtf8Validator::StreamingUtf8Validator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/streaming_utf8_validator.h, строка 35 · function

```
base::StreamingUtf8Validator::StreamingUtf8Validator()
```

AST · строки 35–35

```
35 Инициализирует — : state_(0u)
35 Пустое тело функции.
```

<a id="sym-1990318"></a>

## base::StreamingUtf8Validator::StreamingUtf8Validator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/streaming_utf8_validator.h, строка 39 · prototype

```
base::StreamingUtf8Validator::StreamingUtf8Validator(const StreamingUtf8Validator &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990319"></a>

## base::StreamingUtf8Validator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/i18n/streaming_utf8_validator.h, строка 40 · prototype

```
StreamingUtf8Validator & base::StreamingUtf8Validator::operator =(const StreamingUtf8Validator &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990320"></a>

## base::StreamingUtf8Validator::AddBytes

Source/ThirdParty/WebRTC/5414/Include/base/i18n/streaming_utf8_validator.h, строка 49 · prototype

```
State base::StreamingUtf8Validator::AddBytes(const char * data,size_t size)
```

Комментарий исходника

```
Validate |size| bytes starting at |data|. If the concatenation of all calls
to AddBytes() since this object was constructed or reset is a valid UTF-8
string, returns VALID_ENDPOINT. If it could be the prefix of a valid UTF-8
string, returns VALID_MIDPOINT. If an invalid byte or UTF-8 sequence was
present, returns INVALID.
```

<a id="sym-1990321"></a>

## base::StreamingUtf8Validator::Reset

Source/ThirdParty/WebRTC/5414/Include/base/i18n/streaming_utf8_validator.h, строка 52 · prototype

```
void base::StreamingUtf8Validator::Reset()
```

Комментарий исходника

```
Return the object to a freshly-constructed state so that it can be re-used.
```

<a id="sym-1990322"></a>

## base::StreamingUtf8Validator::Validate

Source/ThirdParty/WebRTC/5414/Include/base/i18n/streaming_utf8_validator.h, строка 56 · prototype

```
bool base::StreamingUtf8Validator::Validate(const std::string & string)
```

Комментарий исходника

```
Validate a complete string using the same criteria. Returns true if the
string only contains complete, valid UTF-8 codepoints.
```

<a id="sym-1990323"></a>

## base::i18n::CompareString16WithCollator

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_compare.h, строка 17 · prototype

```
BASE_I18N_EXPORT UCollationResult base::i18n::CompareString16WithCollator(const icu::Collator & collator,const StringPiece16 lhs,const StringPiece16 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990324"></a>

## base::i18n::StringSearchIgnoringCaseAndAccents

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 28 · prototype

```
BASE_I18N_EXPORT bool base::i18n::StringSearchIgnoringCaseAndAccents(const std::u16string & find_this,const std::u16string & in_this,size_t * match_index,size_t * match_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990325"></a>

## base::i18n::StringSearch

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 44 · prototype

```
BASE_I18N_EXPORT bool base::i18n::StringSearch(const std::u16string & find_this,const std::u16string & in_this,size_t * match_index,size_t * match_length,bool case_sensitive,bool forward_search)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990326"></a>

## base::i18n::FixedPatternStringSearch::FixedPatternStringSearch

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 56 · prototype

```
base::i18n::FixedPatternStringSearch::FixedPatternStringSearch(const std::u16string & find_this,bool case_sensitive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990327"></a>

## base::i18n::FixedPatternStringSearch::~FixedPatternStringSearch

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 58 · prototype

```
base::i18n::FixedPatternStringSearch::~FixedPatternStringSearch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990328"></a>

## base::i18n::FixedPatternStringSearch::Search

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 63 · prototype

```
bool base::i18n::FixedPatternStringSearch::Search(const std::u16string & in_this,size_t * match_index,size_t * match_length,bool forward_search)
```

Комментарий исходника

```
Returns true if |in_this| contains |find_this|. If |match_index| or
|match_length| are non-NULL, they are assigned the start position and total
length of the match.
```

<a id="sym-1990329"></a>

## base::i18n::FixedPatternStringSearchIgnoringCaseAndAccents::FixedPatternStringSearchIgnoringCaseAndAccents

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 78 · prototype

```
base::i18n::FixedPatternStringSearchIgnoringCaseAndAccents::FixedPatternStringSearchIgnoringCaseAndAccents(const std::u16string & find_this)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990330"></a>

## base::i18n::FixedPatternStringSearchIgnoringCaseAndAccents::Search

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 84 · prototype

```
bool base::i18n::FixedPatternStringSearchIgnoringCaseAndAccents::Search(const std::u16string & in_this,size_t * match_index,size_t * match_length)
```

Комментарий исходника

```
Returns true if |in_this| contains |find_this|. If |match_index| or
|match_length| are non-NULL, they are assigned the start position and total
length of the match.
```

<a id="sym-1990331"></a>

## base::i18n::RepeatingStringSearch::RepeatingStringSearch

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 96 · prototype

```
base::i18n::RepeatingStringSearch::RepeatingStringSearch(const std::u16string & find_this,const std::u16string & in_this,bool case_sensitive)
```

Вхождение вызова · строки 96–98

```
96 В теле другой функции вызывается RepeatingStringSearch(const std::u16string& find_this, const std::u16string& in_this, bool case_sensitive). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990332"></a>

## base::i18n::RepeatingStringSearch::~RepeatingStringSearch

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 99 · prototype

```
base::i18n::RepeatingStringSearch::~RepeatingStringSearch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990333"></a>

## base::i18n::RepeatingStringSearch::NextMatchResult

Source/ThirdParty/WebRTC/5414/Include/base/i18n/string_search.h, строка 103 · prototype

```
bool base::i18n::RepeatingStringSearch::NextMatchResult(int & match_index,int & match_length)
```

Комментарий исходника

```
Returns true if the next match exists. `match_index` and `match_length` are
assigned the start position and total length of the match.
```

<a id="sym-1990334"></a>

## base::TimeFormatTimeOfDay

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 57 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatTimeOfDay(const Time & time)
```

Комментарий исходника

```
Returns the time of day, e.g., "3:07 PM".
```

<a id="sym-1990335"></a>

## base::TimeFormatTimeOfDayWithMilliseconds

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 61 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatTimeOfDayWithMilliseconds(const Time & time)
```

Комментарий исходника

```
Returns the time of day in 24-hour clock format with millisecond accuracy,
e.g., "15:07:30.568"
```

<a id="sym-1990336"></a>

## base::TimeFormatTimeOfDayWithHourClockType

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 68 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatTimeOfDayWithHourClockType(const Time & time,HourClockType type,AmPmClockType ampm)
```

Комментарий исходника

```
Returns the time of day in the specified hour clock type. e.g.
"3:07 PM" (type == k12HourClock, ampm == kKeepAmPm).
"3:07"    (type == k12HourClock, ampm == kDropAmPm).
"15:07"   (type == k24HourClock).
```

<a id="sym-1990337"></a>

## base::TimeFormatShortDate

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 74 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatShortDate(const Time & time)
```

Комментарий исходника

```
Returns a shortened date, e.g. "Nov 7, 2007"
```

<a id="sym-1990338"></a>

## base::TimeFormatShortDateNumeric

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 77 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatShortDateNumeric(const Time & time)
```

Комментарий исходника

```
Returns a numeric date such as 12/13/52.
```

<a id="sym-1990339"></a>

## base::TimeFormatShortDateAndTime

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 80 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatShortDateAndTime(const Time & time)
```

Комментарий исходника

```
Returns a numeric date and time such as "12/13/52 2:44:30 PM".
```

<a id="sym-1990340"></a>

## base::TimeFormatMonthAndYearForTimeZone

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 84 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatMonthAndYearForTimeZone(const Time & time,const icu::TimeZone * time_zone)
```

Комментарий исходника

```
Returns a month and year, e.g. "November 2007" for the specified time zone.
```

<a id="sym-1990341"></a>

## base::TimeFormatMonthAndYear

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 90 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatMonthAndYear(const Time & time)
```

Комментарий исходника

```
Returns a month and year, e.g. "November 2007"
```

<a id="sym-1990342"></a>

## base::TimeFormatShortDateAndTimeWithTimeZone

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 94 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatShortDateAndTimeWithTimeZone(const Time & time)
```

Комментарий исходника

```
Returns a numeric date and time with time zone such as
"12/13/52 2:44:30 PM PST".
```

<a id="sym-1990343"></a>

## base::TimeFormatFriendlyDateAndTime

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 99 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatFriendlyDateAndTime(const Time & time)
```

Комментарий исходника

```
Formats a time in a friendly sentence format, e.g.
"Monday, March 6, 2008 2:44:30 PM".
```

<a id="sym-1990344"></a>

## base::TimeFormatFriendlyDate

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 103 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatFriendlyDate(const Time & time)
```

Комментарий исходника

```
Formats a time in a friendly sentence format, e.g.
"Monday, March 6, 2008".
```

<a id="sym-1990345"></a>

## base::TimeFormatWithPattern

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 109 · prototype

```
BASE_I18N_EXPORT std::u16string base::TimeFormatWithPattern(const Time & time,const char * pattern)
```

Комментарий исходника

```
Formats a time using a skeleton to produce a format for different locales
when an unusual time format is needed, e.g. "Feb. 2, 18:00".

See http://userguide.icu-project.org/formatparse/datetime for details.
```

<a id="sym-1990346"></a>

## base::TimeDurationFormat

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 115 · prototype

```
BASE_I18N_EXPORT bool base::TimeDurationFormat(const TimeDelta time,const DurationFormatWidth width,std::u16string * out)
```

Комментарий исходника

```
Formats a time duration of hours and minutes into various formats, e.g.,
"3:07" or "3 hours, 7 minutes", and returns true on success. See
DurationFormatWidth for details.
```

<a id="sym-1990347"></a>

## base::TimeDurationFormatWithSeconds

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 123 · prototype

```
BASE_I18N_EXPORT bool base::TimeDurationFormatWithSeconds(const TimeDelta time,const DurationFormatWidth width,std::u16string * out)
```

Комментарий исходника

```
Formats a time duration of hours, minutes and seconds into various formats,
e.g., "3:07:30" or "3 hours, 7 minutes, 30 seconds", and returns true on
success. See DurationFormatWidth for details.
```

<a id="sym-1990348"></a>

## base::DateIntervalFormat

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 130 · prototype

```
BASE_I18N_EXPORT std::u16string base::DateIntervalFormat(const Time & begin_time,const Time & end_time,DateFormat format)
```

Комментарий исходника

```
Formats a date interval into various formats, e.g. "2 December - 4 December"
or "March 2016 - December 2016". See DateFormat for details.
```

<a id="sym-1990349"></a>

## base::GetHourClockType

Source/ThirdParty/WebRTC/5414/Include/base/i18n/time_formatting.h, строка 137 · prototype

```
BASE_I18N_EXPORT HourClockType base::GetHourClockType()
```

Комментарий исходника

```
Gets the hour clock type of the current locale. e.g.
k12HourClock (en-US).
k24HourClock (en-GB).
```

<a id="sym-1990350"></a>

## base::CountryCodeForCurrentTimezone

Source/ThirdParty/WebRTC/5414/Include/base/i18n/timezone.h, строка 20 · prototype

```
BASE_I18N_EXPORT std::string base::CountryCodeForCurrentTimezone()
```

Комментарий исходника

```
Checks the system timezone and turns it into a two-character ISO 3166 country
code. This may fail (for example, it used to always fail on Android), in
which case it will return an empty string. It'll also return an empty string
when the timezone is Etc/UTC or Etc/UCT, but will return 'GB" for Etc/GMT
because people in the UK tends to select Etc/GMT by mistake instead of
Europe/London (British Time).
```

<a id="sym-1990351"></a>

## base::i18n::UnicodeStringToString16

Source/ThirdParty/WebRTC/5414/Include/base/i18n/unicodestring.h, строка 20 · function

```
std::u16string base::i18n::UnicodeStringToString16(const icu::UnicodeString & unistr)
```

AST · строки 20–29

```
22 Ветка препроцессора — #if U_ICU_VERSION_MAJOR_NUM >= 59
23   Возвращает std::u16string(icu::toUCharPtr(unistr.getBuffer()), static_cast<size_t>(unistr.length()))
25   Ветка препроцессора — #else
26     Возвращает std::u16string(unistr.getBuffer(), static_cast<size_t>(unistr.length()))
```

<a id="sym-1990352"></a>

## base::ImmediateCrash

Source/ThirdParty/WebRTC/5414/Include/base/immediate_crash.h, строка 143 · function

```
IMMEDIATE_CRASH_ALWAYS_INLINE void base::ImmediateCrash()
```

AST · строки 143–148

```
144 Вызывает TRAP_SEQUENCE_()
145 Ветка препроцессора — #if defined(__clang__) || defined(COMPILER_GCC)
146   Вызывает __builtin_unreachable()
```

<a id="sym-1990353"></a>

## base::internal::StackMarker::StackMarker

Source/ThirdParty/WebRTC/5414/Include/base/json/json_common.h, строка 23 · function

```
base::internal::StackMarker::StackMarker(size_t max_depth,size_t * depth)
```

AST · строки 23–27

```
24 Инициализирует — : max_depth_(max_depth), depth_(depth)
25 Операция — ++(*depth_)
26 Вызывает DCHECK_LE(*depth_, max_depth_)
```

<a id="sym-1990354"></a>

## base::internal::StackMarker::StackMarker

Source/ThirdParty/WebRTC/5414/Include/base/json/json_common.h, строка 29 · prototype

```
base::internal::StackMarker::StackMarker(const StackMarker &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990355"></a>

## base::internal::StackMarker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_common.h, строка 30 · prototype

```
StackMarker & base::internal::StackMarker::operator =(const StackMarker &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990356"></a>

## base::internal::StackMarker::~StackMarker

Source/ThirdParty/WebRTC/5414/Include/base/json/json_common.h, строка 32 · function

```
base::internal::StackMarker::~StackMarker()
```

AST · строки 32–32

```
32 Операция — --(*depth_)
```

<a id="sym-1990357"></a>

## base::internal::StackMarker::IsTooDeep

Source/ThirdParty/WebRTC/5414/Include/base/json/json_common.h, строка 34 · function

```
bool base::internal::StackMarker::IsTooDeep() const
```

AST · строки 34–34

```
34 Возвращает *depth_ >= max_depth_
```

<a id="sym-1990358"></a>

## JSONFileValueSerializer::JSONFileValueSerializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 20 · prototype

```
JSONFileValueSerializer::JSONFileValueSerializer()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990359"></a>

## JSONFileValueSerializer::JSONFileValueSerializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 25 · prototype

```
JSONFileValueSerializer::JSONFileValueSerializer(const base::FilePath & json_file_path)
```

Комментарий исходника

```
|json_file_path_| is the path of a file that will be destination of the
serialization. The serializer will attempt to create the file at the
specified location.
```

<a id="sym-1990360"></a>

## JSONFileValueSerializer::JSONFileValueSerializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 27 · prototype

```
JSONFileValueSerializer::JSONFileValueSerializer(const JSONFileValueSerializer &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990361"></a>

## JSONFileValueSerializer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 28 · prototype

```
JSONFileValueSerializer & JSONFileValueSerializer::operator =(const JSONFileValueSerializer &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990362"></a>

## JSONFileValueSerializer::Serialize

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 40 · prototype

```
bool JSONFileValueSerializer::Serialize(base::ValueView root)
```

Комментарий исходника

```
DO NOT USE except in unit tests to verify the file was written properly.
We should never serialize directly to a file since this will block the
thread. Instead, serialize to a string and write to the file you want on
the thread pool.

Attempt to serialize the data structure represented by Value into
JSON.  If the return value is true, the result will have been written
into the file whose name was passed into the constructor.
```

<a id="sym-1990363"></a>

## JSONFileValueSerializer::SerializeAndOmitBinaryValues

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 44 · prototype

```
bool JSONFileValueSerializer::SerializeAndOmitBinaryValues(base::ValueView root)
```

Комментарий исходника

```
Equivalent to Serialize(root) except binary values are omitted from the
output.
```

<a id="sym-1990364"></a>

## JSONFileValueSerializer::SerializeInternal

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 47 · prototype

```
bool JSONFileValueSerializer::SerializeInternal(base::ValueView root,bool omit_binary_values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990365"></a>

## JSONFileValueDeserializer::JSONFileValueDeserializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 54 · prototype

```
JSONFileValueDeserializer::JSONFileValueDeserializer()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990366"></a>

## JSONFileValueDeserializer::JSONFileValueDeserializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 58 · prototype

```
JSONFileValueDeserializer::JSONFileValueDeserializer(const base::FilePath & json_file_path,int options=base::JSON_PARSE_CHROMIUM_EXTENSIONS)
```

Комментарий исходника

```
|json_file_path_| is the path of a file that will be source of the
deserialization. |options| is a bitmask of JSONParserOptions.
```

<a id="sym-1990367"></a>

## JSONFileValueDeserializer::JSONFileValueDeserializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 62 · prototype

```
JSONFileValueDeserializer::JSONFileValueDeserializer(const JSONFileValueDeserializer &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990368"></a>

## JSONFileValueDeserializer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 63 · prototype

```
JSONFileValueDeserializer & JSONFileValueDeserializer::operator =(const JSONFileValueDeserializer &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990369"></a>

## JSONFileValueDeserializer::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 78 · prototype

```
std::unique_ptr<base::Value> JSONFileValueDeserializer::Deserialize(int * error_code,std::string * error_message)
```

Комментарий исходника

```
Attempts to deserialize the data structure encoded in the file passed to
the constructor into a structure of Value objects. If the return value is
null, then
(1) |error_code| will be filled with an integer error code (either a
JsonFileError or base::ValueDeserializer::kErrorCodeInvalidFormat) if a
non-null |error_code| was given.
(2) |error_message| will be filled with a formatted error message,
including the location of the error (if appropriate), if a non-null
|error_message| was given.
The caller takes ownership of the returned value.
```

<a id="sym-1990370"></a>

## JSONFileValueDeserializer::GetErrorMessageForCode

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 101 · prototype

```
const char * JSONFileValueDeserializer::GetErrorMessageForCode(int error_code)
```

Комментарий исходника

```
Convert an error code into an error message.  |error_code| is assumed to
be a JsonFileError.
```

<a id="sym-1990371"></a>

## JSONFileValueDeserializer::get_last_read_size

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 105 · function

```
size_t JSONFileValueDeserializer::get_last_read_size() const
```

AST · строки 105–105

```
105 Возвращает last_read_size_
```

<a id="sym-1990372"></a>

## JSONFileValueDeserializer::ReadFileToString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_file_value_serializer.h, строка 110 · prototype

```
int JSONFileValueDeserializer::ReadFileToString(std::string * json_string)
```

Комментарий исходника

```
A wrapper for ReadFileToString which returns a non-zero JsonFileError if
there were file errors.
```

<a id="sym-1990373"></a>

## base::internal::JSONParser::JSONParser

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 73 · prototype

```
base::internal::JSONParser::JSONParser(int options,size_t max_depth=kAbsoluteMaxDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990374"></a>

## base::internal::JSONParser::JSONParser

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 75 · prototype

```
base::internal::JSONParser::JSONParser(const JSONParser &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990375"></a>

## base::internal::JSONParser::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 76 · prototype

```
JSONParser & base::internal::JSONParser::operator =(const JSONParser &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990376"></a>

## base::internal::JSONParser::~JSONParser

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 78 · prototype

```
base::internal::JSONParser::~JSONParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990377"></a>

## base::internal::JSONParser::Parse

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 84 · prototype

```
absl::optional<Value> base::internal::JSONParser::Parse(StringPiece input)
```

Комментарий исходника

```
Parses the input string according to the set options and returns the
result as a Value.
Wrap this in base::FooValue::From() to check the Value is of type Foo and
convert to a FooValue at the same time.
```

<a id="sym-1990378"></a>

## base::internal::JSONParser::error_code

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 87 · prototype

```
JsonParseError base::internal::JSONParser::error_code() const
```

Комментарий исходника

```
Returns the error code.
```

<a id="sym-1990379"></a>

## base::internal::JSONParser::GetErrorMessage

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 90 · prototype

```
std::string base::internal::JSONParser::GetErrorMessage() const
```

Комментарий исходника

```
Returns the human-friendly error message.
```

<a id="sym-1990380"></a>

## base::internal::JSONParser::error_line

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 94 · prototype

```
int base::internal::JSONParser::error_line() const
```

Комментарий исходника

```
Returns the error line number if parse error happened. Otherwise always
returns 0.
```

<a id="sym-1990381"></a>

## base::internal::JSONParser::error_column

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 98 · prototype

```
int base::internal::JSONParser::error_column() const
```

Комментарий исходника

```
Returns the error column number if parse error happened. Otherwise always
returns 0.
```

<a id="sym-1990382"></a>

## base::internal::JSONParser::StringBuilder::StringBuilder

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 125 · prototype

```
base::internal::JSONParser::StringBuilder::StringBuilder()
```

Комментарий исходника

```
Empty constructor. Used for creating a builder with which to assign to.
```

<a id="sym-1990383"></a>

## base::internal::JSONParser::StringBuilder::StringBuilder

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 128 · prototype

```
base::internal::JSONParser::StringBuilder::StringBuilder(const char * pos)
```

Комментарий исходника

```
|pos| is the beginning of an input string, excluding the |"|.
```

<a id="sym-1990384"></a>

## base::internal::JSONParser::StringBuilder::~StringBuilder

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 130 · prototype

```
base::internal::JSONParser::StringBuilder::~StringBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990385"></a>

## base::internal::JSONParser::StringBuilder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 132 · prototype

```
StringBuilder & base::internal::JSONParser::StringBuilder::operator =(StringBuilder && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990386"></a>

## base::internal::JSONParser::StringBuilder::Append

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 137 · prototype

```
void base::internal::JSONParser::StringBuilder::Append(base_icu::UChar32 point)
```

Комментарий исходника

```
Appends the Unicode code point |point| to the string, either by
increasing the |length_| of the string if the string has not been
converted, or by appending the UTF8 bytes for the code point.
```

<a id="sym-1990387"></a>

## base::internal::JSONParser::StringBuilder::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 142 · prototype

```
void base::internal::JSONParser::StringBuilder::Convert()
```

Комментарий исходника

```
Converts the builder from its default StringPiece to a full std::string,
performing a copy. Once a builder is converted, it cannot be made a
StringPiece again.
```

<a id="sym-1990388"></a>

## base::internal::JSONParser::StringBuilder::DestructiveAsString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 147 · prototype

```
std::string base::internal::JSONParser::StringBuilder::DestructiveAsString()
```

Комментарий исходника

```
Returns the builder as a string, invalidating all state. This allows
the internal string buffer representation to be destructively moved
in cases where the builder will not be needed any more.
```

<a id="sym-1990389"></a>

## base::internal::JSONParser::PeekChars

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 163 · prototype

```
absl::optional<StringPiece> base::internal::JSONParser::PeekChars(size_t count)
```

Комментарий исходника

```
Returns the next |count| bytes of the input stream, or nullopt if fewer
than |count| bytes remain.
```

<a id="sym-1990390"></a>

## base::internal::JSONParser::PeekChar

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 166 · prototype

```
absl::optional<char> base::internal::JSONParser::PeekChar()
```

Комментарий исходника

```
Calls PeekChars() with a |count| of 1.
```

<a id="sym-1990391"></a>

## base::internal::JSONParser::ConsumeChars

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 170 · prototype

```
absl::optional<StringPiece> base::internal::JSONParser::ConsumeChars(size_t count)
```

Комментарий исходника

```
Returns the next |count| bytes of the input stream, or nullopt if fewer
than |count| bytes remain, and advances the parser position by |count|.
```

<a id="sym-1990392"></a>

## base::internal::JSONParser::ConsumeChar

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 173 · prototype

```
absl::optional<char> base::internal::JSONParser::ConsumeChar()
```

Комментарий исходника

```
Calls ConsumeChars() with a |count| of 1.
```

<a id="sym-1990393"></a>

## base::internal::JSONParser::pos

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 176 · prototype

```
const char * base::internal::JSONParser::pos()
```

Комментарий исходника

```
Returns a pointer to the current character position.
```

<a id="sym-1990394"></a>

## base::internal::JSONParser::GetNextToken

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 180 · prototype

```
Token base::internal::JSONParser::GetNextToken()
```

Комментарий исходника

```
Skips over whitespace and comments to find the next token in the stream.
This does not advance the parser for non-whitespace or comment chars.
```

<a id="sym-1990395"></a>

## base::internal::JSONParser::EatWhitespaceAndComments

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 184 · prototype

```
void base::internal::JSONParser::EatWhitespaceAndComments()
```

Комментарий исходника

```
Consumes whitespace characters and comments until the next non-that is
encountered.
```

<a id="sym-1990396"></a>

## base::internal::JSONParser::EatComment

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 187 · prototype

```
bool base::internal::JSONParser::EatComment()
```

Комментарий исходника

```
Helper function that consumes a comment, assuming that the parser is
currently wound to a '/'.
```

<a id="sym-1990397"></a>

## base::internal::JSONParser::ParseNextToken

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 190 · prototype

```
absl::optional<Value> base::internal::JSONParser::ParseNextToken()
```

Комментарий исходника

```
Calls GetNextToken() and then ParseToken().
```

<a id="sym-1990398"></a>

## base::internal::JSONParser::ParseToken

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 194 · prototype

```
absl::optional<Value> base::internal::JSONParser::ParseToken(Token token)
```

Комментарий исходника

```
Takes a token that represents the start of a Value ("a structural token"
in RFC terms) and consumes it, returning the result as a Value.
```

<a id="sym-1990399"></a>

## base::internal::JSONParser::ConsumeDictionary

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 198 · prototype

```
absl::optional<Value> base::internal::JSONParser::ConsumeDictionary()
```

Комментарий исходника

```
Assuming that the parser is currently wound to '{', this parses a JSON
object into a Value.
```

<a id="sym-1990400"></a>

## base::internal::JSONParser::ConsumeList

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 202 · prototype

```
absl::optional<Value> base::internal::JSONParser::ConsumeList()
```

Комментарий исходника

```
Assuming that the parser is wound to '[', this parses a JSON list into a
Value.
```

<a id="sym-1990401"></a>

## base::internal::JSONParser::ConsumeString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 205 · prototype

```
absl::optional<Value> base::internal::JSONParser::ConsumeString()
```

Комментарий исходника

```
Calls through ConsumeStringRaw and wraps it in a value.
```

<a id="sym-1990402"></a>

## base::internal::JSONParser::ConsumeStringRaw

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 211 · prototype

```
bool base::internal::JSONParser::ConsumeStringRaw(StringBuilder * out)
```

Комментарий исходника

```
Assuming that the parser is wound to a double quote, this parses a string,
decoding any escape sequences and converts UTF-16 to UTF-8. Returns true on
success and places result into |out|. Returns false on failure with
error information set.
```

<a id="sym-1990403"></a>

## base::internal::JSONParser::DecodeUTF16

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 216 · prototype

```
bool base::internal::JSONParser::DecodeUTF16(base_icu::UChar32 * out_code_point)
```

Комментарий исходника

```
Helper function for ConsumeStringRaw() that consumes the next four or 10
bytes (parser is wound to the first character of a HEX sequence, with the
potential for consuming another \uXXXX for a surrogate). Returns true on
success and places the code point |out_code_point|, and false on failure.
```

<a id="sym-1990404"></a>

## base::internal::JSONParser::ConsumeNumber

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 220 · prototype

```
absl::optional<Value> base::internal::JSONParser::ConsumeNumber()
```

Комментарий исходника

```
Assuming that the parser is wound to the start of a valid JSON number,
this parses and converts it to either an int or double value.
```

<a id="sym-1990405"></a>

## base::internal::JSONParser::ReadInt

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 223 · prototype

```
bool base::internal::JSONParser::ReadInt(bool allow_leading_zeros)
```

Комментарий исходника

```
Helper that reads characters that are ints. Returns true if a number was
read and false on error.
```

<a id="sym-1990406"></a>

## base::internal::JSONParser::ConsumeLiteral

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 227 · prototype

```
absl::optional<Value> base::internal::JSONParser::ConsumeLiteral()
```

Комментарий исходника

```
Consumes the literal values of |true|, |false|, and |null|, assuming the
parser is wound to the first character of any of those.
```

<a id="sym-1990407"></a>

## base::internal::JSONParser::ConsumeIfMatch

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 233 · prototype

```
bool base::internal::JSONParser::ConsumeIfMatch(StringPiece match)
```

Комментарий исходника

```
Helper function that returns true if the byte squence |match| can be
consumed at the current parser position. Returns false if there are fewer
than |match|-length bytes or if the sequence does not match, and the
parser state is unchanged.
```

<a id="sym-1990408"></a>

## base::internal::JSONParser::ReportError

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 238 · prototype

```
void base::internal::JSONParser::ReportError(JsonParseError code,int column_adjust)
```

Комментарий исходника

```
Sets the error information to |code| at the current column, based on
|index_| and |index_last_line_|, with an optional positive/negative
adjustment by |column_adjust|.
```

<a id="sym-1990409"></a>

## base::internal::JSONParser::FormatErrorMessage

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 242 · prototype

```
std::string base::internal::JSONParser::FormatErrorMessage(int line,int column,const std::string & description)
```

Комментарий исходника

```
Given the line and column number of an error, formats one of the error
message contants from json_reader.h for human display.
```

<a id="sym-1990410"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 272 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,NextChar)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990411"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 273 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,ConsumeDictionary)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990412"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 274 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,ConsumeList)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990413"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 275 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,ConsumeString)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990414"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 276 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,ConsumeLiterals)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990415"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 277 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,ConsumeNumbers)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990416"></a>

## base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/json/json_parser.h, строка 278 · prototype

```
base::internal::JSONParser::FRIEND_TEST_ALL_PREFIXES(JSONParserTest,ErrorMessages)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1990417"></a>

## base::JSONReader::Error::Error

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 91 · prototype

```
base::JSONReader::Error::Error()
```

Вхождение вызова · строки 91–91

```
91 В теле другой функции вызывается Error(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990418"></a>

## base::JSONReader::Error::Error

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 92 · prototype

```
base::JSONReader::Error::Error(Error && other)
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается Error(Error&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990419"></a>

## base::JSONReader::Error::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 93 · prototype

```
Error & base::JSONReader::Error::operator =(Error && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990420"></a>

## base::JSONReader::Error::Error

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 95 · prototype

```
base::JSONReader::Error::Error(const Error &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990421"></a>

## base::JSONReader::Error::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 96 · prototype

```
Error & base::JSONReader::Error::operator =(const Error &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990422"></a>

## base::JSONReader::Error::~Error

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 98 · prototype

```
base::JSONReader::Error::~Error()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990423"></a>

## base::JSONReader::JSONReader

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 108 · prototype

```
base::JSONReader::JSONReader()
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990424"></a>

## base::JSONReader::JSONReader

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 109 · prototype

```
base::JSONReader::JSONReader(const JSONReader &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990425"></a>

## base::JSONReader::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 110 · prototype

```
JSONReader & base::JSONReader::operator =(const JSONReader &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990426"></a>

## base::JSONReader::Read

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 114 · prototype

```
absl::optional<Value> base::JSONReader::Read(StringPiece json,int options=JSON_PARSE_CHROMIUM_EXTENSIONS,size_t max_depth=internal::kAbsoluteMaxDepth)
```

Комментарий исходника

```
Reads and parses |json|, returning a Value.
If |json| is not a properly formed JSON string, returns absl::nullopt.
```

<a id="sym-1990427"></a>

## base::JSONReader::ReadDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 124 · prototype

```
std::unique_ptr<Value> base::JSONReader::ReadDeprecated(StringPiece json,int options=JSON_PARSE_CHROMIUM_EXTENSIONS,size_t max_depth=internal::kAbsoluteMaxDepth)
```

Комментарий исходника

```
Deprecated. Use the Read() method above.
Reads and parses |json|, returning a Value.
If |json| is not a properly formed JSON string, returns nullptr.
Wrap this in base::FooValue::From() to check the Value is of type Foo and
convert to a FooValue at the same time.
```

<a id="sym-1990428"></a>

## base::JSONReader::ReadAndReturnValueWithError

Source/ThirdParty/WebRTC/5414/Include/base/json/json_reader.h, строка 133 · prototype

```
Result base::JSONReader::ReadAndReturnValueWithError(StringPiece json,int options=JSON_PARSE_CHROMIUM_EXTENSIONS)
```

Комментарий исходника

```
Reads and parses |json| like Read(). On success returns a Value as the
expected value. Otherwise, it returns an Error instance, populated with a
formatted error message, an error code, and the error location if
appropriate as the error value of the expected type.
```

<a id="sym-1990429"></a>

## JSONStringValueSerializer::JSONStringValueSerializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 22 · prototype

```
JSONStringValueSerializer::JSONStringValueSerializer(std::string * json_string)
```

Комментарий исходника

```
|json_string| is the string that will be the destination of the
serialization.  The caller of the constructor retains ownership of the
string. |json_string| must not be null.
```

<a id="sym-1990430"></a>

## JSONStringValueSerializer::JSONStringValueSerializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 24 · prototype

```
JSONStringValueSerializer::JSONStringValueSerializer(const JSONStringValueSerializer &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990431"></a>

## JSONStringValueSerializer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 25 · prototype

```
JSONStringValueSerializer & JSONStringValueSerializer::operator =(const JSONStringValueSerializer &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990432"></a>

## JSONStringValueSerializer::Serialize

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 33 · prototype

```
bool JSONStringValueSerializer::Serialize(base::ValueView root)
```

Комментарий исходника

```
Attempt to serialize the data structure represented by Value into
JSON.  If the return value is true, the result will have been written
into the string passed into the constructor.
```

<a id="sym-1990433"></a>

## JSONStringValueSerializer::SerializeAndOmitBinaryValues

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 37 · prototype

```
bool JSONStringValueSerializer::SerializeAndOmitBinaryValues(base::ValueView root)
```

Комментарий исходника

```
Equivalent to Serialize(root) except binary values are omitted from the
output.
```

<a id="sym-1990434"></a>

## JSONStringValueSerializer::set_pretty_print

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 39 · function

```
void JSONStringValueSerializer::set_pretty_print(bool new_value)
```

Выполняет присваивание pretty_print_ из new_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в pretty_print_ значение new_value
```

<a id="sym-1990435"></a>

## JSONStringValueSerializer::pretty_print

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 40 · function

```
bool JSONStringValueSerializer::pretty_print()
```

AST · строки 40–40

```
40 Возвращает pretty_print_
```

<a id="sym-1990436"></a>

## JSONStringValueSerializer::SerializeInternal

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 43 · prototype

```
bool JSONStringValueSerializer::SerializeInternal(base::ValueView root,bool omit_binary_values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990437"></a>

## JSONStringValueDeserializer::JSONStringValueDeserializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 55 · prototype

```
JSONStringValueDeserializer::JSONStringValueDeserializer(const base::StringPiece & json_string,int options=base::JSON_PARSE_CHROMIUM_EXTENSIONS)
```

Комментарий исходника

```
This retains a reference to the contents of |json_string|, so the data
must outlive the JSONStringValueDeserializer. |options| is a bitmask of
JSONParserOptions.
```

<a id="sym-1990438"></a>

## JSONStringValueDeserializer::JSONStringValueDeserializer

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 59 · prototype

```
JSONStringValueDeserializer::JSONStringValueDeserializer(const JSONStringValueDeserializer &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990439"></a>

## JSONStringValueDeserializer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 60 · prototype

```
JSONStringValueDeserializer & JSONStringValueDeserializer::operator =(const JSONStringValueDeserializer &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990440"></a>

## JSONStringValueDeserializer::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/json/json_string_value_serializer.h, строка 74 · prototype

```
std::unique_ptr<base::Value> JSONStringValueDeserializer::Deserialize(int * error_code,std::string * error_message)
```

Комментарий исходника

```
Attempts to deserialize |json_string_| into a structure of Value objects.
If the return value is null, then
(1) |error_code| will be filled with an integer error code
(base::ValueDeserializer::kErrorCodeInvalidFormat) if a non-null
|error_code| was given.
(2) |error_message| will be filled with a formatted error message,
including the location of the error (if appropriate), if a non-null
|error_message| was given.
The caller takes ownership of the returned value.
```

<a id="sym-1990441"></a>

## base::internal::FieldConverterBase::FieldConverterBase

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 97 · function

```
base::internal::FieldConverterBase::FieldConverterBase(const std::string & path)
```

AST · строки 97–97

```
97 Инициализирует — : field_path_(path)
97 Пустое тело функции.
```

<a id="sym-1990442"></a>

## base::internal::FieldConverterBase::FieldConverterBase

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 99 · prototype

```
base::internal::FieldConverterBase::FieldConverterBase(const FieldConverterBase &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990443"></a>

## base::internal::FieldConverterBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 100 · prototype

```
FieldConverterBase & base::internal::FieldConverterBase::operator =(const FieldConverterBase &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990444"></a>

## base::internal::FieldConverterBase::~FieldConverterBase

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 102 · prototype

```
base::internal::FieldConverterBase::~FieldConverterBase()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990445"></a>

## base::internal::FieldConverterBase::ConvertField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 103 · prototype

```
bool base::internal::FieldConverterBase::ConvertField(const base::Value & value,StructType * obj) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990446"></a>

## base::internal::FieldConverterBase::field_path

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 105 · function

```
const std::string & base::internal::FieldConverterBase::field_path() const
```

Границы Ctags · строки 105–105

```
105 Возвращает field_path_
```

<a id="sym-1990447"></a>

## base::internal::ValueConverter::~ValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 114 · prototype

```
base::internal::ValueConverter::~ValueConverter()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990448"></a>

## base::internal::ValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 115 · prototype

```
bool base::internal::ValueConverter::Convert(const base::Value & value,FieldType * field) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990449"></a>

## base::internal::FieldConverter::FieldConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 121 · function

```
base::internal::FieldConverter::FieldConverter(const std::string & path,FieldType StructType::* field,ValueConverter<FieldType> * converter)
```

AST · строки 121–126

```
124 Инициализирует — : FieldConverterBase<StructType>(path), field_pointer_(field), value_converter_(converter)
126 Пустое тело функции.
```

<a id="sym-1990450"></a>

## base::internal::FieldConverter::FieldConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 128 · prototype

```
base::internal::FieldConverter::FieldConverter(const FieldConverter &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990451"></a>

## base::internal::FieldConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 129 · prototype

```
FieldConverter & base::internal::FieldConverter::operator =(const FieldConverter &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990452"></a>

## base::internal::FieldConverter::ConvertField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 131 · function

```
bool base::internal::FieldConverter::ConvertField(const base::Value & value,StructType * dst) const
```

AST с фрагментами · строки 131–133

```
132 Возвращает value_converter_->Convert(value, &(dst->*field_pointer_))
```

<a id="sym-1990453"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 146 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990454"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 148 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter(const BasicValueConverter &)
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990455"></a>

## base::internal::BasicValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 149 · prototype

```
BasicValueConverter & base::internal::BasicValueConverter::operator =(const BasicValueConverter &)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990456"></a>

## base::internal::BasicValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 151 · prototype

```
bool base::internal::BasicValueConverter::Convert(const base::Value & value,int * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990457"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 158 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990458"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 160 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter(const BasicValueConverter &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990459"></a>

## base::internal::BasicValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 161 · prototype

```
BasicValueConverter & base::internal::BasicValueConverter::operator =(const BasicValueConverter &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990460"></a>

## base::internal::BasicValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 163 · prototype

```
bool base::internal::BasicValueConverter::Convert(const base::Value & value,std::string * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990461"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 170 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990462"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 172 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter(const BasicValueConverter &)
```

Явное объявление · строки 172–172

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990463"></a>

## base::internal::BasicValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 173 · prototype

```
BasicValueConverter & base::internal::BasicValueConverter::operator =(const BasicValueConverter &)
```

Явное объявление · строки 173–173

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990464"></a>

## base::internal::BasicValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 175 · prototype

```
bool base::internal::BasicValueConverter::Convert(const base::Value & value,std::u16string * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990465"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 181 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990466"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 183 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter(const BasicValueConverter &)
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990467"></a>

## base::internal::BasicValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 184 · prototype

```
BasicValueConverter & base::internal::BasicValueConverter::operator =(const BasicValueConverter &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990468"></a>

## base::internal::BasicValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 186 · prototype

```
bool base::internal::BasicValueConverter::Convert(const base::Value & value,double * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990469"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 192 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990470"></a>

## base::internal::BasicValueConverter::BasicValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 194 · prototype

```
base::internal::BasicValueConverter::BasicValueConverter(const BasicValueConverter &)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990471"></a>

## base::internal::BasicValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 195 · prototype

```
BasicValueConverter & base::internal::BasicValueConverter::operator =(const BasicValueConverter &)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990472"></a>

## base::internal::BasicValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 197 · prototype

```
bool base::internal::BasicValueConverter::Convert(const base::Value & value,bool * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990473"></a>

## base::internal::ValueFieldConverter::ValueFieldConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 205 · function

```
base::internal::ValueFieldConverter::ValueFieldConverter(ConvertFunc convert_func)
```

AST · строки 205–206

```
206 Инициализирует — : convert_func_(convert_func)
206 Пустое тело функции.
```

<a id="sym-1990474"></a>

## base::internal::ValueFieldConverter::ValueFieldConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 208 · prototype

```
base::internal::ValueFieldConverter::ValueFieldConverter(const ValueFieldConverter &)
```

Явное объявление · строки 208–208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990475"></a>

## base::internal::ValueFieldConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 209 · prototype

```
ValueFieldConverter & base::internal::ValueFieldConverter::operator =(const ValueFieldConverter &)
```

Явное объявление · строки 209–209

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990476"></a>

## base::internal::ValueFieldConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 211 · function

```
bool base::internal::ValueFieldConverter::Convert(const base::Value & value,FieldType * field) const
```

Возвращает результат convert_func_ с аргументами &value, field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает convert_func_(&value, field)
```

<a id="sym-1990477"></a>

## base::internal::CustomFieldConverter::CustomFieldConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 224 · function

```
base::internal::CustomFieldConverter::CustomFieldConverter(ConvertFunc convert_func)
```

AST · строки 224–225

```
225 Инициализирует — : convert_func_(convert_func)
225 Пустое тело функции.
```

<a id="sym-1990478"></a>

## base::internal::CustomFieldConverter::CustomFieldConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 227 · prototype

```
base::internal::CustomFieldConverter::CustomFieldConverter(const CustomFieldConverter &)
```

Явное объявление · строки 227–227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990479"></a>

## base::internal::CustomFieldConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 228 · prototype

```
CustomFieldConverter & base::internal::CustomFieldConverter::operator =(const CustomFieldConverter &)
```

Явное объявление · строки 228–228

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990480"></a>

## base::internal::CustomFieldConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 230 · function

```
bool base::internal::CustomFieldConverter::Convert(const base::Value & value,FieldType * field) const
```

AST · строки 230–232

```
231 Возвращает value.is_string() && convert_func_(value.GetString(), field)
```

<a id="sym-1990481"></a>

## base::internal::NestedValueConverter::NestedValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 241 · prototype

```
base::internal::NestedValueConverter::NestedValueConverter()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990482"></a>

## base::internal::NestedValueConverter::NestedValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 243 · prototype

```
base::internal::NestedValueConverter::NestedValueConverter(const NestedValueConverter &)
```

Явное объявление · строки 243–243

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990483"></a>

## base::internal::NestedValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 244 · prototype

```
NestedValueConverter & base::internal::NestedValueConverter::operator =(const NestedValueConverter &)
```

Явное объявление · строки 244–244

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990484"></a>

## base::internal::NestedValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 246 · function

```
bool base::internal::NestedValueConverter::Convert(const base::Value & value,NestedType * field) const
```

Возвращает результат converter_.Convert с аргументами value, field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает converter_.Convert(value, field)
```

<a id="sym-1990485"></a>

## base::internal::RepeatedValueConverter::RepeatedValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 258 · prototype

```
base::internal::RepeatedValueConverter::RepeatedValueConverter()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990486"></a>

## base::internal::RepeatedValueConverter::RepeatedValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 260 · prototype

```
base::internal::RepeatedValueConverter::RepeatedValueConverter(const RepeatedValueConverter &)
```

Явное объявление · строки 260–260

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990487"></a>

## base::internal::RepeatedValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 261 · prototype

```
RepeatedValueConverter & base::internal::RepeatedValueConverter::operator =(const RepeatedValueConverter &)
```

Явное объявление · строки 261–261

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990488"></a>

## base::internal::RepeatedValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 263 · function

```
bool base::internal::RepeatedValueConverter::Convert(const base::Value & value,std::vector<std::unique_ptr<Element>> * field) const
```

AST · строки 263–284

```
265 Объявляет — const Value::List* list = value.GetIfList();
266 Если (!list)
268   Возвращает false
271 Вызывает field->reserve(list->size())
272 Объявляет — size_t i = 0;
273 Перебор — for (const Value& element : *list)
274   Объявляет — auto e = std::make_unique<Element>();
275   Если (basic_converter_.Convert(element, e.get()))
276     Вызывает field->push_back(std::move(e))
277   Иначе
278     Операция — DVLOG(1) << "failure at " << i << "-th element"
279     Возвращает false
281   Операция — i++
283 Возвращает true
```

<a id="sym-1990489"></a>

## base::internal::RepeatedMessageConverter::RepeatedMessageConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 294 · prototype

```
base::internal::RepeatedMessageConverter::RepeatedMessageConverter()
```

Явное объявление · строки 294–294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990490"></a>

## base::internal::RepeatedMessageConverter::RepeatedMessageConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 296 · prototype

```
base::internal::RepeatedMessageConverter::RepeatedMessageConverter(const RepeatedMessageConverter &)
```

Явное объявление · строки 296–296

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990491"></a>

## base::internal::RepeatedMessageConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 297 · prototype

```
RepeatedMessageConverter & base::internal::RepeatedMessageConverter::operator =(const RepeatedMessageConverter &)
```

Явное объявление · строки 297–297

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990492"></a>

## base::internal::RepeatedMessageConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 299 · function

```
bool base::internal::RepeatedMessageConverter::Convert(const base::Value & value,std::vector<std::unique_ptr<NestedType>> * field) const
```

AST · строки 299–318

```
301 Объявляет — const Value::List* list = value.GetIfList();
302 Если (!list)
303   Возвращает false
305 Вызывает field->reserve(list->size())
306 Объявляет — size_t i = 0;
307 Перебор — for (const Value& element : *list)
308   Объявляет — auto nested = std::make_unique<NestedType>();
309   Если (converter_.Convert(element, nested.get()))
310     Вызывает field->push_back(std::move(nested))
311   Иначе
312     Операция — DVLOG(1) << "failure at " << i << "-th element"
313     Возвращает false
315   Операция — i++
317 Возвращает true
```

<a id="sym-1990493"></a>

## base::internal::RepeatedCustomValueConverter::RepeatedCustomValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 330 · function

```
base::internal::RepeatedCustomValueConverter::RepeatedCustomValueConverter(ConvertFunc convert_func)
```

AST · строки 330–331

```
331 Инициализирует — : convert_func_(convert_func)
331 Пустое тело функции.
```

<a id="sym-1990494"></a>

## base::internal::RepeatedCustomValueConverter::RepeatedCustomValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 333 · prototype

```
base::internal::RepeatedCustomValueConverter::RepeatedCustomValueConverter(const RepeatedCustomValueConverter &)
```

Явное объявление · строки 333–333

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990495"></a>

## base::internal::RepeatedCustomValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 334 · prototype

```
RepeatedCustomValueConverter & base::internal::RepeatedCustomValueConverter::operator =(const RepeatedCustomValueConverter &)
```

Явное объявление · строки 334–334

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990496"></a>

## base::internal::RepeatedCustomValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 337 · function

```
bool base::internal::RepeatedCustomValueConverter::Convert(const base::Value & value,std::vector<std::unique_ptr<NestedType>> * field) const
```

AST · строки 337–356

```
339 Объявляет — const Value::List* list = value.GetIfList();
340 Если (!list)
341   Возвращает false
343 Вызывает field->reserve(list->size())
344 Объявляет — size_t i = 0;
345 Перебор — for (const Value& element : *list)
346   Объявляет — auto nested = std::make_unique<NestedType>();
347   Если ((*convert_func_)(&element, nested.get()))
348     Вызывает field->push_back(std::move(nested))
349   Иначе
350     Операция — DVLOG(1) << "failure at " << i << "-th element"
351     Возвращает false
353   Операция — i++
355 Возвращает true
```

<a id="sym-1990497"></a>

## base::JSONValueConverter::JSONValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 367 · function

```
base::JSONValueConverter::JSONValueConverter()
```

Передаёт управление StructType::RegisterJSONConverter с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 367–367

```
367 Вызывает StructType::RegisterJSONConverter(this)
```

<a id="sym-1990498"></a>

## base::JSONValueConverter::JSONValueConverter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 369 · prototype

```
base::JSONValueConverter::JSONValueConverter(const JSONValueConverter &)
```

Явное объявление · строки 369–369

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990499"></a>

## base::JSONValueConverter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 370 · prototype

```
JSONValueConverter & base::JSONValueConverter::operator =(const JSONValueConverter &)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990500"></a>

## base::JSONValueConverter::RegisterIntField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 372 · function

```
void base::JSONValueConverter::RegisterIntField(const std::string & field_name,int StructType::* field)
```

AST · строки 372–376

```
373 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, int>>( field_name, field, new internal::BasicValueConverter<int>))
```

<a id="sym-1990501"></a>

## base::JSONValueConverter::RegisterStringField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 378 · function

```
void base::JSONValueConverter::RegisterStringField(const std::string & field_name,std::string StructType::* field)
```

AST · строки 378–383

```
380 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, std::string>>( field_name, field, new internal::BasicValueConverter<std::string>))
```

<a id="sym-1990502"></a>

## base::JSONValueConverter::RegisterStringField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 385 · function

```
void base::JSONValueConverter::RegisterStringField(const std::string & field_name,std::u16string StructType::* field)
```

AST · строки 385–391

```
387 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, std::u16string>>( field_name, field, new internal::BasicValueConverter<std::u16string>))
```

<a id="sym-1990503"></a>

## base::JSONValueConverter::RegisterBoolField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 393 · function

```
void base::JSONValueConverter::RegisterBoolField(const std::string & field_name,bool StructType::* field)
```

AST · строки 393–398

```
395 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, bool>>( field_name, field, new internal::BasicValueConverter<bool>))
```

<a id="sym-1990504"></a>

## base::JSONValueConverter::RegisterDoubleField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 400 · function

```
void base::JSONValueConverter::RegisterDoubleField(const std::string & field_name,double StructType::* field)
```

AST · строки 400–405

```
402 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, double>>( field_name, field, new internal::BasicValueConverter<double>))
```

<a id="sym-1990505"></a>

## base::JSONValueConverter::RegisterNestedField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 408 · function

```
void base::JSONValueConverter::RegisterNestedField(const std::string & field_name,NestedType StructType::* field)
```

AST · строки 408–413

```
410 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, NestedType>>( field_name, field, new internal::NestedValueConverter<NestedType>))
```

<a id="sym-1990506"></a>

## base::JSONValueConverter::RegisterCustomField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 416 · function

```
void base::JSONValueConverter::RegisterCustomField(const std::string & field_name,FieldType StructType::* field,bool (* convert_func)(StringPiece,FieldType *))
```

AST · строки 416–423

```
419 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, FieldType>>( field_name, field, new internal::CustomFieldConverter<FieldType>(convert_func)))
```

<a id="sym-1990507"></a>

## base::JSONValueConverter::RegisterCustomValueField

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 426 · function

```
void base::JSONValueConverter::RegisterCustomValueField(const std::string & field_name,FieldType StructType::* field,bool (* convert_func)(const base::Value *,FieldType *))
```

AST · строки 426–434

```
430 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter<StructType, FieldType>>( field_name, field, new internal::ValueFieldConverter<FieldType>(convert_func)))
```

<a id="sym-1990508"></a>

## base::JSONValueConverter::RegisterRepeatedInt

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 436 · function

```
void base::JSONValueConverter::RegisterRepeatedInt(const std::string & field_name,std::vector<std::unique_ptr<int>> StructType::* field)
```

AST · строки 436–442

```
439 Вызывает fields_.push_back(std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<int>>>>( field_name, field, new internal::RepeatedValueConverter<int>))
```

<a id="sym-1990509"></a>

## base::JSONValueConverter::RegisterRepeatedString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 444 · function

```
void base::JSONValueConverter::RegisterRepeatedString(const std::string & field_name,std::vector<std::unique_ptr<std::string>> StructType::* field)
```

AST · строки 444–452

```
447 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<std::string>>>>( field_name, field, new internal::RepeatedValueConverter<std::string>))
```

<a id="sym-1990510"></a>

## base::JSONValueConverter::RegisterRepeatedString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 454 · function

```
void base::JSONValueConverter::RegisterRepeatedString(const std::string & field_name,std::vector<std::unique_ptr<std::u16string>> StructType::* field)
```

AST · строки 454–462

```
457 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<std::u16string>>>>( field_name, field, new internal::RepeatedValueConverter<std::u16string>))
```

<a id="sym-1990511"></a>

## base::JSONValueConverter::RegisterRepeatedDouble

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 464 · function

```
void base::JSONValueConverter::RegisterRepeatedDouble(const std::string & field_name,std::vector<std::unique_ptr<double>> StructType::* field)
```

AST · строки 464–470

```
467 Вызывает fields_.push_back(std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<double>>>>( field_name, field, new internal::RepeatedValueConverter<double>))
```

<a id="sym-1990512"></a>

## base::JSONValueConverter::RegisterRepeatedBool

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 472 · function

```
void base::JSONValueConverter::RegisterRepeatedBool(const std::string & field_name,std::vector<std::unique_ptr<bool>> StructType::* field)
```

AST · строки 472–478

```
475 Вызывает fields_.push_back(std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<bool>>>>( field_name, field, new internal::RepeatedValueConverter<bool>))
```

<a id="sym-1990513"></a>

## base::JSONValueConverter::RegisterRepeatedCustomValue

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 481 · function

```
void base::JSONValueConverter::RegisterRepeatedCustomValue(const std::string & field_name,std::vector<std::unique_ptr<NestedType>> StructType::* field,bool (* convert_func)(const base::Value *,NestedType *))
```

AST · строки 481–491

```
485 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<NestedType>>>>( field_name, field, new internal::RepeatedCustomValueConverter<NestedType>( convert_func)))
```

<a id="sym-1990514"></a>

## base::JSONValueConverter::RegisterRepeatedMessage

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 494 · function

```
void base::JSONValueConverter::RegisterRepeatedMessage(const std::string & field_name,std::vector<std::unique_ptr<NestedType>> StructType::* field)
```

AST · строки 494–502

```
497 Вызывает fields_.push_back( std::make_unique<internal::FieldConverter< StructType, std::vector<std::unique_ptr<NestedType>>>>( field_name, field, new internal::RepeatedMessageConverter<NestedType>))
```

<a id="sym-1990515"></a>

## base::JSONValueConverter::Convert

Source/ThirdParty/WebRTC/5414/Include/base/json/json_value_converter.h, строка 504 · function

```
bool base::JSONValueConverter::Convert(const base::Value & value,StructType * output) const
```

AST · строки 504–522

```
505 Объявляет — const Value::Dict* dict = value.GetIfDict();
506 Если (!dict)
507   Возвращает false
509 Цикл — for (size_t i = 0; i < fields_.size(); ++i)
510   Объявляет — const internal::FieldConverterBase<StructType>* field_converter = fields_[i].get();
512   Объявляет — const base::Value* field = dict->FindByDottedPath(field_converter->field_path());
514   Если (field)
515     Если (!field_converter->ConvertField(*field, output))
516       Операция — DVLOG(1) << "failure at field " << field_converter->field_path()
517       Возвращает false
521 Возвращает true
```

<a id="sym-1990516"></a>

## base::JSONWriter::JSONWriter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 40 · prototype

```
base::JSONWriter::JSONWriter(const JSONWriter &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990517"></a>

## base::JSONWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 41 · prototype

```
JSONWriter & base::JSONWriter::operator =(const JSONWriter &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990518"></a>

## base::JSONWriter::Write

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 49 · prototype

```
bool base::JSONWriter::Write(ValueView node,std::string * json,size_t max_depth=internal::kAbsoluteMaxDepth)
```

Комментарий исходника

```
Given a root node, generates a JSON string and puts it into |json|.
The output string is overwritten and not appended.

TODO(tc): Should we generate json if it would be invalid json (e.g.,
|node| is not a dictionary/list Value or if there are inf/-inf float
values)? Return true on success and false on failure.
```

<a id="sym-1990519"></a>

## base::JSONWriter::WriteWithOptions

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 55 · prototype

```
bool base::JSONWriter::WriteWithOptions(ValueView node,int options,std::string * json,size_t max_depth=internal::kAbsoluteMaxDepth)
```

Комментарий исходника

```
Same as above but with |options| which is a bunch of JSONWriter::Options
bitwise ORed together. Return true on success and false on failure.
```

<a id="sym-1990520"></a>

## base::JSONWriter::JSONWriter

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 61 · prototype

```
base::JSONWriter::JSONWriter(int options,std::string * json,size_t max_depth=internal::kAbsoluteMaxDepth)
```

Вхождение вызова · строки 61–63

```
61 В теле другой функции вызывается JSONWriter(int options, std::string* json, size_t max_depth = internal::kAbsoluteMaxDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990521"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 67 · prototype

```
bool base::JSONWriter::BuildJSONString(absl::monostate node,size_t depth)
```

Комментарий исходника

```
Called recursively to build the JSON string. When completed,
|json_string_| will contain the JSON.
```

<a id="sym-1990522"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 68 · prototype

```
bool base::JSONWriter::BuildJSONString(bool node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990523"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 69 · prototype

```
bool base::JSONWriter::BuildJSONString(int node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990524"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 70 · prototype

```
bool base::JSONWriter::BuildJSONString(double node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990525"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 71 · prototype

```
bool base::JSONWriter::BuildJSONString(StringPiece node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990526"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 72 · prototype

```
bool base::JSONWriter::BuildJSONString(const Value::BlobStorage & node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990527"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 73 · prototype

```
bool base::JSONWriter::BuildJSONString(const Value::Dict & node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990528"></a>

## base::JSONWriter::BuildJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 74 · prototype

```
bool base::JSONWriter::BuildJSONString(const Value::List & node,size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990529"></a>

## base::JSONWriter::IndentLine

Source/ThirdParty/WebRTC/5414/Include/base/json/json_writer.h, строка 77 · prototype

```
void base::JSONWriter::IndentLine(size_t depth)
```

Комментарий исходника

```
Adds space to json_string_ for the indent level.
```

<a id="sym-1990530"></a>

## base::EscapeJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/string_escape.h, строка 29 · prototype

```
BASE_EXPORT bool base::EscapeJSONString(StringPiece str,bool put_in_quotes,std::string * dest)
```

Комментарий исходника

```
Appends to |dest| an escaped version of |str|. Valid UTF-8 code units and
characters will pass through from the input to the output. Invalid code
units and characters will be replaced with the U+FFFD replacement character.
This function returns true if no replacement was necessary and false if
there was a lossy replacement. On return, |dest| will contain a valid UTF-8
JSON string.

Non-printing control characters will be escaped as \uXXXX sequences for
readability.

If |put_in_quotes| is true, then a leading and trailing double-quote mark
will be appended to |dest| as well.
```

<a id="sym-1990531"></a>

## base::EscapeJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/string_escape.h, строка 36 · prototype

```
BASE_EXPORT bool base::EscapeJSONString(StringPiece16 str,bool put_in_quotes,std::string * dest)
```

Комментарий исходника

```
Performs a similar function to the UTF-8 StringPiece version above,
converting UTF-16 code units to UTF-8 code units and escaping non-printing
control characters. On return, |dest| will contain a valid UTF-8 JSON string.
```

<a id="sym-1990532"></a>

## base::GetQuotedJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/string_escape.h, строка 42 · prototype

```
BASE_EXPORT std::string base::GetQuotedJSONString(StringPiece str)
```

Комментарий исходника

```
Helper functions that wrap the above two functions but return the value
instead of appending. |put_in_quotes| is always true.
```

<a id="sym-1990533"></a>

## base::GetQuotedJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/string_escape.h, строка 43 · prototype

```
BASE_EXPORT std::string base::GetQuotedJSONString(StringPiece16 str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990534"></a>

## base::EscapeBytesAsInvalidJSONString

Source/ThirdParty/WebRTC/5414/Include/base/json/string_escape.h, строка 56 · prototype

```
BASE_EXPORT std::string base::EscapeBytesAsInvalidJSONString(StringPiece str,bool put_in_quotes)
```

Комментарий исходника

```
Given an arbitrary byte string |str|, this will escape all non-ASCII bytes
as \uXXXX escape sequences. This function is *NOT* meant to be used with
Unicode strings and does not validate |str| as one.

CAVEAT CALLER: The output of this function may not be valid JSON, since
JSON requires escape sequences to be valid UTF-16 code units. This output
will be mangled if passed to to the base::JSONReader, since the reader will
interpret it as UTF-16 and convert it to UTF-8.

The output of this function takes the *appearance* of JSON but is not in
fact valid according to RFC 8259.
```

<a id="sym-1990535"></a>

## base::Int64ToValue

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 27 · prototype

```
BASE_EXPORT Value base::Int64ToValue(int64_t integer)
```

Комментарий исходника

```
Converts between an int64_t and a string-flavored Value (a human
readable string of that number).
```

<a id="sym-1990536"></a>

## base::ValueToInt64

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 28 · prototype

```
BASE_EXPORT absl::optional<int64_t> base::ValueToInt64(const Value * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990537"></a>

## base::ValueToInt64

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 29 · prototype

```
BASE_EXPORT absl::optional<int64_t> base::ValueToInt64(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990538"></a>

## base::TimeDeltaToValue

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 33 · prototype

```
BASE_EXPORT Value base::TimeDeltaToValue(TimeDelta time_delta)
```

Комментарий исходника

```
Converts between a TimeDelta (an int64_t number of microseconds) and a
string-flavored Value (a human readable string of that number).
```

<a id="sym-1990539"></a>

## base::ValueToTimeDelta

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 34 · prototype

```
BASE_EXPORT absl::optional<TimeDelta> base::ValueToTimeDelta(const Value * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990540"></a>

## base::ValueToTimeDelta

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 35 · prototype

```
BASE_EXPORT absl::optional<TimeDelta> base::ValueToTimeDelta(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990541"></a>

## base::TimeToValue

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 40 · prototype

```
BASE_EXPORT Value base::TimeToValue(Time time)
```

Комментарий исходника

```
Converts between a Time (an int64_t number of microseconds since the
Windows epoch) and a string-flavored Value (a human readable string of
that number).
```

<a id="sym-1990542"></a>

## base::ValueToTime

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 41 · prototype

```
BASE_EXPORT absl::optional<Time> base::ValueToTime(const Value * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990543"></a>

## base::ValueToTime

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 42 · prototype

```
BASE_EXPORT absl::optional<Time> base::ValueToTime(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990544"></a>

## base::FilePathToValue

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 46 · prototype

```
BASE_EXPORT Value base::FilePathToValue(FilePath file_path)
```

Комментарий исходника

```
Converts between a FilePath (a std::string or std::u16string) and a
string-flavored Value (the UTF-8 representation).
```

<a id="sym-1990545"></a>

## base::ValueToFilePath

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 47 · prototype

```
BASE_EXPORT absl::optional<FilePath> base::ValueToFilePath(const Value * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990546"></a>

## base::ValueToFilePath

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 48 · prototype

```
BASE_EXPORT absl::optional<FilePath> base::ValueToFilePath(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990547"></a>

## base::UnguessableTokenToValue

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 52 · prototype

```
BASE_EXPORT Value base::UnguessableTokenToValue(UnguessableToken token)
```

Комментарий исходника

```
Converts between a UnguessableToken (128 bits) and a string-flavored
Value (32 hexadecimal digits).
```

<a id="sym-1990548"></a>

## base::ValueToUnguessableToken

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 53 · prototype

```
BASE_EXPORT absl::optional<UnguessableToken> base::ValueToUnguessableToken(const Value * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990549"></a>

## base::ValueToUnguessableToken

Source/ThirdParty/WebRTC/5414/Include/base/json/values_util.h, строка 55 · prototype

```
BASE_EXPORT absl::optional<UnguessableToken> base::ValueToUnguessableToken(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990550"></a>

## base::LazyInstanceTraitsBase::New

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 66 · function

```
Type * base::LazyInstanceTraitsBase::New(void * instance)
```

AST · строки 66–71

```
67 Вызывает DCHECK_EQ(reinterpret_cast<uintptr_t>(instance) & (alignof(Type) - 1), 0u)
70 Возвращает new (instance) Type()
```

<a id="sym-1990551"></a>

## base::LazyInstanceTraitsBase::CallDestructor

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 73 · function

```
void base::LazyInstanceTraitsBase::CallDestructor(Type * instance)
```

AST · строки 73–76

```
75 Вызывает instance->~Type()
```

<a id="sym-1990552"></a>

## base::internal::DestructorAtExitLazyInstanceTraits::New

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 93 · function

```
Type * base::internal::DestructorAtExitLazyInstanceTraits::New(void * instance)
```

AST · строки 93–95

```
94 Возвращает LazyInstanceTraitsBase<Type>::New(instance)
```

<a id="sym-1990553"></a>

## base::internal::DestructorAtExitLazyInstanceTraits::Delete

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 97 · function

```
void base::internal::DestructorAtExitLazyInstanceTraits::Delete(Type * instance)
```

AST · строки 97–99

```
98 Вызывает LazyInstanceTraitsBase<Type>::CallDestructor(instance)
```

<a id="sym-1990554"></a>

## base::internal::LeakyLazyInstanceTraits::New

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 117 · function

```
Type * base::internal::LeakyLazyInstanceTraits::New(void * instance)
```

AST · строки 117–120

```
118 Операция — ANNOTATE_SCOPED_MEMORY_LEAK
119 Возвращает LazyInstanceTraitsBase<Type>::New(instance)
```

<a id="sym-1990555"></a>

## base::internal::LeakyLazyInstanceTraits::Delete

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 121 · function

```
void base::internal::LeakyLazyInstanceTraits::Delete(Type * instance)
```

AST · строки 121–122

```
121 Пустое тело функции.
```

<a id="sym-1990556"></a>

## base::LazyInstance::Get

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 149 · function

```
Type & base::LazyInstance::Get()
```

Границы Ctags · строки 149–151

```
150 Возвращает *Pointer()
```

<a id="sym-1990557"></a>

## base::LazyInstance::Pointer

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 153 · function

```
Type * base::LazyInstance::Pointer()
```

AST · строки 153–162

```
154 Ветка препроцессора — #if DCHECK_IS_ON()
155   Если (!Traits::kAllowedToAccessOnNonjoinableThread)
156     Вызывает internal::AssertSingletonAllowed()
159 Возвращает subtle::GetOrCreateLazyPointer( private_instance_, &Traits::New, private_buf_, Traits::kRegisterOnExit ? OnExit : nullptr, this)
```

<a id="sym-1990558"></a>

## base::LazyInstance::IsCreated

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 166 · function

```
bool base::LazyInstance::IsCreated()
```

AST · строки 166–172

```
171 Возвращает 0 != private_instance_.load(std::memory_order_relaxed)
```

<a id="sym-1990559"></a>

## base::LazyInstance::instance

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 195 · function

```
Type * base::LazyInstance::instance()
```

AST · строки 195–198

```
196 Возвращает reinterpret_cast<Type*>( private_instance_.load(std::memory_order_relaxed))
```

<a id="sym-1990560"></a>

## base::LazyInstance::OnExit

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance.h, строка 203 · function

```
void base::LazyInstance::OnExit(void * lazy_instance)
```

AST · строки 203–208

```
204 Объявляет — LazyInstance<Type, Traits>* me = reinterpret_cast<LazyInstance<Type, Traits>*>(lazy_instance);
206 Вызывает Traits::Delete(me->instance())
207 Вызывает me->private_instance_.store(0, std::memory_order_relaxed)
```

<a id="sym-1990561"></a>

## base::internal::NeedsLazyInstance

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance_helpers.h, строка 26 · prototype

```
BASE_EXPORT bool base::internal::NeedsLazyInstance(std::atomic<uintptr_t> & state)
```

Комментарий исходника

```
Helper for GetOrCreateLazyPointer(). Checks if instance needs to be created.
If so returns true otherwise if another thread has beat us, waits for
instance to be created and returns false.
```

<a id="sym-1990562"></a>

## base::internal::CompleteLazyInstance

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance_helpers.h, строка 31 · prototype

```
BASE_EXPORT void base::internal::CompleteLazyInstance(std::atomic<uintptr_t> & state,uintptr_t new_instance,void (* destructor)(void *),void * destructor_arg)
```

Комментарий исходника

```
Helper for GetOrCreateLazyPointer(). After creating an instance, this is
called to register the dtor to be called at program exit and to update the
atomic state to hold the |new_instance|
```

<a id="sym-1990563"></a>

## base::subtle::GetOrCreateLazyPointer

Source/ThirdParty/WebRTC/5414/Include/base/lazy_instance_helpers.h, строка 59 · function

```
Type * base::subtle::GetOrCreateLazyPointer(std::atomic<uintptr_t> & state,Type * (* creator_func)(void *),void * creator_arg,void (* destructor)(void *),void * destructor_arg)
```

AST · строки 59–94

```
64 Вызывает DCHECK(creator_func)
68 Объявляет — constexpr uintptr_t kLazyInstanceCreatedMask = ~internal::kLazyInstanceStateCreating;
77 Объявляет — uintptr_t instance = state.load(std::memory_order_acquire);
78 Если (!(instance & kLazyInstanceCreatedMask))
79   Если (internal::NeedsLazyInstance(state))
82     Записывает в instance значение reinterpret_cast<uintptr_t>((*creator_func)(creator_arg))
83     Вызывает internal::CompleteLazyInstance(state, instance, destructor, destructor_arg)
85   Иначе
89     Записывает в instance значение state.load(std::memory_order_acquire)
90     Вызывает DCHECK(instance & kLazyInstanceCreatedMask)
93 Возвращает reinterpret_cast<Type*>(instance)
```

<a id="sym-1990564"></a>

## base::GetLinuxDistro

Source/ThirdParty/WebRTC/5414/Include/base/linux_util.h, строка 23 · prototype

```
BASE_EXPORT std::string base::GetLinuxDistro()
```

Комментарий исходника

```
Get the Linux Distro if we can, or return "Unknown".
```

<a id="sym-1990565"></a>

## base::GetKeyValueFromOSReleaseFileForTesting

Source/ThirdParty/WebRTC/5414/Include/base/linux_util.h, строка 28 · prototype

```
BASE_EXPORT std::string base::GetKeyValueFromOSReleaseFileForTesting(const std::string & input,const char * key)
```

Комментарий исходника

```
Get the value of given key from the given input (content of the
/etc/os-release file. Exposed for testing.
```

<a id="sym-1990566"></a>

## base::SetLinuxDistro

Source/ThirdParty/WebRTC/5414/Include/base/linux_util.h, строка 34 · prototype

```
BASE_EXPORT void base::SetLinuxDistro(const std::string & distro)
```

Комментарий исходника

```
Set the Linux Distro string.
```

<a id="sym-1990567"></a>

## base::GetThreadsForProcess

Source/ThirdParty/WebRTC/5414/Include/base/linux_util.h, строка 38 · prototype

```
BASE_EXPORT bool base::GetThreadsForProcess(pid_t pid,std::vector<pid_t> * tids)
```

Комментарий исходника

```
For a given process |pid|, get a list of all its threads. On success, returns
true and appends the list of threads to |tids|. Otherwise, returns false.
```

<a id="sym-1990568"></a>

## base::FindThreadIDWithSyscall

Source/ThirdParty/WebRTC/5414/Include/base/linux_util.h, строка 45 · prototype

```
BASE_EXPORT pid_t base::FindThreadIDWithSyscall(pid_t pid,const std::string & expected_data,bool * syscall_supported)
```

Комментарий исходника

```
For a given process |pid|, look through all its threads and find the first
thread with /proc/[pid]/task/[thread_id]/syscall whose first N bytes matches
|expected_data|, where N is the length of |expected_data|.
Returns the thread id or -1 on error.  If |syscall_supported| is
set to false the kernel does not support syscall in procfs.
```

<a id="sym-1990569"></a>

## base::FindThreadID

Source/ThirdParty/WebRTC/5414/Include/base/linux_util.h, строка 53 · prototype

```
BASE_EXPORT pid_t base::FindThreadID(pid_t pid,pid_t ns_tid,bool * ns_pid_supported)
```

Комментарий исходника

```
For a given process |pid|, look through all its threads and find the first
thread with /proc/[pid]/task/[thread_id]/status where NSpid matches |ns_tid|.
Returns the thread id or -1 on error.  If |ns_pid_supported| is
set to false the kernel does not support NSpid in procfs.
```

<a id="sym-1990570"></a>

## base::Location::Location

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 35 · prototype

```
base::Location::Location()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается Location(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990571"></a>

## base::Location::Location

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 36 · prototype

```
base::Location::Location(const Location & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1991.md#sym-1990574)

<a id="sym-1990572"></a>

## base::Location::Location

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 37 · prototype

```
base::Location::Location(Location && other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1991.md#sym-1990574)

<a id="sym-1990573"></a>

## base::Location::operator =

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 38 · prototype

```
Location & base::Location::operator =(const Location & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990574"></a>

## base::Location::CreateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 40 · function

```
Location base::Location::CreateForTesting(const char * function_name,const char * file_name,int line_number,const void * program_counter)
```

Возвращает результат Location с аргументами function_name, file_name, line_number, program_counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–45

```
44 Возвращает Location(function_name, file_name, line_number, program_counter)
```

<a id="sym-1990575"></a>

## base::Location::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 49 · function

```
bool base::Location::operator ==(const Location & other) const
```

Результат определяет оператор == для левого операнда program_counter_ и правого операнда other.program_counter_.

AST · строки 49–51

```
50 Возвращает program_counter_ == other.program_counter_
```

<a id="sym-1990576"></a>

## base::Location::operator <

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 55 · function

```
bool base::Location::operator <(const Location & other) const
```

Результат определяет оператор < для левого операнда program_counter_ и правого операнда other.program_counter_.

AST · строки 55–57

```
56 Возвращает program_counter_ < other.program_counter_
```

<a id="sym-1990577"></a>

## base::Location::has_source_info

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 62 · function

```
bool base::Location::has_source_info() const
```

AST · строки 62–62

```
62 Возвращает function_name_ && file_name_
```

<a id="sym-1990578"></a>

## base::Location::function_name

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 66 · function

```
const char * base::Location::function_name() const
```

AST · строки 66–66

```
66 Возвращает function_name_
```

<a id="sym-1990579"></a>

## base::Location::file_name

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 70 · function

```
const char * base::Location::file_name() const
```

AST · строки 70–70

```
70 Возвращает file_name_
```

<a id="sym-1990580"></a>

## base::Location::line_number

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 74 · function

```
int base::Location::line_number() const
```

AST · строки 74–74

```
74 Возвращает line_number_
```

<a id="sym-1990581"></a>

## base::Location::program_counter

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 79 · function

```
const void * base::Location::program_counter() const
```

AST · строки 79–79

```
79 Возвращает program_counter_
```

<a id="sym-1990582"></a>

## base::Location::ToString

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 83 · prototype

```
std::string base::Location::ToString() const
```

Комментарий исходника

```
Converts to the most user-readable form possible. If function and filename
are not available, this will return "pc:<hex address>".
```

<a id="sym-1990583"></a>

## base::Location::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 86 · prototype

```
void base::Location::WriteIntoTrace(perfetto::TracedValue context) const
```

Комментарий исходника

```
Write a representation of this object into a trace.
```

<a id="sym-1990584"></a>

## base::Location::Current

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 90 · prototype

```
Location base::Location::Current(const char * function_name=__builtin_FUNCTION (),const char * file_name=__builtin_FILE (),int line_number=__builtin_LINE ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1990585"></a>

## base::Location::Current

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 94 · prototype

```
Location base::Location::Current(const char * file_name=__builtin_FILE ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1990586"></a>

## base::Location::Current

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 97 · prototype

```
Location base::Location::Current()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990587"></a>

## base::Location::Location

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 104 · prototype

```
base::Location::Location(const char * file_name,const void * program_counter)
```

Употребления имени в той же области · [строка 44](symbols-1991.md#sym-1990574)

Комментарий исходника

```
Only initializes the file name and program counter, the source information
will be null for the strings, and -1 for the line number.
TODO(http://crbug.com/760702) remove file name from this constructor.
```

<a id="sym-1990588"></a>

## base::Location::Location

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 109 · prototype

```
base::Location::Location(const char * function_name,const char * file_name,int line_number,const void * program_counter)
```

Употребления имени в той же области · [строка 44](symbols-1991.md#sym-1990574)

Комментарий исходника

```
Constructor should be called with a long-lived char*, such as __FILE__.
It assumes the provided value will persist as a global constant, and it
will not make a copy of it.
```

<a id="sym-1990589"></a>

## base::GetProgramCounter

Source/ThirdParty/WebRTC/5414/Include/base/location.h, строка 123 · prototype

```
BASE_EXPORT const void * base::GetProgramCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990590"></a>

## logging::BaseInitLoggingImpl

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 273 · prototype

```
BASE_EXPORT bool logging::BaseInitLoggingImpl(const LoggingSettings & settings)
```

Комментарий исходника

```
Implementation of the InitLogging() method declared below.  We use a
more-specific name so we can #define it above without affecting other code
that has named stuff "InitLogging".
```

<a id="sym-1990591"></a>

## logging::InitLogging

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 289 · function

```
bool logging::InitLogging(const LoggingSettings & settings)
```

Возвращает результат BaseInitLoggingImpl с аргументами settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–291

```
290 Возвращает BaseInitLoggingImpl(settings)
```

<a id="sym-1990592"></a>

## logging::SetMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 301 · prototype

```
BASE_EXPORT void logging::SetMinLogLevel(int level)
```

Комментарий исходника

```
Sets the log level. Anything at or above this level will be written to the
log file/displayed to the user (if applicable). Anything below this level
will be silently ignored. The log level defaults to 0 (everything is logged
up to level INFO) if this function is not called.
Note that log messages for VLOG(x) are logged at level -x, so setting
the min log level to negative values enables verbose logging and conversely,
setting the VLOG default level will set this min level to a negative number,
effectively enabling all levels of logging.
```

<a id="sym-1990593"></a>

## logging::GetMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 304 · prototype

```
BASE_EXPORT int logging::GetMinLogLevel()
```

Комментарий исходника

```
Gets the current log level.
```

<a id="sym-1990594"></a>

## logging::ShouldCreateLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 307 · prototype

```
BASE_EXPORT bool logging::ShouldCreateLogMessage(int severity)
```

Комментарий исходника

```
Used by LOG_IS_ON to lazy-evaluate stream arguments.
```

<a id="sym-1990595"></a>

## logging::GetVlogVerbosity

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 310 · prototype

```
BASE_EXPORT int logging::GetVlogVerbosity()
```

Комментарий исходника

```
Gets the VLOG default verbosity level.
```

<a id="sym-1990596"></a>

## logging::GetVlogLevelHelper

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 313 · prototype

```
BASE_EXPORT int logging::GetVlogLevelHelper(const char * file_start,size_t N)
```

Комментарий исходника

```
Note that |N| is the size *with* the null terminator.
```

<a id="sym-1990597"></a>

## logging::GetVlogLevel

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 317 · function

```
int logging::GetVlogLevel(const char (& file)[N])
```

Возвращает результат GetVlogLevelHelper с аргументами file, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает GetVlogLevelHelper(file, N)
```

<a id="sym-1990598"></a>

## logging::SetLogItems

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 325 · prototype

```
BASE_EXPORT void logging::SetLogItems(bool enable_process_id,bool enable_thread_id,bool enable_timestamp,bool enable_tickcount)
```

Комментарий исходника

```
Sets the common items you want to be prepended to each log message.
process and thread IDs default to off, the timestamp defaults to on.
If this function is not called, logging defaults to writing the timestamp
only.
```

<a id="sym-1990599"></a>

## logging::SetLogPrefix

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 332 · prototype

```
BASE_EXPORT void logging::SetLogPrefix(const char * prefix)
```

Комментарий исходника

```
Sets an optional prefix to add to each log message. |prefix| is not copied
and should be a raw string constant. |prefix| must only contain ASCII letters
to avoid confusion with PIDs and timestamps. Pass null to remove the prefix.
Logging defaults to no prefix.
```

<a id="sym-1990600"></a>

## logging::SetShowErrorDialogs

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 337 · prototype

```
BASE_EXPORT void logging::SetShowErrorDialogs(bool enable_dialogs)
```

Комментарий исходника

```
Sets whether or not you'd like to see fatal debug messages popped up in
a dialog box or not.
Dialogs are not shown by default.
```

<a id="sym-1990601"></a>

## logging::ScopedLogAssertHandler::ScopedLogAssertHandler

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 352 · prototype

```
logging::ScopedLogAssertHandler::ScopedLogAssertHandler(LogAssertHandlerFunction handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990602"></a>

## logging::ScopedLogAssertHandler::ScopedLogAssertHandler

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 353 · prototype

```
logging::ScopedLogAssertHandler::ScopedLogAssertHandler(const ScopedLogAssertHandler &)
```

Явное объявление · строки 353–353

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990603"></a>

## logging::ScopedLogAssertHandler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 354 · prototype

```
ScopedLogAssertHandler & logging::ScopedLogAssertHandler::operator =(const ScopedLogAssertHandler &)
```

Явное объявление · строки 354–354

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990604"></a>

## logging::ScopedLogAssertHandler::~ScopedLogAssertHandler

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 355 · prototype

```
logging::ScopedLogAssertHandler::~ScopedLogAssertHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990605"></a>

## logging::SetLogMessageHandler

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 364 · prototype

```
BASE_EXPORT void logging::SetLogMessageHandler(LogMessageHandlerFunction handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990606"></a>

## logging::GetLogMessageHandler

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 365 · prototype

```
BASE_EXPORT LogMessageHandlerFunction logging::GetLogMessageHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990607"></a>

## logging::GetDisableAllVLogLevel

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 471 · prototype

```
BASE_EXPORT int logging::GetDisableAllVLogLevel()
```

Комментарий исходника

```
Returns a vlog level that suppresses all vlogs. Using this function so that
compiler cannot calculate VLOG_IS_ON() and generate unreached code
warnings.
```

<a id="sym-1990608"></a>

## logging::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 639 · prototype

```
logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity)
```

Комментарий исходника

```
Used for LOG(severity).
```

<a id="sym-1990609"></a>

## logging::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 642 · prototype

```
logging::LogMessage::LogMessage(const char * file,int line,const char * condition)
```

Комментарий исходника

```
Used for CHECK().  Implied severity = LOGGING_FATAL.
```

<a id="sym-1990610"></a>

## logging::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 643 · prototype

```
logging::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 643–643

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990611"></a>

## logging::LogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 644 · prototype

```
LogMessage & logging::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 644–644

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990612"></a>

## logging::LogMessage::~LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 645 · prototype

```
logging::LogMessage::~LogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990613"></a>

## logging::LogMessage::stream

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 647 · function

```
std::ostream & logging::LogMessage::stream()
```

Границы Ctags · строки 647–647

```
647 Возвращает stream_
```

<a id="sym-1990614"></a>

## logging::LogMessage::severity

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 649 · function

```
LogSeverity logging::LogMessage::severity() const
```

AST · строки 649–649

```
649 Возвращает severity_
```

<a id="sym-1990615"></a>

## logging::LogMessage::str

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 650 · function

```
std::string logging::LogMessage::str() const
```

Возвращает результат stream_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–650

```
650 Возвращает stream_.str()
```

<a id="sym-1990616"></a>

## logging::LogMessage::file

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 651 · function

```
const char * logging::LogMessage::file() const
```

AST · строки 651–651

```
651 Возвращает file_
```

<a id="sym-1990617"></a>

## logging::LogMessage::line

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 652 · function

```
int logging::LogMessage::line() const
```

AST · строки 652–652

```
652 Возвращает line_
```

<a id="sym-1990618"></a>

## logging::LogMessage::BuildCrashString

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 655 · prototype

```
std::string logging::LogMessage::BuildCrashString() const
```

Комментарий исходника

```
Gets file:line: message in a format suitable for crash reporting.
```

<a id="sym-1990619"></a>

## logging::LogMessage::Init

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 658 · prototype

```
void logging::LogMessage::Init(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990620"></a>

## logging::LogMessage::InitWithSyslogPrefix

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 674 · prototype

```
void logging::LogMessage::InitWithSyslogPrefix(base::StringPiece filename,int line,uint64_t tick_count,const char * log_severity_name_c_str,const char * log_prefix,bool enable_process_id,bool enable_thread_id,bool enable_timestamp,bool enable_tickcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990621"></a>

## logging::LogMessageVoidify::LogMessageVoidify

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 691 · prototype

```
logging::LogMessageVoidify::LogMessageVoidify()
```

Явное объявление · строки 691–691

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990622"></a>

## logging::LogMessageVoidify::operator &

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 694 · function

```
void logging::LogMessageVoidify::operator &(std::ostream &)
```

AST · строки 694–694

```
694 Пустое тело функции.
```

<a id="sym-1990623"></a>

## logging::GetLastSystemErrorCode

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 705 · prototype

```
BASE_EXPORT SystemErrorCode logging::GetLastSystemErrorCode()
```

Комментарий исходника

```
Alias for ::GetLastError() on Windows and errno on POSIX. Avoids having to
pull in windows.h just for GetLastError() and DWORD.
```

<a id="sym-1990624"></a>

## logging::SystemErrorCodeToString

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 706 · prototype

```
BASE_EXPORT std::string logging::SystemErrorCodeToString(SystemErrorCode error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990625"></a>

## logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 712 · prototype

```
logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Вхождение вызова · строки 712–715

```
712 В теле другой функции вызывается Win32ErrorLogMessage(const char* file, int line, LogSeverity severity, SystemErrorCode err). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990626"></a>

## logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 716 · prototype

```
logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const Win32ErrorLogMessage &)
```

Явное объявление · строки 716–716

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990627"></a>

## logging::Win32ErrorLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 717 · prototype

```
Win32ErrorLogMessage & logging::Win32ErrorLogMessage::operator =(const Win32ErrorLogMessage &)
```

Явное объявление · строки 717–717

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990628"></a>

## logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 728 · prototype

```
logging::ErrnoLogMessage::ErrnoLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Вхождение вызова · строки 728–731

```
728 В теле другой функции вызывается ErrnoLogMessage(const char* file, int line, LogSeverity severity, SystemErrorCode err). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990629"></a>

## logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 732 · prototype

```
logging::ErrnoLogMessage::ErrnoLogMessage(const ErrnoLogMessage &)
```

Явное объявление · строки 732–732

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990630"></a>

## logging::ErrnoLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 733 · prototype

```
ErrnoLogMessage & logging::ErrnoLogMessage::operator =(const ErrnoLogMessage &)
```

Явное объявление · строки 733–733

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990631"></a>

## logging::CloseLogFile

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 746 · prototype

```
BASE_EXPORT void logging::CloseLogFile()
```

Комментарий исходника

```
Closes the log file explicitly if open.
NOTE: Since the log file is opened as necessary by the action of logging
statements, there's no guarantee that it will stay closed
after this call.
```

<a id="sym-1990632"></a>

## logging::DuplicateLogFILE

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 753 · prototype

```
BASE_EXPORT FILE * logging::DuplicateLogFILE()
```

Комментарий исходника

```
Returns a new file handle that will write to the same destination as the
currently open log file. Returns nullptr if logging to a file is disabled,
or if opening the file failed. This is intended to be used to initialize
logging in child processes that are unable to open files.
```

<a id="sym-1990633"></a>

## logging::RawLog

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 757 · prototype

```
BASE_EXPORT void logging::RawLog(int level,const char * message)
```

Комментарий исходника

```
Async signal safe logging mechanism.
```

<a id="sym-1990634"></a>

## logging::IsLoggingToFileEnabled

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 764 · prototype

```
BASE_EXPORT bool logging::IsLoggingToFileEnabled()
```

Комментарий исходника

```
Returns true if logging to file is enabled.
```

<a id="sym-1990635"></a>

## logging::GetLogFileFullPath

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 767 · prototype

```
BASE_EXPORT std::wstring logging::GetLogFileFullPath()
```

Комментарий исходника

```
Returns the default log file path.
```

<a id="sym-1990636"></a>

## std::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 787 · prototype

```
BASE_EXPORT std::ostream & std::operator <<(std::ostream & out,const wchar_t * wstr)
```

Комментарий исходника

```
These functions are provided as a convenience for logging, which is where we
use streams (it is against Google style to use streams in other places). It
is designed to allow you to emit non-ASCII Unicode strings to the log file,
which is normally ASCII. It is relatively slow, so try not to use it for
common cases. Non-ASCII characters will be converted to UTF-8 by these
operators.
```

<a id="sym-1990637"></a>

## std::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 788 · prototype

```
BASE_EXPORT std::ostream & std::operator <<(std::ostream & out,const std::wstring & wstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990638"></a>

## std::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 791 · prototype

```
BASE_EXPORT std::ostream & std::operator <<(std::ostream & out,const char16_t * str16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990639"></a>

## std::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/logging.h, строка 792 · prototype

```
BASE_EXPORT std::ostream & std::operator <<(std::ostream & out,const std::u16string & str16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990640"></a>

## logging::LogEventProvider::LogEventProvider

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 57 · prototype

```
logging::LogEventProvider::LogEventProvider(const LogEventProvider &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990641"></a>

## logging::LogEventProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 58 · prototype

```
LogEventProvider & logging::LogEventProvider::operator =(const LogEventProvider &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990642"></a>

## logging::LogEventProvider::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 59 · prototype

```
LogEventProvider * logging::LogEventProvider::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990643"></a>

## logging::LogEventProvider::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 61 · prototype

```
bool logging::LogEventProvider::LogMessage(logging::LogSeverity severity,const char * file,int line,size_t message_start,const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990644"></a>

## logging::LogEventProvider::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 64 · prototype

```
void logging::LogEventProvider::Initialize(const GUID & provider_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990645"></a>

## logging::LogEventProvider::Uninitialize

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 65 · prototype

```
void logging::LogEventProvider::Uninitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990646"></a>

## logging::LogEventProvider::OnEventsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 69 · prototype

```
void logging::LogEventProvider::OnEventsEnabled()
```

Комментарий исходника

```
Overridden to manipulate the log level on ETW control callbacks.
```

<a id="sym-1990647"></a>

## logging::LogEventProvider::OnEventsDisabled

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 70 · prototype

```
void logging::LogEventProvider::OnEventsDisabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990648"></a>

## logging::LogEventProvider::LogEventProvider

Source/ThirdParty/WebRTC/5414/Include/base/logging_win.h, строка 73 · prototype

```
logging::LogEventProvider::LogEventProvider()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается LogEventProvider(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990649"></a>

## base::mac::GetAuthorizationRightsWithPrompt

Source/ThirdParty/WebRTC/5414/Include/base/mac/authorization_util.h, строка 42 · prototype

```
BASE_EXPORT AuthorizationRef base::mac::GetAuthorizationRightsWithPrompt(AuthorizationRights * rights,CFStringRef prompt,AuthorizationFlags extraFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990650"></a>

## base::mac::AuthorizationCreateToRunAsRoot

Source/ThirdParty/WebRTC/5414/Include/base/mac/authorization_util.h, строка 50 · prototype

```
BASE_EXPORT AuthorizationRef base::mac::AuthorizationCreateToRunAsRoot(CFStringRef prompt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990651"></a>

## base::mac::ExecuteWithPrivilegesAndGetPID

Source/ThirdParty/WebRTC/5414/Include/base/mac/authorization_util.h, строка 58 · prototype

```
BASE_EXPORT OSStatus base::mac::ExecuteWithPrivilegesAndGetPID(AuthorizationRef authorization,const char * tool_path,AuthorizationFlags options,const char ** arguments,FILE ** pipe,pid_t * pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990652"></a>

## base::mac::ExecuteWithPrivilegesAndWait

Source/ThirdParty/WebRTC/5414/Include/base/mac/authorization_util.h, строка 71 · prototype

```
BASE_EXPORT OSStatus base::mac::ExecuteWithPrivilegesAndWait(AuthorizationRef authorization,const char * tool_path,AuthorizationFlags options,const char ** arguments,FILE ** pipe,int * exit_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990653"></a>

## base::mac::GetBackupExclusion

Source/ThirdParty/WebRTC/5414/Include/base/mac/backup_util.h, строка 18 · prototype

```
BASE_EXPORT bool base::mac::GetBackupExclusion(const FilePath & file_path)
```

Комментарий исходника

```
Returns true if the file or directory at `file_path` is excluded from
OS-managed backups.
```

<a id="sym-1990654"></a>

## base::mac::SetBackupExclusion

Source/ThirdParty/WebRTC/5414/Include/base/mac/backup_util.h, строка 22 · prototype

```
BASE_EXPORT bool base::mac::SetBackupExclusion(const FilePath & file_path)
```

Комментарий исходника

```
Excludes the file or directory given by `file_path` from OS-managed backups.
Returns true when successful, and false when an error occurs.
```

<a id="sym-1990655"></a>

## base::mac::ClearBackupExclusion

Source/ThirdParty/WebRTC/5414/Include/base/mac/backup_util.h, строка 27 · prototype

```
BASE_EXPORT bool base::mac::ClearBackupExclusion(const FilePath & file_path)
```

Комментарий исходника

```
Allows the file or directory given by `file_path` to be included in
OS-managed backups. Returns true when successful, and false when an error
occurs.
```

<a id="sym-1990656"></a>

## base::mac::MainBundle

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 47 · prototype

```
BASE_EXPORT NSBundle * base::mac::MainBundle()
```

Комментарий исходника

```
Methods for retrieving the various bundles.
```

<a id="sym-1990657"></a>

## base::mac::MainBundlePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 48 · prototype

```
BASE_EXPORT FilePath base::mac::MainBundlePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990658"></a>

## base::mac::OuterBundle

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 49 · prototype

```
BASE_EXPORT NSBundle * base::mac::OuterBundle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990659"></a>

## base::mac::OuterBundlePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 50 · prototype

```
BASE_EXPORT FilePath base::mac::OuterBundlePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990660"></a>

## base::mac::FrameworkBundle

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 51 · prototype

```
BASE_EXPORT NSBundle * base::mac::FrameworkBundle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990661"></a>

## base::mac::FrameworkBundlePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 52 · prototype

```
BASE_EXPORT FilePath base::mac::FrameworkBundlePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990662"></a>

## base::mac::SetOverrideOuterBundle

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 56 · prototype

```
BASE_EXPORT void base::mac::SetOverrideOuterBundle(NSBundle * bundle)
```

Комментарий исходника

```
Set the bundle that the preceding functions will return, overriding the
default values. Restore the default by passing in |nil|.
```

<a id="sym-1990663"></a>

## base::mac::SetOverrideFrameworkBundle

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 57 · prototype

```
BASE_EXPORT void base::mac::SetOverrideFrameworkBundle(NSBundle * bundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990664"></a>

## base::mac::SetOverrideOuterBundlePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 60 · prototype

```
BASE_EXPORT void base::mac::SetOverrideOuterBundlePath(const FilePath & file_path)
```

Комментарий исходника

```
Same as above but accepting a FilePath argument.
```

<a id="sym-1990665"></a>

## base::mac::SetOverrideFrameworkBundlePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/bundle_locations.h, строка 61 · prototype

```
BASE_EXPORT void base::mac::SetOverrideFrameworkBundlePath(const FilePath & file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990666"></a>

## base::DispatchSourceMach::DispatchSourceMach

Source/ThirdParty/WebRTC/5414/Include/base/mac/dispatch_source_mach.h, строка 34 · prototype

```
base::DispatchSourceMach::DispatchSourceMach(const DispatchSourceMach &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990667"></a>

## base::DispatchSourceMach::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/dispatch_source_mach.h, строка 35 · prototype

```
DispatchSourceMach & base::DispatchSourceMach::operator =(const DispatchSourceMach &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990668"></a>

## base::DispatchSourceMach::~DispatchSourceMach

Source/ThirdParty/WebRTC/5414/Include/base/mac/dispatch_source_mach.h, строка 39 · prototype

```
base::DispatchSourceMach::~DispatchSourceMach()
```

Комментарий исходника

```
Cancels the source and waits for it to become fully cancelled before
releasing the source.
```

<a id="sym-1990669"></a>

## base::DispatchSourceMach::Resume

Source/ThirdParty/WebRTC/5414/Include/base/mac/dispatch_source_mach.h, строка 43 · prototype

```
void base::DispatchSourceMach::Resume()
```

Комментарий исходника

```
Resumes the source. This must be called before any Mach messages will
be received.
```

<a id="sym-1990670"></a>

## base::DispatchSourceMach::queue

Source/ThirdParty/WebRTC/5414/Include/base/mac/dispatch_source_mach.h, строка 45 · function

```
dispatch_queue_t base::DispatchSourceMach::queue() const
```

Возвращает результат queue_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает queue_.get()
```

<a id="sym-1990671"></a>

## base::mac::AmIBundled

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 56 · prototype

```
BASE_EXPORT bool base::mac::AmIBundled()
```

Комментарий исходника

```
Returns true if the application is running from a bundle
```

<a id="sym-1990672"></a>

## base::mac::SetOverrideAmIBundled

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 57 · prototype

```
BASE_EXPORT void base::mac::SetOverrideAmIBundled(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990673"></a>

## base::mac::ClearAmIBundledCache

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 65 · prototype

```
BASE_EXPORT void base::mac::ClearAmIBundledCache()
```

Комментарий исходника

```
This is required because instantiating some tests requires checking the
directory structure, which sets the AmIBundled cache state. Individual tests
may or may not be bundled, and this would trip them up if the cache weren't
cleared. This should not be called from individual tests, just from test
instantiation code that gets a path from PathService.
```

<a id="sym-1990674"></a>

## base::mac::IsBackgroundOnlyProcess

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 69 · prototype

```
BASE_EXPORT bool base::mac::IsBackgroundOnlyProcess()
```

Комментарий исходника

```
Returns true if this process is marked as a "Background only process".
```

<a id="sym-1990675"></a>

## base::mac::PathForFrameworkBundleResource

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 72 · prototype

```
BASE_EXPORT FilePath base::mac::PathForFrameworkBundleResource(CFStringRef resourceName)
```

Комментарий исходника

```
Returns the path to a resource within the framework bundle.
```

<a id="sym-1990676"></a>

## base::mac::CreatorCodeForCFBundleRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 75 · prototype

```
OSType base::mac::CreatorCodeForCFBundleRef(CFBundleRef bundle)
```

Комментарий исходника

```
Returns the creator code associated with the CFBundleRef at bundle.
```

<a id="sym-1990677"></a>

## base::mac::CreatorCodeForApplication

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 83 · prototype

```
BASE_EXPORT OSType base::mac::CreatorCodeForApplication()
```

Комментарий исходника

```
Returns the creator code associated with this application, by calling
CreatorCodeForCFBundleRef for the application's main bundle.  If this
information cannot be determined, returns kUnknownType ('????').  This
does not respect the override app bundle because it's based on CFBundle
instead of NSBundle, and because callers probably don't want the override
app bundle's creator code anyway.
```

<a id="sym-1990678"></a>

## base::mac::GetSearchPathDirectory

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 88 · prototype

```
BASE_EXPORT bool base::mac::GetSearchPathDirectory(NSSearchPathDirectory directory,NSSearchPathDomainMask domain_mask,FilePath * result)
```

Комментарий исходника

```
Searches for directories for the given key in only the given |domain_mask|.
If found, fills result (which must always be non-NULL) with the
first found directory and returns true.  Otherwise, returns false.
```

<a id="sym-1990679"></a>

## base::mac::GetLocalDirectory

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 95 · prototype

```
BASE_EXPORT bool base::mac::GetLocalDirectory(NSSearchPathDirectory directory,FilePath * result)
```

Комментарий исходника

```
Searches for directories for the given key in only the local domain.
If found, fills result (which must always be non-NULL) with the
first found directory and returns true.  Otherwise, returns false.
```

<a id="sym-1990680"></a>

## base::mac::GetUserDirectory

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 101 · prototype

```
BASE_EXPORT bool base::mac::GetUserDirectory(NSSearchPathDirectory directory,FilePath * result)
```

Комментарий исходника

```
Searches for directories for the given key in only the user domain.
If found, fills result (which must always be non-NULL) with the
first found directory and returns true.  Otherwise, returns false.
```

<a id="sym-1990681"></a>

## base::mac::GetUserLibraryPath

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 105 · prototype

```
BASE_EXPORT FilePath base::mac::GetUserLibraryPath()
```

Комментарий исходника

```
Returns the ~/Library directory.
```

<a id="sym-1990682"></a>

## base::mac::GetAppBundlePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 112 · prototype

```
BASE_EXPORT FilePath base::mac::GetAppBundlePath(const FilePath & exec_name)
```

Комментарий исходника

```
Takes a path to an (executable) binary and tries to provide the path to an
application bundle containing it. It takes the outermost bundle that it can
find (so for "/Foo/Bar.app/.../Baz.app/..." it produces "/Foo/Bar.app").
|exec_name| - path to the binary
returns - path to the application bundle, or empty on error
```

<a id="sym-1990683"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 117 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFArray)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990684"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 118 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFBag)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990685"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 119 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFBoolean)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990686"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 120 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFData)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990687"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 121 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFDate)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990688"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 122 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFDictionary)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990689"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 123 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFNull)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990690"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 124 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFNumber)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990691"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 125 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFSet)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990692"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 126 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFString)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990693"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 127 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFURL)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990694"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 128 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CFUUID)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990695"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 130 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CGColor)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990696"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 132 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CTFont)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990697"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 133 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(CTRun)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990698"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 135 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(SecAccessControl)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990699"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 136 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(SecCertificate)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990700"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 137 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(SecKey)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990701"></a>

## base::mac::TYPE_NAME_FOR_CF_TYPE_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 138 · prototype

```
base::mac::TYPE_NAME_FOR_CF_TYPE_DECL(SecPolicy)
```

[Одноимённые определения макроса](macros.md#macro-1888)

<a id="sym-1990702"></a>

## base::mac::BaseBundleID

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 145 · prototype

```
BASE_EXPORT const char * base::mac::BaseBundleID()
```

Комментарий исходника

```
Returns the base bundle ID, which can be set by SetBaseBundleID but
defaults to a reasonable string. This never returns NULL. BaseBundleID
returns a pointer to static storage that must not be freed.
```

<a id="sym-1990703"></a>

## base::mac::SetBaseBundleID

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 149 · prototype

```
BASE_EXPORT void base::mac::SetBaseBundleID(const char * new_base_bundle_id)
```

Комментарий исходника

```
Sets the base bundle ID to override the default. The implementation will
make its own copy of new_base_bundle_id.
```

<a id="sym-1990704"></a>

## base::mac::CFCast

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 249 · prototype

```
T base::mac::CFCast(const CFTypeRef & cf_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990705"></a>

## base::mac::CFCastStrict

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 252 · prototype

```
T base::mac::CFCastStrict(const CFTypeRef & cf_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990706"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 261 · prototype

```
base::mac::CF_CAST_DECL(CFArray)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990707"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 262 · prototype

```
base::mac::CF_CAST_DECL(CFBag)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990708"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 263 · prototype

```
base::mac::CF_CAST_DECL(CFBoolean)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990709"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 264 · prototype

```
base::mac::CF_CAST_DECL(CFData)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990710"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 265 · prototype

```
base::mac::CF_CAST_DECL(CFDate)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990711"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 266 · prototype

```
base::mac::CF_CAST_DECL(CFDictionary)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990712"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 267 · prototype

```
base::mac::CF_CAST_DECL(CFNull)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990713"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 268 · prototype

```
base::mac::CF_CAST_DECL(CFNumber)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990714"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 269 · prototype

```
base::mac::CF_CAST_DECL(CFSet)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990715"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 270 · prototype

```
base::mac::CF_CAST_DECL(CFString)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990716"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 271 · prototype

```
base::mac::CF_CAST_DECL(CFURL)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990717"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 272 · prototype

```
base::mac::CF_CAST_DECL(CFUUID)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990718"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 274 · prototype

```
base::mac::CF_CAST_DECL(CGColor)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990719"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 276 · prototype

```
base::mac::CF_CAST_DECL(CTFont)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990720"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 277 · prototype

```
base::mac::CF_CAST_DECL(CTFontDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990721"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 278 · prototype

```
base::mac::CF_CAST_DECL(CTRun)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990722"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 280 · prototype

```
base::mac::CF_CAST_DECL(SecAccessControl)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990723"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 281 · prototype

```
base::mac::CF_CAST_DECL(SecCertificate)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990724"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 282 · prototype

```
base::mac::CF_CAST_DECL(SecKey)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990725"></a>

## base::mac::CF_CAST_DECL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 283 · prototype

```
base::mac::CF_CAST_DECL(SecPolicy)
```

[Одноимённые определения макроса](macros.md#macro-172)

<a id="sym-1990726"></a>

## base::mac::ObjCCast

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 312 · function

```
T * base::mac::ObjCCast(id objc_val)
```

AST с фрагментами · строки 312–317

```
313 Если ([objc_val isKindOfClass:[T class]]) { return reinterpret_cast<T*>(objc_val); }
316   Возвращает nil
```

<a id="sym-1990727"></a>

## base::mac::ObjCCastStrict

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 320 · function

```
T * base::mac::ObjCCastStrict(id objc_val)
```

AST · строки 320–324

```
321 Объявляет — T* rv = ObjCCast<T>(objc_val);
322 Вызывает DCHECK(objc_val == nil || rv)
323 Возвращает rv
```

<a id="sym-1990728"></a>

## base::mac::GetValueFromDictionaryErrorMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 330 · prototype

```
BASE_EXPORT std::string base::mac::GetValueFromDictionaryErrorMessage(CFStringRef key,const std::string & expected_type,CFTypeRef value)
```

Комментарий исходника

```
Helper function for GetValueFromDictionary to create the error message
that appears when a type mismatch is encountered.
```

<a id="sym-1990729"></a>

## base::mac::GetValueFromDictionary

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 336 · function

```
T base::mac::GetValueFromDictionary(CFDictionaryRef dict,CFStringRef key)
```

AST · строки 336–348

```
337 Объявляет — CFTypeRef value = CFDictionaryGetValue(dict, key);
338 Объявляет — T value_specific = CFCast<T>(value);
340 Если (value && !value_specific)
341   Объявляет — std::string expected_type = TypeNameForCFType(value_specific);
342   Операция — DLOG(WARNING) << GetValueFromDictionaryErrorMessage(key, expected_type, value)
347 Возвращает value_specific
```

<a id="sym-1990730"></a>

## base::mac::FilePathToNSURL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 351 · prototype

```
BASE_EXPORT NSURL * base::mac::FilePathToNSURL(const FilePath & path)
```

Комментарий исходника

```
Converts |path| to an autoreleased NSURL. Returns nil if |path| is empty.
```

<a id="sym-1990731"></a>

## base::mac::FilePathToNSString

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 354 · prototype

```
BASE_EXPORT NSString * base::mac::FilePathToNSString(const FilePath & path)
```

Комментарий исходника

```
Converts |path| to an autoreleased NSString. Returns nil if |path| is empty.
```

<a id="sym-1990732"></a>

## base::mac::NSStringToFilePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 357 · prototype

```
BASE_EXPORT FilePath base::mac::NSStringToFilePath(NSString * str)
```

Комментарий исходника

```
Converts |str| to a FilePath. Returns an empty path if |str| is nil.
```

<a id="sym-1990733"></a>

## base::mac::NSURLToFilePath

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 361 · prototype

```
BASE_EXPORT FilePath base::mac::NSURLToFilePath(NSURL * url)
```

Комментарий исходника

```
Converts |url| to a FilePath. Returns an empty path if |url| is nil or if
|url| is not of scheme "file".
```

<a id="sym-1990734"></a>

## base::mac::FilePathToCFURL

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 367 · prototype

```
BASE_EXPORT base::ScopedCFTypeRef<CFURLRef> base::mac::FilePathToCFURL(const FilePath & path)
```

Комментарий исходника

```
Converts a non-null |path| to a CFURLRef. |path| must not be empty.

This function only uses manually-owned resources, so it does not depend on an
NSAutoreleasePool being set up on the current thread.
```

<a id="sym-1990735"></a>

## base::mac::CFRangeToNSRange

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 374 · prototype

```
BASE_EXPORT bool base::mac::CFRangeToNSRange(CFRange range,NSRange * range_out)
```

Комментарий исходника

```
Converts |range| to an NSRange, returning the new range in |range_out|.
Returns true if conversion was successful, false if the values of |range|
could not be converted to NSUIntegers.
```

<a id="sym-1990736"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 385 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,const CFErrorRef err)
```

Комментарий исходника

```
Stream operations for CFTypes. They can be used with NSTypes as well
by using the NSToCFCast methods above.
e.g. LOG(INFO) << base::mac::NSToCFCast(@"foo");
Operator << can not be overloaded for ObjectiveC types as the compiler
can not distinguish between overloads for id with overloads for void*.
```

<a id="sym-1990737"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 387 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,const CFStringRef str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990738"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 389 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,CFRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990739"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 392 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990740"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 393 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,NSRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990741"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 394 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,SEL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990742"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 397 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,NSPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990743"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 398 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,NSRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990744"></a>

## operator <<

Source/ThirdParty/WebRTC/5414/Include/base/mac/foundation_util.h, строка 399 · prototype

```
BASE_EXPORT std::ostream & operator <<(std::ostream & o,NSSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990745"></a>

## base::mac::OpenApplicationWithPath

Source/ThirdParty/WebRTC/5414/Include/base/mac/launch_services_util.h, строка 21 · prototype

```
BASE_EXPORT NSRunningApplication * base::mac::OpenApplicationWithPath(const FilePath & bundle_path,const CommandLine & command_line,NSWorkspaceLaunchOptions launch_options)
```

Комментарий исходника

```
Launches the application bundle at |bundle_path|, passing argv[1..] from
|command_line| as command line arguments if the app isn't already running.
|launch_options| are passed directly to
-[NSWorkspace launchApplicationAtURL:options:configuration:error:].
Returns a non-nil NSRunningApplication if the app was successfully launched.
```

<a id="sym-1990746"></a>

## base::mac::OpenApplicationWithPathAndURLs

Source/ThirdParty/WebRTC/5414/Include/base/mac/launch_services_util.h, строка 32 · prototype

```
BASE_EXPORT NSRunningApplication * base::mac::OpenApplicationWithPathAndURLs(const FilePath & bundle_path,const CommandLine & command_line,const std::vector<std::string> & url_specs,NSWorkspaceLaunchOptions launch_options)
```

Комментарий исходника

```
Launches the application bundle at |bundle_path|, passing argv[1..] from
|command_line| as command line arguments if the app isn't already running,
and passing |urls| to the application as URLs to open.
|launch_options| are passed directly to
-[NSWorkspace openURLs:withApplicationAtURL:options:configuration:error:].
Returns a non-nil NSRunningApplication if the app was successfully launched.
```

<a id="sym-1990747"></a>

## base::mac::MessageForJob

Source/ThirdParty/WebRTC/5414/Include/base/mac/launchd.h, строка 22 · prototype

```
BASE_EXPORT launch_data_t base::mac::MessageForJob(const std::string & job_label,const char * operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990748"></a>

## base::mac::PIDForJob

Source/ThirdParty/WebRTC/5414/Include/base/mac/launchd.h, строка 28 · prototype

```
BASE_EXPORT pid_t base::mac::PIDForJob(const std::string & job_label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990749"></a>

## logging::DescriptionFromOSStatus

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_logging.h, строка 34 · prototype

```
BASE_EXPORT std::string logging::DescriptionFromOSStatus(OSStatus err)
```

Комментарий исходника

```
Returns a UTF8 description from an OS X Status error.
```

<a id="sym-1990750"></a>

## logging::OSStatusLogMessage::OSStatusLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_logging.h, строка 38 · prototype

```
logging::OSStatusLogMessage::OSStatusLogMessage(const char * file_path,int line,LogSeverity severity,OSStatus status)
```

Вхождение вызова · строки 38–41

```
38 В теле другой функции вызывается OSStatusLogMessage(const char* file_path, int line, LogSeverity severity, OSStatus status). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990751"></a>

## logging::OSStatusLogMessage::OSStatusLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_logging.h, строка 43 · prototype

```
logging::OSStatusLogMessage::OSStatusLogMessage(const OSStatusLogMessage &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990752"></a>

## logging::OSStatusLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_logging.h, строка 44 · prototype

```
OSStatusLogMessage & logging::OSStatusLogMessage::operator =(const OSStatusLogMessage &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990753"></a>

## base::mac::GetSRGBColorSpace

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 24 · prototype

```
BASE_EXPORT CGColorSpaceRef base::mac::GetSRGBColorSpace()
```

Комментарий исходника

```
Returns an sRGB color space.  The return value is a static value; do not
release it!
```

<a id="sym-1990754"></a>

## base::mac::GetGenericRGBColorSpace

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 28 · prototype

```
BASE_EXPORT CGColorSpaceRef base::mac::GetGenericRGBColorSpace()
```

Комментарий исходника

```
Returns the generic RGB color space. The return value is a static value; do
not release it!
```

<a id="sym-1990755"></a>

## base::mac::GetSystemColorSpace

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 32 · prototype

```
BASE_EXPORT CGColorSpaceRef base::mac::GetSystemColorSpace()
```

Комментарий исходника

```
Returns the color space being used by the main display.  The return value
is a static value; do not release it!
```

<a id="sym-1990756"></a>

## base::mac::AddToLoginItems

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 40 · prototype

```
BASE_EXPORT void base::mac::AddToLoginItems(const FilePath & app_bundle_file_path,bool hide_on_startup)
```

Комментарий исходника

```
Adds the specified application to the set of Login Items with specified
"hide" flag. This has the same effect as adding/removing the application in
SystemPreferences->Accounts->LoginItems or marking Application in the Dock
as "Options->Open on Login".
Does nothing if the application is already set up as Login Item with
specified hide flag.
```

<a id="sym-1990757"></a>

## base::mac::RemoveFromLoginItems

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 44 · prototype

```
BASE_EXPORT void base::mac::RemoveFromLoginItems(const FilePath & app_bundle_file_path)
```

Комментарий исходника

```
Removes the specified application from the list of Login Items.
```

<a id="sym-1990758"></a>

## base::mac::WasLaunchedAsLoginOrResumeItem

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 48 · prototype

```
BASE_EXPORT bool base::mac::WasLaunchedAsLoginOrResumeItem()
```

Комментарий исходника

```
Returns true if the current process was automatically launched as a
'Login Item' or via Lion's Resume. Used to suppress opening windows.
```

<a id="sym-1990759"></a>

## base::mac::WasLaunchedAsLoginItemRestoreState

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 54 · prototype

```
BASE_EXPORT bool base::mac::WasLaunchedAsLoginItemRestoreState()
```

Комментарий исходника

```
Returns true if the current process was automatically launched as a
'Login Item' or via Resume, and the 'Reopen windows when logging back in'
checkbox was selected by the user.  This indicates that the previous
session should be restored.
```

<a id="sym-1990760"></a>

## base::mac::WasLaunchedAsHiddenLoginItem

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 58 · prototype

```
BASE_EXPORT bool base::mac::WasLaunchedAsHiddenLoginItem()
```

Комментарий исходника

```
Returns true if the current process was automatically launched as a
'Login Item' with 'hide on startup' flag. Used to suppress opening windows.
```

<a id="sym-1990761"></a>

## base::mac::RemoveQuarantineAttribute

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 62 · prototype

```
BASE_EXPORT bool base::mac::RemoveQuarantineAttribute(const FilePath & file_path)
```

Комментарий исходника

```
Remove the quarantine xattr from the given file. Returns false if there was
an error, or true otherwise.
```

<a id="sym-1990762"></a>

## base::mac::internal::MacOSVersion

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 70 · prototype

```
BASE_EXPORT int base::mac::internal::MacOSVersion()
```

Комментарий исходника

```
Returns the system's macOS major and minor version numbers combined into an
integer value. For example, for macOS Sierra this returns 1012, and for macOS
Big Sur it returns 1100. Note that the accuracy returned by this function is
as granular as the major version number of Darwin.
```

<a id="sym-1990763"></a>

## base::mac::IsOSLaterThan13_DontCallThis

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 164 · function

```
base::mac::IsOSLaterThan13_DontCallThis()
```

AST · строки 164–166

```
165 Возвращает !IsAtMostOS13()
```

<a id="sym-1990764"></a>

## base::mac::GetCPUType

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 175 · prototype

```
BASE_EXPORT CPUType base::mac::GetCPUType()
```

Комментарий исходника

```
Returns the type of CPU this is being executed on.
```

<a id="sym-1990765"></a>

## base::mac::GetModelIdentifier

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 180 · prototype

```
BASE_EXPORT std::string base::mac::GetModelIdentifier()
```

Комментарий исходника

```
Retrieve the system's model identifier string from the IOKit registry:
for example, "MacPro4,1", "MacBookPro6,1". Returns empty string upon
failure.
```

<a id="sym-1990766"></a>

## base::mac::ParseModelIdentifier

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 184 · prototype

```
BASE_EXPORT bool base::mac::ParseModelIdentifier(const std::string & ident,std::string * type,int32_t * major,int32_t * minor)
```

Комментарий исходника

```
Parse a model identifier string; for example, into ("MacBookPro", 6, 1).
If any error occurs, none of the input pointers are touched.
```

<a id="sym-1990767"></a>

## base::mac::GetOSDisplayName

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 195 · prototype

```
BASE_EXPORT std::string base::mac::GetOSDisplayName()
```

Комментарий исходника

```
Returns an OS name + version string. e.g.:

"macOS Version 10.14.3 (Build 18D109)"

Parts of this string change based on OS locale, so it's only useful for
displaying to the user.
```

<a id="sym-1990768"></a>

## base::mac::GetPlatformSerialNumber

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 198 · prototype

```
BASE_EXPORT std::string base::mac::GetPlatformSerialNumber()
```

Комментарий исходника

```
Returns the serial number of the macOS device.
```

<a id="sym-1990769"></a>

## base::mac::OpenSystemSettingsPane

Source/ThirdParty/WebRTC/5414/Include/base/mac/mac_util.h, строка 245 · prototype

```
BASE_EXPORT void base::mac::OpenSystemSettingsPane(SystemSettingsPane pane)
```

Комментарий исходника

```
Opens the specified System Settings pane. If the specified subpane does not
exist on the release of macOS that is running, the parent pane will open
instead.
```

<a id="sym-1990770"></a>

## logging::MachLogMessage::MachLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_logging.h, строка 37 · prototype

```
logging::MachLogMessage::MachLogMessage(const char * file_path,int line,LogSeverity severity,mach_error_t mach_err)
```

Вхождение вызова · строки 37–40

```
37 В теле другой функции вызывается MachLogMessage(const char* file_path, int line, LogSeverity severity, mach_error_t mach_err). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990771"></a>

## logging::MachLogMessage::MachLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_logging.h, строка 42 · prototype

```
logging::MachLogMessage::MachLogMessage(const MachLogMessage &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990772"></a>

## logging::MachLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_logging.h, строка 43 · prototype

```
MachLogMessage & logging::MachLogMessage::operator =(const MachLogMessage &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990773"></a>

## logging::BootstrapLogMessage::BootstrapLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_logging.h, строка 106 · prototype

```
logging::BootstrapLogMessage::BootstrapLogMessage(const char * file_path,int line,LogSeverity severity,kern_return_t bootstrap_err)
```

Вхождение вызова · строки 106–109

```
106 В теле другой функции вызывается BootstrapLogMessage(const char* file_path, int line, LogSeverity severity, kern_return_t bootstrap_err). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990774"></a>

## logging::BootstrapLogMessage::BootstrapLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_logging.h, строка 111 · prototype

```
logging::BootstrapLogMessage::BootstrapLogMessage(const BootstrapLogMessage &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990775"></a>

## logging::BootstrapLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_logging.h, строка 112 · prototype

```
BootstrapLogMessage & logging::BootstrapLogMessage::operator =(const BootstrapLogMessage &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990776"></a>

## base::MachRendezvousPort::MachRendezvousPort

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 47 · prototype

```
base::MachRendezvousPort::MachRendezvousPort()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990777"></a>

## base::MachRendezvousPort::MachRendezvousPort

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 49 · prototype

```
base::MachRendezvousPort::MachRendezvousPort(mach_port_t name,mach_msg_type_name_t disposition)
```

Комментарий исходника

```
Creates a rendezvous port that allows specifying the specific disposition.
```

<a id="sym-1990778"></a>

## base::MachRendezvousPort::MachRendezvousPort

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 51 · prototype

```
base::MachRendezvousPort::MachRendezvousPort(mac::ScopedMachSendRight send_right)
```

Комментарий исходника

```
Creates a rendezvous port for MACH_MSG_TYPE_MOVE_SEND.
```

<a id="sym-1990779"></a>

## base::MachRendezvousPort::MachRendezvousPort

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 53 · prototype

```
base::MachRendezvousPort::MachRendezvousPort(mac::ScopedMachReceiveRight receive_right)
```

Комментарий исходника

```
Creates a rendezvous port for MACH_MSG_TYPE_MOVE_RECEIVE.
```

<a id="sym-1990780"></a>

## base::MachRendezvousPort::~MachRendezvousPort

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 59 · prototype

```
base::MachRendezvousPort::~MachRendezvousPort()
```

Комментарий исходника

```
Note that the destructor does not call Destroy() explicitly.
To avoid leaking ports, either use dispositions that create rights during
transit (MAKE or COPY), or use base::LaunchProcess, which will destroy
rights on failure.
```

<a id="sym-1990781"></a>

## base::MachRendezvousPort::Destroy

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 62 · prototype

```
void base::MachRendezvousPort::Destroy()
```

Комментарий исходника

```
Destroys the Mach port right type conveyed |disposition| named by |name|.
```

<a id="sym-1990782"></a>

## base::MachRendezvousPort::name

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 64 · function

```
mach_port_t base::MachRendezvousPort::name() const
```

AST · строки 64–64

```
64 Возвращает name_
```

<a id="sym-1990783"></a>

## base::MachRendezvousPort::disposition

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 66 · function

```
mach_msg_type_name_t base::MachRendezvousPort::disposition() const
```

AST · строки 66–66

```
66 Возвращает disposition_
```

<a id="sym-1990784"></a>

## base::MachPortRendezvousServer::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 86 · prototype

```
MachPortRendezvousServer * base::MachPortRendezvousServer::GetInstance()
```

Комментарий исходника

```
Returns the instance of the server. Upon the first call to this method,
the server is created, which registers an endpoint in the Mach bootstrap
namespace.
```

<a id="sym-1990785"></a>

## base::MachPortRendezvousServer::MachPortRendezvousServer

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 88 · prototype

```
base::MachPortRendezvousServer::MachPortRendezvousServer(const MachPortRendezvousServer &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990786"></a>

## base::MachPortRendezvousServer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 89 · prototype

```
MachPortRendezvousServer & base::MachPortRendezvousServer::operator =(const MachPortRendezvousServer &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990787"></a>

## base::MachPortRendezvousServer::RegisterPortsForPid

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 96 · prototype

```
void base::MachPortRendezvousServer::RegisterPortsForPid(pid_t pid,const MachPortsForRendezvous & ports)
```

Комментарий исходника

```
Registers a collection of Mach ports |ports| to be acquirable by the
process known by |pid|. This cannot be called again for the same |pid|
until the process known by |pid| has either acquired the ports or died.

This must be called with the lock from GetLock() held.
```

<a id="sym-1990788"></a>

## base::MachPortRendezvousServer::GetLock

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 105 · function

```
Lock & base::MachPortRendezvousServer::GetLock()
```

Границы Ctags · строки 105–105

```
105 Возвращает lock_
```

<a id="sym-1990789"></a>

## base::MachPortRendezvousServer::ClientData::ClientData

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 112 · prototype

```
base::MachPortRendezvousServer::ClientData::ClientData(ScopedDispatchObject<dispatch_source_t> exit_watcher,MachPortsForRendezvous ports)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990790"></a>

## base::MachPortRendezvousServer::ClientData::ClientData

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 114 · prototype

```
base::MachPortRendezvousServer::ClientData::ClientData(ClientData &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990791"></a>

## base::MachPortRendezvousServer::ClientData::~ClientData

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 115 · prototype

```
base::MachPortRendezvousServer::ClientData::~ClientData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990792"></a>

## base::MachPortRendezvousServer::MachPortRendezvousServer

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 124 · prototype

```
base::MachPortRendezvousServer::MachPortRendezvousServer()
```

Вхождение вызова · строки 124–124

```
124 В теле другой функции вызывается MachPortRendezvousServer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990793"></a>

## base::MachPortRendezvousServer::~MachPortRendezvousServer

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 125 · prototype

```
base::MachPortRendezvousServer::~MachPortRendezvousServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990794"></a>

## base::MachPortRendezvousServer::HandleRequest

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 129 · prototype

```
void base::MachPortRendezvousServer::HandleRequest()
```

Комментарий исходника

```
The server-side Mach message handler. Called by |dispatch_source_| when a
message is received.
```

<a id="sym-1990795"></a>

## base::MachPortRendezvousServer::PortsForPid

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 135 · prototype

```
MachPortsForRendezvous base::MachPortRendezvousServer::PortsForPid(pid_t pid)
```

Комментарий исходника

```
Returns the registered collection of ports for the specified |pid|. An
empty collection indicates no ports were found, as it is invalid to
register with an empty collection. This claims the collection of ports
and removes the entry from |client_data_|.
```

<a id="sym-1990796"></a>

## base::MachPortRendezvousServer::CreateReplyMessage

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 139 · prototype

```
std::unique_ptr<uint8_t[]> base::MachPortRendezvousServer::CreateReplyMessage(mach_port_t reply_port,const MachPortsForRendezvous & ports)
```

Комментарий исходника

```
Returns a buffer containing a well-formed Mach message, destined for
|reply_port| containing descriptors for the specified |ports|.
```

<a id="sym-1990797"></a>

## base::MachPortRendezvousServer::OnClientExited

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 146 · prototype

```
void base::MachPortRendezvousServer::OnClientExited(pid_t pid)
```

Комментарий исходника

```
Called by the ClientData::exit_watcher dispatch sources when a process
for which ports have been registered exits. This releases port rights
that are strongly owned, in the event that the child has not claimed them.
```

<a id="sym-1990798"></a>

## base::MachPortRendezvousServer::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 157 · prototype

```
std::map<pid_t,ClientData> client_data_ base::MachPortRendezvousServer::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Association of pid-to-ports.
```

<a id="sym-1990799"></a>

## base::MachPortRendezvousClient::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 169 · prototype

```
MachPortRendezvousClient * base::MachPortRendezvousClient::GetInstance()
```

Комментарий исходника

```
Connects to the MachPortRendezvousServer and requests any registered Mach
ports. This only performs the rendezvous once. Subsequent calls to this
method return the same instance. If the rendezvous fails, which can happen
if the server is not available, this returns null. Acquiring zero ports
from the exchange is not considered a failure.
```

<a id="sym-1990800"></a>

## base::MachPortRendezvousClient::MachPortRendezvousClient

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 171 · prototype

```
base::MachPortRendezvousClient::MachPortRendezvousClient(const MachPortRendezvousClient &)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990801"></a>

## base::MachPortRendezvousClient::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 172 · prototype

```
MachPortRendezvousClient & base::MachPortRendezvousClient::operator =(const MachPortRendezvousClient &)
```

Явное объявление · строки 172–172

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990802"></a>

## base::MachPortRendezvousClient::TakeSendRight

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 178 · prototype

```
mac::ScopedMachSendRight base::MachPortRendezvousClient::TakeSendRight(MachPortsForRendezvous::key_type key)
```

Комментарий исходника

```
Returns the Mach send right that was registered with |key|. If no such
right exists, or it was already taken, returns an invalid right. Safe to
call from any thread. DCHECKs if the right referenced by |key| is not a
send or send-once right.
```

<a id="sym-1990803"></a>

## base::MachPortRendezvousClient::TakeReceiveRight

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 184 · prototype

```
mac::ScopedMachReceiveRight base::MachPortRendezvousClient::TakeReceiveRight(MachPortsForRendezvous::key_type key)
```

Комментарий исходника

```
Returns the Mach receive right that was registered with |key|. If no such
right exists, or it was already taken, returns an invalid right. Safe to
call from any thread. DCHECKs if the right referenced by |key| is not a
receive right.
```

<a id="sym-1990804"></a>

## base::MachPortRendezvousClient::GetPortCount

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 190 · prototype

```
size_t base::MachPortRendezvousClient::GetPortCount()
```

Комментарий исходника

```
Returns the number of ports in the client. After PerformRendezvous(), this
reflects the number of ports acquired. But as rights are taken, this
only reflects the number of remaining rights.
```

<a id="sym-1990805"></a>

## base::MachPortRendezvousClient::GetBootstrapName

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 193 · prototype

```
std::string base::MachPortRendezvousClient::GetBootstrapName()
```

Комментарий исходника

```
Returns the name of the server to look up in the bootstrap namespace.
```

<a id="sym-1990806"></a>

## base::MachPortRendezvousClient::MachPortRendezvousClient

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 196 · prototype

```
base::MachPortRendezvousClient::MachPortRendezvousClient()
```

Вхождение вызова · строки 196–196

```
196 В теле другой функции вызывается MachPortRendezvousClient(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990807"></a>

## base::MachPortRendezvousClient::~MachPortRendezvousClient

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 197 · prototype

```
base::MachPortRendezvousClient::~MachPortRendezvousClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990808"></a>

## base::MachPortRendezvousClient::AcquirePorts

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 201 · prototype

```
bool base::MachPortRendezvousClient::AcquirePorts()
```

Комментарий исходника

```
Helper method to look up the server in the bootstrap namespace and send
the acquisition request message.
```

<a id="sym-1990809"></a>

## base::MachPortRendezvousClient::SendRequest

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 204 · prototype

```
bool base::MachPortRendezvousClient::SendRequest(mac::ScopedMachSendRight server_port)
```

Комментарий исходника

```
Sends the actual IPC message to |server_port| and parses the reply.
```

<a id="sym-1990810"></a>

## base::MachPortRendezvousClient::PortForKey

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 210 · prototype

```
MachRendezvousPort base::MachPortRendezvousClient::PortForKey(MachPortsForRendezvous::key_type key)
```

Комментарий исходника

```
Returns a MachRendezvousPort for a given key and removes it from the
|ports_| map. If an entry does not exist for that key, then a
MachRendezvousPort with MACH_PORT_NULL is returned.
```

<a id="sym-1990811"></a>

## base::MachPortRendezvousClient::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/mac/mach_port_rendezvous.h, строка 214 · prototype

```
MachPortsForRendezvous ports_ base::MachPortRendezvousClient::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
The collection of ports that was acquired.
```

<a id="sym-1990812"></a>

## base::mac::DisableOSCrashDumps

Source/ThirdParty/WebRTC/5414/Include/base/mac/os_crash_dumps.h, строка 16 · prototype

```
BASE_EXPORT void base::mac::DisableOSCrashDumps()
```

Комментарий исходника

```
On Mac OS X, it can take a really long time for the OS crash handler to
process a Chrome crash when debugging symbols are available.  This
translates into a long wait until the process actually dies.  This call
disables Apple Crash Reporter entirely.
```

<a id="sym-1990813"></a>

## base::mac::ScopedAEDesc::ScopedAEDesc

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_aedesc.h, строка 22 · function

```
base::mac::ScopedAEDesc::ScopedAEDesc()
```

Передаёт управление AECreateDesc с аргументами typeNull, NULL, 0, &desc_. Сам вызов записан как отдельная инструкция.

AST · строки 22–24

```
23 Вызывает AECreateDesc(typeNull, NULL, 0, &desc_)
```

<a id="sym-1990814"></a>

## base::mac::ScopedAEDesc::ScopedAEDesc

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_aedesc.h, строка 26 · prototype

```
base::mac::ScopedAEDesc::ScopedAEDesc(const ScopedAEDesc &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990815"></a>

## base::mac::ScopedAEDesc::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_aedesc.h, строка 27 · prototype

```
ScopedAEDesc & base::mac::ScopedAEDesc::operator =(const ScopedAEDesc &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990816"></a>

## base::mac::ScopedAEDesc::~ScopedAEDesc

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_aedesc.h, строка 29 · function

```
base::mac::ScopedAEDesc::~ScopedAEDesc()
```

Передаёт управление AEDisposeDesc с аргументами &desc_. Сам вызов записан как отдельная инструкция.

AST · строки 29–31

```
30 Вызывает AEDisposeDesc(&desc_)
```

<a id="sym-1990817"></a>

## base::mac::ScopedAEDesc::operator const AEDescType*

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_aedesc.h, строка 34 · function

```
base::mac::ScopedAEDesc::operator const AEDescType*()
```

Применяет унарный оператор & к desc_ и возвращает результат.

Границы Ctags · строки 34–36

```
35 Возвращает &desc_
```

<a id="sym-1990818"></a>

## base::mac::ScopedAEDesc::OutPointer

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_aedesc.h, строка 39 · function

```
AEDescType * base::mac::ScopedAEDesc::OutPointer()
```

Применяет унарный оператор & к desc_ и возвращает результат.

AST · строки 39–41

```
40 Возвращает &desc_
```

<a id="sym-1990819"></a>

## base::mac::ScopedAuthorizationRef::ScopedAuthorizationRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 19 · function

```
base::mac::ScopedAuthorizationRef::ScopedAuthorizationRef(AuthorizationRef authorization=NULL)
```

AST · строки 19–21

```
20 Инициализирует — : authorization_(authorization)
20 Пустое тело функции.
```

<a id="sym-1990820"></a>

## base::mac::ScopedAuthorizationRef::ScopedAuthorizationRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 23 · prototype

```
base::mac::ScopedAuthorizationRef::ScopedAuthorizationRef(const ScopedAuthorizationRef &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990821"></a>

## base::mac::ScopedAuthorizationRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 24 · prototype

```
ScopedAuthorizationRef & base::mac::ScopedAuthorizationRef::operator =(const ScopedAuthorizationRef &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990822"></a>

## base::mac::ScopedAuthorizationRef::~ScopedAuthorizationRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 26 · function

```
base::mac::ScopedAuthorizationRef::~ScopedAuthorizationRef()
```

AST · строки 26–30

```
27 Если (authorization_)
28   Вызывает FreeInternal()
```

<a id="sym-1990823"></a>

## base::mac::ScopedAuthorizationRef::reset

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 32 · function

```
void base::mac::ScopedAuthorizationRef::reset(AuthorizationRef authorization=NULL)
```

AST · строки 32–39

```
33 Если (authorization_ != authorization)
34   Если (authorization_)
35     Вызывает FreeInternal()
37   Записывает в authorization_ значение authorization
```

<a id="sym-1990824"></a>

## base::mac::ScopedAuthorizationRef::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 41 · function

```
bool base::mac::ScopedAuthorizationRef::operator ==(AuthorizationRef that) const
```

Результат определяет оператор == для левого операнда authorization_ и правого операнда that.

AST · строки 41–43

```
42 Возвращает authorization_ == that
```

<a id="sym-1990825"></a>

## base::mac::ScopedAuthorizationRef::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 45 · function

```
bool base::mac::ScopedAuthorizationRef::operator !=(AuthorizationRef that) const
```

Результат определяет оператор != для левого операнда authorization_ и правого операнда that.

AST · строки 45–47

```
46 Возвращает authorization_ != that
```

<a id="sym-1990826"></a>

## base::mac::ScopedAuthorizationRef::operator AuthorizationRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 49 · function

```
base::mac::ScopedAuthorizationRef::operator AuthorizationRef() const
```

Границы Ctags · строки 49–51

```
50 Возвращает authorization_
```

<a id="sym-1990827"></a>

## base::mac::ScopedAuthorizationRef::get_pointer

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 53 · function

```
AuthorizationRef * base::mac::ScopedAuthorizationRef::get_pointer()
```

Применяет унарный оператор & к authorization_ и возвращает результат.

AST · строки 53–53

```
53 Возвращает &authorization_
```

<a id="sym-1990828"></a>

## base::mac::ScopedAuthorizationRef::get

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 55 · function

```
AuthorizationRef base::mac::ScopedAuthorizationRef::get() const
```

AST · строки 55–57

```
56 Возвращает authorization_
```

<a id="sym-1990829"></a>

## base::mac::ScopedAuthorizationRef::swap

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 59 · function

```
void base::mac::ScopedAuthorizationRef::swap(ScopedAuthorizationRef & that)
```

AST · строки 59–63

```
60 Объявляет — AuthorizationRef temp = that.authorization_;
61 Записывает в that.authorization_ значение authorization_
62 Записывает в authorization_ значение temp
```

<a id="sym-1990830"></a>

## base::mac::ScopedAuthorizationRef::release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 68 · function

```
AuthorizationRef base::mac::ScopedAuthorizationRef::release()
```

AST · строки 68–72

```
69 Объявляет — AuthorizationRef temp = authorization_;
70 Записывает в authorization_ значение NULL
71 Возвращает temp
```

<a id="sym-1990831"></a>

## base::mac::ScopedAuthorizationRef::FreeInternal

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_authorizationref.h, строка 80 · prototype

```
void base::mac::ScopedAuthorizationRef::FreeInternal()
```

Комментарий исходника

```
Calling AuthorizationFree, defined in Security.framework, from an inline
function, results in link errors when linking dynamically with
libbase.dylib. So wrap the call in an un-inlined method. This method
doesn't check if |authorization_| is null; that check should be in the
inlined callers.
```

<a id="sym-1990832"></a>

## base::mac::internal::ScopedBlockTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_block.h, строка 22 · function

```
B base::mac::internal::ScopedBlockTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-1990833"></a>

## base::mac::internal::ScopedBlockTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_block.h, строка 23 · function

```
B base::mac::internal::ScopedBlockTraits::Retain(B block)
```

Возвращает результат Block_copy с аргументами block. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Block_copy(block)
```

<a id="sym-1990834"></a>

## base::mac::internal::ScopedBlockTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_block.h, строка 24 · function

```
void base::mac::internal::ScopedBlockTraits::Release(B block)
```

Передаёт управление Block_release с аргументами block. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Block_release(block)
```

<a id="sym-1990835"></a>

## base::mac::internal::ScopedCFFileDescriptorRefTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_cffiledescriptorref.h, строка 17 · function

```
CFFileDescriptorRef base::mac::internal::ScopedCFFileDescriptorRefTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 17–17

```
17 Возвращает nullptr
```

<a id="sym-1990836"></a>

## base::mac::internal::ScopedCFFileDescriptorRefTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_cffiledescriptorref.h, строка 18 · function

```
void base::mac::internal::ScopedCFFileDescriptorRefTraits::Free(CFFileDescriptorRef ref)
```

AST · строки 18–21

```
19 Вызывает CFFileDescriptorInvalidate(ref)
20 Вызывает CFRelease(ref)
```

<a id="sym-1990837"></a>

## base::internal::ScopedCFTypeRefTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_cftyperef.h, строка 32 · function

```
CFT base::internal::ScopedCFTypeRefTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-1990838"></a>

## base::internal::ScopedCFTypeRefTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_cftyperef.h, строка 33 · function

```
CFT base::internal::ScopedCFTypeRefTraits::Retain(CFT object)
```

AST · строки 33–36

```
34 Вызывает CFRetain(object)
35 Возвращает object
```

<a id="sym-1990839"></a>

## base::internal::ScopedCFTypeRefTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_cftyperef.h, строка 37 · function

```
void base::internal::ScopedCFTypeRefTraits::Release(CFT object)
```

Передаёт управление CFRelease с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает CFRelease(object)
```

<a id="sym-1990840"></a>

## base::internal::ScopedDispatchObjectTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_dispatch_object.h, строка 18 · function

```
T base::internal::ScopedDispatchObjectTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–18

```
18 Возвращает nullptr
```

<a id="sym-1990841"></a>

## base::internal::ScopedDispatchObjectTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_dispatch_object.h, строка 19 · function

```
T base::internal::ScopedDispatchObjectTraits::Retain(T object)
```

AST · строки 19–22

```
20 Вызывает dispatch_retain(object)
21 Возвращает object
```

<a id="sym-1990842"></a>

## base::internal::ScopedDispatchObjectTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_dispatch_object.h, строка 23 · function

```
void base::internal::ScopedDispatchObjectTraits::Release(T object)
```

Передаёт управление dispatch_release с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 23–25

```
24 Вызывает dispatch_release(object)
```

<a id="sym-1990843"></a>

## base::mac::internal::ScopedIONotificationPortRefTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ionotificationportref.h, строка 17 · function

```
IONotificationPortRef base::mac::internal::ScopedIONotificationPortRefTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 17–17

```
17 Возвращает nullptr
```

<a id="sym-1990844"></a>

## base::mac::internal::ScopedIONotificationPortRefTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ionotificationportref.h, строка 18 · function

```
void base::mac::internal::ScopedIONotificationPortRefTraits::Free(IONotificationPortRef object)
```

Передаёт управление IONotificationPortDestroy с аргументами object. Сам вызов записан как отдельная инструкция.

AST · строки 18–20

```
19 Вызывает IONotificationPortDestroy(object)
```

<a id="sym-1990845"></a>

## base::mac::internal::ScopedIOObjectTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ioobject.h, строка 18 · function

```
IOT base::mac::internal::ScopedIOObjectTraits::InvalidValue()
```

AST · строки 18–18

```
18 Возвращает IO_OBJECT_NULL
```

<a id="sym-1990846"></a>

## base::mac::internal::ScopedIOObjectTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ioobject.h, строка 19 · function

```
IOT base::mac::internal::ScopedIOObjectTraits::Retain(IOT iot)
```

AST · строки 19–22

```
20 Вызывает IOObjectRetain(iot)
21 Возвращает iot
```

<a id="sym-1990847"></a>

## base::mac::internal::ScopedIOObjectTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ioobject.h, строка 23 · function

```
void base::mac::internal::ScopedIOObjectTraits::Release(IOT iot)
```

Передаёт управление IOObjectRelease с аргументами iot. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает IOObjectRelease(iot)
```

<a id="sym-1990848"></a>

## base::mac::internal::ScopedIOPluginInterfaceTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ioplugininterface.h, строка 18 · function

```
T base::mac::internal::ScopedIOPluginInterfaceTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–18

```
18 Возвращает nullptr
```

<a id="sym-1990849"></a>

## base::mac::internal::ScopedIOPluginInterfaceTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ioplugininterface.h, строка 19 · function

```
T base::mac::internal::ScopedIOPluginInterfaceTraits::Retain(T t)
```

AST · строки 19–22

```
20 Вызывает (*t)->AddRef(t)
21 Возвращает t
```

<a id="sym-1990850"></a>

## base::mac::internal::ScopedIOPluginInterfaceTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_ioplugininterface.h, строка 23 · function

```
void base::mac::internal::ScopedIOPluginInterfaceTraits::Release(T t)
```

AST · строки 23–23

```
23 Вызывает (*t)->Release(t)
```

<a id="sym-1990851"></a>

## base::mac::internal::ScopedLaunchDataTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_launch_data.h, строка 22 · function

```
launch_data_t base::mac::internal::ScopedLaunchDataTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-1990852"></a>

## base::mac::internal::ScopedLaunchDataTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_launch_data.h, строка 23 · function

```
void base::mac::internal::ScopedLaunchDataTraits::Free(launch_data_t ldt)
```

Передаёт управление launch_data_free с аргументами ldt. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает launch_data_free(ldt)
```

<a id="sym-1990853"></a>

## base::ScopedMachMsgDestroy::ScopedMachMsgDestroy

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_msg_destroy.h, строка 18 · function

```
base::ScopedMachMsgDestroy::ScopedMachMsgDestroy(mach_msg_header_t * header)
```

AST · строки 18–18

```
18 Инициализирует — : header_(header)
18 Пустое тело функции.
```

<a id="sym-1990854"></a>

## base::ScopedMachMsgDestroy::ScopedMachMsgDestroy

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_msg_destroy.h, строка 20 · prototype

```
base::ScopedMachMsgDestroy::ScopedMachMsgDestroy(const ScopedMachMsgDestroy &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990855"></a>

## base::ScopedMachMsgDestroy::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_msg_destroy.h, строка 21 · prototype

```
ScopedMachMsgDestroy & base::ScopedMachMsgDestroy::operator =(const ScopedMachMsgDestroy &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990856"></a>

## base::ScopedMachMsgDestroy::~ScopedMachMsgDestroy

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_msg_destroy.h, строка 23 · function

```
base::ScopedMachMsgDestroy::~ScopedMachMsgDestroy()
```

AST · строки 23–27

```
24 Если (header_)
25   Вызывает mach_msg_destroy(header_)
```

<a id="sym-1990857"></a>

## base::ScopedMachMsgDestroy::Disarm

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_msg_destroy.h, строка 30 · function

```
void base::ScopedMachMsgDestroy::Disarm()
```

Выполняет присваивание header_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в header_ значение nullptr
```

<a id="sym-1990858"></a>

## base::mac::internal::SendRightTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 19 · function

```
mach_port_t base::mac::internal::SendRightTraits::InvalidValue()
```

AST · строки 19–21

```
20 Возвращает MACH_PORT_NULL
```

<a id="sym-1990859"></a>

## base::mac::internal::SendRightTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 23 · prototype

```
BASE_EXPORT void base::mac::internal::SendRightTraits::Free(mach_port_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990860"></a>

## base::mac::internal::ReceiveRightTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 27 · function

```
mach_port_t base::mac::internal::ReceiveRightTraits::InvalidValue()
```

AST · строки 27–29

```
28 Возвращает MACH_PORT_NULL
```

<a id="sym-1990861"></a>

## base::mac::internal::ReceiveRightTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 31 · prototype

```
BASE_EXPORT void base::mac::internal::ReceiveRightTraits::Free(mach_port_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990862"></a>

## base::mac::internal::PortSetTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 35 · function

```
mach_port_t base::mac::internal::PortSetTraits::InvalidValue()
```

AST · строки 35–37

```
36 Возвращает MACH_PORT_NULL
```

<a id="sym-1990863"></a>

## base::mac::internal::PortSetTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 39 · prototype

```
BASE_EXPORT void base::mac::internal::PortSetTraits::Free(mach_port_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990864"></a>

## base::mac::CreateMachPort

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 68 · prototype

```
BASE_EXPORT bool base::mac::CreateMachPort(ScopedMachReceiveRight * receive,ScopedMachSendRight * send,absl::optional<mach_port_msgcount_t> queue_limit=absl::nullopt)
```

Комментарий исходника

```
Constructs a Mach port receive right and places the result in |receive|.
If |send| is non-null, a send right will be created as well and stored
there. If |queue_limit| is specified, the receive right will be constructed
with the specified mpo_qlmit. Returns true on success and false on failure.
```

<a id="sym-1990865"></a>

## base::mac::RetainMachSendRight

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_port.h, строка 75 · prototype

```
BASE_EXPORT ScopedMachSendRight base::mac::RetainMachSendRight(mach_port_t port)
```

Комментарий исходника

```
Increases the user reference count for MACH_PORT_RIGHT_SEND by 1 and returns
a new scoper to manage the additional right.
```

<a id="sym-1990866"></a>

## base::mac::ScopedMachVM::ScopedMachVM

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 50 · function

```
base::mac::ScopedMachVM::ScopedMachVM(vm_address_t address=0,vm_size_t size=0)
```

AST · строки 50–54

```
51 Инициализирует — : address_(address), size_(size)
52 Вызывает DCHECK_EQ(address % PAGE_SIZE, 0u)
53 Вызывает DCHECK_EQ(size % PAGE_SIZE, 0u)
```

<a id="sym-1990867"></a>

## base::mac::ScopedMachVM::ScopedMachVM

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 56 · prototype

```
base::mac::ScopedMachVM::ScopedMachVM(const ScopedMachVM &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990868"></a>

## base::mac::ScopedMachVM::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 57 · prototype

```
ScopedMachVM & base::mac::ScopedMachVM::operator =(const ScopedMachVM &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990869"></a>

## base::mac::ScopedMachVM::~ScopedMachVM

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 59 · function

```
base::mac::ScopedMachVM::~ScopedMachVM()
```

AST · строки 59–63

```
60 Если (size_)
61   Вызывает vm_deallocate(mach_task_self(), address_, size_)
```

<a id="sym-1990870"></a>

## base::mac::ScopedMachVM::reset

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 69 · prototype

```
void base::mac::ScopedMachVM::reset(vm_address_t address=0,vm_size_t size=0)
```

Комментарий исходника

```
Resets the scoper to manage a new memory region. Both |address| and |size|
must be page-aligned. If the new region is a smaller subset of the
existing region (i.e. the new and old regions overlap), the non-
overlapping part of the old region is deallocated.
```

<a id="sym-1990871"></a>

## base::mac::ScopedMachVM::reset_unaligned

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 73 · prototype

```
void base::mac::ScopedMachVM::reset_unaligned(vm_address_t address,vm_size_t size)
```

Комментарий исходника

```
Like reset() but does not DCHECK that |address| and |size| are page-
aligned.
```

<a id="sym-1990872"></a>

## base::mac::ScopedMachVM::address

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 75 · function

```
vm_address_t base::mac::ScopedMachVM::address() const
```

AST · строки 75–77

```
76 Возвращает address_
```

<a id="sym-1990873"></a>

## base::mac::ScopedMachVM::size

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 79 · function

```
vm_size_t base::mac::ScopedMachVM::size() const
```

AST · строки 79–81

```
80 Возвращает size_
```

<a id="sym-1990874"></a>

## base::mac::ScopedMachVM::swap

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 83 · function

```
void base::mac::ScopedMachVM::swap(ScopedMachVM & that)
```

AST · строки 83–86

```
84 Вызывает std::swap(address_, that.address_)
85 Вызывает std::swap(size_, that.size_)
```

<a id="sym-1990875"></a>

## base::mac::ScopedMachVM::release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_mach_vm.h, строка 88 · function

```
void base::mac::ScopedMachVM::release()
```

AST · строки 88–91

```
89 Записывает в address_ значение 0
90 Записывает в size_ значение 0
```

<a id="sym-1990876"></a>

## base::mac::ScopedNSAutoreleasePool::ScopedNSAutoreleasePool

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsautorelease_pool.h, строка 27 · prototype

```
base::mac::ScopedNSAutoreleasePool::ScopedNSAutoreleasePool()
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается ScopedNSAutoreleasePool(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990877"></a>

## base::mac::ScopedNSAutoreleasePool::ScopedNSAutoreleasePool

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsautorelease_pool.h, строка 29 · prototype

```
base::mac::ScopedNSAutoreleasePool::ScopedNSAutoreleasePool(const ScopedNSAutoreleasePool &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990878"></a>

## base::mac::ScopedNSAutoreleasePool::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsautorelease_pool.h, строка 30 · prototype

```
ScopedNSAutoreleasePool & base::mac::ScopedNSAutoreleasePool::operator =(const ScopedNSAutoreleasePool &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990879"></a>

## base::mac::ScopedNSAutoreleasePool::~ScopedNSAutoreleasePool

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsautorelease_pool.h, строка 32 · prototype

```
base::mac::ScopedNSAutoreleasePool::~ScopedNSAutoreleasePool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990880"></a>

## base::mac::ScopedNSAutoreleasePool::Recycle

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsautorelease_pool.h, строка 38 · prototype

```
void base::mac::ScopedNSAutoreleasePool::Recycle()
```

Комментарий исходника

```
Clear out the pool in case its position on the stack causes it to be
alive for long periods of time (such as the entire length of the app).
Only use then when you're certain the items currently in the pool are
no longer needed.
```

<a id="sym-1990881"></a>

## base::internal::ScopedNSProtocolTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 50 · function

```
NST base::internal::ScopedNSProtocolTraits::InvalidValue()
```

AST · строки 50–50

```
50 Возвращает nil
```

<a id="sym-1990882"></a>

## base::internal::ScopedNSProtocolTraits::Retain

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 51 · function

```
NST base::internal::ScopedNSProtocolTraits::Retain(NST nst)
```

AST с фрагментами · строки 51–51

```
51 Возвращает [nst retain]
```

<a id="sym-1990883"></a>

## base::internal::ScopedNSProtocolTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 52 · function

```
void base::internal::ScopedNSProtocolTraits::Release(NST nst)
```

AST с фрагментами · строки 52–52

```
52 Фрагмент с неоднозначным синтаксисом — [nst release]
52 Операция — ;
```

<a id="sym-1990884"></a>

## base::scoped_nsprotocol::autorelease

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 65 · function

```
NST base::scoped_nsprotocol::autorelease()
```

AST с фрагментами · строки 65–65

```
65 Фрагмент с неоднозначным синтаксисом — return [this->release() autorelease];
```

<a id="sym-1990885"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 70 · function

```
void base::swap(scoped_nsprotocol<C> & p1,scoped_nsprotocol<C> & p2)
```

Передаёт управление p1.swap с аргументами p2. Сам вызов записан как отдельная инструкция.

AST · строки 70–72

```
71 Вызывает p1.swap(p2)
```

<a id="sym-1990886"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 75 · function

```
bool base::operator ==(C p1,const scoped_nsprotocol<C> & p2)
```

AST · строки 75–77

```
76 Возвращает p1 == p2.get()
```

<a id="sym-1990887"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_nsobject.h, строка 80 · function

```
bool base::operator !=(C p1,const scoped_nsprotocol<C> & p2)
```

AST · строки 80–82

```
81 Возвращает p1 != p2.get()
```

<a id="sym-1990888"></a>

## base::mac::ScopedObjCClassSwizzler::ScopedObjCClassSwizzler

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 20 · prototype

```
base::mac::ScopedObjCClassSwizzler::ScopedObjCClassSwizzler(Class target,Class source,SEL selector)
```

Комментарий исходника

```
Given two classes that each respond to |selector|, swap the implementations
of those methods.
```

<a id="sym-1990889"></a>

## base::mac::ScopedObjCClassSwizzler::ScopedObjCClassSwizzler

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 25 · prototype

```
base::mac::ScopedObjCClassSwizzler::ScopedObjCClassSwizzler(Class target,SEL original,SEL alternate)
```

Комментарий исходника

```
Given two selectors on the same class interface, |target| (e.g. via
inheritance or categories), swap the implementations of methods |original|
and |alternate|.
```

<a id="sym-1990890"></a>

## base::mac::ScopedObjCClassSwizzler::ScopedObjCClassSwizzler

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 27 · prototype

```
base::mac::ScopedObjCClassSwizzler::ScopedObjCClassSwizzler(const ScopedObjCClassSwizzler &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990891"></a>

## base::mac::ScopedObjCClassSwizzler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 28 · prototype

```
ScopedObjCClassSwizzler & base::mac::ScopedObjCClassSwizzler::operator =(const ScopedObjCClassSwizzler &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990892"></a>

## base::mac::ScopedObjCClassSwizzler::~ScopedObjCClassSwizzler

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 30 · prototype

```
base::mac::ScopedObjCClassSwizzler::~ScopedObjCClassSwizzler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990893"></a>

## base::mac::ScopedObjCClassSwizzler::GetOriginalImplementation

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 35 · prototype

```
IMP base::mac::ScopedObjCClassSwizzler::GetOriginalImplementation() const
```

Комментарий исходника

```
Return a callable function pointer for the replaced method. To call this
from the replacing function, the first two arguments should be |self| and
|_cmd|. These are followed by the (variadic) method arguments.
```

<a id="sym-1990894"></a>

## base::mac::ScopedObjCClassSwizzler::InvokeOriginal

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 41 · function

```
Ret base::mac::ScopedObjCClassSwizzler::InvokeOriginal(id receiver,SEL selector,Args...args) const
```

AST · строки 41–45

```
42 Объявляет — auto func = reinterpret_cast<Ret (*)(id, SEL, Args...)>( GetOriginalImplementation());
44 Возвращает func(receiver, selector, args...)
```

<a id="sym-1990895"></a>

## base::mac::ScopedObjCClassSwizzler::Init

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_objc_class_swizzler.h, строка 49 · prototype

```
void base::mac::ScopedObjCClassSwizzler::Init(Class target,Class source,SEL original,SEL alternate)
```

Комментарий исходника

```
Delegated constructor.
```

<a id="sym-1990896"></a>

## base::mac::ScopedSendingEvent::ScopedSendingEvent

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_sending_event.h, строка 31 · prototype

```
base::mac::ScopedSendingEvent::ScopedSendingEvent()
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается ScopedSendingEvent(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990897"></a>

## base::mac::ScopedSendingEvent::ScopedSendingEvent

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_sending_event.h, строка 33 · prototype

```
base::mac::ScopedSendingEvent::ScopedSendingEvent(const ScopedSendingEvent &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990898"></a>

## base::mac::ScopedSendingEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_sending_event.h, строка 34 · prototype

```
ScopedSendingEvent & base::mac::ScopedSendingEvent::operator =(const ScopedSendingEvent &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990899"></a>

## base::mac::ScopedSendingEvent::~ScopedSendingEvent

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_sending_event.h, строка 36 · prototype

```
base::mac::ScopedSendingEvent::~ScopedSendingEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990900"></a>

## base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 55 · function

```
base::ScopedTypeRef::ScopedTypeRef(element_type object=Traits::InvalidValue (),base::scoped_policy::OwnershipPolicy policy=base::scoped_policy::ASSUME)
```

AST · строки 55–61

```
58 Инициализирует — : object_(object)
59 Если (object_ && policy == base::scoped_policy::RETAIN)
60   Записывает в object_ значение Traits::Retain(object_)
```

<a id="sym-1990901"></a>

## base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 63 · function

```
base::ScopedTypeRef::ScopedTypeRef(const ScopedTypeRef<T,Traits> & that)
```

AST · строки 63–67

```
64 Инициализирует — : object_(that.object_)
65 Если (object_)
66   Записывает в object_ значение Traits::Retain(object_)
```

<a id="sym-1990902"></a>

## base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 71 · function

```
base::ScopedTypeRef::ScopedTypeRef(const ScopedTypeRef<R,RTraits> & that_as_subclass)
```

AST · строки 71–75

```
72 Инициализирует — : object_(that_as_subclass.get())
73 Если (object_)
74   Записывает в object_ значение Traits::Retain(object_)
```

<a id="sym-1990903"></a>

## base::ScopedTypeRef::ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 77 · function

```
base::ScopedTypeRef::ScopedTypeRef(ScopedTypeRef<T,Traits> && that)
```

AST · строки 77–79

```
77 Инициализирует — : object_(that.object_)
78 Записывает в that.object_ значение Traits::InvalidValue()
```

<a id="sym-1990904"></a>

## base::ScopedTypeRef::~ScopedTypeRef

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 81 · function

```
base::ScopedTypeRef::~ScopedTypeRef()
```

AST · строки 81–84

```
82 Если (object_)
83   Вызывает Traits::Release(object_)
```

<a id="sym-1990905"></a>

## base::ScopedTypeRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 86 · function

```
ScopedTypeRef & base::ScopedTypeRef::operator =(const ScopedTypeRef<T,Traits> & that)
```

Границы Ctags · строки 86–89

```
87 Вызывает reset(that.get(), base::scoped_policy::RETAIN)
88 Возвращает *this
```

<a id="sym-1990906"></a>

## base::ScopedTypeRef::InitializeInto

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 94 · function

```
element_type * base::ScopedTypeRef::InitializeInto()
```

AST · строки 94–97

```
95 Вызывает DCHECK(!object_)
96 Возвращает &object_
```

<a id="sym-1990907"></a>

## base::ScopedTypeRef::reset

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 99 · function

```
void base::ScopedTypeRef::reset(const ScopedTypeRef<T,Traits> & that)
```

AST · строки 99–101

```
100 Вызывает reset(that.get(), base::scoped_policy::RETAIN)
```

<a id="sym-1990908"></a>

## base::ScopedTypeRef::reset

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 103 · function

```
void base::ScopedTypeRef::reset(element_type object=Traits::InvalidValue (),base::scoped_policy::OwnershipPolicy policy=base::scoped_policy::ASSUME)
```

AST · строки 103–111

```
106 Если (object && policy == base::scoped_policy::RETAIN)
107   Записывает в object значение Traits::Retain(object)
108 Если (object_)
109   Вызывает Traits::Release(object_)
110 Записывает в object_ значение object
```

<a id="sym-1990909"></a>

## base::ScopedTypeRef::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 113 · function

```
bool base::ScopedTypeRef::operator ==(const ScopedTypeRef & that) const
```

Результат определяет оператор == для левого операнда object_ и правого операнда that.object_.

AST · строки 113–115

```
114 Возвращает object_ == that.object_
```

<a id="sym-1990910"></a>

## base::ScopedTypeRef::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 117 · function

```
bool base::ScopedTypeRef::operator !=(const ScopedTypeRef & that) const
```

Результат определяет оператор != для левого операнда object_ и правого операнда that.object_.

AST · строки 117–119

```
118 Возвращает object_ != that.object_
```

<a id="sym-1990911"></a>

## base::ScopedTypeRef::operator element_type

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 121 · function

```
base::ScopedTypeRef::operator element_type() const
```

Границы Ctags · строки 121–121

```
121 Возвращает object_
```

<a id="sym-1990912"></a>

## base::ScopedTypeRef::get

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 123 · function

```
element_type base::ScopedTypeRef::get() const
```

AST · строки 123–123

```
123 Возвращает object_
```

<a id="sym-1990913"></a>

## base::ScopedTypeRef::swap

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 125 · function

```
void base::ScopedTypeRef::swap(ScopedTypeRef & that)
```

AST · строки 125–129

```
126 Объявляет — element_type temp = that.object_;
127 Записывает в that.object_ значение object_
128 Записывает в object_ значение temp
```

<a id="sym-1990914"></a>

## base::ScopedTypeRef::release

Source/ThirdParty/WebRTC/5414/Include/base/mac/scoped_typeref.h, строка 134 · function

```
element_type base::ScopedTypeRef::release()
```

AST · строки 134–138

```
135 Объявляет — element_type temp = object_;
136 Записывает в object_ значение Traits::InvalidValue()
137 Возвращает temp
```

<a id="sym-1990915"></a>

## base::AlignedAlloc

Source/ThirdParty/WebRTC/5414/Include/base/memory/aligned_memory.h, строка 41 · prototype

```
BASE_EXPORT void * base::AlignedAlloc(size_t size,size_t alignment)
```

Комментарий исходника

```
This can be replaced with std::aligned_alloc when we have C++17.
Caveat: std::aligned_alloc requires the size parameter be an integral
multiple of alignment.
```

<a id="sym-1990916"></a>

## base::AlignedFree

Source/ThirdParty/WebRTC/5414/Include/base/memory/aligned_memory.h, строка 43 · function

```
void base::AlignedFree(void * ptr)
```

AST · строки 43–49

```
44 Ветка препроцессора — #if defined(COMPILER_MSVC)
45   Вызывает _aligned_free(ptr)
46   Ветка препроцессора — #else
47     Вызывает free(ptr)
```

<a id="sym-1990917"></a>

## base::AlignedFreeDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/aligned_memory.h, строка 54 · function

```
void base::AlignedFreeDeleter::operator ()(void * ptr) const
```

Передаёт управление AlignedFree с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает AlignedFree(ptr)
```

<a id="sym-1990918"></a>

## base::IsAligned

Source/ThirdParty/WebRTC/5414/Include/base/memory/aligned_memory.h, строка 65 · function

```
bool base::IsAligned(uintptr_t val,size_t alignment)
```

AST · строки 65–73

```
67 Ветка препроцессора — #if SUPPORTS_BUILTIN_IS_ALIGNED
68   Возвращает __builtin_is_aligned(val, alignment)
69   Ветка препроцессора — #else
70     Операция — DCHECK(bits::IsPowerOfTwo(alignment)) << alignment << " is not a power of 2"
71     Возвращает (val & (alignment - 1)) == 0
```

<a id="sym-1990919"></a>

## base::IsAligned

Source/ThirdParty/WebRTC/5414/Include/base/memory/aligned_memory.h, строка 77 · function

```
bool base::IsAligned(const void * val,size_t alignment)
```

AST · строки 77–79

```
78 Возвращает IsAligned(reinterpret_cast<uintptr_t>(val), alignment)
```

<a id="sym-1990920"></a>

## base::DiscardableMemory::DiscardableMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 46 · prototype

```
base::DiscardableMemory::DiscardableMemory()
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается DiscardableMemory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990921"></a>

## base::DiscardableMemory::~DiscardableMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 47 · prototype

```
base::DiscardableMemory::~DiscardableMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990922"></a>

## base::DiscardableMemory::Lock

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 52 · prototype

```
bool base::DiscardableMemory::Lock()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990923"></a>

## base::DiscardableMemory::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 56 · prototype

```
void base::DiscardableMemory::Unlock()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990924"></a>

## base::DiscardableMemory::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 60 · prototype

```
void * base::DiscardableMemory::data() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990925"></a>

## base::DiscardableMemory::DiscardForTesting

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 64 · prototype

```
void base::DiscardableMemory::DiscardForTesting()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990926"></a>

## base::DiscardableMemory::data_as

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 67 · function

```
T * base::DiscardableMemory::data_as() const
```

AST · строки 67–69

```
68 Возвращает reinterpret_cast<T*>(data())
```

<a id="sym-1990927"></a>

## base::DiscardableMemory::CreateMemoryAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 75 · prototype

```
trace_event::MemoryAllocatorDump * base::DiscardableMemory::CreateMemoryAllocatorDump(const char * name,trace_event::ProcessMemoryDump * pmd) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990928"></a>

## base::GetDiscardableMemoryBacking

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory.h, строка 81 · prototype

```
BASE_EXPORT DiscardableMemoryBacking base::GetDiscardableMemoryBacking()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990929"></a>

## base::DiscardableMemoryAllocator::DiscardableMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 24 · prototype

```
base::DiscardableMemoryAllocator::DiscardableMemoryAllocator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990930"></a>

## base::DiscardableMemoryAllocator::DiscardableMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 26 · prototype

```
base::DiscardableMemoryAllocator::DiscardableMemoryAllocator(const DiscardableMemoryAllocator &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990931"></a>

## base::DiscardableMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 27 · prototype

```
DiscardableMemoryAllocator & base::DiscardableMemoryAllocator::operator =(const DiscardableMemoryAllocator &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990932"></a>

## base::DiscardableMemoryAllocator::~DiscardableMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 30 · prototype

```
base::DiscardableMemoryAllocator::~DiscardableMemoryAllocator()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1990933"></a>

## base::DiscardableMemoryAllocator::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 33 · prototype

```
DiscardableMemoryAllocator * base::DiscardableMemoryAllocator::GetInstance()
```

Комментарий исходника

```
Returns the allocator instance.
```

<a id="sym-1990934"></a>

## base::DiscardableMemoryAllocator::SetInstance

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 37 · prototype

```
void base::DiscardableMemoryAllocator::SetInstance(DiscardableMemoryAllocator * allocator)
```

Комментарий исходника

```
Sets the allocator instance. Can only be called once, e.g. on startup.
Ownership of |instance| remains with the caller.
```

<a id="sym-1990935"></a>

## base::DiscardableMemoryAllocator::AllocateLockedDiscardableMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 44 · prototype

```
std::unique_ptr<DiscardableMemory> base::DiscardableMemoryAllocator::AllocateLockedDiscardableMemory(size_t size)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990936"></a>

## base::DiscardableMemoryAllocator::AllocateLockedDiscardableMemoryWithRetryOrDie

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 57 · prototype

```
std::unique_ptr<DiscardableMemory> base::DiscardableMemoryAllocator::AllocateLockedDiscardableMemoryWithRetryOrDie(size_t size,OnceClosure on_no_memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990937"></a>

## base::DiscardableMemoryAllocator::GetBytesAllocated

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 62 · prototype

```
size_t base::DiscardableMemoryAllocator::GetBytesAllocated() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990938"></a>

## base::DiscardableMemoryAllocator::ReleaseFreeMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_allocator.h, строка 66 · prototype

```
void base::DiscardableMemoryAllocator::ReleaseFreeMemory()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1990939"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_internal.h, строка 31 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kDiscardableMemoryBackingTrial)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Feature flag enabling the discardable memory backing trial.
```

<a id="sym-1990940"></a>

## base::DiscardableMemoryBackingFieldTrialIsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_internal.h, строка 41 · prototype

```
BASE_EXPORT bool base::DiscardableMemoryBackingFieldTrialIsEnabled()
```

Комментарий исходника

```
Whether we should do the discardable memory backing trial for this session.
```

<a id="sym-1990941"></a>

## base::GetDiscardableMemoryBackingFieldTrialGroup

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_memory_internal.h, строка 46 · prototype

```
BASE_EXPORT DiscardableMemoryTrialGroup base::GetDiscardableMemoryBackingFieldTrialGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990942"></a>

## base::DiscardableSharedMemory::DiscardableSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 48 · prototype

```
base::DiscardableSharedMemory::DiscardableSharedMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990943"></a>

## base::DiscardableSharedMemory::DiscardableSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 52 · prototype

```
base::DiscardableSharedMemory::DiscardableSharedMemory(UnsafeSharedMemoryRegion region)
```

Комментарий исходника

```
Create a new DiscardableSharedMemory object from an existing, open shared
memory file. Memory must be locked.
```

<a id="sym-1990944"></a>

## base::DiscardableSharedMemory::DiscardableSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 54 · prototype

```
base::DiscardableSharedMemory::DiscardableSharedMemory(const DiscardableSharedMemory &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990945"></a>

## base::DiscardableSharedMemory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 55 · prototype

```
DiscardableSharedMemory & base::DiscardableSharedMemory::operator =(const DiscardableSharedMemory &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990946"></a>

## base::DiscardableSharedMemory::~DiscardableSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 58 · prototype

```
base::DiscardableSharedMemory::~DiscardableSharedMemory()
```

Комментарий исходника

```
Closes any open files.
```

<a id="sym-1990947"></a>

## base::DiscardableSharedMemory::CreateAndMap

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 62 · prototype

```
bool base::DiscardableSharedMemory::CreateAndMap(size_t size)
```

Комментарий исходника

```
Creates and maps a locked DiscardableSharedMemory object with |size|.
Returns true on success and false on failure.
```

<a id="sym-1990948"></a>

## base::DiscardableSharedMemory::Map

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 66 · prototype

```
bool base::DiscardableSharedMemory::Map(size_t size)
```

Комментарий исходника

```
Maps the locked discardable memory into the caller's address space.
Returns true on success, false otherwise.
```

<a id="sym-1990949"></a>

## base::DiscardableSharedMemory::Unmap

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 72 · prototype

```
bool base::DiscardableSharedMemory::Unmap()
```

Комментарий исходника

```
Unmaps the discardable shared memory from the caller's address space.
Unmapping won't unlock previously locked range.
Returns true if successful; returns false on error or if the memory is
not mapped.
```

<a id="sym-1990950"></a>

## base::DiscardableSharedMemory::mapped_size

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 75 · function

```
size_t base::DiscardableSharedMemory::mapped_size() const
```

AST · строки 75–75

```
75 Возвращает mapped_size_
```

<a id="sym-1990951"></a>

## base::DiscardableSharedMemory::DuplicateRegion

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 79 · function

```
UnsafeSharedMemoryRegion base::DiscardableSharedMemory::DuplicateRegion() const
```

Возвращает результат shared_memory_region_.Duplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает shared_memory_region_.Duplicate()
```

<a id="sym-1990952"></a>

## base::DiscardableSharedMemory::mapped_id

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 86 · function

```
const UnguessableToken & base::DiscardableSharedMemory::mapped_id() const
```

Возвращает результат shared_memory_mapping_.guid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–88

```
87 Возвращает shared_memory_mapping_.guid()
```

<a id="sym-1990953"></a>

## base::DiscardableSharedMemory::Lock

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 102 · prototype

```
LockResult base::DiscardableSharedMemory::Lock(size_t offset,size_t length)
```

Комментарий исходника

```
Locks a range of memory so that it will not be purged by the system.
The range of memory must be unlocked. The result of trying to lock an
already locked range is undefined. |offset| and |length| must both be
a multiple of the page size as returned by GetPageSize().
Passing 0 for |length| means "everything onward".
Returns SUCCESS if range was successfully locked and the memory is still
resident, PURGED if range was successfully locked but has been purged
since last time it was locked and FAILED if range could not be locked.
Locking can fail for two reasons; object might have been purged, our
last known usage timestamp might be out of date. Last known usage time
is updated to the actual last usage timestamp if memory is still resident
or 0 if not.
```

<a id="sym-1990954"></a>

## base::DiscardableSharedMemory::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 110 · prototype

```
void base::DiscardableSharedMemory::Unlock(size_t offset,size_t length)
```

Комментарий исходника

```
Unlock a previously successfully locked range of memory. The range of
memory must be locked. The result of trying to unlock a not
previously locked range is undefined.
|offset| and |length| must both be a multiple of the page size as returned
by GetPageSize().
Passing 0 for |length| means "everything onward".
```

<a id="sym-1990955"></a>

## base::DiscardableSharedMemory::memory

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 114 · prototype

```
void * base::DiscardableSharedMemory::memory() const
```

Комментарий исходника

```
Gets a pointer to the opened discardable memory space. Discardable memory
must have been mapped via Map().
```

<a id="sym-1990956"></a>

## base::DiscardableSharedMemory::last_known_usage

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 119 · function

```
Time base::DiscardableSharedMemory::last_known_usage() const
```

AST · строки 119–119

```
119 Возвращает last_known_usage_
```

<a id="sym-1990957"></a>

## base::DiscardableSharedMemory::ReleaseMemoryIfPossible

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 126 · prototype

```
void base::DiscardableSharedMemory::ReleaseMemoryIfPossible(size_t offset,size_t length)
```

Комментарий исходника

```
Releases any allocated pages in the specified range, if supported by the
platform. Address space in the specified range continues to be reserved.
The memory is not guaranteed to be released immediately.
|offset| and |length| are both in bytes. |offset| and |length| must both be
page aligned.
```

<a id="sym-1990958"></a>

## base::DiscardableSharedMemory::Purge

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 140 · prototype

```
bool base::DiscardableSharedMemory::Purge(Time current_time)
```

Комментарий исходника

```
This returns true and sets |last_known_usage_| to 0 if
DiscardableSharedMemory object was successfully purged. Purging can fail
for two reasons; object might be locked or our last known usage timestamp
might be out of date. Last known usage time is updated to |current_time|
if locked or the actual last usage timestamp if unlocked. It is often
necessary to call this function twice for the object to successfully be
purged. First call, updates |last_known_usage_|. Second call, successfully
purges the object using the updated |last_known_usage_|.
Note: there is no guarantee that multiple calls to this function will
successfully purge object. DiscardableSharedMemory object might be locked
or another thread/process might be able to lock and unlock it in between
each call.
```

<a id="sym-1990959"></a>

## base::DiscardableSharedMemory::IsMemoryResident

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 143 · prototype

```
bool base::DiscardableSharedMemory::IsMemoryResident() const
```

Комментарий исходника

```
Returns true if memory is still resident.
```

<a id="sym-1990960"></a>

## base::DiscardableSharedMemory::IsMemoryLocked

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 146 · prototype

```
bool base::DiscardableSharedMemory::IsMemoryLocked() const
```

Комментарий исходника

```
Returns true if memory is locked.
```

<a id="sym-1990961"></a>

## base::DiscardableSharedMemory::Close

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 150 · prototype

```
void base::DiscardableSharedMemory::Close()
```

Комментарий исходника

```
Closes the open discardable memory segment.
It is safe to call Close repeatedly.
```

<a id="sym-1990962"></a>

## base::DiscardableSharedMemory::CreateSharedMemoryOwnershipEdge

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 157 · prototype

```
void base::DiscardableSharedMemory::CreateSharedMemoryOwnershipEdge(trace_event::MemoryAllocatorDump * local_segment_dump,trace_event::ProcessMemoryDump * pmd,bool is_owned) const
```

Комментарий исходника

```
For tracing: Creates ownership edge to the underlying shared memory dump
which is cross process in the given |pmd|. |local_segment_dump| is the dump
associated with the local discardable shared memory segment and |is_owned|
is true when the current process owns the segment and the effective memory
is assigned to the current process.
```

<a id="sym-1990963"></a>

## base::DiscardableSharedMemory::IsAshmemDeviceSupportedForTesting

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 165 · prototype

```
bool base::DiscardableSharedMemory::IsAshmemDeviceSupportedForTesting()
```

Комментарий исходника

```
Returns true if the Ashmem device is supported on this system.
Only use this for unit-testing.
```

<a id="sym-1990964"></a>

## base::DiscardableSharedMemory::LockPages

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 174 · prototype

```
LockResult base::DiscardableSharedMemory::LockPages(const UnsafeSharedMemoryRegion & region,size_t offset,size_t length)
```

Комментарий исходника

```
LockPages/UnlockPages are platform-native discardable page management
helper functions. Both expect |offset| to be specified relative to the
base address at which |memory| is mapped, and that |offset| and |length|
are page-aligned by the caller.
Returns SUCCESS on platforms which do not support discardable pages.
```

<a id="sym-1990965"></a>

## base::DiscardableSharedMemory::UnlockPages

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 178 · prototype

```
void base::DiscardableSharedMemory::UnlockPages(const UnsafeSharedMemoryRegion & region,size_t offset,size_t length)
```

Комментарий исходника

```
UnlockPages() is a no-op on platforms not supporting discardable pages.
```

<a id="sym-1990966"></a>

## base::DiscardableSharedMemory::Now

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 183 · prototype

```
Time base::DiscardableSharedMemory::Now() const
```

Комментарий исходника

```
Virtual for tests.
```

<a id="sym-1990967"></a>

## base::DiscardableSharedMemory::DFAKE_MUTEX

Source/ThirdParty/WebRTC/5414/Include/base/memory/discardable_shared_memory.h, строка 194 · prototype

```
base::DiscardableSharedMemory::DFAKE_MUTEX(thread_collision_warner_)
```

[Одноимённые определения макроса](macros.md#macro-466)

Комментарий исходника

```
Implementation is not thread-safe but still usable if clients are
synchronized somehow. Use a collision warner to detect incorrect usage.
```

<a id="sym-1990968"></a>

## base::FreeDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/memory/free_deleter.h, строка 18 · function

```
void base::FreeDeleter::operator ()(void * ptr) const
```

Передаёт управление free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 18–20

```
19 Вызывает free(ptr)
```

<a id="sym-1990969"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::MadvFreeDiscardableMemoryAllocatorPosix

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 27 · prototype

```
base::MadvFreeDiscardableMemoryAllocatorPosix::MadvFreeDiscardableMemoryAllocatorPosix()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990970"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::MadvFreeDiscardableMemoryAllocatorPosix

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 29 · prototype

```
base::MadvFreeDiscardableMemoryAllocatorPosix::MadvFreeDiscardableMemoryAllocatorPosix(const MadvFreeDiscardableMemoryAllocatorPosix &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990971"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 31 · prototype

```
MadvFreeDiscardableMemoryAllocatorPosix & base::MadvFreeDiscardableMemoryAllocatorPosix::operator =(const MadvFreeDiscardableMemoryAllocatorPosix &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990972"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::AllocateLockedDiscardableMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 36 · prototype

```
std::unique_ptr<DiscardableMemory> base::MadvFreeDiscardableMemoryAllocatorPosix::AllocateLockedDiscardableMemory(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990973"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::GetBytesAllocated

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 39 · prototype

```
size_t base::MadvFreeDiscardableMemoryAllocatorPosix::GetBytesAllocated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990974"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::ReleaseFreeMemory

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 41 · function

```
void base::MadvFreeDiscardableMemoryAllocatorPosix::ReleaseFreeMemory()
```

AST · строки 41–44

```
41 Пустое тело функции.
```

<a id="sym-1990975"></a>

## base::MadvFreeDiscardableMemoryAllocatorPosix::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_allocator_posix.h, строка 46 · prototype

```
bool base::MadvFreeDiscardableMemoryAllocatorPosix::OnMemoryDump(const trace_event::MemoryDumpArgs & args,trace_event::ProcessMemoryDump * pmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990976"></a>

## base::MadvFreeDiscardableMemoryPosix::MadvFreeDiscardableMemoryPosix

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 61 · prototype

```
base::MadvFreeDiscardableMemoryPosix::MadvFreeDiscardableMemoryPosix(size_t size_in_pages,std::atomic<size_t> * allocator_byte_count)
```

Вхождение вызова · строки 61–62

```
61 В теле другой функции вызывается MadvFreeDiscardableMemoryPosix(size_t size_in_pages, std::atomic<size_t>* allocator_byte_count). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1990977"></a>

## base::MadvFreeDiscardableMemoryPosix::MadvFreeDiscardableMemoryPosix

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 64 · prototype

```
base::MadvFreeDiscardableMemoryPosix::MadvFreeDiscardableMemoryPosix(const MadvFreeDiscardableMemoryPosix &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990978"></a>

## base::MadvFreeDiscardableMemoryPosix::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 66 · prototype

```
MadvFreeDiscardableMemoryPosix & base::MadvFreeDiscardableMemoryPosix::operator =(const MadvFreeDiscardableMemoryPosix &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1990979"></a>

## base::MadvFreeDiscardableMemoryPosix::Lock

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 71 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990980"></a>

## base::MadvFreeDiscardableMemoryPosix::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 72 · prototype

```
void base::MadvFreeDiscardableMemoryPosix::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990981"></a>

## base::MadvFreeDiscardableMemoryPosix::data

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 73 · prototype

```
void * base::MadvFreeDiscardableMemoryPosix::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990982"></a>

## base::MadvFreeDiscardableMemoryPosix::IsLockedForTesting

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 75 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::IsLockedForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990983"></a>

## base::MadvFreeDiscardableMemoryPosix::DiscardForTesting

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 76 · prototype

```
void base::MadvFreeDiscardableMemoryPosix::DiscardForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990984"></a>

## base::MadvFreeDiscardableMemoryPosix::CreateMemoryAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 78 · prototype

```
trace_event::MemoryAllocatorDump * base::MadvFreeDiscardableMemoryPosix::CreateMemoryAllocatorDump(const char * name,trace_event::ProcessMemoryDump * pmd) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990985"></a>

## base::MadvFreeDiscardableMemoryPosix::GetPageCount

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 83 · function

```
size_t base::MadvFreeDiscardableMemoryPosix::GetPageCount() const
```

AST · строки 83–83

```
83 Возвращает allocated_pages_
```

<a id="sym-1990986"></a>

## base::MadvFreeDiscardableMemoryPosix::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 85 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1990987"></a>

## base::MadvFreeDiscardableMemoryPosix::SetKeepMemoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 87 · prototype

```
void base::MadvFreeDiscardableMemoryPosix::SetKeepMemoryForTesting(bool keep_memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990988"></a>

## base::MadvFreeDiscardableMemoryPosix::DiscardPage

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 94 · prototype

```
void base::MadvFreeDiscardableMemoryPosix::DiscardPage(size_t page_index)
```

Комментарий исходника

```
Force page discard by applying MADV_DONTNEED hint on a page.
Has the same effect as if the page was naturally discarded during
memory pressure due to MADV_FREE (i.e. zero-fill-on-demand pages for
anonymous private mappings).
Note that MADV_DONTNEED takes effect immediately for non-shared mappings.
```

<a id="sym-1990989"></a>

## base::MadvFreeDiscardableMemoryPosix::LockPage

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 97 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::LockPage(size_t page_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990990"></a>

## base::MadvFreeDiscardableMemoryPosix::UnlockPage

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 98 · prototype

```
void base::MadvFreeDiscardableMemoryPosix::UnlockPage(size_t page_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990991"></a>

## base::MadvFreeDiscardableMemoryPosix::Deallocate

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 100 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::Deallocate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990992"></a>

## base::MadvFreeDiscardableMemoryPosix::IsDiscarded

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 103 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::IsDiscarded() const
```

Комментарий исходника

```
Gets whether this instance has been discarded (but not yet unmapped).
```

<a id="sym-1990993"></a>

## base::MadvFreeDiscardableMemoryPosix::IsResident

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 106 · prototype

```
bool base::MadvFreeDiscardableMemoryPosix::IsResident() const
```

Комментарий исходника

```
Get whether all pages in this discardable memory instance are resident.
```

<a id="sym-1990994"></a>

## base::MadvFreeDiscardableMemoryPosix::DFAKE_MUTEX

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 124 · prototype

```
base::MadvFreeDiscardableMemoryPosix::DFAKE_MUTEX(thread_collision_warner_)
```

[Одноимённые определения макроса](macros.md#macro-466)

<a id="sym-1990995"></a>

## base::GetMadvFreeSupport

Source/ThirdParty/WebRTC/5414/Include/base/memory/madv_free_discardable_memory_posix.h, строка 128 · prototype

```
BASE_EXPORT MadvFreeSupport base::GetMadvFreeSupport()
```

Реализация для этой записи пока не установлена.

<a id="sym-1990996"></a>

## base::MemoryPressureListener::MemoryPressureListener

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 79 · prototype

```
base::MemoryPressureListener::MemoryPressureListener(const base::Location & creation_location,const MemoryPressureCallback & memory_pressure_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990997"></a>

## base::MemoryPressureListener::MemoryPressureListener

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 82 · prototype

```
base::MemoryPressureListener::MemoryPressureListener(const base::Location & creation_location,const MemoryPressureCallback & memory_pressure_callback,const SyncMemoryPressureCallback & sync_memory_pressure_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1990998"></a>

## base::MemoryPressureListener::MemoryPressureListener

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 87 · prototype

```
base::MemoryPressureListener::MemoryPressureListener(const MemoryPressureListener &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1990999"></a>

## base::MemoryPressureListener::operator =

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 88 · prototype

```
MemoryPressureListener & base::MemoryPressureListener::operator =(const MemoryPressureListener &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1991000"></a>

## base::MemoryPressureListener::~MemoryPressureListener

Source/ThirdParty/WebRTC/5414/Include/base/memory/memory_pressure_listener.h, строка 90 · prototype

```
base::MemoryPressureListener::~MemoryPressureListener()
```

Реализация для этой записи пока не установлена.

