# Записи 1777001–1778000

[По модулям](README.md) · [Предыдущий том](symbols-1777.md) · [Следующий том](symbols-1779.md)

<a id="sym-1777001"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 564 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 564–568

```
567 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1777002"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 580 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 580–584

```
583 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1777003"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 613 · function

```
void base::cef_internal::FunctorTraits::Invoke(IgnoreResultType && ignore_result_helper,RunArgs &&...args)
```

AST · строки 613–618

```
615 Вызывает FunctorTraits<T>::Invoke( std::forward<IgnoreResultType>(ignore_result_helper).functor_, std::forward<RunArgs>(args)...)
```

<a id="sym-1777004"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 630 · function

```
R base::cef_internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 630–634

```
631 Вызывает DCHECK(!callback.is_null())
632 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1777005"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 646 · function

```
R base::cef_internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 646–650

```
647 Вызывает DCHECK(!callback.is_null())
648 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1777006"></a>

## base::cef_internal::InvokeHelper::MakeItSo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 670 · function

```
ReturnType base::cef_internal::InvokeHelper::MakeItSo(Functor && functor,RunArgs &&...args)
```

AST · строки 670–674

```
671 Операция — using Traits = MakeFunctorTraits<Functor>;
672 Возвращает Traits::Invoke(std::forward<Functor>(functor), std::forward<RunArgs>(args)...)
```

<a id="sym-1777007"></a>

## base::cef_internal::InvokeHelper::MakeItSo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 686 · function

```
void base::cef_internal::InvokeHelper::MakeItSo(Functor && functor,BoundWeakPtr && weak_ptr,RunArgs &&...args)
```

AST · строки 686–696

```
689 Если (!weak_ptr)
690   Завершает вызов без значения
692 Операция — using Traits = MakeFunctorTraits<Functor>;
693 Вызывает Traits::Invoke(std::forward<Functor>(functor), std::forward<BoundWeakPtr>(weak_ptr), std::forward<RunArgs>(args)...)
```

<a id="sym-1777008"></a>

## base::cef_internal::Invoker::RunOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 707 · function

```
R base::cef_internal::Invoker::RunOnce(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 707–719

```
712 Объявляет — StorageType* storage = static_cast<StorageType*>(base);
713 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
715 Возвращает RunImpl(std::move(storage->functor_), std::move(storage->bound_args_), std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1777009"></a>

## base::cef_internal::Invoker::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 721 · function

```
R base::cef_internal::Invoker::Run(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 721–731

```
725 Объявляет — const StorageType* storage = static_cast<StorageType*>(base);
726 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
728 Возвращает RunImpl(storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1777010"></a>

## base::cef_internal::Invoker::RunImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 735 · function

```
R base::cef_internal::Invoker::RunImpl(Functor && functor,BoundArgsTuple && bound,std::index_sequence<indices...>,UnboundArgs &&...unbound_args)
```

AST · строки 735–750

```
739 Объявляет — static constexpr bool is_method = MakeFunctorTraits<Functor>::is_method;
741 Операция — using DecayedArgsTuple = std::decay_t<BoundArgsTuple>;
742 Объявляет — static constexpr bool is_weak_call = IsWeakMethod<is_method, std::tuple_element_t<indices, DecayedArgsTuple>...>();
746 Возвращает InvokeHelper<is_weak_call, R>::MakeItSo( std::forward<Functor>(functor), Unwrap(std::get<indices>(std::forward<BoundArgsTuple>(bound)))..., std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1777011"></a>

## base::cef_internal::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 783 · function

```
std::enable_if_t<FunctorTraits<Functor>::is_nullable,bool> base::cef_internal::IsNull(const Functor & functor)
```

Возвращает результат применения оператора ! к functor.

AST · строки 783–786

```
785 Возвращает !functor
```

<a id="sym-1777012"></a>

## base::cef_internal::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 789 · function

```
std::enable_if_t<!FunctorTraits<Functor>::is_nullable,bool> base::cef_internal::IsNull(const Functor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 789–792

```
791 Возвращает false
```

<a id="sym-1777013"></a>

## base::cef_internal::QueryCancellationTraitsImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 796 · function

```
bool base::cef_internal::QueryCancellationTraitsImpl(BindStateBase::CancellationQueryMode mode,const Functor & functor,const BoundArgsTuple & bound_args,std::index_sequence<indices...>)
```

AST · строки 796–810

```
800 Выбор ветви — switch (mode)
801   Ветка BindStateBase::IS_CANCELLED
802     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::IsCancelled( functor, std::get<indices>(bound_args)...)
804   Ветка BindStateBase::MAYBE_VALID
805     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::MaybeValid( functor, std::get<indices>(bound_args)...)
808 Вызывает NOTREACHED()
809 Возвращает false
```

<a id="sym-1777014"></a>

## base::cef_internal::QueryCancellationTraits

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 815 · function

```
bool base::cef_internal::QueryCancellationTraits(const BindStateBase * base,BindStateBase::CancellationQueryMode mode)
```

AST · строки 815–823

```
817 Объявляет — const BindStateType* storage = static_cast<const BindStateType*>(base);
818 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
820 Возвращает QueryCancellationTraitsImpl( mode, storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>())
```

<a id="sym-1777015"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 831 · function

```
std::enable_if_t<!(MakeFunctorTraits<Functor>::is_method && std::is_pointer<std::decay_t<Receiver>>::value && IsRefCountedType<std::remove_pointer_t<std::decay_t<Receiver>>>::value)> base::cef_internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 831–831

```
831 Пустое тело функции.
```

<a id="sym-1777016"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 834 · function

```
void base::cef_internal::BanUnconstructedRefCountedReceiver()
```

AST · строки 834–834

```
834 Пустое тело функции.
```

<a id="sym-1777017"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 842 · function

```
base::cef_internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 842–873

```
843 Вызывает DCHECK(receiver)
868 Операция — DCHECK(receiver->HasAtLeastOneRef()) << "base::Bind{Once,Repeating}() refuses to create the first reference " "to ref-counted objects. That typically happens around PostTask() in " "their constructor, and such objects can be destroyed before `new` " "returns if the task resolves fast enough."
```

<a id="sym-1777018"></a>

## base::cef_internal::BindState::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 884 · function

```
BindState * base::cef_internal::BindState::Create(BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 884–897

```
889 Вызывает BanUnconstructedRefCountedReceiver<ForwardFunctor>(bound_args...)
894 Возвращает new BindState(IsCancellable{}, invoke_func, std::forward<ForwardFunctor>(functor), std::forward<ForwardBoundArgs>(bound_args)...)
```

<a id="sym-1777019"></a>

## base::cef_internal::BindState::BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 907 · function

```
base::cef_internal::BindState::BindState(std::true_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 907–925

```
911 Инициализирует — : BindStateBase(invoke_func, &Destroy, &QueryCancellationTraits<BindState>), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
920 Если (is_nested_callback)
921   Вызывает CHECK(!IsNull(functor_))
922 Иначе
923   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1777020"></a>

## base::cef_internal::BindState::BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 928 · function

```
base::cef_internal::BindState::BindState(std::false_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 928–941

```
932 Инициализирует — : BindStateBase(invoke_func, &Destroy), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
936 Если (is_nested_callback)
937   Вызывает CHECK(!IsNull(functor_))
938 Иначе
939   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1777021"></a>

## base::cef_internal::BindState::~BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 943 · prototype

```
base::cef_internal::BindState::~BindState()
```

Явное объявление · строки 943–943

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777022"></a>

## base::cef_internal::BindState::Destroy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 945 · function

```
void base::cef_internal::BindState::Destroy(const BindStateBase * self)
```

AST · строки 945–947

```
946 Операция — delete static_cast<const BindState*>(self)
```

<a id="sym-1777023"></a>

## base::cef_internal::GetInvokeFunc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1215 · function

```
auto base::cef_internal::GetInvokeFunc(std::true_type)
```

AST · строки 1215–1217

```
1216 Возвращает Invoker::RunOnce
```

<a id="sym-1777024"></a>

## base::cef_internal::GetInvokeFunc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1220 · function

```
auto base::cef_internal::GetInvokeFunc(std::false_type)
```

AST · строки 1220–1222

```
1221 Возвращает Invoker::Run
```

<a id="sym-1777025"></a>

## base::cef_internal::BindImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1227 · function

```
decltype(auto) base::cef_internal::BindImpl(Functor && functor,Args &&...args)
```

AST · строки 1227–1260

```
1231 Объявляет — static constexpr bool kIsOnce = IsOnceCallback<CallbackT<void()>>::value;
1232 Операция — using Helper = BindTypeHelper<Functor, Args...>;
1233 Операция — using FunctorTraits = typename Helper::FunctorTraits;
1234 Операция — using BoundArgsList = typename Helper::BoundArgsList;
1235 Операция — using UnwrappedArgsList = MakeUnwrappedTypeList<kIsOnce, FunctorTraits::is_method, Args&&...>;
1237 Операция — using BoundParamsList = typename Helper::BoundParamsList;
1238 Операция — static_assert( AssertBindArgsValidity<std::make_index_sequence<Helper::num_bounds>, BoundArgsList, UnwrappedArgsList, BoundParamsList>::ok, "The bound args need to be convertible to the target params.");
1244 Операция — using BindState = MakeBindStateType<Functor, Args...>;
1245 Операция — using UnboundRunType = MakeUnboundRunType<Functor, Args...>;
1246 Операция — using Invoker = Invoker<BindState, UnboundRunType>;
1247 Операция — using CallbackType = CallbackT<UnboundRunType>;
1252 Операция — using PolymorphicInvoke = typename CallbackType::PolymorphicInvoke;
1253 Объявляет — PolymorphicInvoke invoke_func = GetInvokeFunc<Invoker>(std::bool_constant<kIsOnce>());
1256 Операция — using InvokeFuncStorage = BindStateBase::InvokeFuncStorage;
1257 Возвращает CallbackType(BindState::Create( reinterpret_cast<InvokeFuncStorage>(invoke_func), std::forward<Functor>(functor), std::forward<Args>(args)...))
```

<a id="sym-1777026"></a>

## base::MaybeValidTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1289 · function

```
bool base::MaybeValidTraits::MaybeValid(const T & o)
```

Возвращает результат o.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1291

```
1290 Возвращает o.MaybeValid()
```

<a id="sym-1777027"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1300 · function

```
T && base::BindUnwrapTraits::Unwrap(T && o)
```

Границы Ctags · строки 1300–1302

```
1301 Возвращает std::forward<T>(o)
```

<a id="sym-1777028"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1307 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::UnretainedWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1309

```
1308 Возвращает o.get()
```

<a id="sym-1777029"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1314 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::RetainedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1316

```
1315 Возвращает o.get()
```

<a id="sym-1777030"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1321 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::OwnedWrapper<T,Deleter> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1323

```
1322 Возвращает o.get()
```

<a id="sym-1777031"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1328 · function

```
T & base::BindUnwrapTraits::Unwrap(const cef_internal::OwnedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1328–1330

```
1329 Возвращает o.get()
```

<a id="sym-1777032"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1335 · function

```
T base::BindUnwrapTraits::Unwrap(const cef_internal::PassedWrapper<T> & o)
```

Возвращает результат o.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает o.Take()
```

<a id="sym-1777033"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1341 · function

```
T * base::BindUnwrapTraits::Unwrap(const Microsoft::WRL::ComPtr<T> & ptr)
```

Возвращает результат ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1341

```
1341 Возвращает ptr.Get()
```

<a id="sym-1777034"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1365 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor &,const Receiver & receiver,const Args &...)
```

Возвращает результат применения оператора ! к receiver.

AST · строки 1365–1369

```
1368 Возвращает !receiver
```

<a id="sym-1777035"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1372 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor &,const Receiver & receiver,const Args &...)
```

AST · строки 1372–1376

```
1375 Возвращает MaybeValidTraits<Receiver>::MaybeValid(receiver)
```

<a id="sym-1777036"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1386 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1386–1388

```
1387 Возвращает functor.IsCancelled()
```

<a id="sym-1777037"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1391 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1391–1393

```
1392 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1777038"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1402 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1404

```
1403 Возвращает functor.IsCancelled()
```

<a id="sym-1777039"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 1407 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1407–1409

```
1408 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1777040"></a>

## base::cef_internal::BindStateBaseRefCountTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 62 · prototype

```
void base::cef_internal::BindStateBaseRefCountTraits::Destruct(const BindStateBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777041"></a>

## base::cef_internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 81 · prototype

```
base::cef_internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE()
```

[Одноимённые определения макроса](macros.md#macro-1730)

<a id="sym-1777042"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 90 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(const BindStateBase &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1777043"></a>

## base::cef_internal::BindStateBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 91 · prototype

```
BindStateBase & base::cef_internal::BindStateBase::operator =(const BindStateBase &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1777044"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 94 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1777045"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 96 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *),bool (* query_cancellation_traits)(const BindStateBase *,CancellationQueryMode mode))
```

Реализация для этой записи пока не установлена.

<a id="sym-1777046"></a>

## base::cef_internal::BindStateBase::~BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 101 · prototype

```
base::cef_internal::BindStateBase::~BindStateBase()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777047"></a>

## base::cef_internal::BindStateBase::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 114 · function

```
bool base::cef_internal::BindStateBase::IsCancelled() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, IS_CANCELLED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает query_cancellation_traits_(this, IS_CANCELLED)
```

<a id="sym-1777048"></a>

## base::cef_internal::BindStateBase::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 118 · function

```
bool base::cef_internal::BindStateBase::MaybeValid() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, MAYBE_VALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает query_cancellation_traits_(this, MAYBE_VALID)
```

<a id="sym-1777049"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 140 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777050"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 141 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777051"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 143 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777052"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 144 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777053"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 146 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777054"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 147 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777055"></a>

## base::cef_internal::CallbackBase::is_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 150 · function

```
bool base::cef_internal::CallbackBase::is_null() const
```

Возвращает результат применения оператора ! к bind_state_.

AST · строки 150–150

```
150 Возвращает !bind_state_
```

<a id="sym-1777056"></a>

## base::cef_internal::CallbackBase::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 151 · function

```
base::cef_internal::CallbackBase::operator bool() const
```

Границы Ctags · строки 151–151

```
151 Возвращает !is_null()
```

<a id="sym-1777057"></a>

## base::cef_internal::CallbackBase::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 157 · prototype

```
bool base::cef_internal::CallbackBase::IsCancelled() const
```

Комментарий исходника

```
Returns true if the callback invocation will be nop due to an cancellation.
It's invalid to call this on uninitialized callback.

Must be called on the Callback's destination sequence.
```

<a id="sym-1777058"></a>

## base::cef_internal::CallbackBase::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 163 · prototype

```
bool base::cef_internal::CallbackBase::MaybeValid() const
```

Комментарий исходника

```
If this returns false, the callback invocation will be a nop due to a
cancellation. This may(!) still return true, even on a cancelled callback.

This function is thread-safe.
```

<a id="sym-1777059"></a>

## base::cef_internal::CallbackBase::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 166 · prototype

```
void base::cef_internal::CallbackBase::Reset()
```

Комментарий исходника

```
Returns the Callback into an uninitialized state.
```

<a id="sym-1777060"></a>

## base::cef_internal::CallbackBase::EqualsInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 178 · prototype

```
bool base::cef_internal::CallbackBase::EqualsInternal(const CallbackBase & other) const
```

Комментарий исходника

```
Returns true if this callback equals |other|. |other| may be null.
```

<a id="sym-1777061"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 180 · prototype

```
base::cef_internal::CallbackBase::CallbackBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1777062"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 184 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771490) · [вариант 2](symbols-1775.md#sym-1774284) · [вариант 3](symbols-1778.md#sym-1777067)

Комментарий исходника

```
Allow initializing of |bind_state_| via the constructor to avoid default
initialization of the scoped_refptr.
```

<a id="sym-1777063"></a>

## base::cef_internal::CallbackBase::polymorphic_invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 186 · function

```
InvokeFuncStorage base::cef_internal::CallbackBase::polymorphic_invoke() const
```

AST · строки 186–188

```
187 Возвращает bind_state_->polymorphic_invoke_
```

<a id="sym-1777064"></a>

## base::cef_internal::CallbackBase::~CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 193 · prototype

```
base::cef_internal::CallbackBase::~CallbackBase()
```

Комментарий исходника

```
Force the destructor to be instantiated inside this translation unit so
that our subclasses will not get inlined versions.  Avoids more template
bloat.
```

<a id="sym-1777065"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 198 · prototype

```
base::cef_internal::CallbackBase::CallbackBase()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777066"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 199 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBase &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777067"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 200 · function

```
base::cef_internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_INTERNAL_CEF_CALLBACK_INTERNAL_H_
```

AST · строки 200–201

```
201 Инициализирует — : bind_state_(AdoptRef(bind_state))
201 Пустое тело функции.
```

<a id="sym-1777068"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 206 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777069"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 207 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(CallbackBaseCopyable && c)
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777070"></a>

## base::cef_internal::CallbackBaseCopyable::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 208 · prototype

```
CallbackBaseCopyable & base::cef_internal::CallbackBaseCopyable::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777071"></a>

## base::cef_internal::CallbackBaseCopyable::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 209 · prototype

```
CallbackBaseCopyable & base::cef_internal::CallbackBaseCopyable::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777072"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 212 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777073"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 213 · function

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(BindStateBase * bind_state)
```

AST · строки 213–214

```
214 Инициализирует — : CallbackBase(bind_state)
214 Пустое тело функции.
```

<a id="sym-1777074"></a>

## base::cef_internal::CallbackBaseCopyable::~CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 215 · prototype

```
base::cef_internal::CallbackBaseCopyable::~CallbackBaseCopyable()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777075"></a>

## base::cef_internal::ThenHelper::CreateTrampoline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 235 · function

```
auto base::cef_internal::ThenHelper::CreateTrampoline()
```

AST · строки 235–241

```
236 Возвращает [](OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...); return std::move(c2).Run(); }
```

<a id="sym-1777076"></a>

## base::cef_internal::ThenHelper::CreateTrampoline::__anonc12baacb0102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 237 · function

```
base::cef_internal::ThenHelper::CreateTrampoline::__anonc12baacb0102(OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — []
238 Вызывает std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)
239 Возвращает std::move(c2).Run()
```

<a id="sym-1777077"></a>

## base::cef_internal::ThenHelper::CreateTrampoline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 263 · function

```
auto base::cef_internal::ThenHelper::CreateTrampoline()
```

AST · строки 263–269

```
264 Возвращает [](OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { return std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)); }
```

<a id="sym-1777078"></a>

## base::cef_internal::ThenHelper::CreateTrampoline::__anonc12baacb0202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_callback_internal.h, строка 265 · function

```
base::cef_internal::ThenHelper::CreateTrampoline::__anonc12baacb0202(OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — []
266 Возвращает std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...))
```

<a id="sym-1777079"></a>

## base::cef_internal::LockImpl::LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 57 · prototype

```
base::cef_internal::LockImpl::LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1777080"></a>

## base::cef_internal::LockImpl::LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 59 · prototype

```
base::cef_internal::LockImpl::LockImpl(const LockImpl &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1777081"></a>

## base::cef_internal::LockImpl::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 60 · prototype

```
LockImpl & base::cef_internal::LockImpl::operator =(const LockImpl &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1777082"></a>

## base::cef_internal::LockImpl::~LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 62 · prototype

```
base::cef_internal::LockImpl::~LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1777083"></a>

## base::cef_internal::LockImpl::Try

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 66 · prototype

```
bool base::cef_internal::LockImpl::Try()
```

Комментарий исходника

```
If the lock is not held, take it and return true.  If the lock is already
held by something else, immediately return false.
```

<a id="sym-1777084"></a>

## base::cef_internal::LockImpl::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 69 · prototype

```
void base::cef_internal::LockImpl::Lock()
```

Комментарий исходника

```
Take the lock, blocking until it is available if necessary.
```

<a id="sym-1777085"></a>

## base::cef_internal::LockImpl::Unlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 73 · prototype

```
void base::cef_internal::LockImpl::Unlock()
```

Комментарий исходника

```
Release the lock.  This must only be called by the lock's holder: after
a successful call to Try, or a call to Lock.
```

<a id="sym-1777086"></a>

## base::cef_internal::LockImpl::native_handle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_lock_impl.h, строка 78 · function

```
NativeHandle * base::cef_internal::LockImpl::native_handle()
```

Применяет унарный оператор & к native_handle_ и возвращает результат.

AST · строки 78–78

```
78 Возвращает &native_handle_
```

<a id="sym-1777087"></a>

## base::cef_internal::ThreadCheckerImpl::ThreadCheckerImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_thread_checker_impl.h, строка 50 · prototype

```
base::cef_internal::ThreadCheckerImpl::ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1777088"></a>

## base::cef_internal::ThreadCheckerImpl::~ThreadCheckerImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_thread_checker_impl.h, строка 51 · prototype

```
base::cef_internal::ThreadCheckerImpl::~ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1777089"></a>

## base::cef_internal::ThreadCheckerImpl::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_thread_checker_impl.h, строка 53 · prototype

```
bool base::cef_internal::ThreadCheckerImpl::CalledOnValidThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1777090"></a>

## base::cef_internal::ThreadCheckerImpl::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_thread_checker_impl.h, строка 58 · prototype

```
void base::cef_internal::ThreadCheckerImpl::DetachFromThread()
```

Комментарий исходника

```
Changes the thread that is checked for in CalledOnValidThread.  This may
be useful when an object may be created on one thread and then used
exclusively on another thread.
```

<a id="sym-1777091"></a>

## base::cef_internal::ThreadCheckerImpl::EnsureThreadIdAssigned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_thread_checker_impl.h, строка 61 · prototype

```
void base::cef_internal::ThreadCheckerImpl::EnsureThreadIdAssigned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1777092"></a>

## cef_execute_process

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 128 · prototype

```
CEF_EXPORT int cef_execute_process(const cef_main_args_t * args,cef_app_t * application,void * windows_sandbox_info)
```

Комментарий исходника

```

This function should be called from the application entry point function to
execute a secondary process. It can be used to run secondary processes from
the browser client executable (default behavior) or from a separate
executable specified by the cef_settings_t.browser_subprocess_path value. If
called for the browser process (identified by no "type" command-line value)
it will return immediately with a value of -1. If called for a recognized
secondary process it will block until the process should exit and then
return the process exit code. The |application| parameter may be NULL. The
|windows_sandbox_info| parameter is only used on Windows and may be NULL
(see cef_sandbox_win.h for details).
```

<a id="sym-1777093"></a>

## cef_initialize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 142 · prototype

```
CEF_EXPORT int cef_initialize(const cef_main_args_t * args,const struct _cef_settings_t * settings,cef_app_t * application,void * windows_sandbox_info)
```

Комментарий исходника

```

This function should be called on the main application thread to initialize
the CEF browser process. The |application| parameter may be NULL. Returns
true (1) if initialization succeeds. Returns false (0) if initialization
fails or if early exit is desired (for example, due to process singleton
relaunch behavior). If this function returns false (0) then the application
should exit immediately without calling any other CEF functions except,
optionally, CefGetErrorCode. The |windows_sandbox_info| parameter is only
used on Windows and may be NULL (see cef_sandbox_win.h for details).
```

<a id="sym-1777094"></a>

## cef_get_exit_code

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 156 · prototype

```
CEF_EXPORT int cef_get_exit_code(void)
```

Комментарий исходника

```

This function can optionally be called on the main application thread after
CefInitialize to retrieve the initialization exit code. When CefInitialize
returns true (1) the exit code will be 0 (CEF_RESULT_CODE_NORMAL_EXIT).
Otherwise, see cef_resultcode_t for possible exit code values including
browser process initialization errors and normal early exit conditions (such
as CEF_RESULT_CODE_NORMAL_EXIT_PROCESS_NOTIFIED for process singleton
relaunch behavior).
```

<a id="sym-1777095"></a>

## cef_shutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 163 · prototype

```
CEF_EXPORT void cef_shutdown(void)
```

Комментарий исходника

```

This function should be called on the main application thread to shut down
the CEF browser process before the application exits. Do not call any other
CEF functions after calling this function.
```

<a id="sym-1777096"></a>

## cef_do_message_loop_work

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 180 · prototype

```
CEF_EXPORT void cef_do_message_loop_work(void)
```

Комментарий исходника

```

Perform a single iteration of CEF message loop processing. This function is
provided for cases where the CEF message loop must be integrated into an
existing application message loop. Use of this function is not recommended
for most users; use either the cef_run_message_loop() function or
cef_settings_t.multi_threaded_message_loop if possible. When using this
function care must be taken to balance performance against excessive CPU
usage. It is recommended to enable the cef_settings_t.external_message_pump
option when using this function so that
cef_browser_process_handler_t::on_schedule_message_pump_work() callbacks can
facilitate the scheduling process. This function should only be called on
the main application thread and only if cef_initialize() is called with a
cef_settings_t.multi_threaded_message_loop value of false (0). This function
will not block.
```

<a id="sym-1777097"></a>

## cef_run_message_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 190 · prototype

```
CEF_EXPORT void cef_run_message_loop(void)
```

Комментарий исходника

```

Run the CEF message loop. Use this function instead of an application-
provided message loop to get the best balance between performance and CPU
usage. This function should only be called on the main application thread
and only if cef_initialize() is called with a
cef_settings_t.multi_threaded_message_loop value of false (0). This function
will block until a quit message is received by the system.
```

<a id="sym-1777098"></a>

## cef_quit_message_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_app_capi.h, строка 197 · prototype

```
CEF_EXPORT void cef_quit_message_loop(void)
```

Комментарий исходника

```

Quit the CEF message loop that was started by calling
cef_run_message_loop(). This function should only be called on the main
application thread and only if cef_run_message_loop() was used.
```

<a id="sym-1777099"></a>

## _cef_browser_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_browser_capi.h, строка 182 · prototype

```
_cef_browser_t::size_t(CEF_CALLBACK * get_frame_count)
```

Комментарий исходника

```

Returns the number of frames that currently exist.
```

<a id="sym-1777100"></a>

## _cef_browser_host_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_browser_capi.h, строка 338 · prototype

```
_cef_browser_host_t::cef_window_handle_t(CEF_CALLBACK * get_window_handle)
```

Комментарий исходника

```

Retrieve the window handle (if any) for this browser. If this browser is
wrapped in a cef_browser_view_t this function should be called on the
browser process UI thread and it will return the handle for the top-level
native window.
```

<a id="sym-1777101"></a>

## _cef_browser_host_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_browser_capi.h, строка 347 · prototype

```
_cef_browser_host_t::cef_window_handle_t(CEF_CALLBACK * get_opener_window_handle)
```

Комментарий исходника

```

Retrieve the window handle (if any) of the browser that opened this
browser. Will return NULL for non-popup browsers or if this browser is
wrapped in a cef_browser_view_t. This function can be used in combination
with custom handling of modal windows.
```

<a id="sym-1777102"></a>

## _cef_browser_host_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_browser_capi.h, строка 978 · prototype

```
_cef_browser_host_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this browser (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1777103"></a>

## cef_browser_host_create_browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_browser_capi.h, строка 992 · prototype

```
CEF_EXPORT int cef_browser_host_create_browser(const cef_window_info_t * windowInfo,struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new browser using the window parameters specified by |windowInfo|.
All values will be copied internally and the actual window (if any) will be
created on the UI thread. If |request_context| is NULL the global request
context will be used. This function can be called on any browser process
thread and will not block. The optional |extra_info| parameter provides an
opportunity to specify extra information specific to the created browser
that will be passed to cef_render_process_handler_t::on_browser_created() in
the render process.
```

<a id="sym-1777104"></a>

## cef_browser_host_create_browser_sync

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_browser_capi.h, строка 1008 · prototype

```
CEF_EXPORT cef_browser_t * cef_browser_host_create_browser_sync(const cef_window_info_t * windowInfo,struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new browser using the window parameters specified by |windowInfo|.
If |request_context| is NULL the global request context will be used. This
function can only be called on the browser process UI thread. The optional
|extra_info| parameter provides an opportunity to specify extra information
specific to the created browser that will be passed to
cef_render_process_handler_t::on_browser_created() in the render process.
```

<a id="sym-1777105"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_command_line_capi.h, строка 118 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_command_line_string)
```

Комментарий исходника

```

Constructs and returns the represented command line string. Use this
function cautiously because quoting behavior is unclear.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777106"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_command_line_capi.h, строка 125 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_program)
```

Комментарий исходника

```

Get the program part of the command line string (the first item).

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777107"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_command_line_capi.h, строка 150 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_switch_value)
```

Комментарий исходника

```

Returns the value associated with the given switch. If the switch has no
value or isn't present this function returns the NULL string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777108"></a>

## cef_command_line_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_command_line_capi.h, строка 203 · prototype

```
CEF_EXPORT cef_command_line_t * cef_command_line_create(void)
```

Комментарий исходника

```

Create a new cef_command_line_t instance.
```

<a id="sym-1777109"></a>

## cef_command_line_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_command_line_capi.h, строка 209 · prototype

```
CEF_EXPORT cef_command_line_t * cef_command_line_get_global(void)
```

Комментарий исходника

```

Returns the singleton global cef_command_line_t object. The returned object
will be read-only.
```

<a id="sym-1777110"></a>

## _cef_context_menu_params_t::cef_context_menu_type_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 233 · prototype

```
_cef_context_menu_params_t::cef_context_menu_type_flags_t(CEF_CALLBACK * get_type_flags)
```

Комментарий исходника

```

Returns flags representing the type of node that the context menu was
invoked on.
```

<a id="sym-1777111"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 241 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_link_url)
```

Комментарий исходника

```

Returns the URL of the link, if any, that encloses the node that the
context menu was invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777112"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 249 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_unfiltered_link_url)
```

Комментарий исходника

```

Returns the link URL, if any, to be used ONLY for "copy link address". We
don't validate this field in the frontend process.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777113"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 258 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_source_url)
```

Комментарий исходника

```

Returns the source URL, if any, for the element that the context menu was
invoked on. Example of elements with source URLs are img, audio, and
video.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777114"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 273 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_title_text)
```

Комментарий исходника

```

Returns the title text or the alt text if the context menu was invoked on
an image.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777115"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 281 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_page_url)
```

Комментарий исходника

```

Returns the URL of the top level page that the context menu was invoked
on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777116"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 288 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_frame_url)
```

Комментарий исходника

```

Returns the URL of the subframe that the context menu was invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777117"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 296 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_frame_charset)
```

Комментарий исходника

```

Returns the character encoding of the subframe that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777118"></a>

## _cef_context_menu_params_t::cef_context_menu_media_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 302 · prototype

```
_cef_context_menu_params_t::cef_context_menu_media_type_t(CEF_CALLBACK * get_media_type)
```

Комментарий исходника

```

Returns the type of context node that the context menu was invoked on.
```

<a id="sym-1777119"></a>

## _cef_context_menu_params_t::cef_context_menu_media_state_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 309 · prototype

```
_cef_context_menu_params_t::cef_context_menu_media_state_flags_t(CEF_CALLBACK * get_media_state_flags)
```

Комментарий исходника

```

Returns flags representing the actions supported by the media element, if
any, that the context menu was invoked on.
```

<a id="sym-1777120"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 317 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_text)
```

Комментарий исходника

```

Returns the text of the selection, if any, that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777121"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 325 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_misspelled_word)
```

Комментарий исходника

```

Returns the text of the misspelled word, if any, that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777122"></a>

## _cef_context_menu_params_t::cef_context_menu_edit_state_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_context_menu_handler_capi.h, строка 353 · prototype

```
_cef_context_menu_params_t::cef_context_menu_edit_state_flags_t(CEF_CALLBACK * get_edit_state_flags)
```

Комментарий исходника

```

Returns flags representing the actions supported by the editable node, if
any, that the context menu was invoked on.
```

<a id="sym-1777123"></a>

## cef_cookie_manager_get_global_manager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_cookie_capi.h, строка 132 · prototype

```
CEF_EXPORT cef_cookie_manager_t * cef_cookie_manager_get_global_manager(struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Returns the global cookie manager. By default data will be stored at
cef_settings_t.cache_path if specified or in memory otherwise. If |callback|
is non-NULL it will be executed asnychronously on the UI thread after the
manager's storage has been initialized. Using this function is equivalent to
calling cef_request_context_t::cef_request_context_get_global_context()-
>GetDefaultCookieManager().
```

<a id="sym-1777124"></a>

## cef_crash_reporting_enabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_crash_util_capi.h, строка 142 · prototype

```
CEF_EXPORT int cef_crash_reporting_enabled(void)
```

Комментарий исходника

```

Crash reporting is configured using an INI-style config file named
"crash_reporter.cfg". On Windows and Linux this file must be placed next to
the main application executable. On macOS this file must be placed in the
top-level app bundle Resources directory (e.g.
"<appname>.app/Contents/Resources"). File contents are as follows:

<pre>
# Comments start with a hash character and must be on their own line.

[Config]
ProductName=<Value of the "prod" crash key; defaults to "cef">
ProductVersion=<Value of the "ver" crash key; defaults to the CEF version>
AppName=<Windows only; App-specific folder name component for storing crash
information; default to "CEF">
ExternalHandler=<Windows only; Name of the external handler exe to use
instead of re-launching the main exe; default to empty>
BrowserCrashForwardingEnabled=<macOS only; True if browser process crashes
should be forwarded to the system crash
reporter; default to false>
ServerURL=<crash server URL; default to empty>
RateLimitEnabled=<True if uploads should be rate limited; default to true>
MaxUploadsPerDay=<Max uploads per 24 hours, used if rate limit is enabled;
default to 5>
MaxDatabaseSizeInMb=<Total crash report disk usage greater than this value
will cause older reports to be deleted; default to 20>
MaxDatabaseAgeInDays=<Crash reports older than this value will be deleted;
default to 5>

[CrashKeys]
my_key1=<small|medium|large>
my_key2=<small|medium|large>
</pre>

<b>Config section:</b>

If "ProductName" and/or "ProductVersion" are set then the specified values
will be included in the crash dump metadata. On macOS if these values are
set to NULL then they will be retrieved from the Info.plist file using the
"CFBundleName" and "CFBundleShortVersionString" keys respectively.

If "AppName" is set on Windows then crash report information (metrics,
database and dumps) will be stored locally on disk under the
"C:\Users\[CurrentUser]\AppData\Local\[AppName]\User Data" folder. On other
platforms the cef_settings_t.root_cache_path value will be used.

If "ExternalHandler" is set on Windows then the specified exe will be
launched as the crashpad-handler instead of re-launching the main process
exe. The value can be an absolute path or a path relative to the main exe
directory. On Linux the cef_settings_t.browser_subprocess_path value will be
used. On macOS the existing subprocess app bundle will be used.

If "BrowserCrashForwardingEnabled" is set to true (1) on macOS then browser
process crashes will be forwarded to the system crash reporter. This results
in the crash UI dialog being displayed to the user and crash reports being
logged under "~/Library/Logs/DiagnosticReports". Forwarding of crash reports
from non-browser processes and Debug builds is always disabled.

If "ServerURL" is set then crashes will be uploaded as a multi-part POST
request to the specified URL. Otherwise, reports will only be stored locally
on disk.

If "RateLimitEnabled" is set to true (1) then crash report uploads will be
rate limited as follows:
1. If "MaxUploadsPerDay" is set to a positive value then at most the
specified number of crashes will be uploaded in each 24 hour period.
2. If crash upload fails due to a network or server error then an
incremental backoff delay up to a maximum of 24 hours will be applied
for retries.
3. If a backoff delay is applied and "MaxUploadsPerDay" is > 1 then the
"MaxUploadsPerDay" value will be reduced to 1 until the client is
restarted. This helps to avoid an upload flood when the network or
server error is resolved.
Rate limiting is not supported on Linux.

If "MaxDatabaseSizeInMb" is set to a positive value then crash report
storage on disk will be limited to that size in megabytes. For example, on
Windows each dump is about 600KB so a "MaxDatabaseSizeInMb" value of 20
equates to about 34 crash reports stored on disk. Not supported on Linux.

If "MaxDatabaseAgeInDays" is set to a positive value then crash reports
older than the specified age in days will be deleted. Not supported on
Linux.

<b>CrashKeys section:</b>

A maximum of 26 crash keys of each size can be specified for use by the
application. Crash key values will be truncated based on the specified size
(small = 64 bytes, medium = 256 bytes, large = 1024 bytes). The value of
crash keys can be set from any thread or process using the
CefSetCrashKeyValue function. These key/value pairs will be sent to the
crash server along with the crash dump file.
```

<a id="sym-1777125"></a>

## cef_set_crash_key_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_crash_util_capi.h, строка 147 · prototype

```
CEF_EXPORT void cef_set_crash_key_value(const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Sets or clears a specific key-value pair from the crash metadata.
```

<a id="sym-1777126"></a>

## _cef_domdocument_t::cef_dom_document_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 86 · prototype

```
_cef_domdocument_t::cef_dom_document_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the document type.
```

<a id="sym-1777127"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 111 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Returns the title of an HTML document.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777128"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 147 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_as_markup)
```

Комментарий исходника

```

Returns the contents of this selection as markup.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777129"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 154 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_as_text)
```

Комментарий исходника

```

Returns the contents of this selection as text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777130"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 161 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_base_url)
```

Комментарий исходника

```

Returns the base URL for the document.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777131"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 169 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_complete_url)
```

Комментарий исходника

```

Returns a complete URL based on the document base URL and the specified
partial URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777132"></a>

## _cef_domnode_t::cef_dom_node_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 187 · prototype

```
_cef_domnode_t::cef_dom_node_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the type for this node.
```

<a id="sym-1777133"></a>

## _cef_domnode_t::cef_dom_form_control_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 212 · prototype

```
_cef_domnode_t::cef_dom_form_control_type_t(CEF_CALLBACK * get_form_control_element_type)
```

Комментарий исходника

```

Returns the type of this form control element node.
```

<a id="sym-1777134"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 226 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name of this node.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777135"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 232 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_value)
```

Комментарий исходника

```

Returns the value of this node.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777136"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 244 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_as_markup)
```

Комментарий исходника

```

Returns the contents of this node as markup.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777137"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 291 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_tag_name)
```

Комментарий исходника

```

Returns the tag name of this element.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777138"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 309 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_attribute)
```

Комментарий исходника

```

Returns the element attribute named |attrName|.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777139"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 331 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_inner_text)
```

Комментарий исходника

```

Returns the inner text of the element.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777140"></a>

## _cef_domnode_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_dom_capi.h, строка 338 · prototype

```
_cef_domnode_t::cef_rect_t(CEF_CALLBACK * get_element_bounds)
```

Комментарий исходника

```

Returns the bounds of the element in device pixels. Use
"window.devicePixelRatio" to convert to/from CSS pixels.
```

<a id="sym-1777141"></a>

## _cef_download_item_t::cef_download_interrupt_reason_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 87 · prototype

```
_cef_download_item_t::cef_download_interrupt_reason_t(CEF_CALLBACK * get_interrupt_reason)
```

Комментарий исходника

```

Returns the most recent interrupt reason.
```

<a id="sym-1777142"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 93 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_current_speed)
```

Комментарий исходника

```

Returns a simple speed estimate in bytes/s.
```

<a id="sym-1777143"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 104 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_total_bytes)
```

Комментарий исходника

```

Returns the total number of bytes.
```

<a id="sym-1777144"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 109 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_received_bytes)
```

Комментарий исходника

```

Returns the number of received bytes.
```

<a id="sym-1777145"></a>

## _cef_download_item_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 114 · prototype

```
_cef_download_item_t::cef_basetime_t(CEF_CALLBACK * get_start_time)
```

Комментарий исходника

```

Returns the time that the download started.
```

<a id="sym-1777146"></a>

## _cef_download_item_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 120 · prototype

```
_cef_download_item_t::cef_basetime_t(CEF_CALLBACK * get_end_time)
```

Комментарий исходника

```

Returns the time that the download ended.
```

<a id="sym-1777147"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 126 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_full_path)
```

Комментарий исходника

```

Returns the full path to the downloaded or downloading file.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777148"></a>

## _cef_download_item_t::uint32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 132 · prototype

```
_cef_download_item_t::uint32_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the unique identifier for this download.
```

<a id="sym-1777149"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 138 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777150"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 145 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_original_url)
```

Комментарий исходника

```

Returns the original URL before any redirections.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777151"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 152 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_suggested_file_name)
```

Комментарий исходника

```

Returns the suggested file name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777152"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 159 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_content_disposition)
```

Комментарий исходника

```

Returns the content disposition.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777153"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_download_item_capi.h, строка 166 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_mime_type)
```

Комментарий исходника

```

Returns the mime type.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777154"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 90 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_url)
```

Комментарий исходника

```

Return the link URL that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777155"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 97 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_title)
```

Комментарий исходника

```

Return the title associated with the link being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777156"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 104 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_metadata)
```

Комментарий исходника

```

Return the metadata, if any, associated with the link being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777157"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 111 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_text)
```

Комментарий исходника

```

Return the plain text fragment that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777158"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 118 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_html)
```

Комментарий исходника

```

Return the text/html fragment that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777159"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 126 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_base_url)
```

Комментарий исходника

```

Return the base URL that the fragment came from. This value is used for
resolving relative URLs and may be NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777160"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 133 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_file_name)
```

Комментарий исходника

```

Return the name of the file being dragged out of the browser window.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777161"></a>

## _cef_drag_data_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 142 · prototype

```
_cef_drag_data_t::size_t(CEF_CALLBACK * get_file_contents)
```

Комментарий исходника

```

Write the contents of the file being dragged out of the web view into
|writer|. Returns the number of bytes sent to |writer|. If |writer| is
NULL this function will return the size of the file contents in bytes.
Call get_file_name() to get a suggested name for the file.
```

<a id="sym-1777162"></a>

## _cef_drag_data_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 223 · prototype

```
_cef_drag_data_t::cef_point_t(CEF_CALLBACK * get_image_hotspot)
```

Комментарий исходника

```

Get the image hotspot (drag start location relative to image dimensions).
```

<a id="sym-1777163"></a>

## cef_drag_data_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_drag_data_capi.h, строка 234 · prototype

```
CEF_EXPORT cef_drag_data_t * cef_drag_data_create(void)
```

Комментарий исходника

```

Create a new cef_drag_data_t object.
```

<a id="sym-1777164"></a>

## cef_create_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 55 · prototype

```
CEF_EXPORT int cef_create_directory(const cef_string_t * full_path)
```

Комментарий исходника

```

Creates a directory and all parent directories if they don't already exist.
Returns true (1) on successful creation or if the directory already exists.
The directory is only readable by the current user. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1777165"></a>

## cef_get_temp_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 65 · prototype

```
CEF_EXPORT int cef_get_temp_directory(cef_string_t * temp_dir)
```

Комментарий исходника

```

Get the temporary directory provided by the system.

WARNING: In general, you should use the temp directory variants below
instead of this function. Those variants will ensure that the proper
permissions are set so that other users on the system can't edit them while
they're open (which could lead to security issues).
```

<a id="sym-1777166"></a>

## cef_create_new_temp_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 74 · prototype

```
CEF_EXPORT int cef_create_new_temp_directory(const cef_string_t * prefix,cef_string_t * new_temp_path)
```

Комментарий исходника

```

Creates a new directory. On Windows if |prefix| is provided the new
directory name is in the format of "prefixyyyy". Returns true (1) on success
and sets |new_temp_path| to the full path of the directory that was created.
The directory is only readable by the current user. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1777167"></a>

## cef_create_temp_directory_in_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 85 · prototype

```
CEF_EXPORT int cef_create_temp_directory_in_directory(const cef_string_t * base_dir,const cef_string_t * prefix,cef_string_t * new_dir)
```

Комментарий исходника

```

Creates a directory within another directory. Extra characters will be
appended to |prefix| to ensure that the new directory does not have the same
name as an existing directory. Returns true (1) on success and sets
|new_dir| to the full path of the directory that was created. The directory
is only readable by the current user. Calling this function on the browser
process UI or IO threads is not allowed.
```

<a id="sym-1777168"></a>

## cef_directory_exists

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 94 · prototype

```
CEF_EXPORT int cef_directory_exists(const cef_string_t * path)
```

Комментарий исходника

```

Returns true (1) if the given path exists and is a directory. Calling this
function on the browser process UI or IO threads is not allowed.
```

<a id="sym-1777169"></a>

## cef_delete_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 105 · prototype

```
CEF_EXPORT int cef_delete_file(const cef_string_t * path,int recursive)
```

Комментарий исходника

```

Deletes the given path whether it's a file or a directory. If |path| is a
directory all contents will be deleted.  If |recursive| is true (1) any sub-
directories and their contents will also be deleted (equivalent to executing
"rm -rf", so use with caution). On POSIX environments if |path| is a
symbolic link then only the symlink will be deleted. Returns true (1) on
successful deletion or if |path| does not exist. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1777170"></a>

## cef_zip_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 113 · prototype

```
CEF_EXPORT int cef_zip_directory(const cef_string_t * src_dir,const cef_string_t * dest_file,int include_hidden_files)
```

Комментарий исходника

```

Writes the contents of |src_dir| into a zip archive at |dest_file|. If
|include_hidden_files| is true (1) files starting with "." will be included.
Returns true (1) on success.  Calling this function on the browser process
UI or IO threads is not allowed.
```

<a id="sym-1777171"></a>

## cef_load_crlsets_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_file_util_capi.h, строка 126 · prototype

```
CEF_EXPORT void cef_load_crlsets_file(const cef_string_t * path)
```

Комментарий исходника

```

Loads the existing "Certificate Revocation Lists" file that is managed by
Google Chrome. This file can generally be found in Chrome's User Data
directory (e.g. "C:\Users\[User]\AppData\Local\Google\Chrome\User Data\" on
Windows) and is updated periodically by Chrome's component updater service.
Must be called in the browser process after the context has been
initialized. See https://dev.chromium.org/Home/chromium-security/crlsets for
background.
```

<a id="sym-1777172"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_frame_capi.h, строка 178 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name for this frame. If the frame has an assigned name (for
example, set via the iframe "name" attribute) then that value will be
returned. Otherwise a unique name will be constructed based on the frame
parent hierarchy. The main (top-level) frame will always have an NULL name
value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777173"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_frame_capi.h, строка 185 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_identifier)
```

Комментарий исходника

```

Returns the globally unique identifier for this frame or NULL if the
underlying frame does not yet exist.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777174"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_frame_capi.h, строка 198 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the URL currently loaded in this frame.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777175"></a>

## cef_is_rtl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_i18n_util_capi.h, строка 52 · prototype

```
CEF_EXPORT int cef_is_rtl(void)
```

Комментарий исходника

```

Returns true (1) if the application text direction is right-to-left.
```

<a id="sym-1777176"></a>

## _cef_image_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_image_capi.h, строка 115 · prototype

```
_cef_image_t::size_t(CEF_CALLBACK * get_width)
```

Комментарий исходника

```

Returns the image width in density independent pixel (DIP) units.
```

<a id="sym-1777177"></a>

## _cef_image_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_image_capi.h, строка 120 · prototype

```
_cef_image_t::size_t(CEF_CALLBACK * get_height)
```

Комментарий исходника

```

Returns the image height in density independent pixel (DIP) units.
```

<a id="sym-1777178"></a>

## cef_image_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_image_capi.h, строка 200 · prototype

```
CEF_EXPORT cef_image_t * cef_image_create(void)
```

Комментарий исходника

```

Create a new cef_image_t. It will initially be NULL. Use the Add*()
functions to add representations at different scale factors.
```

<a id="sym-1777179"></a>

## cef_media_router_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_media_router_capi.h, строка 120 · prototype

```
CEF_EXPORT cef_media_router_t * cef_media_router_get_global(struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Returns the MediaRouter object associated with the global request context.
If |callback| is non-NULL it will be executed asnychronously on the UI
thread after the manager's storage has been initialized. Equivalent to
calling cef_request_context_t::cef_request_context_get_global_context()-
>get_media_router().
```

<a id="sym-1777180"></a>

## _cef_media_route_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_media_router_capi.h, строка 186 · prototype

```
_cef_media_route_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID for this route.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777181"></a>

## _cef_media_sink_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_media_router_capi.h, строка 252 · prototype

```
_cef_media_sink_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID for this sink.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777182"></a>

## _cef_media_sink_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_media_router_capi.h, строка 258 · prototype

```
_cef_media_sink_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name of this sink.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777183"></a>

## _cef_media_sink_t::cef_media_sink_icon_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_media_router_capi.h, строка 263 · prototype

```
_cef_media_sink_t::cef_media_sink_icon_type_t(CEF_CALLBACK * get_icon_type)
```

Комментарий исходника

```

Returns the icon type for this sink.
```

<a id="sym-1777184"></a>

## _cef_media_source_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_media_router_capi.h, строка 325 · prototype

```
_cef_media_source_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID (media source URN or URL) for this source.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777185"></a>

## _cef_menu_model_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_menu_model_capi.h, строка 75 · prototype

```
_cef_menu_model_t::size_t(CEF_CALLBACK * get_count)
```

Комментарий исходника

```

Returns the number of items in this menu.
```

<a id="sym-1777186"></a>

## _cef_menu_model_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_menu_model_capi.h, строка 195 · prototype

```
_cef_menu_model_t::cef_string_userfree_t(CEF_CALLBACK * get_label)
```

Комментарий исходника

```

Returns the label for the specified |command_id| or NULL if not found.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777187"></a>

## _cef_menu_model_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_menu_model_capi.h, строка 203 · prototype

```
_cef_menu_model_t::cef_string_userfree_t(CEF_CALLBACK * get_label_at)
```

Комментарий исходника

```

Returns the label at the specified |index| or NULL if not found due to
invalid range or the index being a separator.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777188"></a>

## _cef_menu_model_t::cef_menu_item_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_menu_model_capi.h, строка 224 · prototype

```
_cef_menu_model_t::cef_menu_item_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the item type for the specified |command_id|.
```

<a id="sym-1777189"></a>

## _cef_menu_model_t::cef_menu_item_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_menu_model_capi.h, строка 230 · prototype

```
_cef_menu_model_t::cef_menu_item_type_t(CEF_CALLBACK * get_type_at)
```

Комментарий исходника

```

Returns the item type at the specified |index|.
```

<a id="sym-1777190"></a>

## cef_menu_model_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_menu_model_capi.h, строка 510 · prototype

```
CEF_EXPORT cef_menu_model_t * cef_menu_model_create(struct _cef_menu_model_delegate_t * delegate)
```

Комментарий исходника

```

Create a new MenuModel with the specified |delegate|.
```

<a id="sym-1777191"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_navigation_entry_capi.h, строка 70 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the actual URL of the page. For some pages this may be data: URL
or similar. Use get_display_url() to return a display-friendly version.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777192"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_navigation_entry_capi.h, строка 77 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_display_url)
```

Комментарий исходника

```

Returns a display-friendly version of the URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777193"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_navigation_entry_capi.h, строка 85 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_original_url)
```

Комментарий исходника

```

Returns the original URL that was entered by the user before any
redirects.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777194"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_navigation_entry_capi.h, строка 92 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Returns the title set by the page. This value may be NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777195"></a>

## _cef_navigation_entry_t::cef_transition_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_navigation_entry_capi.h, строка 99 · prototype

```
_cef_navigation_entry_t::cef_transition_type_t(CEF_CALLBACK * get_transition_type)
```

Комментарий исходника

```

Returns the transition type which indicates what the user did to move to
this page from the previous page.
```

<a id="sym-1777196"></a>

## _cef_navigation_entry_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_navigation_entry_capi.h, строка 112 · prototype

```
_cef_navigation_entry_t::cef_basetime_t(CEF_CALLBACK * get_completion_time)
```

Комментарий исходника

```

Returns the time for the last known successful navigation completion. A
navigation may be completed more than once if the page is reloaded. May be
0 if the navigation has not yet completed.
```

<a id="sym-1777197"></a>

## cef_add_cross_origin_whitelist_entry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_origin_whitelist_capi.h, строка 86 · prototype

```
CEF_EXPORT int cef_add_cross_origin_whitelist_entry(const cef_string_t * source_origin,const cef_string_t * target_protocol,const cef_string_t * target_domain,int allow_target_subdomains)
```

Комментарий исходника

```

Add an entry to the cross-origin access whitelist.

The same-origin policy restricts how scripts hosted from different origins
(scheme + domain + port) can communicate. By default, scripts can only
access resources with the same origin. Scripts hosted on the HTTP and HTTPS
schemes (but no other schemes) can use the "Access-Control-Allow-Origin"
header to allow cross-origin requests. For example,
https://source.example.com can make XMLHttpRequest requests on
http://target.example.com if the http://target.example.com request returns
an "Access-Control-Allow-Origin: https://source.example.com" response
header.

Scripts in separate frames or iframes and hosted from the same protocol and
domain suffix can execute cross-origin JavaScript if both pages set the
document.domain value to the same domain suffix. For example,
scheme://foo.example.com and scheme://bar.example.com can communicate using
JavaScript if both domains set document.domain="example.com".

This function is used to allow access to origins that would otherwise
violate the same-origin policy. Scripts hosted underneath the fully
qualified |source_origin| URL (like http://www.example.com) will be allowed
access to all resources hosted on the specified |target_protocol| and
|target_domain|. If |target_domain| is non-NULL and
|allow_target_subdomains| is false (0) only exact domain matches will be
allowed. If |target_domain| contains a top- level domain component (like
"example.com") and |allow_target_subdomains| is true (1) sub-domain matches
will be allowed. If |target_domain| is NULL and |allow_target_subdomains| if
true (1) all domains and IP addresses will be allowed.

This function cannot be used to bypass the restrictions on local or display
isolated schemes. See the comments on CefRegisterCustomScheme for more
information.

This function may be called on any thread. Returns false (0) if
|source_origin| is invalid or the whitelist cannot be accessed.
```

<a id="sym-1777198"></a>

## cef_remove_cross_origin_whitelist_entry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_origin_whitelist_capi.h, строка 96 · prototype

```
CEF_EXPORT int cef_remove_cross_origin_whitelist_entry(const cef_string_t * source_origin,const cef_string_t * target_protocol,const cef_string_t * target_domain,int allow_target_subdomains)
```

Комментарий исходника

```

Remove an entry from the cross-origin access whitelist. Returns false (0) if
|source_origin| is invalid or the whitelist cannot be accessed.
```

<a id="sym-1777199"></a>

## cef_clear_cross_origin_whitelist

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_origin_whitelist_capi.h, строка 106 · prototype

```
CEF_EXPORT int cef_clear_cross_origin_whitelist(void)
```

Комментарий исходника

```

Remove all entries from the cross-origin access whitelist. Returns false (0)
if the whitelist cannot be accessed.
```

<a id="sym-1777200"></a>

## cef_resolve_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 53 · prototype

```
CEF_EXPORT int cef_resolve_url(const cef_string_t * base_url,const cef_string_t * relative_url,cef_string_t * resolved_url)
```

Комментарий исходника

```

Combines specified |base_url| and |relative_url| into |resolved_url|.
Returns false (0) if one of the URLs is NULL or invalid.
```

<a id="sym-1777201"></a>

## cef_parse_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 61 · prototype

```
CEF_EXPORT int cef_parse_url(const cef_string_t * url,struct _cef_urlparts_t * parts)
```

Комментарий исходника

```

Parse the specified |url| into its component parts. Returns false (0) if the
URL is NULL or invalid.
```

<a id="sym-1777202"></a>

## cef_create_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 69 · prototype

```
CEF_EXPORT int cef_create_url(const struct _cef_urlparts_t * parts,cef_string_t * url)
```

Комментарий исходника

```

Creates a URL from the specified |parts|, which must contain a non-NULL spec
or a non-NULL host and path (at a minimum), but not both. Returns false (0)
if |parts| isn't initialized as described.
```

<a id="sym-1777203"></a>

## cef_format_url_for_security_display

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 84 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_format_url_for_security_display(const cef_string_t * origin_url)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777204"></a>

## cef_get_mime_type

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 92 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_get_mime_type(const cef_string_t * extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777205"></a>

## cef_get_extensions_for_mime_type

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 100 · prototype

```
CEF_EXPORT void cef_get_extensions_for_mime_type(const cef_string_t * mime_type,cef_string_list_t extensions)
```

Комментарий исходника

```

Get the extensions associated with the given mime type. This should be
passed in lower case. There could be multiple extensions for a given mime
type, like "html,htm" for "text/html", or "txt,text,html,..." for "text/*".
Any existing elements in the provided vector will not be erased.
```

<a id="sym-1777206"></a>

## cef_base64encode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 107 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_base64encode(const void * data,size_t data_size)
```

Комментарий исходника

```

Encodes |data| as a base64 string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777207"></a>

## cef_base64decode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 114 · prototype

```
CEF_EXPORT struct _cef_binary_value_t * cef_base64decode(const cef_string_t * data)
```

Комментарий исходника

```

Decodes the base64 encoded string |data|. The returned value will be NULL if
the decoding fails.
```

<a id="sym-1777208"></a>

## cef_uriencode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 124 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_uriencode(const cef_string_t * text,int use_plus)
```

Комментарий исходника

```

Escapes characters in |text| which are unsuitable for use as a query
parameter value. Everything except alphanumerics and -_.!~*'() will be
converted to "%XX". If |use_plus| is true (1) spaces will change to "+". The
result is basically the same as encodeURIComponent in Javacript.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777209"></a>

## cef_uridecode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 139 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_uridecode(const cef_string_t * text,int convert_to_utf8,cef_uri_unescape_rule_t unescape_rule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777210"></a>

## cef_parse_json

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 147 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_json(const cef_string_t * json_string,cef_json_parser_options_t options)
```

Комментарий исходника

```

Parses the specified |json_string| and returns a dictionary or list
representation. If JSON parsing fails this function returns NULL.
```

<a id="sym-1777211"></a>

## cef_parse_json_buffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 156 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_json_buffer(const void * json,size_t json_size,cef_json_parser_options_t options)
```

Комментарий исходника

```

Parses the specified UTF8-encoded |json| buffer of size |json_size| and
returns a dictionary or list representation. If JSON parsing fails this
function returns NULL.
```

<a id="sym-1777212"></a>

## cef_parse_jsonand_return_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 166 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_jsonand_return_error(const cef_string_t * json_string,cef_json_parser_options_t options,cef_string_t * error_msg_out)
```

Комментарий исходника

```

Parses the specified |json_string| and returns a dictionary or list
representation. If JSON parsing fails this function returns NULL and
populates |error_msg_out| with a formatted error message.
```

<a id="sym-1777213"></a>

## cef_write_json

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_parser_capi.h, строка 178 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_write_json(struct _cef_value_t * node,cef_json_writer_options_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777214"></a>

## cef_get_path

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_path_util_capi.h, строка 53 · prototype

```
CEF_EXPORT int cef_get_path(cef_path_key_t key,cef_string_t * path)
```

Комментарий исходника

```

Retrieve the path associated with the specified |key|. Returns true (1) on
success. Can be called on any thread in the browser process.
```

<a id="sym-1777215"></a>

## cef_preference_manager_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_preference_capi.h, строка 142 · prototype

```
CEF_EXPORT cef_preference_manager_t * cef_preference_manager_get_global(void)
```

Комментарий исходника

```

Returns the global preference manager object.
```

<a id="sym-1777216"></a>

## _cef_print_handler_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_print_handler_capi.h, строка 150 · prototype

```
_cef_print_handler_t::cef_size_t(CEF_CALLBACK * get_pdf_paper_size)
```

Комментарий исходника

```

Return the PDF paper size in device units. Used in combination with
cef_browser_host_t::print_to_pdf().
```

<a id="sym-1777217"></a>

## _cef_print_settings_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_print_settings_capi.h, строка 102 · prototype

```
_cef_print_settings_t::cef_string_userfree_t(CEF_CALLBACK * get_device_name)
```

Комментарий исходника

```

Get the device name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777218"></a>

## _cef_print_settings_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_print_settings_capi.h, строка 125 · prototype

```
_cef_print_settings_t::size_t(CEF_CALLBACK * get_page_ranges_count)
```

Комментарий исходника

```

Returns the number of page ranges that currently exist.
```

<a id="sym-1777219"></a>

## _cef_print_settings_t::cef_color_model_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_print_settings_capi.h, строка 166 · prototype

```
_cef_print_settings_t::cef_color_model_t(CEF_CALLBACK * get_color_model)
```

Комментарий исходника

```

Get the color model.
```

<a id="sym-1777220"></a>

## _cef_print_settings_t::cef_duplex_mode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_print_settings_capi.h, строка 189 · prototype

```
_cef_print_settings_t::cef_duplex_mode_t(CEF_CALLBACK * get_duplex_mode)
```

Комментарий исходника

```

Get the duplex mode.
```

<a id="sym-1777221"></a>

## cef_print_settings_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_print_settings_capi.h, строка 196 · prototype

```
CEF_EXPORT cef_print_settings_t * cef_print_settings_create(void)
```

Комментарий исходника

```

Create a new cef_print_settings_t object.
```

<a id="sym-1777222"></a>

## _cef_process_message_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_process_message_capi.h, строка 83 · prototype

```
_cef_process_message_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the message name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777223"></a>

## cef_process_message_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_process_message_capi.h, строка 104 · prototype

```
CEF_EXPORT cef_process_message_t * cef_process_message_create(const cef_string_t * name)
```

Комментарий исходника

```

Create a new cef_process_message_t object with the specified name.
```

<a id="sym-1777224"></a>

## cef_launch_process

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_process_util_capi.h, строка 59 · prototype

```
CEF_EXPORT int cef_launch_process(struct _cef_command_line_t * command_line)
```

Комментарий исходника

```

Launches the process specified via |command_line|. Returns true (1) upon
success. Must be called on the browser process TID_PROCESS_LAUNCHER thread.

Unix-specific notes:
- All file descriptors open in the parent process will be closed in the
child process except for stdin, stdout, and stderr.
- If the first argument on the command line does not contain a slash, PATH
will be searched. (See man execvp.)
```

<a id="sym-1777225"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 71 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Get the fully qualified URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777226"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 84 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_method)
```

Комментарий исходника

```

Get the request function type. The value will default to POST if post data
is provided and GET otherwise.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777227"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 105 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_referrer_url)
```

Комментарий исходника

```

Get the referrer URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777228"></a>

## _cef_request_t::cef_referrer_policy_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 111 · prototype

```
_cef_request_t::cef_referrer_policy_t(CEF_CALLBACK * get_referrer_policy)
```

Комментарий исходника

```

Get the referrer policy.
```

<a id="sym-1777229"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 145 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_header_by_name)
```

Комментарий исходника

```

Returns the first header value for |name| or an NULL string if not found.
Will not return the Referer value if any. Use GetHeaderMap instead if
|name| might have multiple values.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777230"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 186 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_first_party_for_cookies)
```

Комментарий исходника

```

Get the URL to the first party for cookies used in combination with
cef_urlrequest_t.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777231"></a>

## _cef_request_t::cef_resource_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 200 · prototype

```
_cef_request_t::cef_resource_type_t(CEF_CALLBACK * get_resource_type)
```

Комментарий исходника

```

Get the resource type for this request. Only available in the browser
process.
```

<a id="sym-1777232"></a>

## _cef_request_t::cef_transition_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 208 · prototype

```
_cef_request_t::cef_transition_type_t(CEF_CALLBACK * get_transition_type)
```

Комментарий исходника

```

Get the transition type for this request. Only available in the browser
process and only applies to requests that represent a main frame or sub-
frame navigation.
```

<a id="sym-1777233"></a>

## _cef_request_t::uint64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 217 · prototype

```
_cef_request_t::uint64_t(CEF_CALLBACK * get_identifier)
```

Комментарий исходника

```

Returns the globally unique identifier for this request or 0 if not
specified. Can be used by cef_resource_request_handler_t implementations
in the browser process to track a single request across multiple
callbacks.
```

<a id="sym-1777234"></a>

## cef_request_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 223 · prototype

```
CEF_EXPORT cef_request_t * cef_request_create(void)
```

Комментарий исходника

```

Create a new cef_request_t object.
```

<a id="sym-1777235"></a>

## _cef_post_data_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 251 · prototype

```
_cef_post_data_t::size_t(CEF_CALLBACK * get_element_count)
```

Комментарий исходника

```

Returns the number of existing post data elements.
```

<a id="sym-1777236"></a>

## cef_post_data_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 283 · prototype

```
CEF_EXPORT cef_post_data_t * cef_post_data_create(void)
```

Комментарий исходника

```

Create a new cef_post_data_t object.
```

<a id="sym-1777237"></a>

## _cef_post_data_element_t::cef_postdataelement_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 322 · prototype

```
_cef_post_data_element_t::cef_postdataelement_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Return the type of this post data element.
```

<a id="sym-1777238"></a>

## _cef_post_data_element_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 329 · prototype

```
_cef_post_data_element_t::cef_string_userfree_t(CEF_CALLBACK * get_file)
```

Комментарий исходника

```

Return the file name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777239"></a>

## _cef_post_data_element_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 335 · prototype

```
_cef_post_data_element_t::size_t(CEF_CALLBACK * get_bytes_count)
```

Комментарий исходника

```

Return the number of bytes.
```

<a id="sym-1777240"></a>

## _cef_post_data_element_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 341 · prototype

```
_cef_post_data_element_t::size_t(CEF_CALLBACK * get_bytes)
```

Комментарий исходника

```

Read up to |size| bytes into |bytes| and return the number of bytes
actually read.
```

<a id="sym-1777241"></a>

## cef_post_data_element_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_capi.h, строка 349 · prototype

```
CEF_EXPORT cef_post_data_element_t * cef_post_data_element_create(void)
```

Комментарий исходника

```

Create a new cef_post_data_element_t object.
```

<a id="sym-1777242"></a>

## _cef_request_context_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 129 · prototype

```
_cef_request_context_t::cef_string_userfree_t(CEF_CALLBACK * get_cache_path)
```

Комментарий исходника

```

Returns the cache path for this object. If NULL an "incognito mode" in-
memory cache is being used.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777243"></a>

## _cef_request_context_t::cef_content_setting_values_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 254 · prototype

```
_cef_request_context_t::cef_content_setting_values_t(CEF_CALLBACK * get_content_setting)
```

Комментарий исходника

```

Returns the current value for |content_type| that applies for the
specified URLs. If both URLs are NULL the default value will be returned.
Returns CEF_CONTENT_SETTING_VALUE_DEFAULT if no value is configured. Must
be called on the browser process UI thread.
```

<a id="sym-1777244"></a>

## _cef_request_context_t::cef_color_variant_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 297 · prototype

```
_cef_request_context_t::cef_color_variant_t(CEF_CALLBACK * get_chrome_color_scheme_mode)
```

Комментарий исходника

```

Returns the current Chrome color scheme mode (SYSTEM, LIGHT or DARK). Must
be called on the browser process UI thread.
```

<a id="sym-1777245"></a>

## _cef_request_context_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 304 · prototype

```
_cef_request_context_t::cef_color_t(CEF_CALLBACK * get_chrome_color_scheme_color)
```

Комментарий исходника

```

Returns the current Chrome color scheme color, or transparent (0) for the
default color. Must be called on the browser process UI thread.
```

<a id="sym-1777246"></a>

## _cef_request_context_t::cef_color_variant_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 311 · prototype

```
_cef_request_context_t::cef_color_variant_t(CEF_CALLBACK * get_chrome_color_scheme_variant)
```

Комментарий исходника

```

Returns the current Chrome color scheme variant. Must be called on the
browser process UI thread.
```

<a id="sym-1777247"></a>

## cef_request_context_get_global_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 318 · prototype

```
CEF_EXPORT cef_request_context_t * cef_request_context_get_global_context(void)
```

Комментарий исходника

```

Returns the global context object.
```

<a id="sym-1777248"></a>

## cef_request_context_create_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 324 · prototype

```
CEF_EXPORT cef_request_context_t * cef_request_context_create_context(const struct _cef_request_context_settings_t * settings,struct _cef_request_context_handler_t * handler)
```

Комментарий исходника

```

Creates a new context object with the specified |settings| and optional
|handler|.
```

<a id="sym-1777249"></a>

## cef_create_context_shared

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_request_context_capi.h, строка 332 · prototype

```
CEF_EXPORT cef_request_context_t * cef_create_context_shared(cef_request_context_t * other,struct _cef_request_context_handler_t * handler)
```

Комментарий исходника

```

Creates a new context object that shares storage with |other| and uses an
optional |handler|.
```

<a id="sym-1777250"></a>

## _cef_resource_bundle_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_resource_bundle_capi.h, строка 69 · prototype

```
_cef_resource_bundle_t::cef_string_userfree_t(CEF_CALLBACK * get_localized_string)
```

Комментарий исходника

```

Returns the localized string for the specified |string_id| or an NULL
string if the value is not found. Include cef_pack_strings.h for a listing
of valid string ID values.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777251"></a>

## cef_resource_bundle_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_resource_bundle_capi.h, строка 98 · prototype

```
CEF_EXPORT cef_resource_bundle_t * cef_resource_bundle_get_global(void)
```

Комментарий исходника

```

Returns the global resource bundle instance.
```

<a id="sym-1777252"></a>

## _cef_resource_request_handler_t::cef_return_value_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_resource_request_handler_capi.h, строка 94 · prototype

```
_cef_resource_request_handler_t::cef_return_value_t(CEF_CALLBACK * on_before_resource_load)
```

Комментарий исходника

```

Called on the IO thread before a resource request is loaded. The |browser|
and |frame| values represent the source of the request, and may be NULL
for requests originating from service workers or cef_urlrequest_t. To
redirect or change the resource load optionally modify |request|.
Modification of the request URL will be treated as a redirect. Return
RV_CONTINUE to continue the request immediately. Return RV_CONTINUE_ASYNC
and call cef_callback_t functions at a later time to continue or cancel
the request asynchronously. Return RV_CANCEL to cancel the request
immediately.
```

<a id="sym-1777253"></a>

## _cef_response_t::cef_errorcode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 67 · prototype

```
_cef_response_t::cef_errorcode_t(CEF_CALLBACK * get_error)
```

Комментарий исходника

```

Get the response error code. Returns ERR_NONE if there was no error.
```

<a id="sym-1777254"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 90 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_status_text)
```

Комментарий исходника

```

Get the response status text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777255"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 103 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_mime_type)
```

Комментарий исходника

```

Get the response mime type.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777256"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 116 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_charset)
```

Комментарий исходника

```

Get the response charset.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777257"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 129 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_header_by_name)
```

Комментарий исходника

```

Get the value for the specified response header field.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777258"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 159 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Get the resolved URL after redirects or changed as a result of HSTS.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777259"></a>

## cef_response_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_capi.h, строка 171 · prototype

```
CEF_EXPORT cef_response_t * cef_response_create(void)
```

Комментарий исходника

```

Create a new cef_response_t object.
```

<a id="sym-1777260"></a>

## _cef_response_filter_t::cef_response_filter_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_response_filter_capi.h, строка 96 · prototype

```
_cef_response_filter_t::cef_response_filter_status_t(CEF_CALLBACK * filter)
```

Комментарий исходника

```

Called to filter a chunk of data. Expected usage is as follows:

1. Read input data from |data_in| and set |data_in_read| to the number of
bytes that were read up to a maximum of |data_in_size|. |data_in| will
be NULL if |data_in_size| is zero.
2. Write filtered output data to |data_out| and set |data_out_written| to
the number of bytes that were written up to a maximum of
|data_out_size|. If no output data was written then all data must be
read from |data_in| (user must set |data_in_read| = |data_in_size|).
3. Return RESPONSE_FILTER_DONE if all output data was written or
RESPONSE_FILTER_NEED_MORE_DATA if output data is still pending.

This function will be called repeatedly until the input buffer has been
fully read (user sets |data_in_read| = |data_in_size|) and there is no
more input data to filter (the resource response is complete). This
function may then be called an additional time with an NULL input buffer
if the user filled the output buffer (set |data_out_written| =
|data_out_size|) and returned RESPONSE_FILTER_NEED_MORE_DATA to indicate
that output data is still pending.

Calls to this function will stop when one of the following conditions is
met:

1. There is no more input data to filter (the resource response is
complete) and the user sets |data_out_written| = 0 or returns
RESPONSE_FILTER_DONE to indicate that all data has been written, or;
2. The user returns RESPONSE_FILTER_ERROR to indicate an error.

Do not keep a reference to the buffers passed to this function.
```

<a id="sym-1777261"></a>

## cef_register_scheme_handler_factory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_scheme_capi.h, строка 122 · prototype

```
CEF_EXPORT int cef_register_scheme_handler_factory(const cef_string_t * scheme_name,const cef_string_t * domain_name,cef_scheme_handler_factory_t * factory)
```

Комментарий исходника

```

Register a scheme handler factory with the global request context. An NULL
|domain_name| value for a standard scheme will cause the factory to match
all domain names. The |domain_name| value will be ignored for non-standard
schemes. If |scheme_name| is a built-in scheme and no handler is returned by
|factory| then the built-in scheme handler factory will be called. If
|scheme_name| is a custom scheme then you must also implement the
cef_app_t::on_register_custom_schemes() function in all processes. This
function may be called multiple times to change or remove the factory that
matches the specified |scheme_name| and optional |domain_name|. Returns
false (0) if an error occurs. This function may be called on any thread in
the browser process. Using this function is equivalent to calling cef_reques
t_context_t::cef_request_context_get_global_context()-
>register_scheme_handler_factory().
```

<a id="sym-1777262"></a>

## cef_clear_scheme_handler_factories

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_scheme_capi.h, строка 134 · prototype

```
CEF_EXPORT int cef_clear_scheme_handler_factories(void)
```

Комментарий исходника

```

Clear all scheme handler factories registered with the global request
context. Returns false (0) on error. This function may be called on any
thread in the browser process. Using this function is equivalent to calling
cef_request_context_t::cef_request_context_get_global_context()-
>clear_scheme_handler_factories().
```

<a id="sym-1777263"></a>

## _cef_server_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_server_capi.h, строка 92 · prototype

```
_cef_server_t::cef_string_userfree_t(CEF_CALLBACK * get_address)
```

Комментарий исходника

```

Returns the server address including the port number.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777264"></a>

## cef_server_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_server_capi.h, строка 205 · prototype

```
CEF_EXPORT void cef_server_create(const cef_string_t * address,uint16_t port,int backlog,struct _cef_server_handler_t * handler)
```

Комментарий исходника

```

Create a new server that binds to |address| and |port|. |address| must be a
valid IPv4 or IPv6 address (e.g. 127.0.0.1 or ::1) and |port| must be a port
number outside of the reserved range (e.g. between 1025 and 65535 on most
platforms). |backlog| is the maximum number of pending connections. A new
thread will be created for each CreateServer call (the "dedicated server
thread"). It is therefore recommended to use a different
cef_server_handler_t instance for each CreateServer call to avoid thread
safety issues in the cef_server_handler_t implementation. The
cef_server_handler_t::OnServerCreated function will be called on the
dedicated server thread to report success or failure. See
cef_server_handler_t::OnServerCreated documentation for a description of
server lifespan.
```

<a id="sym-1777265"></a>

## _cef_shared_memory_region_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_shared_memory_region_capi.h, строка 66 · prototype

```
_cef_shared_memory_region_t::size_t(CEF_CALLBACK * size)
```

Комментарий исходника

```

Returns the size of the mapping in bytes. Returns 0 for invalid instances.
```

<a id="sym-1777266"></a>

## _cef_shared_process_message_builder_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_shared_process_message_builder_capi.h, строка 70 · prototype

```
_cef_shared_process_message_builder_t::size_t(CEF_CALLBACK * size)
```

Комментарий исходника

```

Returns the size of the shared memory region in bytes. Returns 0 for
invalid instances.
```

<a id="sym-1777267"></a>

## cef_shared_process_message_builder_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_shared_process_message_builder_capi.h, строка 94 · prototype

```
CEF_EXPORT cef_shared_process_message_builder_t * cef_shared_process_message_builder_create(const cef_string_t * name,size_t byte_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777268"></a>

## _cef_sslinfo_t::cef_cert_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_ssl_info_capi.h, строка 64 · prototype

```
_cef_sslinfo_t::cef_cert_status_t(CEF_CALLBACK * get_cert_status)
```

Комментарий исходника

```

Returns a bitmask containing any and all problems verifying the server
certificate.
```

<a id="sym-1777269"></a>

## cef_is_cert_status_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_ssl_info_capi.h, строка 76 · prototype

```
CEF_EXPORT int cef_is_cert_status_error(cef_cert_status_t status)
```

Комментарий исходника

```

Returns true (1) if the certificate status represents an error.
```

<a id="sym-1777270"></a>

## _cef_sslstatus_t::cef_cert_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_ssl_status_capi.h, строка 69 · prototype

```
_cef_sslstatus_t::cef_cert_status_t(CEF_CALLBACK * get_cert_status)
```

Комментарий исходника

```

Returns a bitmask containing any and all problems verifying the server
certificate.
```

<a id="sym-1777271"></a>

## _cef_sslstatus_t::cef_ssl_version_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_ssl_status_capi.h, строка 75 · prototype

```
_cef_sslstatus_t::cef_ssl_version_t(CEF_CALLBACK * get_sslversion)
```

Комментарий исходника

```

Returns the SSL version used for the SSL connection.
```

<a id="sym-1777272"></a>

## _cef_sslstatus_t::cef_ssl_content_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_ssl_status_capi.h, строка 81 · prototype

```
_cef_sslstatus_t::cef_ssl_content_status_t(CEF_CALLBACK * get_content_status)
```

Комментарий исходника

```

Returns a bitmask containing the page security content status.
```

<a id="sym-1777273"></a>

## _cef_read_handler_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 62 · prototype

```
_cef_read_handler_t::size_t(CEF_CALLBACK * read)
```

Комментарий исходника

```

Read raw binary data.
```

<a id="sym-1777274"></a>

## _cef_read_handler_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 79 · prototype

```
_cef_read_handler_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1777275"></a>

## _cef_stream_reader_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 107 · prototype

```
_cef_stream_reader_t::size_t(CEF_CALLBACK * read)
```

Комментарий исходника

```

Read raw binary data.
```

<a id="sym-1777276"></a>

## _cef_stream_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 124 · prototype

```
_cef_stream_reader_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1777277"></a>

## cef_stream_reader_create_for_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 142 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_file(const cef_string_t * fileName)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from a file.
```

<a id="sym-1777278"></a>

## cef_stream_reader_create_for_data

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 148 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_data(void * data,size_t size)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from data.
```

<a id="sym-1777279"></a>

## cef_stream_reader_create_for_handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 154 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_handler(cef_read_handler_t * handler)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from a custom handler.
```

<a id="sym-1777280"></a>

## _cef_write_handler_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 170 · prototype

```
_cef_write_handler_t::size_t(CEF_CALLBACK * write)
```

Комментарий исходника

```

Write raw binary data.
```

<a id="sym-1777281"></a>

## _cef_write_handler_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 187 · prototype

```
_cef_write_handler_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1777282"></a>

## _cef_stream_writer_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 215 · prototype

```
_cef_stream_writer_t::size_t(CEF_CALLBACK * write)
```

Комментарий исходника

```

Write raw binary data.
```

<a id="sym-1777283"></a>

## _cef_stream_writer_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 232 · prototype

```
_cef_stream_writer_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1777284"></a>

## cef_stream_writer_create_for_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 250 · prototype

```
CEF_EXPORT cef_stream_writer_t * cef_stream_writer_create_for_file(const cef_string_t * fileName)
```

Комментарий исходника

```

Create a new cef_stream_writer_t object for a file.
```

<a id="sym-1777285"></a>

## cef_stream_writer_create_for_handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_stream_capi.h, строка 256 · prototype

```
CEF_EXPORT cef_stream_writer_t * cef_stream_writer_create_for_handler(cef_write_handler_t * handler)
```

Комментарий исходника

```

Create a new cef_stream_writer_t object for a custom handler.
```

<a id="sym-1777286"></a>

## cef_task_runner_get_for_current_thread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_capi.h, строка 125 · prototype

```
CEF_EXPORT cef_task_runner_t * cef_task_runner_get_for_current_thread(void)
```

Комментарий исходника

```

Returns the task runner for the current thread. Only CEF threads will have
task runners. An NULL reference will be returned if this function is called
on an invalid thread.
```

<a id="sym-1777287"></a>

## cef_task_runner_get_for_thread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_capi.h, строка 130 · prototype

```
CEF_EXPORT cef_task_runner_t * cef_task_runner_get_for_thread(cef_thread_id_t threadId)
```

Комментарий исходника

```

Returns the task runner for the specified CEF thread.
```

<a id="sym-1777288"></a>

## cef_currently_on

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_capi.h, строка 137 · prototype

```
CEF_EXPORT int cef_currently_on(cef_thread_id_t threadId)
```

Комментарий исходника

```

Returns true (1) if called on the specified thread. Equivalent to using
cef_task_runner_t::GetForThread(threadId)->belongs_to_current_thread().
```

<a id="sym-1777289"></a>

## cef_post_task

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_capi.h, строка 143 · prototype

```
CEF_EXPORT int cef_post_task(cef_thread_id_t threadId,cef_task_t * task)
```

Комментарий исходника

```

Post a task for execution on the specified thread. Equivalent to using
cef_task_runner_t::GetForThread(threadId)->PostTask(task).
```

<a id="sym-1777290"></a>

## cef_post_delayed_task

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_capi.h, строка 150 · prototype

```
CEF_EXPORT int cef_post_delayed_task(cef_thread_id_t threadId,cef_task_t * task,int64_t delay_ms)
```

Комментарий исходника

```

Post a task for delayed execution on the specified thread. Equivalent to
using cef_task_runner_t::GetForThread(threadId)->PostDelayedTask(task,
delay_ms).
```

<a id="sym-1777291"></a>

## _cef_task_manager_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_manager_capi.h, строка 63 · prototype

```
_cef_task_manager_t::size_t(CEF_CALLBACK * get_tasks_count)
```

Комментарий исходника

```

Returns the number of tasks currently tracked by the task manager. Returns
0 if the function was called from the incorrect thread.
```

<a id="sym-1777292"></a>

## _cef_task_manager_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_manager_capi.h, строка 102 · prototype

```
_cef_task_manager_t::int64_t(CEF_CALLBACK * get_task_id_for_browser_id)
```

Комментарий исходника

```

Returns the task ID associated with the main task for |browser_id| (value
from cef_browser_t::GetIdentifier). Returns -1 if |browser_id| is invalid,
does not currently have an associated task, or the function was called
from the incorrect thread.
```

<a id="sym-1777293"></a>

## cef_task_manager_get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_task_manager_capi.h, строка 111 · prototype

```
CEF_EXPORT cef_task_manager_t * cef_task_manager_get(void)
```

Комментарий исходника

```

Returns the global task manager object. Returns nullptr if the function was
called from the incorrect thread.
```

<a id="sym-1777294"></a>

## _cef_thread_t::cef_platform_thread_id_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_thread_capi.h, строка 78 · prototype

```
_cef_thread_t::cef_platform_thread_id_t(CEF_CALLBACK * get_platform_thread_id)
```

Комментарий исходника

```

Returns the platform thread ID. It will return the same value after stop()
is called. This function is safe to call from any thread.
```

<a id="sym-1777295"></a>

## cef_thread_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_thread_capi.h, строка 106 · prototype

```
CEF_EXPORT cef_thread_t * cef_thread_create(const cef_string_t * display_name,cef_thread_priority_t priority,cef_message_loop_type_t message_loop_type,int stoppable,cef_com_init_mode_t com_init_mode)
```

Комментарий исходника

```

Create and start a new thread. This function does not block waiting for the
thread to run initialization. |display_name| is the name that will be used
to identify the thread. |priority| is the thread execution priority.
|message_loop_type| indicates the set of asynchronous events that the thread
can process. If |stoppable| is true (1) the thread will stopped and joined
on destruction or when stop() is called; otherwise, the thread cannot be
stopped and will be leaked on shutdown. On Windows the |com_init_mode| value
specifies how COM will be initialized for the thread. If |com_init_mode| is
set to COM_INIT_MODE_STA then |message_loop_type| must be set to ML_TYPE_UI.
```

<a id="sym-1777296"></a>

## cef_begin_tracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_trace_capi.h, строка 90 · prototype

```
CEF_EXPORT int cef_begin_tracing(const cef_string_t * categories,struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Start tracing events on all processes. Tracing is initialized asynchronously
and |callback| will be executed on the UI thread after initialization is
complete.

If CefBeginTracing was called previously, or if a CefEndTracingAsync call is
pending, CefBeginTracing will fail and return false (0).

|categories| is a comma-delimited list of category wildcards. A category can
have an optional '-' prefix to make it an excluded category. Having both
included and excluded categories in the same list is not supported.

Examples:
- "test_MyTest*"
- "test_MyTest*,test_OtherStuff"
- "-excluded_category1,-excluded_category2"

This function must be called on the browser process UI thread.
```

<a id="sym-1777297"></a>

## cef_end_tracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_trace_capi.h, строка 106 · prototype

```
CEF_EXPORT int cef_end_tracing(const cef_string_t * tracing_file,cef_end_tracing_callback_t * callback)
```

Комментарий исходника

```

Stop tracing events on all processes.

This function will fail and return false (0) if a previous call to
CefEndTracingAsync is already pending or if CefBeginTracing was not called.

|tracing_file| is the path at which tracing data will be written and
|callback| is the callback that will be executed once all processes have
sent their trace data. If |tracing_file| is NULL a new temporary file path
will be used. If |callback| is NULL no trace data will be written.

This function must be called on the browser process UI thread.
```

<a id="sym-1777298"></a>

## cef_now_from_system_trace_time

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_trace_capi.h, строка 114 · prototype

```
CEF_EXPORT int64_t cef_now_from_system_trace_time(void)
```

Комментарий исходника

```

Returns the current system trace time or, if none is defined, the current
high-res time. Can be used by clients to synchronize with the time
information in trace events.
```

<a id="sym-1777299"></a>

## _cef_urlrequest_t::cef_urlrequest_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_urlrequest_capi.h, строка 84 · prototype

```
_cef_urlrequest_t::cef_urlrequest_status_t(CEF_CALLBACK * get_request_status)
```

Комментарий исходника

```

Returns the request status.
```

<a id="sym-1777300"></a>

## _cef_urlrequest_t::cef_errorcode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_urlrequest_capi.h, строка 91 · prototype

```
_cef_urlrequest_t::cef_errorcode_t(CEF_CALLBACK * get_request_error)
```

Комментарий исходника

```

Returns the request error if status is UR_CANCELED or UR_FAILED, or 0
otherwise.
```

<a id="sym-1777301"></a>

## cef_urlrequest_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_urlrequest_capi.h, строка 129 · prototype

```
CEF_EXPORT cef_urlrequest_t * cef_urlrequest_create(struct _cef_request_t * request,struct _cef_urlrequest_client_t * client,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new URL request that is not associated with a specific browser or
frame. Use cef_frame_t::CreateURLRequest instead if you want the request to
have this association, in which case it may be handled differently (see
documentation on that function). A request created with this function may
only originate from the browser process, and will behave as follows:
- It may be intercepted by the client via CefResourceRequestHandler or
CefSchemeHandlerFactory.
- POST data may only contain only a single element of type PDE_TYPE_FILE
or PDE_TYPE_BYTES.
- If |request_context| is empty the global request context will be used.

The |request| object will be marked as read-only after calling this
function.
```

<a id="sym-1777302"></a>

## cef_v8context_get_current_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 146 · prototype

```
CEF_EXPORT cef_v8context_t * cef_v8context_get_current_context(void)
```

Комментарий исходника

```

Returns the current (top) context object in the V8 context stack.
```

<a id="sym-1777303"></a>

## cef_v8context_get_entered_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 151 · prototype

```
CEF_EXPORT cef_v8context_t * cef_v8context_get_entered_context(void)
```

Комментарий исходника

```

Returns the entered (bottom) context object in the V8 context stack.
```

<a id="sym-1777304"></a>

## cef_v8context_in_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 156 · prototype

```
CEF_EXPORT int cef_v8context_in_context(void)
```

Комментарий исходника

```

Returns true (1) if V8 is currently inside a context.
```

<a id="sym-1777305"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 309 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_message)
```

Комментарий исходника

```

Returns the exception message.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777306"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 316 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_source_line)
```

Комментарий исходника

```

Returns the line of source code that the exception occurred within.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777307"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 324 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_script_resource_name)
```

Комментарий исходника

```

Returns the resource name for the script from where the function causing
the error originates.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777308"></a>

## _cef_v8value_t::int32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 477 · prototype

```
_cef_v8value_t::int32_t(CEF_CALLBACK * get_int_value)
```

Комментарий исходника

```

Return an int value.
```

<a id="sym-1777309"></a>

## _cef_v8value_t::uint32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 482 · prototype

```
_cef_v8value_t::uint32_t(CEF_CALLBACK * get_uint_value)
```

Комментарий исходника

```

Return an unsigned int value.
```

<a id="sym-1777310"></a>

## _cef_v8value_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 492 · prototype

```
_cef_v8value_t::cef_basetime_t(CEF_CALLBACK * get_date_value)
```

Комментарий исходника

```

Return a Date value.
```

<a id="sym-1777311"></a>

## _cef_v8value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 498 · prototype

```
_cef_v8value_t::cef_string_userfree_t(CEF_CALLBACK * get_string_value)
```

Комментарий исходника

```

Return a string value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777312"></a>

## _cef_v8value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 684 · prototype

```
_cef_v8value_t::size_t(CEF_CALLBACK * get_array_buffer_byte_length)
```

Комментарий исходника

```

Returns the length (in bytes) of the ArrayBuffer.
```

<a id="sym-1777313"></a>

## _cef_v8value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 698 · prototype

```
_cef_v8value_t::cef_string_userfree_t(CEF_CALLBACK * get_function_name)
```

Комментарий исходника

```

Returns the function name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777314"></a>

## cef_v8value_create_undefined

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 764 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_undefined(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type undefined.
```

<a id="sym-1777315"></a>

## cef_v8value_create_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 769 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_null(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type null.
```

<a id="sym-1777316"></a>

## cef_v8value_create_bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 774 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_bool(int value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type bool.
```

<a id="sym-1777317"></a>

## cef_v8value_create_int

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 779 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_int(int32_t value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type int.
```

<a id="sym-1777318"></a>

## cef_v8value_create_uint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 784 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_uint(uint32_t value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type unsigned int.
```

<a id="sym-1777319"></a>

## cef_v8value_create_double

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 789 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_double(double value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type double.
```

<a id="sym-1777320"></a>

## cef_v8value_create_date

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 797 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_date(cef_basetime_t date)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type Date. This function should only be
called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1777321"></a>

## cef_v8value_create_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 802 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_string(const cef_string_t * value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type string.
```

<a id="sym-1777322"></a>

## cef_v8value_create_object

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 811 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_object(cef_v8accessor_t * accessor,cef_v8interceptor_t * interceptor)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type object with optional accessor
and/or interceptor. This function should only be called from within the
scope of a cef_render_process_handler_t, cef_v8handler_t or cef_v8accessor_t
callback, or in combination with calling enter() and exit() on a stored
cef_v8context_t reference.
```

<a id="sym-1777323"></a>

## cef_v8value_create_array

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 823 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array(int length)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type array with the specified |length|.
If |length| is negative the returned array will have length 0. This function
should only be called from within the scope of a
cef_render_process_handler_t, cef_v8handler_t or cef_v8accessor_t callback,
or in combination with calling enter() and exit() on a stored
cef_v8context_t reference.
```

<a id="sym-1777324"></a>

## cef_v8value_create_array_buffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 837 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array_buffer(void * buffer,size_t length,cef_v8array_buffer_release_callback_t * release_callback)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type ArrayBuffer which wraps the
provided |buffer| of size |length| bytes. The ArrayBuffer is externalized,
meaning that it does not own |buffer|. The caller is responsible for freeing
|buffer| when requested via a call to
cef_v8array_buffer_release_callback_t::ReleaseBuffer. This function should
only be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.

NOTE: Always returns nullptr when V8 sandbox is enabled.
```

<a id="sym-1777325"></a>

## cef_v8value_create_array_buffer_with_copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 849 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array_buffer_with_copy(void * buffer,size_t length)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type ArrayBuffer which copies the
provided |buffer| of size |length| bytes. This function should only be
called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1777326"></a>

## cef_v8value_create_function

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 859 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_function(const cef_string_t * name,cef_v8handler_t * handler)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type function. This function should
only be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1777327"></a>

## cef_v8value_create_promise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 868 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_promise(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type Promise. This function should only
be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1777328"></a>

## cef_v8stack_trace_get_current

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 906 · prototype

```
CEF_EXPORT cef_v8stack_trace_t * cef_v8stack_trace_get_current(int frame_limit)
```

Комментарий исходника

```

Returns the stack trace for the currently active context. |frame_limit| is
the maximum number of frames that will be captured.
```

<a id="sym-1777329"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 932 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_script_name)
```

Комментарий исходника

```

Returns the name of the resource script that contains the function.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777330"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 941 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_script_name_or_source_url)
```

Комментарий исходника

```

Returns the name of the resource script that contains the function or the
sourceURL value if the script name is undefined and its source ends with a
"//@ sourceURL=..." string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777331"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 948 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_function_name)
```

Комментарий исходника

```

Returns the name of the function.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777332"></a>

## cef_register_extension

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_v8_capi.h, строка 1031 · prototype

```
CEF_EXPORT int cef_register_extension(const cef_string_t * extension_name,const cef_string_t * javascript_code,cef_v8handler_t * handler)
```

Комментарий исходника

```

Register a new V8 extension with the specified JavaScript extension code and
handler. Functions implemented by the handler are prototyped using the
keyword 'native'. The calling of a native function is restricted to the
scope in which the prototype of the native function is defined. This
function may only be called on the render process main thread.

Example JavaScript extension code: <pre>
// create the 'example' global object if it doesn't already exist.
if (!example)
example = {};
// create the 'example.test' global object if it doesn't already exist.
if (!example.test)
example.test = {};
(function() {
// Define the function 'example.test.myfunction'.
example.test.myfunction = function() {
// Call CefV8Handler::Execute() with the function name 'MyFunction'
// and no arguments.
native function MyFunction();
return MyFunction();
};
// Define the getter function for parameter 'example.test.myparam'.
example.test.__defineGetter__('myparam', function() {
// Call CefV8Handler::Execute() with the function name 'GetMyParam'
// and no arguments.
native function GetMyParam();
return GetMyParam();
});
// Define the setter function for parameter 'example.test.myparam'.
example.test.__defineSetter__('myparam', function(b) {
// Call CefV8Handler::Execute() with the function name 'SetMyParam'
// and a single argument.
native function SetMyParam();
if(b) SetMyParam(b);
});

// Extension definitions can also contain normal JavaScript variables
// and functions.
var myint = 0;
example.test.increment = function() {
myint += 1;
return myint;
};
})();
</pre>

Example usage in the page: <pre>
// Call the function.
example.test.myfunction();
// Set the parameter.
example.test.myparam = value;
// Get the parameter.
value = example.test.myparam;
// Call another function.
example.test.increment();
</pre>
```

<a id="sym-1777333"></a>

## _cef_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 108 · prototype

```
_cef_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the underlying value type.
```

<a id="sym-1777334"></a>

## _cef_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 129 · prototype

```
_cef_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the underlying value as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777335"></a>

## cef_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 222 · prototype

```
CEF_EXPORT cef_value_t * cef_value_create(void)
```

Комментарий исходника

```

Creates a new object.
```

<a id="sym-1777336"></a>

## _cef_binary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 277 · prototype

```
_cef_binary_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the data size.
```

<a id="sym-1777337"></a>

## _cef_binary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 283 · prototype

```
_cef_binary_value_t::size_t(CEF_CALLBACK * get_data)
```

Комментарий исходника

```

Read up to |buffer_size| number of bytes into |buffer|. Reading begins at
the specified byte |data_offset|. Returns the number of bytes read.
```

<a id="sym-1777338"></a>

## cef_binary_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 293 · prototype

```
CEF_EXPORT cef_binary_value_t * cef_binary_value_create(const void * data,size_t data_size)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object. The specified
|data| will be copied.
```

<a id="sym-1777339"></a>

## _cef_dictionary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 351 · prototype

```
_cef_dictionary_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the number of values.
```

<a id="sym-1777340"></a>

## _cef_dictionary_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 380 · prototype

```
_cef_dictionary_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the value type for the specified key.
```

<a id="sym-1777341"></a>

## _cef_dictionary_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 416 · prototype

```
_cef_dictionary_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the value at the specified key as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777342"></a>

## cef_dictionary_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 534 · prototype

```
CEF_EXPORT cef_dictionary_value_t * cef_dictionary_value_create(void)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object.
```

<a id="sym-1777343"></a>

## _cef_list_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 593 · prototype

```
_cef_list_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the number of values.
```

<a id="sym-1777344"></a>

## _cef_list_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 608 · prototype

```
_cef_list_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the value type at the specified index.
```

<a id="sym-1777345"></a>

## _cef_list_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 641 · prototype

```
_cef_list_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the value at the specified index as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777346"></a>

## cef_list_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_values_capi.h, строка 755 · prototype

```
CEF_EXPORT cef_list_value_t * cef_list_value_create(void)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object.
```

<a id="sym-1777347"></a>

## cef_waitable_event_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_waitable_event_capi.h, строка 109 · prototype

```
CEF_EXPORT cef_waitable_event_t * cef_waitable_event_create(int automatic_reset,int initially_signaled)
```

Комментарий исходника

```

Create a new waitable event. If |automatic_reset| is true (1) then the event
state is automatically reset to un-signaled after a single waiting thread
has been released; otherwise, the state remains signaled until reset() is
called manually. If |initially_signaled| is true (1) then the event will
start in the signaled state.
```

<a id="sym-1777348"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 65 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_display_name)
```

Комментарий исходника

```

Returns a name that can be used to represent the issuer. It tries in this
order: Common Name (CN), Organization Name (O) and Organizational Unit
Name (OU) and returns the first non-NULL one found.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777349"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 72 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_common_name)
```

Комментарий исходника

```

Returns the common name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777350"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 79 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_locality_name)
```

Комментарий исходника

```

Returns the locality name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777351"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 86 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_state_or_province_name)
```

Комментарий исходника

```

Returns the state or province name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777352"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 93 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_country_name)
```

Комментарий исходника

```

Returns the country name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777353"></a>

## _cef_x509certificate_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 145 · prototype

```
_cef_x509certificate_t::cef_basetime_t(CEF_CALLBACK * get_valid_start)
```

Комментарий исходника

```

Returns the date before which the X.509 certificate is invalid.
CefBaseTime.GetTimeT() will return 0 if no date was specified.
```

<a id="sym-1777354"></a>

## _cef_x509certificate_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 152 · prototype

```
_cef_x509certificate_t::cef_basetime_t(CEF_CALLBACK * get_valid_expiry)
```

Комментарий исходника

```

Returns the date after which the X.509 certificate is invalid.
CefBaseTime.GetTimeT() will return 0 if no date was specified.
```

<a id="sym-1777355"></a>

## _cef_x509certificate_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_x509_certificate_capi.h, строка 171 · prototype

```
_cef_x509certificate_t::size_t(CEF_CALLBACK * get_issuer_chain_size)
```

Комментарий исходника

```

Returns the number of certificates in the issuer chain. If 0, the
certificate is self-signed.
```

<a id="sym-1777356"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 83 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_error)
```

Комментарий исходника

```

Returns the error string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777357"></a>

## _cef_xml_reader_t::cef_xml_node_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 89 · prototype

```
_cef_xml_reader_t::cef_xml_node_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the node type.
```

<a id="sym-1777358"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 101 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_local_name)
```

Комментарий исходника

```

Returns the local name. See http://www.w3.org/TR/REC-xml-names/#NT-
LocalPart for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777359"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 109 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_prefix)
```

Комментарий исходника

```

Returns the namespace prefix. See http://www.w3.org/TR/REC-xml-names/ for
additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777360"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 117 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_qualified_name)
```

Комментарий исходника

```

Returns the qualified name, equal to (Prefix:)LocalName. See
http://www.w3.org/TR/REC-xml-names/#ns-qualnames for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777361"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 125 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_namespace_uri)
```

Комментарий исходника

```

Returns the URI defining the namespace associated with the node. See
http://www.w3.org/TR/REC-xml-names/ for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777362"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 133 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_base_uri)
```

Комментарий исходника

```

Returns the base URI of the node. See http://www.w3.org/TR/xmlbase/ for
additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777363"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 141 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_xml_lang)
```

Комментарий исходника

```

Returns the xml:lang scope within which the node resides. See
http://www.w3.org/TR/REC-xml/#sec-lang-tag for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777364"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 159 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_value)
```

Комментарий исходника

```

Returns the text value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777365"></a>

## _cef_xml_reader_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 170 · prototype

```
_cef_xml_reader_t::size_t(CEF_CALLBACK * get_attribute_count)
```

Комментарий исходника

```

Returns the number of attributes.
```

<a id="sym-1777366"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 176 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_byindex)
```

Комментарий исходника

```

Returns the value of the attribute at the specified 0-based index.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777367"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 184 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_byqname)
```

Комментарий исходника

```

Returns the value of the attribute with the specified qualified name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777368"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 193 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_bylname)
```

Комментарий исходника

```

Returns the value of the attribute with the specified local name and
namespace URI.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777369"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 202 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_inner_xml)
```

Комментарий исходника

```

Returns an XML representation of the current node's children.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777370"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 209 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_outer_xml)
```

Комментарий исходника

```

Returns an XML representation of the current node including its children.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777371"></a>

## cef_xml_reader_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_xml_reader_capi.h, строка 265 · prototype

```
CEF_EXPORT cef_xml_reader_t * cef_xml_reader_create(struct _cef_stream_reader_t * stream,cef_xml_encoding_type_t encodingType,const cef_string_t * URI)
```

Комментарий исходника

```

Create a new cef_xml_reader_t object. The returned object's functions can
only be called from the thread that created the object.
```

<a id="sym-1777372"></a>

## _cef_zip_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_zip_reader_capi.h, строка 92 · prototype

```
_cef_zip_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_file_name)
```

Комментарий исходника

```

Returns the name of the file.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777373"></a>

## _cef_zip_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_zip_reader_capi.h, строка 98 · prototype

```
_cef_zip_reader_t::int64_t(CEF_CALLBACK * get_file_size)
```

Комментарий исходника

```

Returns the uncompressed size of the file.
```

<a id="sym-1777374"></a>

## _cef_zip_reader_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_zip_reader_capi.h, строка 103 · prototype

```
_cef_zip_reader_t::cef_basetime_t(CEF_CALLBACK * get_file_last_modified)
```

Комментарий исходника

```

Returns the last modified timestamp for the file.
```

<a id="sym-1777375"></a>

## _cef_zip_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_zip_reader_capi.h, строка 129 · prototype

```
_cef_zip_reader_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Returns the current offset in the uncompressed file contents.
```

<a id="sym-1777376"></a>

## cef_zip_reader_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/cef_zip_reader_capi.h, строка 141 · prototype

```
CEF_EXPORT cef_zip_reader_t * cef_zip_reader_create(struct _cef_stream_reader_t * stream)
```

Комментарий исходника

```

Create a new cef_zip_reader_t object. The returned object's functions can
only be called from the thread that created the object.
```

<a id="sym-1777377"></a>

## cef_execute_java_script_with_user_gesture_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_test_helpers_capi.h, строка 58 · prototype

```
CEF_EXPORT void cef_execute_java_script_with_user_gesture_for_tests(struct _cef_frame_t * frame,const cef_string_t * javascript)
```

Комментарий исходника

```

Execute JavaScript with a user gesture to trigger functionality like
onbeforeunload handlers that will otherwise be blocked.
```

<a id="sym-1777378"></a>

## cef_set_data_directory_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_test_helpers_capi.h, строка 68 · prototype

```
CEF_EXPORT void cef_set_data_directory_for_tests(const cef_string_t * dir)
```

Комментарий исходника

```

Set the DIR_SRC_TEST_DATA_ROOT directory used to load test data. Must be
configured when running from a CEF binary distribution. Defaults to the
"chromium/src" directory when running from a local CEF/Chromium build. |dir|
must be an absolute path.
```

<a id="sym-1777379"></a>

## cef_is_feature_enabled_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_test_helpers_capi.h, строка 75 · prototype

```
CEF_EXPORT int cef_is_feature_enabled_for_tests(const cef_string_t * feature_name)
```

Комментарий исходника

```

Returns true (1) if |feature_name| is enabled by default, command line or
field trial. This supports a short list of curated values that are queried
by unit tests.
```

<a id="sym-1777380"></a>

## _cef_test_server_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_test_server_capi.h, строка 86 · prototype

```
_cef_test_server_t::cef_string_userfree_t(CEF_CALLBACK * get_origin)
```

Комментарий исходника

```

Returns the server origin including the port number (e.g.
"[http|https]://127.0.0.1:<port>".

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777381"></a>

## cef_test_server_create_and_start

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_test_server_capi.h, строка 106 · prototype

```
CEF_EXPORT cef_test_server_t * cef_test_server_create_and_start(uint16_t port,int https_server,cef_test_cert_type_t https_cert_type,struct _cef_test_server_handler_t * handler)
```

Комментарий исходника

```

Create and start a new test server that binds to |port|. If |port| is 0 an
available port number will be selected. If |https_server| is true (1) the
server will be HTTPS, otherwise it will be HTTP. When |https_server| is true
(1) the |https_cert_type| value is used to configure the certificate type.
Returns the newly created server object on success, or nullptr if the server
cannot be started.

A new thread will be created for each CreateAndStart call (the "dedicated
server thread"). It is therefore recommended to use a different
cef_test_server_handler_t instance for each CreateAndStart call to avoid
thread safety issues in the cef_test_server_handler_t implementation.

On success, this function will block until the dedicated server thread has
started. The server will continue running until Stop is called.
```

<a id="sym-1777382"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 100 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_sizet)
```

Комментарий исходника

```

Return a size_t value.
```

<a id="sym-1777383"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 150 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_int_list_size)
```

Комментарий исходника

```

Return the number of points that will be output above.
```

<a id="sym-1777384"></a>

## _cef_translator_test_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 156 · prototype

```
_cef_translator_test_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Return a string value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777385"></a>

## _cef_translator_test_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 211 · prototype

```
_cef_translator_test_t::cef_point_t(CEF_CALLBACK * get_point)
```

Комментарий исходника

```

Return a point value.
```

<a id="sym-1777386"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 242 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_point_list_size)
```

Комментарий исходника

```

Return the number of points that will be output above.
```

<a id="sym-1777387"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 311 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_ref_ptr_library_list_size)
```

Комментарий исходника

```

Return the number of object that will be output above.
```

<a id="sym-1777388"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 373 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_ref_ptr_client_list_size)
```

Комментарий исходника

```

Return the number of object that will be output above.
```

<a id="sym-1777389"></a>

## cef_translator_test_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 515 · prototype

```
CEF_EXPORT cef_translator_test_t * cef_translator_test_create(void)
```

Комментарий исходника

```

Create the test object.
```

<a id="sym-1777390"></a>

## cef_translator_test_ref_ptr_library_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 544 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_t * cef_translator_test_ref_ptr_library_create(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777391"></a>

## cef_translator_test_ref_ptr_library_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 573 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_child_t * cef_translator_test_ref_ptr_library_child_create(int value,int other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777392"></a>

## cef_translator_test_ref_ptr_library_child_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 602 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_child_child_t * cef_translator_test_ref_ptr_library_child_child_create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777393"></a>

## cef_translator_test_scoped_library_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 665 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_t * cef_translator_test_scoped_library_create(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777394"></a>

## cef_translator_test_scoped_library_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 694 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_child_t * cef_translator_test_scoped_library_child_create(int value,int other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777395"></a>

## cef_translator_test_scoped_library_child_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/test/cef_translator_test_capi.h, строка 723 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_child_child_t * cef_translator_test_scoped_library_child_child_create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777396"></a>

## _cef_browser_view_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_browser_view_capi.h, строка 101 · prototype

```
_cef_browser_view_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this BrowserView (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1777397"></a>

## cef_browser_view_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_browser_view_capi.h, строка 112 · prototype

```
CEF_EXPORT cef_browser_view_t * cef_browser_view_create(struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context,struct _cef_browser_view_delegate_t * delegate)
```

Комментарий исходника

```

Create a new BrowserView. The underlying cef_browser_t will not be created
until this view is added to the views hierarchy. The optional |extra_info|
parameter provides an opportunity to specify extra information specific to
the created browser that will be passed to
cef_render_process_handler_t::on_browser_created() in the render process.
```

<a id="sym-1777398"></a>

## cef_browser_view_get_for_browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_browser_view_capi.h, строка 123 · prototype

```
CEF_EXPORT cef_browser_view_t * cef_browser_view_get_for_browser(struct _cef_browser_t * browser)
```

Комментарий исходника

```

Returns the BrowserView associated with |browser|.
```

<a id="sym-1777399"></a>

## _cef_browser_view_delegate_t::cef_chrome_toolbar_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_browser_view_delegate_capi.h, строка 121 · prototype

```
_cef_browser_view_delegate_t::cef_chrome_toolbar_type_t(CEF_CALLBACK * get_chrome_toolbar_type)
```

Комментарий исходника

```

Returns the Chrome toolbar type that will be available via
cef_browser_view_t::get_chrome_toolbar(). See that function for related
documentation.
```

<a id="sym-1777400"></a>

## _cef_browser_view_delegate_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_browser_view_delegate_capi.h, строка 149 · prototype

```
_cef_browser_view_delegate_t::cef_runtime_style_t(CEF_CALLBACK * get_browser_runtime_style)
```

Комментарий исходника

```

Optionally change the runtime style for this BrowserView. See
cef_runtime_style_t documentation for details.
```

<a id="sym-1777401"></a>

## _cef_button_t::cef_button_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_button_capi.h, строка 77 · prototype

```
_cef_button_t::cef_button_state_t(CEF_CALLBACK * get_state)
```

Комментарий исходника

```

Returns the current display state of the Button.
```

<a id="sym-1777402"></a>

## _cef_display_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 66 · prototype

```
_cef_display_t::int64_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the unique identifier for this Display.
```

<a id="sym-1777403"></a>

## _cef_display_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 94 · prototype

```
_cef_display_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns this Display's bounds in DIP screen coordinates. This is the full
size of the display.
```

<a id="sym-1777404"></a>

## _cef_display_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 100 · prototype

```
_cef_display_t::cef_rect_t(CEF_CALLBACK * get_work_area)
```

Комментарий исходника

```

Returns this Display's work area in DIP screen coordinates. This excludes
areas of the display that are occupied with window manager toolbars, etc.
```

<a id="sym-1777405"></a>

## cef_display_get_primary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 111 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_primary(void)
```

Комментарий исходника

```

Returns the primary Display.
```

<a id="sym-1777406"></a>

## cef_display_get_nearest_point

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 117 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_nearest_point(const cef_point_t * point,int input_pixel_coords)
```

Комментарий исходника

```

Returns the Display nearest |point|. Set |input_pixel_coords| to true (1) if
|point| is in pixel screen coordinates instead of DIP screen coordinates.
```

<a id="sym-1777407"></a>

## cef_display_get_matching_bounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 126 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_matching_bounds(const cef_rect_t * bounds,int input_pixel_coords)
```

Комментарий исходника

```

Returns the Display that most closely intersects |bounds|.  Set
|input_pixel_coords| to true (1) if |bounds| is in pixel screen coordinates
instead of DIP screen coordinates.
```

<a id="sym-1777408"></a>

## cef_display_get_count

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 134 · prototype

```
CEF_EXPORT size_t cef_display_get_count(void)
```

Комментарий исходника

```

Returns the total number of Displays. Mirrored displays are excluded; this
function is intended to return the number of distinct, usable displays.
```

<a id="sym-1777409"></a>

## cef_display_get_alls

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 140 · prototype

```
CEF_EXPORT void cef_display_get_alls(size_t * displaysCount,cef_display_t ** displays)
```

Комментарий исходника

```

Returns all Displays. Mirrored displays are excluded; this function is
intended to return distinct, usable displays.
```

<a id="sym-1777410"></a>

## cef_display_convert_screen_point_to_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 148 · prototype

```
CEF_EXPORT cef_point_t cef_display_convert_screen_point_to_pixels(const cef_point_t * point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777411"></a>

## cef_display_convert_screen_point_from_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 155 · prototype

```
CEF_EXPORT cef_point_t cef_display_convert_screen_point_from_pixels(const cef_point_t * point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777412"></a>

## cef_display_convert_screen_rect_to_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 162 · prototype

```
CEF_EXPORT cef_rect_t cef_display_convert_screen_rect_to_pixels(const cef_rect_t * rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777413"></a>

## cef_display_convert_screen_rect_from_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_display_capi.h, строка 169 · prototype

```
CEF_EXPORT cef_rect_t cef_display_convert_screen_rect_from_pixels(const cef_rect_t * rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1777414"></a>

## _cef_label_button_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_label_button_capi.h, строка 81 · prototype

```
_cef_label_button_t::cef_string_userfree_t(CEF_CALLBACK * get_text)
```

Комментарий исходника

```

Returns the text shown on the LabelButton.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777415"></a>

## cef_label_button_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_label_button_capi.h, строка 155 · prototype

```
CEF_EXPORT cef_label_button_t * cef_label_button_create(struct _cef_button_delegate_t * delegate,const cef_string_t * text)
```

Комментарий исходника

```

Create a new LabelButton. A |delegate| must be provided to handle the button
click. |text| will be shown on the LabelButton and used as the default
accessible name.
```

<a id="sym-1777416"></a>

## cef_menu_button_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_menu_button_capi.h, строка 91 · prototype

```
CEF_EXPORT cef_menu_button_t * cef_menu_button_create(struct _cef_menu_button_delegate_t * delegate,const cef_string_t * text)
```

Комментарий исходника

```

Create a new MenuButton. A |delegate| must be provided to call show_menu()
when the button is clicked. |text| will be shown on the MenuButton and used
as the default accessible name. If |with_frame| is true (1) the button will
have a visible frame at all times, center alignment, additional padding and
a default minimum size of 70x33 DIP. If |with_frame| is false (0) the button
will only have a visible frame on hover/press, left alignment, less padding
and no default minimum size.
```

<a id="sym-1777417"></a>

## _cef_overlay_controller_t::cef_docking_mode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_overlay_controller_capi.h, строка 92 · prototype

```
_cef_overlay_controller_t::cef_docking_mode_t(CEF_CALLBACK * get_docking_mode)
```

Комментарий исходника

```

Returns the docking mode for this overlay.
```

<a id="sym-1777418"></a>

## _cef_overlay_controller_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_overlay_controller_capi.h, строка 117 · prototype

```
_cef_overlay_controller_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns the bounds (size and position) of this overlay in parent
coordinates.
```

<a id="sym-1777419"></a>

## _cef_overlay_controller_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_overlay_controller_capi.h, строка 123 · prototype

```
_cef_overlay_controller_t::cef_rect_t(CEF_CALLBACK * get_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this overlay in DIP screen
coordinates.
```

<a id="sym-1777420"></a>

## _cef_overlay_controller_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_overlay_controller_capi.h, строка 142 · prototype

```
_cef_overlay_controller_t::cef_size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the size of this overlay in parent coordinates.
```

<a id="sym-1777421"></a>

## _cef_overlay_controller_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_overlay_controller_capi.h, строка 159 · prototype

```
_cef_overlay_controller_t::cef_point_t(CEF_CALLBACK * get_position)
```

Комментарий исходника

```

Returns the position of this overlay in parent coordinates.
```

<a id="sym-1777422"></a>

## _cef_overlay_controller_t::cef_insets_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_overlay_controller_capi.h, строка 173 · prototype

```
_cef_overlay_controller_t::cef_insets_t(CEF_CALLBACK * get_insets)
```

Комментарий исходника

```

Returns the insets for this overlay in parent coordinates.
```

<a id="sym-1777423"></a>

## _cef_panel_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_panel_capi.h, строка 132 · prototype

```
_cef_panel_t::size_t(CEF_CALLBACK * get_child_view_count)
```

Комментарий исходника

```

Returns the number of child Views.
```

<a id="sym-1777424"></a>

## cef_panel_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_panel_capi.h, строка 144 · prototype

```
CEF_EXPORT cef_panel_t * cef_panel_create(struct _cef_panel_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Panel.
```

<a id="sym-1777425"></a>

## _cef_scroll_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_scroll_view_capi.h, строка 76 · prototype

```
_cef_scroll_view_t::cef_rect_t(CEF_CALLBACK * get_visible_content_rect)
```

Комментарий исходника

```

Returns the visible region of the content View.
```

<a id="sym-1777426"></a>

## cef_scroll_view_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_scroll_view_capi.h, строка 105 · prototype

```
CEF_EXPORT cef_scroll_view_t * cef_scroll_view_create(struct _cef_view_delegate_t * delegate)
```

Комментарий исходника

```

Create a new ScrollView.
```

<a id="sym-1777427"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 87 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_text)
```

Комментарий исходника

```

Returns the currently displayed text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777428"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 117 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_selected_text)
```

Комментарий исходника

```

Returns the currently selected text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777429"></a>

## _cef_textfield_t::cef_range_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 135 · prototype

```
_cef_textfield_t::cef_range_t(CEF_CALLBACK * get_selected_range)
```

Комментарий исходника

```

Returns the selected logical text range.
```

<a id="sym-1777430"></a>

## _cef_textfield_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 146 · prototype

```
_cef_textfield_t::size_t(CEF_CALLBACK * get_cursor_position)
```

Комментарий исходника

```

Returns the current cursor position.
```

<a id="sym-1777431"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 157 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_text_color)
```

Комментарий исходника

```

Returns the text color.
```

<a id="sym-1777432"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 168 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_selection_text_color)
```

Комментарий исходника

```

Returns the selection text color.
```

<a id="sym-1777433"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 181 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_selection_background_color)
```

Комментарий исходника

```

Returns the selection background color.
```

<a id="sym-1777434"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 249 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_placeholder_text)
```

Комментарий исходника

```

Returns the placeholder text that will be displayed when the Textfield is
NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777435"></a>

## cef_textfield_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_textfield_capi.h, строка 268 · prototype

```
CEF_EXPORT cef_textfield_t * cef_textfield_create(struct _cef_textfield_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Textfield.
```

<a id="sym-1777436"></a>

## _cef_view_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 101 · prototype

```
_cef_view_t::cef_string_userfree_t(CEF_CALLBACK * get_type_string)
```

Комментарий исходника

```

Returns the type of this View as a string. Used primarily for testing
purposes.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777437"></a>

## _cef_view_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 111 · prototype

```
_cef_view_t::cef_string_userfree_t(CEF_CALLBACK * to_string)
```

Комментарий исходника

```

Returns a string representation of this View which includes the type and
various type-specific identifying attributes. If |include_children| is
true (1) any child Views will also be included. Used primarily for testing
purposes.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777438"></a>

## _cef_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 189 · prototype

```
_cef_view_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns the bounds (size and position) of this View in parent coordinates,
or DIP screen coordinates if there is no parent.
```

<a id="sym-1777439"></a>

## _cef_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 195 · prototype

```
_cef_view_t::cef_rect_t(CEF_CALLBACK * get_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this View in DIP screen
coordinates.
```

<a id="sym-1777440"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 208 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the size of this View in parent coordinates, or DIP screen
coordinates if there is no parent.
```

<a id="sym-1777441"></a>

## _cef_view_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 221 · prototype

```
_cef_view_t::cef_point_t(CEF_CALLBACK * get_position)
```

Комментарий исходника

```

Returns the position of this View. Position is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1777442"></a>

## _cef_view_t::cef_insets_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 234 · prototype

```
_cef_view_t::cef_insets_t(CEF_CALLBACK * get_insets)
```

Комментарий исходника

```

Returns the insets for this View in parent coordinates, or DIP screen
coordinates if there is no parent.
```

<a id="sym-1777443"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 241 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_preferred_size)
```

Комментарий исходника

```

Returns the size this View would like to be if enough space is available.
Size is in parent coordinates, or DIP screen coordinates if there is no
parent.
```

<a id="sym-1777444"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 253 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_minimum_size)
```

Комментарий исходника

```

Returns the minimum size for this View. Size is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1777445"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 259 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_maximum_size)
```

Комментарий исходника

```

Returns the maximum size for this View. Size is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1777446"></a>

## _cef_view_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 354 · prototype

```
_cef_view_t::cef_color_t(CEF_CALLBACK * get_background_color)
```

Комментарий исходника

```

Returns the background color for this View. If the background color is
unset then the current `GetThemeColor(CEF_ColorPrimaryBackground)` value
will be returned. If this View belongs to an overlay (created with
cef_window_t::AddOverlayView), and the background color is unset, then a
value of transparent (0) will be returned.
```

<a id="sym-1777447"></a>

## _cef_view_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_capi.h, строка 362 · prototype

```
_cef_view_t::cef_color_t(CEF_CALLBACK * get_theme_color)
```

Комментарий исходника

```

Returns the current theme color associated with |color_id|, or the
placeholder color (red) if unset. See cef_color_ids.h for standard ID
values. Standard colors can be overridden and custom colors can be added
using cef_window_t::SetThemeColor.
```

<a id="sym-1777448"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_delegate_capi.h, строка 67 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_preferred_size)
```

Комментарий исходника

```

Return the preferred size for |view|. The Layout will use this information
to determine the display size.
```

<a id="sym-1777449"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_delegate_capi.h, строка 74 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_minimum_size)
```

Комментарий исходника

```

Return the minimum size for |view|.
```

<a id="sym-1777450"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_view_delegate_capi.h, строка 80 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_maximum_size)
```

Комментарий исходника

```

Return the maximum size for |view|.
```

<a id="sym-1777451"></a>

## _cef_window_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_capi.h, строка 190 · prototype

```
_cef_window_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Get the Window title.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1777452"></a>

## _cef_window_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_capi.h, строка 281 · prototype

```
_cef_window_t::cef_rect_t(CEF_CALLBACK * get_client_area_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this Window's client area.
Position is in screen coordinates.
```

<a id="sym-1777453"></a>

## _cef_window_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_capi.h, строка 298 · prototype

```
_cef_window_t::cef_window_handle_t(CEF_CALLBACK * get_window_handle)
```

Комментарий исходника

```

Retrieve the platform window handle for this Window.
```

<a id="sym-1777454"></a>

## _cef_window_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_capi.h, строка 409 · prototype

```
_cef_window_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this Window (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1777455"></a>

## cef_window_create_top_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_capi.h, строка 416 · prototype

```
CEF_EXPORT cef_window_t * cef_window_create_top_level(struct _cef_window_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Window.
```

<a id="sym-1777456"></a>

## _cef_window_delegate_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_delegate_capi.h, строка 147 · prototype

```
_cef_window_delegate_t::cef_rect_t(CEF_CALLBACK * get_initial_bounds)
```

Комментарий исходника

```

Return the initial bounds for |window| in density independent pixel (DIP)
coordinates. If this function returns an NULL CefRect then
get_preferred_size() will be called to retrieve the size, and the window
will be placed on the screen with origin (0,0). This function can be used
in combination with cef_view_t::get_bounds_in_screen() to restore the
previous window bounds.
```

<a id="sym-1777457"></a>

## _cef_window_delegate_t::cef_show_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_delegate_capi.h, строка 154 · prototype

```
_cef_window_delegate_t::cef_show_state_t(CEF_CALLBACK * get_initial_show_state)
```

Комментарий исходника

```

Return the initial show state for |window|.
```

<a id="sym-1777458"></a>

## _cef_window_delegate_t::cef_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_delegate_capi.h, строка 195 · prototype

```
_cef_window_delegate_t::cef_state_t(CEF_CALLBACK * accepts_first_mouse)
```

Комментарий исходника

```

Return whether the view should accept the initial mouse-down event,
allowing it to respond to click-through behavior. If STATE_ENABLED is
returned, the view will be sent a mouseDown: message for an initial mouse-
down event, activating the view with one click, instead of clicking first
to make the window active and then clicking the view.

This function is only supported on macOS. For more details, refer to the
documentation of acceptsFirstMouse.
```

<a id="sym-1777459"></a>

## _cef_window_delegate_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/capi/views/cef_window_delegate_capi.h, строка 281 · prototype

```
_cef_window_delegate_t::cef_runtime_style_t(CEF_CALLBACK * get_window_runtime_style)
```

Комментарий исходника

```

Optionally change the runtime style for this Window. See
cef_runtime_style_t documentation for details.
```

<a id="sym-1777460"></a>

## CefAccessibilityHandler::OnAccessibilityTreeChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_accessibility_handler.h, строка 56 · prototype

```
void CefAccessibilityHandler::OnAccessibilityTreeChange(CefRefPtr<CefValue> value)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777461"></a>

## CefAccessibilityHandler::OnAccessibilityLocationChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_accessibility_handler.h, строка 63 · prototype

```
void CefAccessibilityHandler::OnAccessibilityLocationChange(CefRefPtr<CefValue> value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777462"></a>

## cef_api_hash

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_api_hash.h, строка 66 · prototype

```
CEF_EXPORT const char * cef_api_hash(int entry)
```

Комментарий исходника

```

Returns CEF API hashes for the libcef library. The returned string is owned
by the library and should not be freed. The |entry| parameter describes which
hash value will be returned:
0 - CEF_API_HASH_PLATFORM
1 - CEF_API_HASH_UNIVERSAL
2 - CEF_COMMIT_HASH (from cef_version.h)
```

<a id="sym-1777463"></a>

## CefExecuteProcess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 64 · prototype

```
int CefExecuteProcess(const CefMainArgs & args,CefRefPtr<CefApp> application,void * windows_sandbox_info)
```

Комментарий исходника

```
--cef(api_hash_check,optional_param=application,
optional_param=windows_sandbox_info)--
```

<a id="sym-1777464"></a>

## CefInitialize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 80 · prototype

```
bool CefInitialize(const CefMainArgs & args,const CefSettings & settings,CefRefPtr<CefApp> application,void * windows_sandbox_info)
```

Комментарий исходника

```
--cef(api_hash_check,optional_param=application,
optional_param=windows_sandbox_info)--
```

<a id="sym-1777465"></a>

## CefGetExitCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 95 · prototype

```
int CefGetExitCode()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777466"></a>

## CefShutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 103 · prototype

```
void CefShutdown()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777467"></a>

## CefDoMessageLoopWork

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 121 · prototype

```
void CefDoMessageLoopWork()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777468"></a>

## CefRunMessageLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 132 · prototype

```
void CefRunMessageLoop()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777469"></a>

## CefQuitMessageLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 140 · prototype

```
void CefQuitMessageLoop()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777470"></a>

## CefApp::OnBeforeCommandLineProcessing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 162 · function

```
void CefApp::OnBeforeCommandLineProcessing(const CefString & process_type,CefRefPtr<CefCommandLine> command_line)
```

AST · строки 162–164

```
164 Пустое тело функции.
```

<a id="sym-1777471"></a>

## CefApp::OnRegisterCustomSchemes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 173 · function

```
void CefApp::OnRegisterCustomSchemes(CefRawPtr<CefSchemeRegistrar> registrar)
```

AST · строки 173–174

```
174 Пустое тело функции.
```

<a id="sym-1777472"></a>

## CefApp::GetResourceBundleHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 182 · function

```
CefRefPtr<CefResourceBundleHandler> CefApp::GetResourceBundleHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 182–184

```
183 Возвращает nullptr
```

<a id="sym-1777473"></a>

## CefApp::GetBrowserProcessHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 191 · function

```
CefRefPtr<CefBrowserProcessHandler> CefApp::GetBrowserProcessHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 191–193

```
192 Возвращает nullptr
```

<a id="sym-1777474"></a>

## CefApp::GetRenderProcessHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_app.h, строка 200 · function

```
CefRefPtr<CefRenderProcessHandler> CefApp::GetRenderProcessHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 200–202

```
201 Возвращает nullptr
```

<a id="sym-1777475"></a>

## CefAudioHandler::GetAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_audio_handler.h, строка 59 · function

```
bool CefAudioHandler::GetAudioParameters(CefRefPtr<CefBrowser> browser,CefAudioParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-1777476"></a>

## CefAudioHandler::OnAudioStreamStarted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_audio_handler.h, строка 72 · prototype

```
void CefAudioHandler::OnAudioStreamStarted(CefRefPtr<CefBrowser> browser,const CefAudioParameters & params,int channels)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777477"></a>

## CefAudioHandler::OnAudioStreamPacket

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_audio_handler.h, строка 87 · prototype

```
void CefAudioHandler::OnAudioStreamPacket(CefRefPtr<CefBrowser> browser,const float ** data,int frames,int64_t pts)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777478"></a>

## CefAudioHandler::OnAudioStreamStopped

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_audio_handler.h, строка 98 · prototype

```
void CefAudioHandler::OnAudioStreamStopped(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777479"></a>

## CefAudioHandler::OnAudioStreamError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_audio_handler.h, строка 107 · prototype

```
void CefAudioHandler::OnAudioStreamError(CefRefPtr<CefBrowser> browser,const CefString & message)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777480"></a>

## CefAuthCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_auth_callback.h, строка 54 · prototype

```
void CefAuthCallback::Continue(const CefString & username,const CefString & password)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777481"></a>

## CefAuthCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_auth_callback.h, строка 61 · prototype

```
void CefAuthCallback::Cancel()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777482"></a>

## CefBaseRefCounted::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 59 · prototype

```
void CefBaseRefCounted::AddRef() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777483"></a>

## CefBaseRefCounted::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 65 · prototype

```
bool CefBaseRefCounted::Release() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777484"></a>

## CefBaseRefCounted::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 70 · prototype

```
bool CefBaseRefCounted::HasOneRef() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777485"></a>

## CefBaseRefCounted::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 75 · prototype

```
bool CefBaseRefCounted::HasAtLeastOneRef() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777486"></a>

## CefBaseRefCounted::~CefBaseRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 78 · function

```
CefBaseRefCounted::~CefBaseRefCounted()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1777487"></a>

## CefBaseScoped::~CefBaseScoped

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 86 · function

```
CefBaseScoped::~CefBaseScoped()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1777488"></a>

## CefRefCount::CefRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 94 · prototype

```
CefRefCount::CefRefCount()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1777489"></a>

## CefRefCount::CefRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 96 · prototype

```
CefRefCount::CefRefCount(const CefRefCount &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1777490"></a>

## CefRefCount::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 97 · prototype

```
CefRefCount & CefRefCount::operator =(const CefRefCount &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1777491"></a>

## CefRefCount::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 102 · function

```
void CefRefCount::AddRef() const
```

Передаёт управление ref_count_.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает ref_count_.Increment()
```

<a id="sym-1777492"></a>

## CefRefCount::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 107 · function

```
bool CefRefCount::Release() const
```

AST · строки 107–107

```
107 Возвращает !ref_count_.Decrement()
```

<a id="sym-1777493"></a>

## CefRefCount::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 112 · function

```
bool CefRefCount::HasOneRef() const
```

Возвращает результат ref_count_.IsOne без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает ref_count_.IsOne()
```

<a id="sym-1777494"></a>

## CefRefCount::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_base.h, строка 117 · function

```
bool CefRefCount::HasAtLeastOneRef() const
```

AST · строки 117–117

```
117 Возвращает !ref_count_.IsZero()
```

<a id="sym-1777495"></a>

## CefBrowser::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 69 · prototype

```
bool CefBrowser::IsValid()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777496"></a>

## CefBrowser::GetHost

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 76 · prototype

```
CefRefPtr<CefBrowserHost> CefBrowser::GetHost()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777497"></a>

## CefBrowser::CanGoBack

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 82 · prototype

```
bool CefBrowser::CanGoBack()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777498"></a>

## CefBrowser::GoBack

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 88 · prototype

```
void CefBrowser::GoBack()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777499"></a>

## CefBrowser::CanGoForward

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 94 · prototype

```
bool CefBrowser::CanGoForward()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777500"></a>

## CefBrowser::GoForward

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 100 · prototype

```
void CefBrowser::GoForward()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777501"></a>

## CefBrowser::IsLoading

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 106 · prototype

```
bool CefBrowser::IsLoading()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777502"></a>

## CefBrowser::Reload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 112 · prototype

```
void CefBrowser::Reload()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777503"></a>

## CefBrowser::ReloadIgnoreCache

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 118 · prototype

```
void CefBrowser::ReloadIgnoreCache()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777504"></a>

## CefBrowser::StopLoad

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 124 · prototype

```
void CefBrowser::StopLoad()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777505"></a>

## CefBrowser::GetIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 131 · prototype

```
int CefBrowser::GetIdentifier()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777506"></a>

## CefBrowser::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 138 · prototype

```
bool CefBrowser::IsSame(CefRefPtr<CefBrowser> that)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777507"></a>

## CefBrowser::IsPopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 144 · prototype

```
bool CefBrowser::IsPopup()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777508"></a>

## CefBrowser::HasDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 150 · prototype

```
bool CefBrowser::HasDocument()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777509"></a>

## CefBrowser::GetMainFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 162 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetMainFrame()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777510"></a>

## CefBrowser::GetFocusedFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 168 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFocusedFrame()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777511"></a>

## CefBrowser::GetFrameByIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 174 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFrameByIdentifier(const CefString & identifier)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777512"></a>

## CefBrowser::GetFrameByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 181 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFrameByName(const CefString & name)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777513"></a>

## CefBrowser::GetFrameCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 187 · prototype

```
size_t CefBrowser::GetFrameCount()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777514"></a>

## CefBrowser::GetFrameIdentifiers

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 193 · prototype

```
void CefBrowser::GetFrameIdentifiers(std::vector<CefString> & identifiers)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777515"></a>

## CefBrowser::GetFrameNames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 199 · prototype

```
void CefBrowser::GetFrameNames(std::vector<CefString> & names)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777516"></a>

## CefRunFileDialogCallback::OnFileDialogDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 215 · prototype

```
void CefRunFileDialogCallback::OnFileDialogDismissed(const std::vector<CefString> & file_paths)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777517"></a>

## CefNavigationEntryVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 234 · prototype

```
bool CefNavigationEntryVisitor::Visit(CefRefPtr<CefNavigationEntry> entry,bool current,int index,int total)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777518"></a>

## CefPdfPrintCallback::OnPdfPrintFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 253 · prototype

```
void CefPdfPrintCallback::OnPdfPrintFinished(const CefString & path,bool ok)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777519"></a>

## CefDownloadImageCallback::OnDownloadImageFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 270 · prototype

```
void CefDownloadImageCallback::OnDownloadImageFinished(const CefString & image_url,int http_status_code,CefRefPtr<CefImage> image)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777520"></a>

## CefBrowserHost::CreateBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 301 · prototype

```
bool CefBrowserHost::CreateBrowser(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=extra_info)--
```

<a id="sym-1777521"></a>

## CefBrowserHost::CreateBrowserSync

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 319 · prototype

```
CefRefPtr<CefBrowser> CefBrowserHost::CreateBrowserSync(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=extra_info)--
```

<a id="sym-1777522"></a>

## CefBrowserHost::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 331 · prototype

```
CefRefPtr<CefBrowser> CefBrowserHost::GetBrowser()
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777523"></a>

## CefBrowserHost::CloseBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 344 · prototype

```
void CefBrowserHost::CloseBrowser(bool force_close)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777524"></a>

## CefBrowserHost::TryCloseBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 356 · prototype

```
bool CefBrowserHost::TryCloseBrowser()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777525"></a>

## CefBrowserHost::SetFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 362 · prototype

```
void CefBrowserHost::SetFocus(bool focus)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777526"></a>

## CefBrowserHost::GetWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 371 · prototype

```
CefWindowHandle CefBrowserHost::GetWindowHandle()
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777527"></a>

## CefBrowserHost::GetOpenerWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 380 · prototype

```
CefWindowHandle CefBrowserHost::GetOpenerWindowHandle()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777528"></a>

## CefBrowserHost::HasView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 386 · prototype

```
bool CefBrowserHost::HasView()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777529"></a>

## CefBrowserHost::GetClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 392 · prototype

```
CefRefPtr<CefClient> CefBrowserHost::GetClient()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777530"></a>

## CefBrowserHost::GetRequestContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 398 · prototype

```
CefRefPtr<CefRequestContext> CefBrowserHost::GetRequestContext()
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777531"></a>

## CefBrowserHost::CanZoom

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 405 · prototype

```
bool CefBrowserHost::CanZoom(cef_zoom_command_t command)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777532"></a>

## CefBrowserHost::Zoom

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 413 · prototype

```
void CefBrowserHost::Zoom(cef_zoom_command_t command)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777533"></a>

## CefBrowserHost::GetDefaultZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 420 · prototype

```
double CefBrowserHost::GetDefaultZoomLevel()
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777534"></a>

## CefBrowserHost::GetZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 427 · prototype

```
double CefBrowserHost::GetZoomLevel()
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777535"></a>

## CefBrowserHost::SetZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 436 · prototype

```
void CefBrowserHost::SetZoomLevel(double zoomLevel)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777536"></a>

## CefBrowserHost::RunFileDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 456 · prototype

```
void CefBrowserHost::RunFileDialog(FileDialogMode mode,const CefString & title,const CefString & default_file_path,const std::vector<CefString> & accept_filters,CefRefPtr<CefRunFileDialogCallback> callback)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777537"></a>

## CefBrowserHost::StartDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 466 · prototype

```
void CefBrowserHost::StartDownload(const CefString & url)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777538"></a>

## CefBrowserHost::DownloadImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 481 · prototype

```
void CefBrowserHost::DownloadImage(const CefString & image_url,bool is_favicon,uint32_t max_image_size,bool bypass_cache,CefRefPtr<CefDownloadImageCallback> callback)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777539"></a>

## CefBrowserHost::Print

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 491 · prototype

```
void CefBrowserHost::Print()
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777540"></a>

## CefBrowserHost::PrintToPDF

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 500 · prototype

```
void CefBrowserHost::PrintToPDF(const CefString & path,const CefPdfPrintSettings & settings,CefRefPtr<CefPdfPrintCallback> callback)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777541"></a>

## CefBrowserHost::Find

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 514 · prototype

```
void CefBrowserHost::Find(const CefString & searchText,bool forward,bool matchCase,bool findNext)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777542"></a>

## CefBrowserHost::StopFinding

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 523 · prototype

```
void CefBrowserHost::StopFinding(bool clearSelection)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777543"></a>

## CefBrowserHost::ShowDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 536 · prototype

```
void CefBrowserHost::ShowDevTools(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefBrowserSettings & settings,const CefPoint & inspect_element_at)
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777544"></a>

## CefBrowserHost::CloseDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 545 · prototype

```
void CefBrowserHost::CloseDevTools()
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777545"></a>

## CefBrowserHost::HasDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 552 · prototype

```
bool CefBrowserHost::HasDevTools()
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777546"></a>

## CefBrowserHost::SendDevToolsMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 587 · prototype

```
bool CefBrowserHost::SendDevToolsMessage(const void * message,size_t message_size)
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777547"></a>

## CefBrowserHost::ExecuteDevToolsMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 603 · prototype

```
int CefBrowserHost::ExecuteDevToolsMethod(int message_id,const CefString & method,CefRefPtr<CefDictionaryValue> params)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777548"></a>

## CefBrowserHost::AddDevToolsMessageObserver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 614 · prototype

```
CefRefPtr<CefRegistration> CefBrowserHost::AddDevToolsMessageObserver(CefRefPtr<CefDevToolsMessageObserver> observer)
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777549"></a>

## CefBrowserHost::GetNavigationEntries

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 623 · prototype

```
void CefBrowserHost::GetNavigationEntries(CefRefPtr<CefNavigationEntryVisitor> visitor,bool current_only)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777550"></a>

## CefBrowserHost::ReplaceMisspelling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 632 · prototype

```
void CefBrowserHost::ReplaceMisspelling(const CefString & word)
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777551"></a>

## CefBrowserHost::AddWordToDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 638 · prototype

```
void CefBrowserHost::AddWordToDictionary(const CefString & word)
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777552"></a>

## CefBrowserHost::IsWindowRenderingDisabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 644 · prototype

```
bool CefBrowserHost::IsWindowRenderingDisabled()
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777553"></a>

## CefBrowserHost::WasResized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 653 · prototype

```
void CefBrowserHost::WasResized()
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777554"></a>

## CefBrowserHost::WasHidden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 661 · prototype

```
void CefBrowserHost::WasHidden(bool hidden)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777555"></a>

## CefBrowserHost::NotifyScreenInfoChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 672 · prototype

```
void CefBrowserHost::NotifyScreenInfoChanged()
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777556"></a>

## CefBrowserHost::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 680 · prototype

```
void CefBrowserHost::Invalidate(PaintElementType type)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777557"></a>

## CefBrowserHost::SendExternalBeginFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 687 · prototype

```
void CefBrowserHost::SendExternalBeginFrame()
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777558"></a>

## CefBrowserHost::SendKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 693 · prototype

```
void CefBrowserHost::SendKeyEvent(const CefKeyEvent & event)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777559"></a>

## CefBrowserHost::SendMouseClickEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 700 · prototype

```
void CefBrowserHost::SendMouseClickEvent(const CefMouseEvent & event,MouseButtonType type,bool mouseUp,int clickCount)
```

Явное объявление · строки 700–700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777560"></a>

## CefBrowserHost::SendMouseMoveEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 710 · prototype

```
void CefBrowserHost::SendMouseMoveEvent(const CefMouseEvent & event,bool mouseLeave)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777561"></a>

## CefBrowserHost::SendMouseWheelEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 722 · prototype

```
void CefBrowserHost::SendMouseWheelEvent(const CefMouseEvent & event,int deltaX,int deltaY)
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777562"></a>

## CefBrowserHost::SendTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 730 · prototype

```
void CefBrowserHost::SendTouchEvent(const CefTouchEvent & event)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777563"></a>

## CefBrowserHost::SendCaptureLostEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 736 · prototype

```
void CefBrowserHost::SendCaptureLostEvent()
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777564"></a>

## CefBrowserHost::NotifyMoveOrResizeStarted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 743 · prototype

```
void CefBrowserHost::NotifyMoveOrResizeStarted()
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777565"></a>

## CefBrowserHost::GetWindowlessFrameRate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 753 · prototype

```
int CefBrowserHost::GetWindowlessFrameRate()
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777566"></a>

## CefBrowserHost::SetWindowlessFrameRate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 763 · prototype

```
void CefBrowserHost::SetWindowlessFrameRate(int frame_rate)
```

Явное объявление · строки 763–763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777567"></a>

## CefBrowserHost::ImeSetComposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 791 · prototype

```
void CefBrowserHost::ImeSetComposition(const CefString & text,const std::vector<CefCompositionUnderline> & underlines,const CefRange & replacement_range,const CefRange & selection_range)
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777568"></a>

## CefBrowserHost::ImeCommitText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 807 · prototype

```
void CefBrowserHost::ImeCommitText(const CefString & text,const CefRange & replacement_range,int relative_cursor_pos)
```

Явное объявление · строки 807–807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777569"></a>

## CefBrowserHost::ImeFinishComposingText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 818 · prototype

```
void CefBrowserHost::ImeFinishComposingText(bool keep_selection)
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777570"></a>

## CefBrowserHost::ImeCancelComposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 827 · prototype

```
void CefBrowserHost::ImeCancelComposition()
```

Явное объявление · строки 827–827

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777571"></a>

## CefBrowserHost::DragTargetDragEnter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 839 · prototype

```
void CefBrowserHost::DragTargetDragEnter(CefRefPtr<CefDragData> drag_data,const CefMouseEvent & event,DragOperationsMask allowed_ops)
```

Явное объявление · строки 839–839

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777572"></a>

## CefBrowserHost::DragTargetDragOver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 850 · prototype

```
void CefBrowserHost::DragTargetDragOver(const CefMouseEvent & event,DragOperationsMask allowed_ops)
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777573"></a>

## CefBrowserHost::DragTargetDragLeave

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 859 · prototype

```
void CefBrowserHost::DragTargetDragLeave()
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777574"></a>

## CefBrowserHost::DragTargetDrop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 869 · prototype

```
void CefBrowserHost::DragTargetDrop(const CefMouseEvent & event)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777575"></a>

## CefBrowserHost::DragSourceEndedAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 881 · prototype

```
void CefBrowserHost::DragSourceEndedAt(int x,int y,DragOperationsMask op)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777576"></a>

## CefBrowserHost::DragSourceSystemDragEnded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 893 · prototype

```
void CefBrowserHost::DragSourceSystemDragEnded()
```

Явное объявление · строки 893–893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777577"></a>

## CefBrowserHost::GetVisibleNavigationEntry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 900 · prototype

```
CefRefPtr<CefNavigationEntry> CefBrowserHost::GetVisibleNavigationEntry()
```

Явное объявление · строки 900–900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777578"></a>

## CefBrowserHost::SetAccessibilityState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 929 · prototype

```
void CefBrowserHost::SetAccessibilityState(cef_state_t accessibility_state)
```

Явное объявление · строки 929–929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777579"></a>

## CefBrowserHost::SetAutoResizeEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 937 · prototype

```
void CefBrowserHost::SetAutoResizeEnabled(bool enabled,const CefSize & min_size,const CefSize & max_size)
```

Явное объявление · строки 937–937

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777580"></a>

## CefBrowserHost::SetAudioMuted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 945 · prototype

```
void CefBrowserHost::SetAudioMuted(bool mute)
```

Явное объявление · строки 945–945

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777581"></a>

## CefBrowserHost::IsAudioMuted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 952 · prototype

```
bool CefBrowserHost::IsAudioMuted()
```

Явное объявление · строки 952–952

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777582"></a>

## CefBrowserHost::IsFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 962 · prototype

```
bool CefBrowserHost::IsFullscreen()
```

Явное объявление · строки 962–962

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777583"></a>

## CefBrowserHost::ExitFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 976 · prototype

```
void CefBrowserHost::ExitFullscreen(bool will_cause_resize)
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777584"></a>

## CefBrowserHost::CanExecuteChromeCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 984 · prototype

```
bool CefBrowserHost::CanExecuteChromeCommand(int command_id)
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777585"></a>

## CefBrowserHost::ExecuteChromeCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 992 · prototype

```
void CefBrowserHost::ExecuteChromeCommand(int command_id,cef_window_open_disposition_t disposition)
```

Явное объявление · строки 992–992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777586"></a>

## CefBrowserHost::IsRenderProcessUnresponsive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 1005 · prototype

```
bool CefBrowserHost::IsRenderProcessUnresponsive()
```

Явное объявление · строки 1005–1005

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777587"></a>

## CefBrowserHost::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser.h, строка 1012 · prototype

```
cef_runtime_style_t CefBrowserHost::GetRuntimeStyle()
```

Явное объявление · строки 1012–1012

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777588"></a>

## CefBrowserProcessHandler::OnRegisterCustomPreferences

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 78 · function

```
void CefBrowserProcessHandler::OnRegisterCustomPreferences(cef_preferences_type_t type,CefRawPtr<CefPreferenceRegistrar> registrar)
```

AST · строки 78–80

```
80 Пустое тело функции.
```

<a id="sym-1777589"></a>

## CefBrowserProcessHandler::OnContextInitialized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 87 · function

```
void CefBrowserProcessHandler::OnContextInitialized()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1777590"></a>

## CefBrowserProcessHandler::OnBeforeChildProcessLaunch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 97 · function

```
void CefBrowserProcessHandler::OnBeforeChildProcessLaunch(CefRefPtr<CefCommandLine> command_line)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1777591"></a>

## CefBrowserProcessHandler::OnAlreadyRunningAppRelaunch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 119 · function

```
bool CefBrowserProcessHandler::OnAlreadyRunningAppRelaunch(CefRefPtr<CefCommandLine> command_line,const CefString & current_directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–123

```
122 Возвращает false
```

<a id="sym-1777592"></a>

## CefBrowserProcessHandler::OnScheduleMessagePumpWork

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 139 · function

```
void CefBrowserProcessHandler::OnScheduleMessagePumpWork(int64_t delay_ms)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1777593"></a>

## CefBrowserProcessHandler::GetDefaultClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 150 · function

```
CefRefPtr<CefClient> CefBrowserProcessHandler::GetDefaultClient()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 150–150

```
150 Возвращает nullptr
```

<a id="sym-1777594"></a>

## CefBrowserProcessHandler::GetDefaultRequestContextHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_browser_process_handler.h, строка 161 · function

```
CefRefPtr<CefRequestContextHandler> CefBrowserProcessHandler::GetDefaultRequestContextHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–163

```
162 Возвращает nullptr
```

<a id="sym-1777595"></a>

## CefCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_callback.h, строка 53 · prototype

```
void CefCallback::Continue()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777596"></a>

## CefCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_callback.h, строка 59 · prototype

```
void CefCallback::Cancel()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777597"></a>

## CefCompletionCallback::OnComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_callback.h, строка 72 · prototype

```
void CefCompletionCallback::OnComplete()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777598"></a>

## CefClient::GetAudioHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 72 · function

```
CefRefPtr<CefAudioHandler> CefClient::GetAudioHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1777599"></a>

## CefClient::GetCommandHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 79 · function

```
CefRefPtr<CefCommandHandler> CefClient::GetCommandHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-1777600"></a>

## CefClient::GetContextMenuHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 86 · function

```
CefRefPtr<CefContextMenuHandler> CefClient::GetContextMenuHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–88

```
87 Возвращает nullptr
```

<a id="sym-1777601"></a>

## CefClient::GetDialogHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 95 · function

```
CefRefPtr<CefDialogHandler> CefClient::GetDialogHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 95–95

```
95 Возвращает nullptr
```

<a id="sym-1777602"></a>

## CefClient::GetDisplayHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 101 · function

```
CefRefPtr<CefDisplayHandler> CefClient::GetDisplayHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–101

```
101 Возвращает nullptr
```

<a id="sym-1777603"></a>

## CefClient::GetDownloadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 108 · function

```
CefRefPtr<CefDownloadHandler> CefClient::GetDownloadHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 108–108

```
108 Возвращает nullptr
```

<a id="sym-1777604"></a>

## CefClient::GetDragHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 114 · function

```
CefRefPtr<CefDragHandler> CefClient::GetDragHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–114

```
114 Возвращает nullptr
```

<a id="sym-1777605"></a>

## CefClient::GetFindHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 120 · function

```
CefRefPtr<CefFindHandler> CefClient::GetFindHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 120–120

```
120 Возвращает nullptr
```

<a id="sym-1777606"></a>

## CefClient::GetFocusHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 126 · function

```
CefRefPtr<CefFocusHandler> CefClient::GetFocusHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 126–126

```
126 Возвращает nullptr
```

<a id="sym-1777607"></a>

## CefClient::GetFrameHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 134 · function

```
CefRefPtr<CefFrameHandler> CefClient::GetFrameHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–134

```
134 Возвращает nullptr
```

<a id="sym-1777608"></a>

## CefClient::GetPermissionHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 140 · function

```
CefRefPtr<CefPermissionHandler> CefClient::GetPermissionHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 140–142

```
141 Возвращает nullptr
```

<a id="sym-1777609"></a>

## CefClient::GetJSDialogHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 149 · function

```
CefRefPtr<CefJSDialogHandler> CefClient::GetJSDialogHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 149–149

```
149 Возвращает nullptr
```

<a id="sym-1777610"></a>

## CefClient::GetKeyboardHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 155 · function

```
CefRefPtr<CefKeyboardHandler> CefClient::GetKeyboardHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–155

```
155 Возвращает nullptr
```

<a id="sym-1777611"></a>

## CefClient::GetLifeSpanHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 161 · function

```
CefRefPtr<CefLifeSpanHandler> CefClient::GetLifeSpanHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–161

```
161 Возвращает nullptr
```

<a id="sym-1777612"></a>

## CefClient::GetLoadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 167 · function

```
CefRefPtr<CefLoadHandler> CefClient::GetLoadHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 167–167

```
167 Возвращает nullptr
```

<a id="sym-1777613"></a>

## CefClient::GetPrintHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 174 · function

```
CefRefPtr<CefPrintHandler> CefClient::GetPrintHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–174

```
174 Возвращает nullptr
```

<a id="sym-1777614"></a>

## CefClient::GetRenderHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 180 · function

```
CefRefPtr<CefRenderHandler> CefClient::GetRenderHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 180–180

```
180 Возвращает nullptr
```

<a id="sym-1777615"></a>

## CefClient::GetRequestHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 186 · function

```
CefRefPtr<CefRequestHandler> CefClient::GetRequestHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 186–186

```
186 Возвращает nullptr
```

<a id="sym-1777616"></a>

## CefClient::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_client.h, строка 194 · function

```
bool CefClient::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–199

```
198 Возвращает false
```

<a id="sym-1777617"></a>

## CefCommandHandler::OnChromeCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_handler.h, строка 61 · function

```
bool CefCommandHandler::OnChromeCommand(CefRefPtr<CefBrowser> browser,int command_id,cef_window_open_disposition_t disposition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–65

```
64 Возвращает false
```

<a id="sym-1777618"></a>

## CefCommandHandler::IsChromeAppMenuItemVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_handler.h, строка 73 · function

```
bool CefCommandHandler::IsChromeAppMenuItemVisible(CefRefPtr<CefBrowser> browser,int command_id)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-1777619"></a>

## CefCommandHandler::IsChromeAppMenuItemEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_handler.h, строка 84 · function

```
bool CefCommandHandler::IsChromeAppMenuItemEnabled(CefRefPtr<CefBrowser> browser,int command_id)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-1777620"></a>

## CefCommandHandler::IsChromePageActionIconVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_handler.h, строка 95 · function

```
bool CefCommandHandler::IsChromePageActionIconVisible(cef_chrome_page_action_icon_type_t icon_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1777621"></a>

## CefCommandHandler::IsChromeToolbarButtonVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_handler.h, строка 106 · function

```
bool CefCommandHandler::IsChromeToolbarButtonVisible(cef_chrome_toolbar_button_type_t button_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-1777622"></a>

## CefCommandLine::CreateCommandLine

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 67 · prototype

```
CefRefPtr<CefCommandLine> CefCommandLine::CreateCommandLine()
```

Комментарий исходника

```
--cef(api_hash_check)--
```

<a id="sym-1777623"></a>

## CefCommandLine::GetGlobalCommandLine

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 74 · prototype

```
CefRefPtr<CefCommandLine> CefCommandLine::GetGlobalCommandLine()
```

Комментарий исходника

```
--cef(api_hash_check)--
```

<a id="sym-1777624"></a>

## CefCommandLine::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 81 · prototype

```
bool CefCommandLine::IsValid()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777625"></a>

## CefCommandLine::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 88 · prototype

```
bool CefCommandLine::IsReadOnly()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777626"></a>

## CefCommandLine::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 94 · prototype

```
CefRefPtr<CefCommandLine> CefCommandLine::Copy()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777627"></a>

## CefCommandLine::InitFromArgv

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 102 · prototype

```
void CefCommandLine::InitFromArgv(int argc,const char * const * argv)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777628"></a>

## CefCommandLine::InitFromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 109 · prototype

```
void CefCommandLine::InitFromString(const CefString & command_line)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777629"></a>

## CefCommandLine::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 116 · prototype

```
void CefCommandLine::Reset()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777630"></a>

## CefCommandLine::GetArgv

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 124 · prototype

```
void CefCommandLine::GetArgv(std::vector<CefString> & argv)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777631"></a>

## CefCommandLine::GetCommandLineString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 131 · prototype

```
CefString CefCommandLine::GetCommandLineString()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777632"></a>

## CefCommandLine::GetProgram

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 137 · prototype

```
CefString CefCommandLine::GetProgram()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777633"></a>

## CefCommandLine::SetProgram

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 143 · prototype

```
void CefCommandLine::SetProgram(const CefString & program)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777634"></a>

## CefCommandLine::HasSwitches

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 149 · prototype

```
bool CefCommandLine::HasSwitches()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777635"></a>

## CefCommandLine::HasSwitch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 155 · prototype

```
bool CefCommandLine::HasSwitch(const CefString & name)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777636"></a>

## CefCommandLine::GetSwitchValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 162 · prototype

```
CefString CefCommandLine::GetSwitchValue(const CefString & name)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777637"></a>

## CefCommandLine::GetSwitches

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 169 · prototype

```
void CefCommandLine::GetSwitches(SwitchMap & switches)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777638"></a>

## CefCommandLine::AppendSwitch

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 175 · prototype

```
void CefCommandLine::AppendSwitch(const CefString & name)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777639"></a>

## CefCommandLine::AppendSwitchWithValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 182 · prototype

```
void CefCommandLine::AppendSwitchWithValue(const CefString & name,const CefString & value)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777640"></a>

## CefCommandLine::HasArguments

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 189 · prototype

```
bool CefCommandLine::HasArguments()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777641"></a>

## CefCommandLine::GetArguments

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 195 · prototype

```
void CefCommandLine::GetArguments(ArgumentList & arguments)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777642"></a>

## CefCommandLine::AppendArgument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 201 · prototype

```
void CefCommandLine::AppendArgument(const CefString & argument)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777643"></a>

## CefCommandLine::PrependWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_command_line.h, строка 208 · prototype

```
void CefCommandLine::PrependWrapper(const CefString & wrapper)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777644"></a>

## CefRunContextMenuCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 59 · prototype

```
void CefRunContextMenuCallback::Continue(int command_id,cef_event_flags_t event_flags)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777645"></a>

## CefRunContextMenuCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 65 · prototype

```
void CefRunContextMenuCallback::Cancel()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777646"></a>

## CefRunQuickMenuCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 79 · prototype

```
void CefRunQuickMenuCallback::Continue(int command_id,cef_event_flags_t event_flags)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777647"></a>

## CefRunQuickMenuCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 85 · prototype

```
void CefRunQuickMenuCallback::Cancel()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777648"></a>

## CefContextMenuHandler::OnBeforeContextMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 106 · function

```
void CefContextMenuHandler::OnBeforeContextMenu(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefContextMenuParams> params,CefRefPtr<CefMenuModel> model)
```

AST · строки 106–109

```
109 Пустое тело функции.
```

<a id="sym-1777649"></a>

## CefContextMenuHandler::RunContextMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 120 · function

```
bool CefContextMenuHandler::RunContextMenu(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefContextMenuParams> params,CefRefPtr<CefMenuModel> model,CefRefPtr<CefRunContextMenuCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–126

```
125 Возвращает false
```

<a id="sym-1777650"></a>

## CefContextMenuHandler::OnContextMenuCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 138 · function

```
bool CefContextMenuHandler::OnContextMenuCommand(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefContextMenuParams> params,int command_id,EventFlags event_flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–144

```
143 Возвращает false
```

<a id="sym-1777651"></a>

## CefContextMenuHandler::OnContextMenuDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 151 · function

```
void CefContextMenuHandler::OnContextMenuDismissed(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-1777652"></a>

## CefContextMenuHandler::RunQuickMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 163 · function

```
bool CefContextMenuHandler::RunQuickMenu(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefPoint & location,const CefSize & size,QuickMenuEditStateFlags edit_state_flags,CefRefPtr<CefRunQuickMenuCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–170

```
169 Возвращает false
```

<a id="sym-1777653"></a>

## CefContextMenuHandler::OnQuickMenuCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 179 · function

```
bool CefContextMenuHandler::OnQuickMenuCommand(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int command_id,EventFlags event_flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–184

```
183 Возвращает false
```

<a id="sym-1777654"></a>

## CefContextMenuHandler::OnQuickMenuDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 191 · function

```
void CefContextMenuHandler::OnQuickMenuDismissed(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

AST · строки 191–192

```
192 Пустое тело функции.
```

<a id="sym-1777655"></a>

## CefContextMenuParams::GetXCoord

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 212 · prototype

```
int CefContextMenuParams::GetXCoord()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777656"></a>

## CefContextMenuParams::GetYCoord

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 219 · prototype

```
int CefContextMenuParams::GetYCoord()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777657"></a>

## CefContextMenuParams::GetTypeFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 226 · prototype

```
TypeFlags CefContextMenuParams::GetTypeFlags()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777658"></a>

## CefContextMenuParams::GetLinkUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 233 · prototype

```
CefString CefContextMenuParams::GetLinkUrl()
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777659"></a>

## CefContextMenuParams::GetUnfilteredLinkUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 240 · prototype

```
CefString CefContextMenuParams::GetUnfilteredLinkUrl()
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777660"></a>

## CefContextMenuParams::GetSourceUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 248 · prototype

```
CefString CefContextMenuParams::GetSourceUrl()
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777661"></a>

## CefContextMenuParams::HasImageContents

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 255 · prototype

```
bool CefContextMenuParams::HasImageContents()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777662"></a>

## CefContextMenuParams::GetTitleText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 262 · prototype

```
CefString CefContextMenuParams::GetTitleText()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777663"></a>

## CefContextMenuParams::GetPageUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 269 · prototype

```
CefString CefContextMenuParams::GetPageUrl()
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777664"></a>

## CefContextMenuParams::GetFrameUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 275 · prototype

```
CefString CefContextMenuParams::GetFrameUrl()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777665"></a>

## CefContextMenuParams::GetFrameCharset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 282 · prototype

```
CefString CefContextMenuParams::GetFrameCharset()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777666"></a>

## CefContextMenuParams::GetMediaType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 288 · prototype

```
MediaType CefContextMenuParams::GetMediaType()
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777667"></a>

## CefContextMenuParams::GetMediaStateFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 295 · prototype

```
MediaStateFlags CefContextMenuParams::GetMediaStateFlags()
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777668"></a>

## CefContextMenuParams::GetSelectionText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 302 · prototype

```
CefString CefContextMenuParams::GetSelectionText()
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777669"></a>

## CefContextMenuParams::GetMisspelledWord

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 309 · prototype

```
CefString CefContextMenuParams::GetMisspelledWord()
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777670"></a>

## CefContextMenuParams::GetDictionarySuggestions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 316 · prototype

```
bool CefContextMenuParams::GetDictionarySuggestions(std::vector<CefString> & suggestions)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777671"></a>

## CefContextMenuParams::IsEditable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 323 · prototype

```
bool CefContextMenuParams::IsEditable()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777672"></a>

## CefContextMenuParams::IsSpellCheckEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 330 · prototype

```
bool CefContextMenuParams::IsSpellCheckEnabled()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777673"></a>

## CefContextMenuParams::GetEditStateFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 337 · prototype

```
EditStateFlags CefContextMenuParams::GetEditStateFlags()
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777674"></a>

## CefContextMenuParams::IsCustomMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_context_menu_handler.h, строка 344 · prototype

```
bool CefContextMenuParams::IsCustomMenu()
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777675"></a>

## CefCookieManager::GetGlobalManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 66 · prototype

```
CefRefPtr<CefCookieManager> CefCookieManager::GetGlobalManager(CefRefPtr<CefCompletionCallback> callback)
```

Комментарий исходника

```
--cef(optional_param=callback)--
```

<a id="sym-1777676"></a>

## CefCookieManager::VisitAllCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 75 · prototype

```
bool CefCookieManager::VisitAllCookies(CefRefPtr<CefCookieVisitor> visitor)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777677"></a>

## CefCookieManager::VisitUrlCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 85 · prototype

```
bool CefCookieManager::VisitUrlCookies(const CefString & url,bool includeHttpOnly,CefRefPtr<CefCookieVisitor> visitor)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777678"></a>

## CefCookieManager::SetCookie

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 99 · prototype

```
bool CefCookieManager::SetCookie(const CefString & url,const CefCookie & cookie,CefRefPtr<CefSetCookieCallback> callback)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777679"></a>

## CefCookieManager::DeleteCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 116 · prototype

```
bool CefCookieManager::DeleteCookies(const CefString & url,const CefString & cookie_name,CefRefPtr<CefDeleteCookiesCallback> callback)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777680"></a>

## CefCookieManager::FlushStore

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 126 · prototype

```
bool CefCookieManager::FlushStore(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777681"></a>

## CefCookieVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 144 · prototype

```
bool CefCookieVisitor::Visit(const CefCookie & cookie,int count,int total,bool & deleteCookie)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777682"></a>

## CefSetCookieCallback::OnComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 162 · prototype

```
void CefSetCookieCallback::OnComplete(bool success)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777683"></a>

## CefDeleteCookiesCallback::OnComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_cookie.h, строка 177 · prototype

```
void CefDeleteCookiesCallback::OnComplete(int num_deleted)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777684"></a>

## CefCrashReportingEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_crash_util.h, строка 135 · prototype

```
bool CefCrashReportingEnabled()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777685"></a>

## CefSetCrashKeyValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_crash_util.h, строка 143 · prototype

```
void CefSetCrashKeyValue(const CefString & key,const CefString & value)
```

Комментарий исходника

```
--cef(optional_param=value)--
```

<a id="sym-1777686"></a>

## CefDevToolsMessageObserver::OnDevToolsMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_devtools_message_observer.h, строка 75 · function

```
bool CefDevToolsMessageObserver::OnDevToolsMessage(CefRefPtr<CefBrowser> browser,const void * message,size_t message_size)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–79

```
78 Возвращает false
```

<a id="sym-1777687"></a>

## CefDevToolsMessageObserver::OnDevToolsMethodResult

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_devtools_message_observer.h, строка 94 · function

```
void CefDevToolsMessageObserver::OnDevToolsMethodResult(CefRefPtr<CefBrowser> browser,int message_id,bool success,const void * result,size_t result_size)
```

AST · строки 94–98

```
98 Пустое тело функции.
```

<a id="sym-1777688"></a>

## CefDevToolsMessageObserver::OnDevToolsEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_devtools_message_observer.h, строка 109 · function

```
void CefDevToolsMessageObserver::OnDevToolsEvent(CefRefPtr<CefBrowser> browser,const CefString & method,const void * params,size_t params_size)
```

AST · строки 109–112

```
112 Пустое тело функции.
```

<a id="sym-1777689"></a>

## CefDevToolsMessageObserver::OnDevToolsAgentAttached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_devtools_message_observer.h, строка 120 · function

```
void CefDevToolsMessageObserver::OnDevToolsAgentAttached(CefRefPtr<CefBrowser> browser)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1777690"></a>

## CefDevToolsMessageObserver::OnDevToolsAgentDetached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_devtools_message_observer.h, строка 129 · function

```
void CefDevToolsMessageObserver::OnDevToolsAgentDetached(CefRefPtr<CefBrowser> browser)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1777691"></a>

## CefFileDialogCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dialog_handler.h, строка 56 · prototype

```
void CefFileDialogCallback::Continue(const std::vector<CefString> & file_paths)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777692"></a>

## CefFileDialogCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dialog_handler.h, строка 62 · prototype

```
void CefFileDialogCallback::Cancel()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777693"></a>

## CefDialogHandler::OnFileDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dialog_handler.h, строка 97 · function

```
bool CefDialogHandler::OnFileDialog(CefRefPtr<CefBrowser> browser,FileDialogMode mode,const CefString & title,const CefString & default_file_path,const std::vector<CefString> & accept_filters,const std::vector<CefString> & accept_extensions,const std::vector<CefString> & accept_descriptions,CefRefPtr<CefFileDialogCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–106

```
105 Возвращает false
```

<a id="sym-1777694"></a>

## CefDisplayHandler::OnAddressChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 56 · function

```
void CefDisplayHandler::OnAddressChange(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefString & url)
```

AST · строки 56–58

```
58 Пустое тело функции.
```

<a id="sym-1777695"></a>

## CefDisplayHandler::OnTitleChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 64 · function

```
void CefDisplayHandler::OnTitleChange(CefRefPtr<CefBrowser> browser,const CefString & title)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1777696"></a>

## CefDisplayHandler::OnFaviconURLChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 71 · function

```
void CefDisplayHandler::OnFaviconURLChange(CefRefPtr<CefBrowser> browser,const std::vector<CefString> & icon_urls)
```

AST · строки 71–72

```
72 Пустое тело функции.
```

<a id="sym-1777697"></a>

## CefDisplayHandler::OnFullscreenModeChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 86 · function

```
void CefDisplayHandler::OnFullscreenModeChange(CefRefPtr<CefBrowser> browser,bool fullscreen)
```

AST · строки 86–87

```
87 Пустое тело функции.
```

<a id="sym-1777698"></a>

## CefDisplayHandler::OnTooltip

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 98 · function

```
bool CefDisplayHandler::OnTooltip(CefRefPtr<CefBrowser> browser,CefString & text)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–100

```
99 Возвращает false
```

<a id="sym-1777699"></a>

## CefDisplayHandler::OnStatusMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 107 · function

```
void CefDisplayHandler::OnStatusMessage(CefRefPtr<CefBrowser> browser,const CefString & value)
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-1777700"></a>

## CefDisplayHandler::OnConsoleMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 115 · function

```
bool CefDisplayHandler::OnConsoleMessage(CefRefPtr<CefBrowser> browser,cef_log_severity_t level,const CefString & message,const CefString & source,int line)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–121

```
120 Возвращает false
```

<a id="sym-1777701"></a>

## CefDisplayHandler::OnAutoResize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 130 · function

```
bool CefDisplayHandler::OnAutoResize(CefRefPtr<CefBrowser> browser,const CefSize & new_size)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-1777702"></a>

## CefDisplayHandler::OnLoadingProgressChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 140 · function

```
void CefDisplayHandler::OnLoadingProgressChange(CefRefPtr<CefBrowser> browser,double progress)
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-1777703"></a>

## CefDisplayHandler::OnCursorChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 150 · function

```
bool CefDisplayHandler::OnCursorChange(CefRefPtr<CefBrowser> browser,CefCursorHandle cursor,cef_cursor_type_t type,const CefCursorInfo & custom_cursor_info)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–155

```
154 Возвращает false
```

<a id="sym-1777704"></a>

## CefDisplayHandler::OnMediaAccessChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_display_handler.h, строка 162 · function

```
void CefDisplayHandler::OnMediaAccessChange(CefRefPtr<CefBrowser> browser,bool has_video_access,bool has_audio_access)
```

AST · строки 162–164

```
164 Пустое тело функции.
```

<a id="sym-1777705"></a>

## CefDOMVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 63 · prototype

```
void CefDOMVisitor::Visit(CefRefPtr<CefDOMDocument> document)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777706"></a>

## CefDOMDocument::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 79 · prototype

```
Type CefDOMDocument::GetType()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777707"></a>

## CefDOMDocument::GetDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 85 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetDocument()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777708"></a>

## CefDOMDocument::GetBody

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 91 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetBody()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777709"></a>

## CefDOMDocument::GetHead

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 97 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetHead()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777710"></a>

## CefDOMDocument::GetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 103 · prototype

```
CefString CefDOMDocument::GetTitle()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777711"></a>

## CefDOMDocument::GetElementById

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 109 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetElementById(const CefString & id)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777712"></a>

## CefDOMDocument::GetFocusedNode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 115 · prototype

```
CefRefPtr<CefDOMNode> CefDOMDocument::GetFocusedNode()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777713"></a>

## CefDOMDocument::HasSelection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 121 · prototype

```
bool CefDOMDocument::HasSelection()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777714"></a>

## CefDOMDocument::GetSelectionStartOffset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 127 · prototype

```
int CefDOMDocument::GetSelectionStartOffset()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777715"></a>

## CefDOMDocument::GetSelectionEndOffset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 133 · prototype

```
int CefDOMDocument::GetSelectionEndOffset()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777716"></a>

## CefDOMDocument::GetSelectionAsMarkup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 139 · prototype

```
CefString CefDOMDocument::GetSelectionAsMarkup()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777717"></a>

## CefDOMDocument::GetSelectionAsText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 145 · prototype

```
CefString CefDOMDocument::GetSelectionAsText()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777718"></a>

## CefDOMDocument::GetBaseURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 151 · prototype

```
CefString CefDOMDocument::GetBaseURL()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777719"></a>

## CefDOMDocument::GetCompleteURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 158 · prototype

```
CefString CefDOMDocument::GetCompleteURL(const CefString & partialURL)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777720"></a>

## CefDOMNode::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 176 · prototype

```
Type CefDOMNode::GetType()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777721"></a>

## CefDOMNode::IsText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 182 · prototype

```
bool CefDOMNode::IsText()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777722"></a>

## CefDOMNode::IsElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 188 · prototype

```
bool CefDOMNode::IsElement()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777723"></a>

## CefDOMNode::IsEditable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 194 · prototype

```
bool CefDOMNode::IsEditable()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777724"></a>

## CefDOMNode::IsFormControlElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 200 · prototype

```
bool CefDOMNode::IsFormControlElement()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777725"></a>

## CefDOMNode::GetFormControlElementType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 206 · prototype

```
FormControlType CefDOMNode::GetFormControlElementType()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777726"></a>

## CefDOMNode::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 213 · prototype

```
bool CefDOMNode::IsSame(CefRefPtr<CefDOMNode> that)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777727"></a>

## CefDOMNode::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 219 · prototype

```
CefString CefDOMNode::GetName()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777728"></a>

## CefDOMNode::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 225 · prototype

```
CefString CefDOMNode::GetValue()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777729"></a>

## CefDOMNode::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 231 · prototype

```
bool CefDOMNode::SetValue(const CefString & value)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777730"></a>

## CefDOMNode::GetAsMarkup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 237 · prototype

```
CefString CefDOMNode::GetAsMarkup()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777731"></a>

## CefDOMNode::GetDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 243 · prototype

```
CefRefPtr<CefDOMDocument> CefDOMNode::GetDocument()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777732"></a>

## CefDOMNode::GetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 249 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetParent()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777733"></a>

## CefDOMNode::GetPreviousSibling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 255 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetPreviousSibling()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777734"></a>

## CefDOMNode::GetNextSibling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 261 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetNextSibling()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777735"></a>

## CefDOMNode::HasChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 267 · prototype

```
bool CefDOMNode::HasChildren()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777736"></a>

## CefDOMNode::GetFirstChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 273 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetFirstChild()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777737"></a>

## CefDOMNode::GetLastChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 279 · prototype

```
CefRefPtr<CefDOMNode> CefDOMNode::GetLastChild()
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777738"></a>

## CefDOMNode::GetElementTagName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 287 · prototype

```
CefString CefDOMNode::GetElementTagName()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777739"></a>

## CefDOMNode::HasElementAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 293 · prototype

```
bool CefDOMNode::HasElementAttributes()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777740"></a>

## CefDOMNode::HasElementAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 299 · prototype

```
bool CefDOMNode::HasElementAttribute(const CefString & attrName)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777741"></a>

## CefDOMNode::GetElementAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 305 · prototype

```
CefString CefDOMNode::GetElementAttribute(const CefString & attrName)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777742"></a>

## CefDOMNode::GetElementAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 311 · prototype

```
void CefDOMNode::GetElementAttributes(AttributeMap & attrMap)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777743"></a>

## CefDOMNode::SetElementAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 318 · prototype

```
bool CefDOMNode::SetElementAttribute(const CefString & attrName,const CefString & value)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777744"></a>

## CefDOMNode::GetElementInnerText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 325 · prototype

```
CefString CefDOMNode::GetElementInnerText()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777745"></a>

## CefDOMNode::GetElementBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_dom.h, строка 332 · prototype

```
CefRect CefDOMNode::GetElementBounds()
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777746"></a>

## CefBeforeDownloadCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 58 · prototype

```
void CefBeforeDownloadCallback::Continue(const CefString & download_path,bool show_dialog)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777747"></a>

## CefDownloadItemCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 71 · prototype

```
void CefDownloadItemCallback::Cancel()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777748"></a>

## CefDownloadItemCallback::Pause

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 77 · prototype

```
void CefDownloadItemCallback::Pause()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777749"></a>

## CefDownloadItemCallback::Resume

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 83 · prototype

```
void CefDownloadItemCallback::Resume()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777750"></a>

## CefDownloadHandler::CanDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 101 · function

```
bool CefDownloadHandler::CanDownload(CefRefPtr<CefBrowser> browser,const CefString & url,const CefString & request_method)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–105

```
104 Возвращает true
```

<a id="sym-1777751"></a>

## CefDownloadHandler::OnBeforeDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 116 · function

```
bool CefDownloadHandler::OnBeforeDownload(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDownloadItem> download_item,const CefString & suggested_name,CefRefPtr<CefBeforeDownloadCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–121

```
120 Возвращает false
```

<a id="sym-1777752"></a>

## CefDownloadHandler::OnDownloadUpdated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_handler.h, строка 131 · function

```
void CefDownloadHandler::OnDownloadUpdated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDownloadItem> download_item,CefRefPtr<CefDownloadItemCallback> callback)
```

AST · строки 131–133

```
133 Пустое тело функции.
```

<a id="sym-1777753"></a>

## CefDownloadItem::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 54 · prototype

```
bool CefDownloadItem::IsValid()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777754"></a>

## CefDownloadItem::IsInProgress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 60 · prototype

```
bool CefDownloadItem::IsInProgress()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777755"></a>

## CefDownloadItem::IsComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 66 · prototype

```
bool CefDownloadItem::IsComplete()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777756"></a>

## CefDownloadItem::IsCanceled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 72 · prototype

```
bool CefDownloadItem::IsCanceled()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777757"></a>

## CefDownloadItem::IsInterrupted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 78 · prototype

```
bool CefDownloadItem::IsInterrupted()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777758"></a>

## CefDownloadItem::GetInterruptReason

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 84 · prototype

```
cef_download_interrupt_reason_t CefDownloadItem::GetInterruptReason()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777759"></a>

## CefDownloadItem::GetCurrentSpeed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 90 · prototype

```
int64_t CefDownloadItem::GetCurrentSpeed()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777760"></a>

## CefDownloadItem::GetPercentComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 97 · prototype

```
int CefDownloadItem::GetPercentComplete()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777761"></a>

## CefDownloadItem::GetTotalBytes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 103 · prototype

```
int64_t CefDownloadItem::GetTotalBytes()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777762"></a>

## CefDownloadItem::GetReceivedBytes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 109 · prototype

```
int64_t CefDownloadItem::GetReceivedBytes()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777763"></a>

## CefDownloadItem::GetStartTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 115 · prototype

```
CefBaseTime CefDownloadItem::GetStartTime()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777764"></a>

## CefDownloadItem::GetEndTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 121 · prototype

```
CefBaseTime CefDownloadItem::GetEndTime()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777765"></a>

## CefDownloadItem::GetFullPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 127 · prototype

```
CefString CefDownloadItem::GetFullPath()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777766"></a>

## CefDownloadItem::GetId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 133 · prototype

```
uint32_t CefDownloadItem::GetId()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777767"></a>

## CefDownloadItem::GetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 139 · prototype

```
CefString CefDownloadItem::GetURL()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777768"></a>

## CefDownloadItem::GetOriginalUrl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 145 · prototype

```
CefString CefDownloadItem::GetOriginalUrl()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777769"></a>

## CefDownloadItem::GetSuggestedFileName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 151 · prototype

```
CefString CefDownloadItem::GetSuggestedFileName()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777770"></a>

## CefDownloadItem::GetContentDisposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 157 · prototype

```
CefString CefDownloadItem::GetContentDisposition()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777771"></a>

## CefDownloadItem::GetMimeType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_download_item.h, строка 163 · prototype

```
CefString CefDownloadItem::GetMimeType()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777772"></a>

## CefDragData::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 58 · prototype

```
CefRefPtr<CefDragData> CefDragData::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777773"></a>

## CefDragData::Clone

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 64 · prototype

```
CefRefPtr<CefDragData> CefDragData::Clone()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777774"></a>

## CefDragData::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 70 · prototype

```
bool CefDragData::IsReadOnly()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777775"></a>

## CefDragData::IsLink

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 76 · prototype

```
bool CefDragData::IsLink()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777776"></a>

## CefDragData::IsFragment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 82 · prototype

```
bool CefDragData::IsFragment()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777777"></a>

## CefDragData::IsFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 88 · prototype

```
bool CefDragData::IsFile()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777778"></a>

## CefDragData::GetLinkURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 94 · prototype

```
CefString CefDragData::GetLinkURL()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777779"></a>

## CefDragData::GetLinkTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 100 · prototype

```
CefString CefDragData::GetLinkTitle()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777780"></a>

## CefDragData::GetLinkMetadata

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 106 · prototype

```
CefString CefDragData::GetLinkMetadata()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777781"></a>

## CefDragData::GetFragmentText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 112 · prototype

```
CefString CefDragData::GetFragmentText()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777782"></a>

## CefDragData::GetFragmentHtml

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 118 · prototype

```
CefString CefDragData::GetFragmentHtml()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777783"></a>

## CefDragData::GetFragmentBaseURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 125 · prototype

```
CefString CefDragData::GetFragmentBaseURL()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777784"></a>

## CefDragData::GetFileName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 131 · prototype

```
CefString CefDragData::GetFileName()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777785"></a>

## CefDragData::GetFileContents

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 140 · prototype

```
size_t CefDragData::GetFileContents(CefRefPtr<CefStreamWriter> writer)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777786"></a>

## CefDragData::GetFileNames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 147 · prototype

```
bool CefDragData::GetFileNames(std::vector<CefString> & names)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777787"></a>

## CefDragData::GetFilePaths

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 154 · prototype

```
bool CefDragData::GetFilePaths(std::vector<CefString> & paths)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777788"></a>

## CefDragData::SetLinkURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 160 · prototype

```
void CefDragData::SetLinkURL(const CefString & url)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777789"></a>

## CefDragData::SetLinkTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 166 · prototype

```
void CefDragData::SetLinkTitle(const CefString & title)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777790"></a>

## CefDragData::SetLinkMetadata

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 172 · prototype

```
void CefDragData::SetLinkMetadata(const CefString & data)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777791"></a>

## CefDragData::SetFragmentText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 178 · prototype

```
void CefDragData::SetFragmentText(const CefString & text)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777792"></a>

## CefDragData::SetFragmentHtml

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 184 · prototype

```
void CefDragData::SetFragmentHtml(const CefString & html)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777793"></a>

## CefDragData::SetFragmentBaseURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 190 · prototype

```
void CefDragData::SetFragmentBaseURL(const CefString & base_url)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777794"></a>

## CefDragData::ResetFileContents

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 198 · prototype

```
void CefDragData::ResetFileContents()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777795"></a>

## CefDragData::AddFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 204 · prototype

```
void CefDragData::AddFile(const CefString & path,const CefString & display_name)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777796"></a>

## CefDragData::ClearFilenames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 211 · prototype

```
void CefDragData::ClearFilenames()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777797"></a>

## CefDragData::GetImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 218 · prototype

```
CefRefPtr<CefImage> CefDragData::GetImage()
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777798"></a>

## CefDragData::GetImageHotspot

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 224 · prototype

```
CefPoint CefDragData::GetImageHotspot()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777799"></a>

## CefDragData::HasImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_data.h, строка 230 · prototype

```
bool CefDragData::HasImage()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777800"></a>

## CefDragHandler::OnDragEnter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_handler.h, строка 62 · function

```
bool CefDragHandler::OnDragEnter(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDragData> dragData,DragOperationsMask mask)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–66

```
65 Возвращает false
```

<a id="sym-1777801"></a>

## CefDragHandler::OnDraggableRegionsChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_drag_handler.h, строка 76 · function

```
void CefDragHandler::OnDraggableRegionsChanged(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const std::vector<CefDraggableRegion> & regions)
```

AST · строки 76–79

```
79 Пустое тело функции.
```

<a id="sym-1777802"></a>

## CefCreateDirectory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 51 · prototype

```
bool CefCreateDirectory(const CefString & full_path)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777803"></a>

## CefGetTempDirectory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 62 · prototype

```
bool CefGetTempDirectory(CefString & temp_dir)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777804"></a>

## CefCreateNewTempDirectory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 72 · prototype

```
bool CefCreateNewTempDirectory(const CefString & prefix,CefString & new_temp_path)
```

Комментарий исходника

```
--cef(optional_param=prefix)--
```

<a id="sym-1777805"></a>

## CefCreateTempDirectoryInDirectory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 84 · prototype

```
bool CefCreateTempDirectoryInDirectory(const CefString & base_dir,const CefString & prefix,CefString & new_dir)
```

Комментарий исходника

```
--cef(optional_param=prefix)--
```

<a id="sym-1777806"></a>

## CefDirectoryExists

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 93 · prototype

```
bool CefDirectoryExists(const CefString & path)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777807"></a>

## CefDeleteFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 105 · prototype

```
bool CefDeleteFile(const CefString & path,bool recursive)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777808"></a>

## CefZipDirectory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 114 · prototype

```
bool CefZipDirectory(const CefString & src_dir,const CefString & dest_file,bool include_hidden_files)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777809"></a>

## CefLoadCRLSetsFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_file_util.h, строка 128 · prototype

```
void CefLoadCRLSetsFile(const CefString & path)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777810"></a>

## CefFindHandler::OnFindResult

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_find_handler.h, строка 60 · function

```
void CefFindHandler::OnFindResult(CefRefPtr<CefBrowser> browser,int identifier,int count,const CefRect & selectionRect,int activeMatchOrdinal,bool finalUpdate)
```

AST · строки 60–65

```
65 Пустое тело функции.
```

<a id="sym-1777811"></a>

## CefFocusHandler::OnTakeFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_focus_handler.h, строка 62 · function

```
void CefFocusHandler::OnTakeFocus(CefRefPtr<CefBrowser> browser,bool next)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1777812"></a>

## CefFocusHandler::OnSetFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_focus_handler.h, строка 70 · function

```
bool CefFocusHandler::OnSetFocus(CefRefPtr<CefBrowser> browser,FocusSource source)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–72

```
71 Возвращает false
```

<a id="sym-1777813"></a>

## CefFocusHandler::OnGotFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_focus_handler.h, строка 78 · function

```
void CefFocusHandler::OnGotFocus(CefRefPtr<CefBrowser> browser)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1777814"></a>

## CefFrame::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 66 · prototype

```
bool CefFrame::IsValid()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777815"></a>

## CefFrame::Undo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 72 · prototype

```
void CefFrame::Undo()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777816"></a>

## CefFrame::Redo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 78 · prototype

```
void CefFrame::Redo()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777817"></a>

## CefFrame::Cut

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 84 · prototype

```
void CefFrame::Cut()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777818"></a>

## CefFrame::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 90 · prototype

```
void CefFrame::Copy()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777819"></a>

## CefFrame::Paste

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 96 · prototype

```
void CefFrame::Paste()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777820"></a>

## CefFrame::Delete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 102 · prototype

```
void CefFrame::Delete()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777821"></a>

## CefFrame::SelectAll

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 108 · prototype

```
void CefFrame::SelectAll()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777822"></a>

## CefFrame::ViewSource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 116 · prototype

```
void CefFrame::ViewSource()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777823"></a>

## CefFrame::GetSource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 123 · prototype

```
void CefFrame::GetSource(CefRefPtr<CefStringVisitor> visitor)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777824"></a>

## CefFrame::GetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 130 · prototype

```
void CefFrame::GetText(CefRefPtr<CefStringVisitor> visitor)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777825"></a>

## CefFrame::LoadRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 140 · prototype

```
void CefFrame::LoadRequest(CefRefPtr<CefRequest> request)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777826"></a>

## CefFrame::LoadURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 146 · prototype

```
void CefFrame::LoadURL(const CefString & url)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777827"></a>

## CefFrame::ExecuteJavaScript

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 156 · prototype

```
void CefFrame::ExecuteJavaScript(const CefString & code,const CefString & script_url,int start_line)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777828"></a>

## CefFrame::IsMain

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 164 · prototype

```
bool CefFrame::IsMain()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777829"></a>

## CefFrame::IsFocused

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 170 · prototype

```
bool CefFrame::IsFocused()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777830"></a>

## CefFrame::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 180 · prototype

```
CefString CefFrame::GetName()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777831"></a>

## CefFrame::GetIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 187 · prototype

```
CefString CefFrame::GetIdentifier()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777832"></a>

## CefFrame::GetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 194 · prototype

```
CefRefPtr<CefFrame> CefFrame::GetParent()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777833"></a>

## CefFrame::GetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 200 · prototype

```
CefString CefFrame::GetURL()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777834"></a>

## CefFrame::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 206 · prototype

```
CefRefPtr<CefBrowser> CefFrame::GetBrowser()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777835"></a>

## CefFrame::GetV8Context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 213 · prototype

```
CefRefPtr<CefV8Context> CefFrame::GetV8Context()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777836"></a>

## CefFrame::VisitDOM

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 220 · prototype

```
void CefFrame::VisitDOM(CefRefPtr<CefDOMVisitor> visitor)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777837"></a>

## CefFrame::CreateURLRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 238 · prototype

```
CefRefPtr<CefURLRequest> CefFrame::CreateURLRequest(CefRefPtr<CefRequest> request,CefRefPtr<CefURLRequestClient> client)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777838"></a>

## CefFrame::SendProcessMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame.h, строка 251 · prototype

```
void CefFrame::SendProcessMessage(CefProcessId target_process,CefRefPtr<CefProcessMessage> message)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777839"></a>

## CefFrameHandler::OnFrameCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame_handler.h, строка 132 · function

```
void CefFrameHandler::OnFrameCreated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

AST · строки 132–133

```
133 Пустое тело функции.
```

<a id="sym-1777840"></a>

## CefFrameHandler::OnFrameAttached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame_handler.h, строка 142 · function

```
void CefFrameHandler::OnFrameAttached(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,bool reattached)
```

AST · строки 142–144

```
144 Пустое тело функции.
```

<a id="sym-1777841"></a>

## CefFrameHandler::OnFrameDetached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame_handler.h, строка 154 · function

```
void CefFrameHandler::OnFrameDetached(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

AST · строки 154–155

```
155 Пустое тело функции.
```

<a id="sym-1777842"></a>

## CefFrameHandler::OnMainFrameChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_frame_handler.h, строка 172 · function

```
void CefFrameHandler::OnMainFrameChanged(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> old_frame,CefRefPtr<CefFrame> new_frame)
```

AST · строки 172–174

```
174 Пустое тело функции.
```

<a id="sym-1777843"></a>

## CefIsRTL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_i18n_util.h, строка 47 · prototype

```
bool CefIsRTL()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777844"></a>

## CefImage::CreateImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 60 · prototype

```
CefRefPtr<CefImage> CefImage::CreateImage()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777845"></a>

## CefImage::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 66 · prototype

```
bool CefImage::IsEmpty()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777846"></a>

## CefImage::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 73 · prototype

```
bool CefImage::IsSame(CefRefPtr<CefImage> that)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777847"></a>

## CefImage::AddBitmap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 83 · prototype

```
bool CefImage::AddBitmap(float scale_factor,int pixel_width,int pixel_height,cef_color_type_t color_type,cef_alpha_type_t alpha_type,const void * pixel_data,size_t pixel_data_size)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777848"></a>

## CefImage::AddPNG

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 97 · prototype

```
bool CefImage::AddPNG(float scale_factor,const void * png_data,size_t png_data_size)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777849"></a>

## CefImage::AddJPEG

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 107 · prototype

```
bool CefImage::AddJPEG(float scale_factor,const void * jpeg_data,size_t jpeg_data_size)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777850"></a>

## CefImage::GetWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 115 · prototype

```
size_t CefImage::GetWidth()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777851"></a>

## CefImage::GetHeight

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 121 · prototype

```
size_t CefImage::GetHeight()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777852"></a>

## CefImage::HasRepresentation

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 127 · prototype

```
bool CefImage::HasRepresentation(float scale_factor)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777853"></a>

## CefImage::RemoveRepresentation

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 133 · prototype

```
bool CefImage::RemoveRepresentation(float scale_factor)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777854"></a>

## CefImage::GetRepresentationInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 142 · prototype

```
bool CefImage::GetRepresentationInfo(float scale_factor,float & actual_scale_factor,int & pixel_width,int & pixel_height)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777855"></a>

## CefImage::GetAsBitmap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 156 · prototype

```
CefRefPtr<CefBinaryValue> CefImage::GetAsBitmap(float scale_factor,cef_color_type_t color_type,cef_alpha_type_t alpha_type,int & pixel_width,int & pixel_height)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777856"></a>

## CefImage::GetAsPNG

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 171 · prototype

```
CefRefPtr<CefBinaryValue> CefImage::GetAsPNG(float scale_factor,bool with_transparency,int & pixel_width,int & pixel_height)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777857"></a>

## CefImage::GetAsJPEG

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_image.h, строка 186 · prototype

```
CefRefPtr<CefBinaryValue> CefImage::GetAsJPEG(float scale_factor,int quality,int & pixel_width,int & pixel_height)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777858"></a>

## CefJSDialogCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_jsdialog_handler.h, строка 56 · prototype

```
void CefJSDialogCallback::Continue(bool success,const CefString & user_input)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777859"></a>

## CefJSDialogHandler::OnJSDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_jsdialog_handler.h, строка 86 · function

```
bool CefJSDialogHandler::OnJSDialog(CefRefPtr<CefBrowser> browser,const CefString & origin_url,JSDialogType dialog_type,const CefString & message_text,const CefString & default_prompt_text,CefRefPtr<CefJSDialogCallback> callback,bool & suppress_message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–94

```
93 Возвращает false
```

<a id="sym-1777860"></a>

## CefJSDialogHandler::OnBeforeUnloadDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_jsdialog_handler.h, строка 105 · function

```
bool CefJSDialogHandler::OnBeforeUnloadDialog(CefRefPtr<CefBrowser> browser,const CefString & message_text,bool is_reload,CefRefPtr<CefJSDialogCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–110

```
109 Возвращает false
```

<a id="sym-1777861"></a>

## CefJSDialogHandler::OnResetDialogState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_jsdialog_handler.h, строка 118 · function

```
void CefJSDialogHandler::OnResetDialogState(CefRefPtr<CefBrowser> browser)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1777862"></a>

## CefJSDialogHandler::OnDialogClosed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_jsdialog_handler.h, строка 124 · function

```
void CefJSDialogHandler::OnDialogClosed(CefRefPtr<CefBrowser> browser)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1777863"></a>

## CefKeyboardHandler::OnPreKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_keyboard_handler.h, строка 59 · function

```
bool CefKeyboardHandler::OnPreKeyEvent(CefRefPtr<CefBrowser> browser,const CefKeyEvent & event,CefEventHandle os_event,bool * is_keyboard_shortcut)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–64

```
63 Возвращает false
```

<a id="sym-1777864"></a>

## CefKeyboardHandler::OnKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_keyboard_handler.h, строка 73 · function

```
bool CefKeyboardHandler::OnKeyEvent(CefRefPtr<CefBrowser> browser,const CefKeyEvent & event,CefEventHandle os_event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–77

```
76 Возвращает false
```

<a id="sym-1777865"></a>

## CefLifeSpanHandler::OnBeforePopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_life_span_handler.h, строка 82 · function

```
bool CefLifeSpanHandler::OnBeforePopup(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefString & target_url,const CefString & target_frame_name,WindowOpenDisposition target_disposition,bool user_gesture,const CefPopupFeatures & popupFeatures,CefWindowInfo & windowInfo,CefRefPtr<CefClient> & client,CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> & extra_info,bool * no_javascript_access)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–95

```
94 Возвращает false
```

<a id="sym-1777866"></a>

## CefLifeSpanHandler::OnBeforeDevToolsPopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_life_span_handler.h, строка 117 · function

```
void CefLifeSpanHandler::OnBeforeDevToolsPopup(CefRefPtr<CefBrowser> browser,CefWindowInfo & windowInfo,CefRefPtr<CefClient> & client,CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> & extra_info,bool * use_default_window)
```

AST · строки 117–122

```
122 Пустое тело функции.
```

<a id="sym-1777867"></a>

## CefLifeSpanHandler::OnAfterCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_life_span_handler.h, строка 131 · function

```
void CefLifeSpanHandler::OnAfterCreated(CefRefPtr<CefBrowser> browser)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1777868"></a>

## CefLifeSpanHandler::DoClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_life_span_handler.h, строка 223 · function

```
bool CefLifeSpanHandler::DoClose(CefRefPtr<CefBrowser> browser)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–223

```
223 Возвращает false
```

<a id="sym-1777869"></a>

## CefLifeSpanHandler::OnBeforeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_life_span_handler.h, строка 238 · function

```
void CefLifeSpanHandler::OnBeforeClose(CefRefPtr<CefBrowser> browser)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-1777870"></a>

## CefLoadHandler::OnLoadingStateChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_load_handler.h, строка 64 · function

```
void CefLoadHandler::OnLoadingStateChange(CefRefPtr<CefBrowser> browser,bool isLoading,bool canGoBack,bool canGoForward)
```

AST · строки 64–67

```
67 Пустое тело функции.
```

<a id="sym-1777871"></a>

## CefLoadHandler::OnLoadStart

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_load_handler.h, строка 82 · function

```
void CefLoadHandler::OnLoadStart(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,TransitionType transition_type)
```

AST · строки 82–84

```
84 Пустое тело функции.
```

<a id="sym-1777872"></a>

## CefLoadHandler::OnLoadEnd

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_load_handler.h, строка 97 · function

```
void CefLoadHandler::OnLoadEnd(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int httpStatusCode)
```

AST · строки 97–99

```
99 Пустое тело функции.
```

<a id="sym-1777873"></a>

## CefLoadHandler::OnLoadError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_load_handler.h, строка 110 · function

```
void CefLoadHandler::OnLoadError(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,ErrorCode errorCode,const CefString & errorText,const CefString & failedUrl)
```

AST · строки 110–114

```
114 Пустое тело функции.
```

<a id="sym-1777874"></a>

## CefMediaRouter::GetGlobalMediaRouter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 69 · prototype

```
CefRefPtr<CefMediaRouter> CefMediaRouter::GetGlobalMediaRouter(CefRefPtr<CefCompletionCallback> callback)
```

Комментарий исходника

```
--cef(optional_param=callback)--
```

<a id="sym-1777875"></a>

## CefMediaRouter::AddObserver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 77 · prototype

```
CefRefPtr<CefRegistration> CefMediaRouter::AddObserver(CefRefPtr<CefMediaObserver> observer)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777876"></a>

## CefMediaRouter::GetSource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 86 · prototype

```
CefRefPtr<CefMediaSource> CefMediaRouter::GetSource(const CefString & urn)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777877"></a>

## CefMediaRouter::NotifyCurrentSinks

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 93 · prototype

```
void CefMediaRouter::NotifyCurrentSinks()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777878"></a>

## CefMediaRouter::CreateRoute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 104 · prototype

```
void CefMediaRouter::CreateRoute(CefRefPtr<CefMediaSource> source,CefRefPtr<CefMediaSink> sink,CefRefPtr<CefMediaRouteCreateCallback> callback)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777879"></a>

## CefMediaRouter::NotifyCurrentRoutes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 113 · prototype

```
void CefMediaRouter::NotifyCurrentRoutes()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777880"></a>

## CefMediaObserver::OnSinks

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 131 · prototype

```
void CefMediaObserver::OnSinks(const std::vector<CefRefPtr<CefMediaSink>> & sinks)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777881"></a>

## CefMediaObserver::OnRoutes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 138 · prototype

```
void CefMediaObserver::OnRoutes(const std::vector<CefRefPtr<CefMediaRoute>> & routes)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777882"></a>

## CefMediaObserver::OnRouteStateChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 145 · prototype

```
void CefMediaObserver::OnRouteStateChanged(CefRefPtr<CefMediaRoute> route,ConnectionState state)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777883"></a>

## CefMediaObserver::OnRouteMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 153 · prototype

```
void CefMediaObserver::OnRouteMessageReceived(CefRefPtr<CefMediaRoute> route,const void * message,size_t message_size)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777884"></a>

## CefMediaRoute::GetId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 172 · prototype

```
CefString CefMediaRoute::GetId()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777885"></a>

## CefMediaRoute::GetSource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 178 · prototype

```
CefRefPtr<CefMediaSource> CefMediaRoute::GetSource()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777886"></a>

## CefMediaRoute::GetSink

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 184 · prototype

```
CefRefPtr<CefMediaSink> CefMediaRoute::GetSink()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777887"></a>

## CefMediaRoute::SendRouteMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 190 · prototype

```
void CefMediaRoute::SendRouteMessage(const void * message,size_t message_size)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777888"></a>

## CefMediaRoute::Terminate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 197 · prototype

```
void CefMediaRoute::Terminate()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777889"></a>

## CefMediaRouteCreateCallback::OnMediaRouteCreateFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 216 · prototype

```
void CefMediaRouteCreateCallback::OnMediaRouteCreateFinished(RouteCreateResult result,const CefString & error,CefRefPtr<CefMediaRoute> route)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777890"></a>

## CefMediaSink::GetId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 235 · prototype

```
CefString CefMediaSink::GetId()
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777891"></a>

## CefMediaSink::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 241 · prototype

```
CefString CefMediaSink::GetName()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777892"></a>

## CefMediaSink::GetIconType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 247 · prototype

```
IconType CefMediaSink::GetIconType()
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777893"></a>

## CefMediaSink::GetDeviceInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 253 · prototype

```
void CefMediaSink::GetDeviceInfo(CefRefPtr<CefMediaSinkDeviceInfoCallback> callback)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777894"></a>

## CefMediaSink::IsCastSink

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 260 · prototype

```
bool CefMediaSink::IsCastSink()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777895"></a>

## CefMediaSink::IsDialSink

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 266 · prototype

```
bool CefMediaSink::IsDialSink()
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777896"></a>

## CefMediaSink::IsCompatibleWith

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 272 · prototype

```
bool CefMediaSink::IsCompatibleWith(CefRefPtr<CefMediaSource> source)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777897"></a>

## CefMediaSinkDeviceInfoCallback::OnMediaSinkDeviceInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 287 · prototype

```
void CefMediaSinkDeviceInfoCallback::OnMediaSinkDeviceInfo(const CefMediaSinkDeviceInfo & device_info)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777898"></a>

## CefMediaSource::GetId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 303 · prototype

```
CefString CefMediaSource::GetId()
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777899"></a>

## CefMediaSource::IsCastSource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 309 · prototype

```
bool CefMediaSource::IsCastSource()
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777900"></a>

## CefMediaSource::IsDialSource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_media_router.h, строка 315 · prototype

```
bool CefMediaSource::IsDialSource()
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777901"></a>

## CefMenuModel::CreateMenuModel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 59 · prototype

```
CefRefPtr<CefMenuModel> CefMenuModel::CreateMenuModel(CefRefPtr<CefMenuModelDelegate> delegate)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777902"></a>

## CefMenuModel::IsSubMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 66 · prototype

```
bool CefMenuModel::IsSubMenu()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777903"></a>

## CefMenuModel::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 72 · prototype

```
bool CefMenuModel::Clear()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777904"></a>

## CefMenuModel::GetCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 78 · prototype

```
size_t CefMenuModel::GetCount()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777905"></a>

## CefMenuModel::AddSeparator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 84 · prototype

```
bool CefMenuModel::AddSeparator()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777906"></a>

## CefMenuModel::AddItem

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 90 · prototype

```
bool CefMenuModel::AddItem(int command_id,const CefString & label)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777907"></a>

## CefMenuModel::AddCheckItem

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 96 · prototype

```
bool CefMenuModel::AddCheckItem(int command_id,const CefString & label)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777908"></a>

## CefMenuModel::AddRadioItem

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 102 · prototype

```
bool CefMenuModel::AddRadioItem(int command_id,const CefString & label,int group_id)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777909"></a>

## CefMenuModel::AddSubMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 110 · prototype

```
CefRefPtr<CefMenuModel> CefMenuModel::AddSubMenu(int command_id,const CefString & label)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777910"></a>

## CefMenuModel::InsertSeparatorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 118 · prototype

```
bool CefMenuModel::InsertSeparatorAt(size_t index)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777911"></a>

## CefMenuModel::InsertItemAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 125 · prototype

```
bool CefMenuModel::InsertItemAt(size_t index,int command_id,const CefString & label)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777912"></a>

## CefMenuModel::InsertCheckItemAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 134 · prototype

```
bool CefMenuModel::InsertCheckItemAt(size_t index,int command_id,const CefString & label)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777913"></a>

## CefMenuModel::InsertRadioItemAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 144 · prototype

```
bool CefMenuModel::InsertRadioItemAt(size_t index,int command_id,const CefString & label,int group_id)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777914"></a>

## CefMenuModel::InsertSubMenuAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 154 · prototype

```
CefRefPtr<CefMenuModel> CefMenuModel::InsertSubMenuAt(size_t index,int command_id,const CefString & label)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777915"></a>

## CefMenuModel::Remove

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 162 · prototype

```
bool CefMenuModel::Remove(int command_id)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777916"></a>

## CefMenuModel::RemoveAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 168 · prototype

```
bool CefMenuModel::RemoveAt(size_t index)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777917"></a>

## CefMenuModel::GetIndexOf

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 175 · prototype

```
int CefMenuModel::GetIndexOf(int command_id)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777918"></a>

## CefMenuModel::GetCommandIdAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 182 · prototype

```
int CefMenuModel::GetCommandIdAt(size_t index)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777919"></a>

## CefMenuModel::SetCommandIdAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 188 · prototype

```
bool CefMenuModel::SetCommandIdAt(size_t index,int command_id)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777920"></a>

## CefMenuModel::GetLabel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 194 · prototype

```
CefString CefMenuModel::GetLabel(int command_id)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777921"></a>

## CefMenuModel::GetLabelAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 201 · prototype

```
CefString CefMenuModel::GetLabelAt(size_t index)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777922"></a>

## CefMenuModel::SetLabel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 207 · prototype

```
bool CefMenuModel::SetLabel(int command_id,const CefString & label)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777923"></a>

## CefMenuModel::SetLabelAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 213 · prototype

```
bool CefMenuModel::SetLabelAt(size_t index,const CefString & label)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777924"></a>

## CefMenuModel::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 219 · prototype

```
MenuItemType CefMenuModel::GetType(int command_id)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777925"></a>

## CefMenuModel::GetTypeAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 225 · prototype

```
MenuItemType CefMenuModel::GetTypeAt(size_t index)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777926"></a>

## CefMenuModel::GetGroupId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 231 · prototype

```
int CefMenuModel::GetGroupId(int command_id)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777927"></a>

## CefMenuModel::GetGroupIdAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 237 · prototype

```
int CefMenuModel::GetGroupIdAt(size_t index)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777928"></a>

## CefMenuModel::SetGroupId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 243 · prototype

```
bool CefMenuModel::SetGroupId(int command_id,int group_id)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777929"></a>

## CefMenuModel::SetGroupIdAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 249 · prototype

```
bool CefMenuModel::SetGroupIdAt(size_t index,int group_id)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777930"></a>

## CefMenuModel::GetSubMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 255 · prototype

```
CefRefPtr<CefMenuModel> CefMenuModel::GetSubMenu(int command_id)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777931"></a>

## CefMenuModel::GetSubMenuAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 261 · prototype

```
CefRefPtr<CefMenuModel> CefMenuModel::GetSubMenuAt(size_t index)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777932"></a>

## CefMenuModel::IsVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 267 · prototype

```
bool CefMenuModel::IsVisible(int command_id)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777933"></a>

## CefMenuModel::IsVisibleAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 273 · prototype

```
bool CefMenuModel::IsVisibleAt(size_t index)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777934"></a>

## CefMenuModel::SetVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 280 · prototype

```
bool CefMenuModel::SetVisible(int command_id,bool visible)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777935"></a>

## CefMenuModel::SetVisibleAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 286 · prototype

```
bool CefMenuModel::SetVisibleAt(size_t index,bool visible)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777936"></a>

## CefMenuModel::IsEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 292 · prototype

```
bool CefMenuModel::IsEnabled(int command_id)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777937"></a>

## CefMenuModel::IsEnabledAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 298 · prototype

```
bool CefMenuModel::IsEnabledAt(size_t index)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777938"></a>

## CefMenuModel::SetEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 305 · prototype

```
bool CefMenuModel::SetEnabled(int command_id,bool enabled)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777939"></a>

## CefMenuModel::SetEnabledAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 312 · prototype

```
bool CefMenuModel::SetEnabledAt(size_t index,bool enabled)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777940"></a>

## CefMenuModel::IsChecked

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 319 · prototype

```
bool CefMenuModel::IsChecked(int command_id)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777941"></a>

## CefMenuModel::IsCheckedAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 326 · prototype

```
bool CefMenuModel::IsCheckedAt(size_t index)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777942"></a>

## CefMenuModel::SetChecked

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 333 · prototype

```
bool CefMenuModel::SetChecked(int command_id,bool checked)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777943"></a>

## CefMenuModel::SetCheckedAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 340 · prototype

```
bool CefMenuModel::SetCheckedAt(size_t index,bool checked)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777944"></a>

## CefMenuModel::HasAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 347 · prototype

```
bool CefMenuModel::HasAccelerator(int command_id)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777945"></a>

## CefMenuModel::HasAcceleratorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 353 · prototype

```
bool CefMenuModel::HasAcceleratorAt(size_t index)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777946"></a>

## CefMenuModel::SetAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 360 · prototype

```
bool CefMenuModel::SetAccelerator(int command_id,int key_code,bool shift_pressed,bool ctrl_pressed,bool alt_pressed)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777947"></a>

## CefMenuModel::SetAcceleratorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 371 · prototype

```
bool CefMenuModel::SetAcceleratorAt(size_t index,int key_code,bool shift_pressed,bool ctrl_pressed,bool alt_pressed)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777948"></a>

## CefMenuModel::RemoveAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 382 · prototype

```
bool CefMenuModel::RemoveAccelerator(int command_id)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777949"></a>

## CefMenuModel::RemoveAcceleratorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 389 · prototype

```
bool CefMenuModel::RemoveAcceleratorAt(size_t index)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777950"></a>

## CefMenuModel::GetAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 396 · prototype

```
bool CefMenuModel::GetAccelerator(int command_id,int & key_code,bool & shift_pressed,bool & ctrl_pressed,bool & alt_pressed)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777951"></a>

## CefMenuModel::GetAcceleratorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 407 · prototype

```
bool CefMenuModel::GetAcceleratorAt(size_t index,int & key_code,bool & shift_pressed,bool & ctrl_pressed,bool & alt_pressed)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777952"></a>

## CefMenuModel::SetColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 420 · prototype

```
bool CefMenuModel::SetColor(int command_id,cef_menu_color_type_t color_type,cef_color_t color)
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777953"></a>

## CefMenuModel::SetColorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 432 · prototype

```
bool CefMenuModel::SetColorAt(int index,cef_menu_color_type_t color_type,cef_color_t color)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777954"></a>

## CefMenuModel::GetColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 442 · prototype

```
bool CefMenuModel::GetColor(int command_id,cef_menu_color_type_t color_type,cef_color_t & color)
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777955"></a>

## CefMenuModel::GetColorAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 453 · prototype

```
bool CefMenuModel::GetColorAt(int index,cef_menu_color_type_t color_type,cef_color_t & color)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777956"></a>

## CefMenuModel::SetFontList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 471 · prototype

```
bool CefMenuModel::SetFontList(int command_id,const CefString & font_list)
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777957"></a>

## CefMenuModel::SetFontListAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model.h, строка 488 · prototype

```
bool CefMenuModel::SetFontListAt(int index,const CefString & font_list)
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777958"></a>

## CefMenuModelDelegate::ExecuteCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 58 · prototype

```
void CefMenuModelDelegate::ExecuteCommand(CefRefPtr<CefMenuModel> menu_model,int command_id,cef_event_flags_t event_flags)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777959"></a>

## CefMenuModelDelegate::MouseOutsideMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 67 · function

```
void CefMenuModelDelegate::MouseOutsideMenu(CefRefPtr<CefMenuModel> menu_model,const CefPoint & screen_point)
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1777960"></a>

## CefMenuModelDelegate::UnhandledOpenSubmenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 75 · function

```
void CefMenuModelDelegate::UnhandledOpenSubmenu(CefRefPtr<CefMenuModel> menu_model,bool is_rtl)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1777961"></a>

## CefMenuModelDelegate::UnhandledCloseSubmenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 83 · function

```
void CefMenuModelDelegate::UnhandledCloseSubmenu(CefRefPtr<CefMenuModel> menu_model,bool is_rtl)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-1777962"></a>

## CefMenuModelDelegate::MenuWillShow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 90 · function

```
void CefMenuModelDelegate::MenuWillShow(CefRefPtr<CefMenuModel> menu_model)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1777963"></a>

## CefMenuModelDelegate::MenuClosed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 96 · function

```
void CefMenuModelDelegate::MenuClosed(CefRefPtr<CefMenuModel> menu_model)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1777964"></a>

## CefMenuModelDelegate::FormatLabel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_menu_model_delegate.h, строка 102 · function

```
bool CefMenuModelDelegate::FormatLabel(CefRefPtr<CefMenuModel> menu_model,CefString & label)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-1777965"></a>

## CefNavigationEntry::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 57 · prototype

```
bool CefNavigationEntry::IsValid()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777966"></a>

## CefNavigationEntry::GetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 64 · prototype

```
CefString CefNavigationEntry::GetURL()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777967"></a>

## CefNavigationEntry::GetDisplayURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 70 · prototype

```
CefString CefNavigationEntry::GetDisplayURL()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777968"></a>

## CefNavigationEntry::GetOriginalURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 77 · prototype

```
CefString CefNavigationEntry::GetOriginalURL()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777969"></a>

## CefNavigationEntry::GetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 83 · prototype

```
CefString CefNavigationEntry::GetTitle()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777970"></a>

## CefNavigationEntry::GetTransitionType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 90 · prototype

```
TransitionType CefNavigationEntry::GetTransitionType()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777971"></a>

## CefNavigationEntry::HasPostData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 96 · prototype

```
bool CefNavigationEntry::HasPostData()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777972"></a>

## CefNavigationEntry::GetCompletionTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 104 · prototype

```
CefBaseTime CefNavigationEntry::GetCompletionTime()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777973"></a>

## CefNavigationEntry::GetHttpStatusCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 112 · prototype

```
int CefNavigationEntry::GetHttpStatusCode()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777974"></a>

## CefNavigationEntry::GetSSLStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_navigation_entry.h, строка 118 · prototype

```
CefRefPtr<CefSSLStatus> CefNavigationEntry::GetSSLStatus()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777975"></a>

## CefAddCrossOriginWhitelistEntry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_origin_whitelist.h, строка 81 · prototype

```
bool CefAddCrossOriginWhitelistEntry(const CefString & source_origin,const CefString & target_protocol,const CefString & target_domain,bool allow_target_subdomains)
```

Комментарий исходника

```
--cef(optional_param=target_domain)--
```

<a id="sym-1777976"></a>

## CefRemoveCrossOriginWhitelistEntry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_origin_whitelist.h, строка 91 · prototype

```
bool CefRemoveCrossOriginWhitelistEntry(const CefString & source_origin,const CefString & target_protocol,const CefString & target_domain,bool allow_target_subdomains)
```

Комментарий исходника

```
--cef(optional_param=target_domain)--
```

<a id="sym-1777977"></a>

## CefClearCrossOriginWhitelist

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_origin_whitelist.h, строка 101 · prototype

```
bool CefClearCrossOriginWhitelist()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777978"></a>

## CefResolveURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 51 · prototype

```
bool CefResolveURL(const CefString & base_url,const CefString & relative_url,CefString & resolved_url)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777979"></a>

## CefParseURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 60 · prototype

```
bool CefParseURL(const CefString & url,CefURLParts & parts)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777980"></a>

## CefCreateURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 68 · prototype

```
bool CefCreateURL(const CefURLParts & parts,CefString & url)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777981"></a>

## CefFormatUrlForSecurityDisplay

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 81 · prototype

```
CefString CefFormatUrlForSecurityDisplay(const CefString & origin_url)
```

Комментарий исходника

```
--cef(optional_param=languages)--
```

<a id="sym-1777982"></a>

## CefGetMimeType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 88 · prototype

```
CefString CefGetMimeType(const CefString & extension)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777983"></a>

## CefGetExtensionsForMimeType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 97 · prototype

```
void CefGetExtensionsForMimeType(const CefString & mime_type,std::vector<CefString> & extensions)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777984"></a>

## CefBase64Encode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 104 · prototype

```
CefString CefBase64Encode(const void * data,size_t data_size)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777985"></a>

## CefBase64Decode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 111 · prototype

```
CefRefPtr<CefBinaryValue> CefBase64Decode(const CefString & data)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777986"></a>

## CefURIEncode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 120 · prototype

```
CefString CefURIEncode(const CefString & text,bool use_plus)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777987"></a>

## CefURIDecode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 133 · prototype

```
CefString CefURIDecode(const CefString & text,bool convert_to_utf8,cef_uri_unescape_rule_t unescape_rule)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777988"></a>

## CefParseJSON

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 142 · prototype

```
CefRefPtr<CefValue> CefParseJSON(const CefString & json_string,cef_json_parser_options_t options)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777989"></a>

## CefParseJSON

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 151 · prototype

```
CefRefPtr<CefValue> CefParseJSON(const void * json,size_t json_size,cef_json_parser_options_t options)
```

Комментарий исходника

```
--cef(capi_name=cef_parse_json_buffer)--
```

<a id="sym-1777990"></a>

## CefParseJSONAndReturnError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 161 · prototype

```
CefRefPtr<CefValue> CefParseJSONAndReturnError(const CefString & json_string,cef_json_parser_options_t options,CefString & error_msg_out)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777991"></a>

## CefWriteJSON

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_parser.h, строка 172 · prototype

```
CefString CefWriteJSON(CefRefPtr<CefValue> node,cef_json_writer_options_t options)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777992"></a>

## CefGetPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_path_util.h, строка 50 · prototype

```
bool CefGetPath(PathKey key,CefString & path)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1777993"></a>

## CefMediaAccessCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_permission_handler.h, строка 60 · prototype

```
void CefMediaAccessCallback::Continue(uint32_t allowed_permissions)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777994"></a>

## CefMediaAccessCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_permission_handler.h, строка 66 · prototype

```
void CefMediaAccessCallback::Cancel()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777995"></a>

## CefPermissionPromptCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_permission_handler.h, строка 79 · prototype

```
void CefPermissionPromptCallback::Continue(cef_permission_request_result_t result)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1777996"></a>

## CefPermissionHandler::OnRequestMediaAccessPermission

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_permission_handler.h, строка 103 · function

```
bool CefPermissionHandler::OnRequestMediaAccessPermission(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefString & requesting_origin,uint32_t requested_permissions,CefRefPtr<CefMediaAccessCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–110

```
109 Возвращает false
```

<a id="sym-1777997"></a>

## CefPermissionHandler::OnShowPermissionPrompt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_permission_handler.h, строка 124 · function

```
bool CefPermissionHandler::OnShowPermissionPrompt(CefRefPtr<CefBrowser> browser,uint64_t prompt_id,const CefString & requesting_origin,uint32_t requested_permissions,CefRefPtr<CefPermissionPromptCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–131

```
130 Возвращает false
```

<a id="sym-1777998"></a>

## CefPermissionHandler::OnDismissPermissionPrompt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_permission_handler.h, строка 143 · function

```
void CefPermissionHandler::OnDismissPermissionPrompt(CefRefPtr<CefBrowser> browser,uint64_t prompt_id,cef_permission_request_result_t result)
```

AST · строки 143–146

```
146 Пустое тело функции.
```

<a id="sym-1777999"></a>

## CefPreferenceRegistrar::AddPreference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 64 · prototype

```
bool CefPreferenceRegistrar::AddPreference(const CefString & name,CefRefPtr<CefValue> default_value)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778000"></a>

## CefPreferenceManager::GetGlobalPreferenceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 80 · prototype

```
CefRefPtr<CefPreferenceManager> CefPreferenceManager::GetGlobalPreferenceManager()
```

Комментарий исходника

```
--cef()--
```

