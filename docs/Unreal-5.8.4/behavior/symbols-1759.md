# Записи 1758001–1759000

[По модулям](README.md) · [Предыдущий том](symbols-1758.md) · [Следующий том](symbols-1760.md)

<a id="sym-1758001"></a>

## boost::detail::shared_state::mark_finished_with_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 782 · function

```
void boost::detail::shared_state::mark_finished_with_result(source_reference_type result_)
```

AST · строки 782–786

```
784 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
785 Вызывает mark_finished_with_result_internal(result_, lock)
```

<a id="sym-1758002"></a>

## boost::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 788 · function

```
T & boost::detail::shared_state::get(boost::unique_lock<boost::mutex> & lock)
```

Границы Ctags · строки 788–792

```
790 Вызывает wait_internal(lock)
791 Возвращает *result
```

<a id="sym-1758003"></a>

## boost::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 793 · function

```
T & boost::detail::shared_state::get()
```

Границы Ctags · строки 793–797

```
795 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
796 Возвращает get(lk)
```

<a id="sym-1758004"></a>

## boost::detail::shared_state::get_sh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 799 · function

```
T & boost::detail::shared_state::get_sh(boost::unique_lock<boost::mutex> & lock)
```

Границы Ctags · строки 799–803

```
801 Вызывает wait_internal(lock)
802 Возвращает *result
```

<a id="sym-1758005"></a>

## boost::detail::shared_state::get_sh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 804 · function

```
T & boost::detail::shared_state::get_sh()
```

Границы Ctags · строки 804–808

```
806 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
807 Возвращает get_sh(lock)
```

<a id="sym-1758006"></a>

## boost::detail::shared_state::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 810 · function

```
void boost::detail::shared_state::set_value_deferred(T & result_)
```

AST · строки 810–819

```
812 Объявляет — unique_lock<boost::mutex> lk(this->mutex);
813 Если (this->has_value(lk))
815   Вызывает throw_exception(promise_already_satisfied())
817 Записывает в result значение &result_
818 Записывает в this->is_constructed значение true
```

<a id="sym-1758007"></a>

## boost::detail::shared_state::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 821 · function

```
void boost::detail::shared_state::set_value_at_thread_exit(T & result_)
```

AST · строки 821–830

```
823 Вызывает set_value_deferred(result_)
829 Вызывает detail::make_ready_at_thread_exit(shared_from_this())
```

<a id="sym-1758008"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 833 · prototype

```
boost::detail::shared_state::shared_state(shared_state const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758009"></a>

## boost::detail::shared_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 834 · prototype

```
shared_state & boost::detail::shared_state::operator =(shared_state const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758010"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 844 · function

```
boost::detail::shared_state::shared_state()
```

AST · строки 844–845

```
845 Пустое тело функции.
```

<a id="sym-1758011"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 847 · function

```
boost::detail::shared_state::shared_state(exceptional_ptr const & ex)
```

AST · строки 847–849

```
847 Инициализирует — : detail::shared_state_base(ex)
849 Пустое тело функции.
```

<a id="sym-1758012"></a>

## boost::detail::shared_state::mark_finished_with_result_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 854 · function

```
BOOST_THREAD_DO_CONTINUATION void boost::detail::shared_state::mark_finished_with_result_internal(boost::unique_lock<boost::mutex> & lock)
```

Передаёт управление mark_finished_internal с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 854–857

```
856 Вызывает mark_finished_internal(lock)
```

<a id="sym-1758013"></a>

## boost::detail::shared_state::mark_finished_with_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 859 · function

```
void boost::detail::shared_state::mark_finished_with_result()
```

AST · строки 859–863

```
861 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
862 Вызывает mark_finished_with_result_internal(lock)
```

<a id="sym-1758014"></a>

## boost::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 865 · function

```
void boost::detail::shared_state::get(boost::unique_lock<boost::mutex> & lock)
```

Передаёт управление this->wait_internal с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 865–868

```
867 Вызывает this->wait_internal(lock)
```

<a id="sym-1758015"></a>

## boost::detail::shared_state::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 869 · function

```
void boost::detail::shared_state::get()
```

AST · строки 869–873

```
871 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
872 Вызывает this->get(lock)
```

<a id="sym-1758016"></a>

## boost::detail::shared_state::get_sh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 875 · function

```
void boost::detail::shared_state::get_sh(boost::unique_lock<boost::mutex> & lock)
```

Передаёт управление this->wait_internal с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает this->wait_internal(lock)
```

<a id="sym-1758017"></a>

## boost::detail::shared_state::get_sh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 879 · function

```
void boost::detail::shared_state::get_sh()
```

AST · строки 879–883

```
881 Объявляет — boost::unique_lock<boost::mutex> lock(this->mutex);
882 Вызывает this->get_sh(lock)
```

<a id="sym-1758018"></a>

## boost::detail::shared_state::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 885 · function

```
void boost::detail::shared_state::set_value_deferred()
```

AST · строки 885–893

```
887 Объявляет — unique_lock<boost::mutex> lk(this->mutex);
888 Если (this->has_value(lk))
890   Вызывает throw_exception(promise_already_satisfied())
892 Записывает в this->is_constructed значение true
```

<a id="sym-1758019"></a>

## boost::detail::shared_state::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 894 · function

```
void boost::detail::shared_state::set_value_at_thread_exit()
```

AST · строки 894–904

```
896 Вызывает set_value_deferred()
903 Вызывает detail::make_ready_at_thread_exit(shared_from_this())
```

<a id="sym-1758020"></a>

## boost::detail::shared_state::shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 906 · prototype

```
boost::detail::shared_state::shared_state(shared_state const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758021"></a>

## boost::detail::shared_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 907 · prototype

```
shared_state & boost::detail::shared_state::operator =(shared_state const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758022"></a>

## boost::detail::future_async_shared_state_base::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 920 · function

```
void boost::detail::future_async_shared_state_base::join()
```

AST · строки 920–928

```
922 Если (this_thread::get_id() == thr_.get_id())
924   Вызывает thr_.detach()
925   Завершает вызов без значения
927 Если (thr_.joinable())
927   Вызывает thr_.join()
```

<a id="sym-1758023"></a>

## boost::detail::future_async_shared_state_base::future_async_shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 931 · function

```
boost::detail::future_async_shared_state_base::future_async_shared_state_base()
```

Передаёт управление this->set_async без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 931–934

```
933 Вызывает this->set_async()
```

<a id="sym-1758024"></a>

## boost::detail::future_async_shared_state_base::~future_async_shared_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 936 · function

```
boost::detail::future_async_shared_state_base::~future_async_shared_state_base()
```

AST · строки 936–944

```
938 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
939   Вызывает join()
940   Ветка препроцессора — #elif defined BOOST_THREAD_ASYNC_FUTURE_WAITS
941     Объявляет — unique_lock<boost::mutex> lk(this->mutex);
942     Вызывает this->waiters.wait(lk, boost::bind(&shared_state_base::is_done, boost::ref(*this)))
```

<a id="sym-1758025"></a>

## boost::detail::future_async_shared_state_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 946 · function

```
void boost::detail::future_async_shared_state_base::wait(boost::unique_lock<boost::mutex> & lk,bool rethrow)
```

AST · строки 946–955

```
948 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
950   Объявляет — relocker rlk(lk);
951   Вызывает join()
954 Вызывает this->base_type::wait(lk, rethrow)
```

<a id="sym-1758026"></a>

## boost::detail::future_async_shared_state::future_async_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 964 · function

```
boost::detail::future_async_shared_state::future_async_shared_state()
```

AST · строки 964–966

```
965 Пустое тело функции.
```

<a id="sym-1758027"></a>

## boost::detail::future_async_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 968 · function

```
void boost::detail::future_async_shared_state::init(BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 968–975

```
970 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
971   Записывает в this->thr_ значение boost::thread(&future_async_shared_state::run, static_shared_from_this(this), boost::forward<Fp>(f))
972   Ветка препроцессора — #else
973     Вызывает boost::thread(&future_async_shared_state::run, static_shared_from_this(this), boost::forward<Fp>(f)).detach()
```

<a id="sym-1758028"></a>

## boost::detail::future_async_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 977 · function

```
void boost::detail::future_async_shared_state::run(shared_ptr<future_async_shared_state> that,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 977–987

```
979 Защищённый блок — try
981   Вызывает that->mark_finished_with_result(f())
983   Обработчик исключения — catch(...)
985     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758029"></a>

## boost::detail::future_async_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 993 · function

```
void boost::detail::future_async_shared_state::init(BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 993–1000

```
995 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
996   Записывает в this->thr_ значение boost::thread(&future_async_shared_state::run, static_shared_from_this(this), boost::move(f))
997   Ветка препроцессора — #else
998     Вызывает boost::thread(&future_async_shared_state::run, static_shared_from_this(this), boost::move(f)).detach()
```

<a id="sym-1758030"></a>

## boost::detail::future_async_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1002 · function

```
void boost::detail::future_async_shared_state::run(shared_ptr<future_async_shared_state> that,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 1002–1013

```
1004 Защищённый блок — try
1006   Вызывает f()
1007   Вызывает that->mark_finished_with_result()
1009   Обработчик исключения — catch(...)
1011     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758031"></a>

## boost::detail::future_async_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1019 · function

```
void boost::detail::future_async_shared_state::init(BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 1019–1026

```
1021 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
1022   Записывает в this->thr_ значение boost::thread(&future_async_shared_state::run, static_shared_from_this(this), boost::move(f))
1023   Ветка препроцессора — #else
1024     Вызывает boost::thread(&future_async_shared_state::run, static_shared_from_this(this), boost::move(f)).detach()
```

<a id="sym-1758032"></a>

## boost::detail::future_async_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1028 · function

```
void boost::detail::future_async_shared_state::run(shared_ptr<future_async_shared_state> that,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 1028–1038

```
1030 Защищённый блок — try
1032   Вызывает that->mark_finished_with_result(f())
1034   Обработчик исключения — catch(...)
1036     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758033"></a>

## boost::detail::future_deferred_shared_state::future_deferred_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1049 · function

```
boost::detail::future_deferred_shared_state::future_deferred_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 1049–1053

```
1050 Инициализирует — : func_(boost::move(f))
1052 Вызывает this->set_deferred()
```

<a id="sym-1758034"></a>

## boost::detail::future_deferred_shared_state::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1055 · function

```
void boost::detail::future_deferred_shared_state::execute(boost::unique_lock<boost::mutex> & lck)
```

AST · строки 1055–1068

```
1056 Защищённый блок — try
1058   Объявляет — Fp local_fuct=boost::move(func_);
1059   Объявляет — relocker relock(lck);
1060   Объявляет — Rp res = local_fuct();
1061   Вызывает relock.lock()
1062   Вызывает this->mark_finished_with_result_internal(boost::move(res), lck)
1064   Обработчик исключения — catch (...)
1066     Вызывает this->mark_exceptional_finish_internal(current_exception(), lck)
```

<a id="sym-1758035"></a>

## boost::detail::future_deferred_shared_state::future_deferred_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1075 · function

```
boost::detail::future_deferred_shared_state::future_deferred_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 1075–1079

```
1076 Инициализирует — : func_(boost::move(f))
1078 Вызывает this->set_deferred()
```

<a id="sym-1758036"></a>

## boost::detail::future_deferred_shared_state::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1081 · function

```
void boost::detail::future_deferred_shared_state::execute(boost::unique_lock<boost::mutex> & lck)
```

AST · строки 1081–1090

```
1082 Защищённый блок — try
1084   Вызывает this->mark_finished_with_result_internal(func_(), lck)
1086   Обработчик исключения — catch (...)
1088     Вызывает this->mark_exceptional_finish_internal(current_exception(), lck)
```

<a id="sym-1758037"></a>

## boost::detail::future_deferred_shared_state::future_deferred_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1098 · function

```
boost::detail::future_deferred_shared_state::future_deferred_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 1098–1102

```
1099 Инициализирует — : func_(boost::move(f))
1101 Вызывает this->set_deferred()
```

<a id="sym-1758038"></a>

## boost::detail::future_deferred_shared_state::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1104 · function

```
void boost::detail::future_deferred_shared_state::execute(boost::unique_lock<boost::mutex> & lck)
```

AST · строки 1104–1117

```
1105 Защищённый блок — try
1107   Объявляет — Fp local_fuct=boost::move(func_);
1108   Объявляет — relocker relock(lck);
1109   Вызывает local_fuct()
1110   Вызывает relock.lock()
1111   Вызывает this->mark_finished_with_result_internal(lck)
1113   Обработчик исключения — catch (...)
1115     Вызывает this->mark_exceptional_finish_internal(current_exception(), lck)
```

<a id="sym-1758039"></a>

## boost::detail::future_waiter::registered_waiter::registered_waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1131 · function

```
boost::detail::future_waiter::registered_waiter::registered_waiter(boost::shared_ptr<detail::shared_state_base> const & a_future,detail::shared_state_base::notify_when_ready_handle handle_,count_type index_)
```

AST · строки 1131–1135

```
1133 Инициализирует — : future_(a_future),handle(handle_),index(index_)
1135 Пустое тело функции.
```

<a id="sym-1758040"></a>

## boost::detail::future_waiter::all_futures_lock::all_futures_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1148 · function

```
boost::detail::future_waiter::all_futures_lock::all_futures_lock(std::vector<registered_waiter> & futures)
```

AST · строки 1148–1155

```
1148 Инициализирует — : count(futures.size()),locks(new boost::unique_lock<boost::mutex>[count])
1151 Цикл — for(count_type_portable i=0;i<count;++i)
1153   Записывает в locks[i] значение BOOST_THREAD_MAKE_RV_REF(boost::unique_lock<boost::mutex>(futures[i].future_->mutex))
```

<a id="sym-1758041"></a>

## boost::detail::future_waiter::all_futures_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1157 · function

```
void boost::detail::future_waiter::all_futures_lock::lock()
```

AST · строки 1157–1160

```
1159 Вызывает boost::lock(locks.get(),locks.get()+count)
```

<a id="sym-1758042"></a>

## boost::detail::future_waiter::all_futures_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1162 · function

```
void boost::detail::future_waiter::all_futures_lock::unlock()
```

AST · строки 1162–1168

```
1164 Цикл — for(count_type_portable i=0;i<count;++i)
1166   Вызывает locks[i].unlock()
```

<a id="sym-1758043"></a>

## boost::detail::future_waiter::future_waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1176 · function

```
boost::detail::future_waiter::future_waiter()
```

AST · строки 1176–1178

```
1176 Инициализирует — : future_count(0)
1178 Пустое тело функции.
```

<a id="sym-1758044"></a>

## boost::detail::future_waiter::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1181 · function

```
void boost::detail::future_waiter::add(F & f)
```

AST · строки 1181–1194

```
1183 Если (f.future_)
1185   Объявляет — registered_waiter waiter(f.future_,f.future_->notify_when_ready(cv),future_count);
1186   Защищённый блок — try
1187     Вызывает futures_.push_back(waiter)
1188     Обработчик исключения — catch(...)
1189       Вызывает f.future_->unnotify_when_ready(waiter.handle)
1190       Выбрасывает исключение — throw;
1193 Операция — ++future_count
```

<a id="sym-1758045"></a>

## boost::detail::future_waiter::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1198 · function

```
void boost::detail::future_waiter::add(F1 & f1,Fs &...fs)
```

AST · строки 1198–1201

```
1200 Вызывает add(f1)
1200 Вызывает add(fs...)
```

<a id="sym-1758046"></a>

## boost::detail::future_waiter::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1204 · function

```
count_type boost::detail::future_waiter::wait()
```

AST · строки 1204–1218

```
1206 Объявляет — all_futures_lock lk(futures_);
1207 Цикл — for(;;)
1209   Цикл — for(count_type i=0;i<futures_.size();++i)
1211     Если (futures_[i].future_->done)
1213       Возвращает futures_[i].index
1216   Вызывает cv.wait(lk)
```

<a id="sym-1758047"></a>

## boost::detail::future_waiter::~future_waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1220 · function

```
boost::detail::future_waiter::~future_waiter()
```

AST · строки 1220–1226

```
1222 Цикл — for(count_type i=0;i<futures_.size();++i)
1224   Вызывает futures_[i].future_->unnotify_when_ready(futures_[i].handle)
```

<a id="sym-1758048"></a>

## boost::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1263 · function

```
boost::enable_if<is_future_type<F1>,typename detail::future_waiter::count_type>::type boost::wait_for_any(F1 & f1,F2 & f2)
```

AST · строки 1263–1269

```
1265 Объявляет — detail::future_waiter waiter;
1266 Вызывает waiter.add(f1)
1267 Вызывает waiter.add(f2)
1268 Возвращает waiter.wait()
```

<a id="sym-1758049"></a>

## boost::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1272 · function

```
detail::future_waiter::count_type boost::wait_for_any(F1 & f1,F2 & f2,F3 & f3)
```

AST · строки 1272–1279

```
1274 Объявляет — detail::future_waiter waiter;
1275 Вызывает waiter.add(f1)
1276 Вызывает waiter.add(f2)
1277 Вызывает waiter.add(f3)
1278 Возвращает waiter.wait()
```

<a id="sym-1758050"></a>

## boost::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1282 · function

```
detail::future_waiter::count_type boost::wait_for_any(F1 & f1,F2 & f2,F3 & f3,F4 & f4)
```

AST · строки 1282–1290

```
1284 Объявляет — detail::future_waiter waiter;
1285 Вызывает waiter.add(f1)
1286 Вызывает waiter.add(f2)
1287 Вызывает waiter.add(f3)
1288 Вызывает waiter.add(f4)
1289 Возвращает waiter.wait()
```

<a id="sym-1758051"></a>

## boost::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1293 · function

```
detail::future_waiter::count_type boost::wait_for_any(F1 & f1,F2 & f2,F3 & f3,F4 & f4,F5 & f5)
```

AST · строки 1293–1302

```
1295 Объявляет — detail::future_waiter waiter;
1296 Вызывает waiter.add(f1)
1297 Вызывает waiter.add(f2)
1298 Вызывает waiter.add(f3)
1299 Вызывает waiter.add(f4)
1300 Вызывает waiter.add(f5)
1301 Возвращает waiter.wait()
```

<a id="sym-1758052"></a>

## boost::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1306 · function

```
boost::enable_if<is_future_type<F1>,typename detail::future_waiter::count_type>::type boost::wait_for_any(F1 & f1,Fs &...fs)
```

AST · строки 1306–1311

```
1308 Объявляет — detail::future_waiter waiter;
1309 Вызывает waiter.add(f1, fs...)
1310 Возвращает waiter.wait()
```

<a id="sym-1758053"></a>

## boost::detail::basic_future::make_exceptional_future_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1338 · function

```
future_ptr boost::detail::basic_future::make_exceptional_future_ptr(exceptional_ptr const & ex)
```

AST · строки 1338–1340

```
1339 Возвращает future_ptr(new detail::shared_state<R>(ex))
```

<a id="sym-1758054"></a>

## boost::detail::basic_future::basic_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1344 · function

```
boost::detail::basic_future::basic_future(future_ptr a_future)
```

AST · строки 1344–1347

```
1344 Инициализирует — : future_(a_future)
1346 Пустое тело функции.
```

<a id="sym-1758055"></a>

## boost::detail::basic_future::basic_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1353 · function

```
basic_future boost::detail::basic_future::basic_future()
```

AST · строки 1353–1353

```
1353 Инициализирует — : future_()
1353 Пустое тело функции.
```

<a id="sym-1758056"></a>

## boost::detail::basic_future::basic_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1357 · function

```
boost::detail::basic_future::basic_future(exceptional_ptr const & ex)
```

AST · строки 1357–1360

```
1358 Инициализирует — : future_(make_exceptional_future_ptr(ex))
1359 Пустое тело функции.
```

<a id="sym-1758057"></a>

## boost::detail::basic_future::~basic_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1362 · function

```
boost::detail::basic_future::~basic_future()
```

AST · строки 1362–1363

```
1362 Пустое тело функции.
```

<a id="sym-1758058"></a>

## boost::detail::basic_future::basic_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1365 · function

```
boost::detail::basic_future::basic_future(BOOST_THREAD_RV_REF (basic_future)other)
```

Границы Ctags · строки 1365–1369

```
1368 Вызывает BOOST_THREAD_RV(other).future_.reset()
```

<a id="sym-1758059"></a>

## boost::detail::basic_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1370 · function

```
basic_future & boost::detail::basic_future::operator =(BOOST_THREAD_RV_REF (basic_future)other)
```

Границы Ctags · строки 1370–1375

```
1372 Записывает в future_ значение BOOST_THREAD_RV(other).future_
1373 Вызывает BOOST_THREAD_RV(other).future_.reset()
1374 Возвращает *this
```

<a id="sym-1758060"></a>

## boost::detail::basic_future::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1376 · function

```
void boost::detail::basic_future::swap(basic_future & that)
```

Передаёт управление future_.swap с аргументами that.future_. Сам вызов записан как отдельная инструкция.

AST · строки 1376–1379

```
1378 Вызывает future_.swap(that.future_)
```

<a id="sym-1758061"></a>

## boost::detail::basic_future::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1381 · function

```
state boost::detail::basic_future::get_state(boost::unique_lock<boost::mutex> & lk) const
```

AST · строки 1381–1388

```
1383 Если (!future_)
1385   Возвращает future_state::uninitialized
1387 Возвращает future_->get_state(lk)
```

<a id="sym-1758062"></a>

## boost::detail::basic_future::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1389 · function

```
state boost::detail::basic_future::get_state() const
```

AST · строки 1389–1396

```
1391 Если (!future_)
1393   Возвращает future_state::uninitialized
1395 Возвращает future_->get_state()
```

<a id="sym-1758063"></a>

## boost::detail::basic_future::is_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1398 · function

```
bool boost::detail::basic_future::is_ready() const
```

AST · строки 1398–1401

```
1400 Возвращает get_state()==future_state::ready
```

<a id="sym-1758064"></a>

## boost::detail::basic_future::is_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1403 · function

```
bool boost::detail::basic_future::is_ready(boost::unique_lock<boost::mutex> & lk) const
```

AST · строки 1403–1406

```
1405 Возвращает get_state(lk)==future_state::ready
```

<a id="sym-1758065"></a>

## boost::detail::basic_future::has_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1407 · function

```
bool boost::detail::basic_future::has_exception() const
```

AST · строки 1407–1410

```
1409 Возвращает future_ && future_->has_exception()
```

<a id="sym-1758066"></a>

## boost::detail::basic_future::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1412 · function

```
bool boost::detail::basic_future::has_value() const
```

AST · строки 1412–1415

```
1414 Возвращает future_ && future_->has_value()
```

<a id="sym-1758067"></a>

## boost::detail::basic_future::launch_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1417 · function

```
launch boost::detail::basic_future::launch_policy(boost::unique_lock<boost::mutex> & lk) const
```

AST · строки 1417–1421

```
1419 Если ( future_ )
1419   Возвращает future_->launch_policy(lk)
1420 Иначе
1420   Возвращает launch(launch::none)
```

<a id="sym-1758068"></a>

## boost::detail::basic_future::launch_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1423 · function

```
launch boost::detail::basic_future::launch_policy() const
```

AST · строки 1423–1430

```
1425 Если ( future_ )
1426   Объявляет — boost::unique_lock<boost::mutex> lk(this->future_->mutex);
1427   Возвращает future_->launch_policy(lk)
1429 Иначе
1429   Возвращает launch(launch::none)
```

<a id="sym-1758069"></a>

## boost::detail::basic_future::get_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1432 · function

```
exception_ptr boost::detail::basic_future::get_exception_ptr()
```

AST · строки 1432–1437

```
1434 Возвращает future_ ? future_->get_exception_ptr() : exception_ptr()
```

<a id="sym-1758070"></a>

## boost::detail::basic_future::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1439 · function

```
bool boost::detail::basic_future::valid() const
```

Границы Ctags · строки 1439–1442

```
1441 Возвращает future_.get() != 0 && future_->valid()
```

<a id="sym-1758071"></a>

## boost::detail::basic_future::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1444 · function

```
void boost::detail::basic_future::wait() const
```

AST · строки 1444–1451

```
1446 Если (!future_)
1448   Вызывает boost::throw_exception(future_uninitialized())
1450 Вызывает future_->wait(false)
```

<a id="sym-1758072"></a>

## boost::detail::basic_future::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1455 · function

```
boost::mutex & boost::detail::basic_future::mutex()
```

Границы Ctags · строки 1455–1461

```
1456 Если (!future_)
1458   Вызывает boost::throw_exception(future_uninitialized())
1460 Возвращает future_->mutex
```

<a id="sym-1758073"></a>

## boost::detail::basic_future::notify_when_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1463 · function

```
notify_when_ready_handle boost::detail::basic_future::notify_when_ready(boost::condition_variable_any & cv)
```

AST · строки 1463–1470

```
1465 Если (!future_)
1467   Вызывает boost::throw_exception(future_uninitialized())
1469 Возвращает future_->notify_when_ready(cv)
```

<a id="sym-1758074"></a>

## boost::detail::basic_future::unnotify_when_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1472 · function

```
void boost::detail::basic_future::unnotify_when_ready(notify_when_ready_handle h)
```

AST · строки 1472–1479

```
1474 Если (!future_)
1476   Вызывает boost::throw_exception(future_uninitialized())
1478 Возвращает future_->unnotify_when_ready(h)
```

<a id="sym-1758075"></a>

## boost::detail::basic_future::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1483 · function

```
bool boost::detail::basic_future::timed_wait(Duration const & rel_time) const
```

AST · строки 1483–1490

```
1485 Если (!future_)
1487   Вызывает boost::throw_exception(future_uninitialized())
1489 Возвращает future_->timed_wait(rel_time)
```

<a id="sym-1758076"></a>

## boost::detail::basic_future::timed_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1492 · function

```
bool boost::detail::basic_future::timed_wait_until(boost::system_time const & abs_time) const
```

AST · строки 1492–1499

```
1494 Если (!future_)
1496   Вызывает boost::throw_exception(future_uninitialized())
1498 Возвращает future_->timed_wait_until(abs_time)
```

<a id="sym-1758077"></a>

## boost::detail::basic_future::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1504 · function

```
future_status boost::detail::basic_future::wait_for(const chrono::duration<Rep,Period> & rel_time) const
```

AST · строки 1504–1508

```
1506 Возвращает wait_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1758078"></a>

## boost::detail::basic_future::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1511 · function

```
future_status boost::detail::basic_future::wait_until(const chrono::time_point<Clock,Duration> & abs_time) const
```

AST · строки 1511–1518

```
1513 Если (!future_)
1515   Вызывает boost::throw_exception(future_uninitialized())
1517 Возвращает future_->wait_until(abs_time)
```

<a id="sym-1758079"></a>

## boost::detail::make_future_async_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1531 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_async_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758286)

<a id="sym-1758080"></a>

## boost::detail::make_future_deferred_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1535 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_deferred_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758285)

<a id="sym-1758081"></a>

## boost::detail::make_future_async_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1545 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_async_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758374)

<a id="sym-1758082"></a>

## boost::detail::make_future_sync_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1549 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_sync_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758375)

<a id="sym-1758083"></a>

## boost::detail::make_future_deferred_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1553 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_deferred_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758373)

<a id="sym-1758084"></a>

## boost::detail::make_shared_future_deferred_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1557 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_deferred_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758377)

<a id="sym-1758085"></a>

## boost::detail::make_shared_future_async_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1561 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_async_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758378)

<a id="sym-1758086"></a>

## boost::detail::make_shared_future_sync_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1565 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_sync_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758379)

<a id="sym-1758087"></a>

## boost::detail::make_future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1571 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_executor_continuation_shared_state(Ex & ex,boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758376)

<a id="sym-1758088"></a>

## boost::detail::make_shared_future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1575 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_executor_continuation_shared_state(Ex & ex,boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758380)

<a id="sym-1758089"></a>

## boost::detail::make_future_executor_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1579 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_executor_shared_state(Executor & ex,BOOST_THREAD_FWD_REF (Fp)f)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758307)

<a id="sym-1758090"></a>

## boost::detail::make_future_unwrap_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1587 · prototype

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_unwrap_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758400)

<a id="sym-1758091"></a>

## boost::when_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1595 · prototype

```
boost::disable_if<is_future_type<InputIterator>,BOOST_THREAD_FUTURE<csbl::vector<typename InputIterator::value_type>>>::type boost::when_all(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758435)

<a id="sym-1758092"></a>

## boost::when_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1597 · prototype

```
BOOST_THREAD_FUTURE<csbl::tuple<>> boost::when_all()
```

[Разбор связанной реализации](symbols-1759.md#sym-1758436)

<a id="sym-1758093"></a>

## boost::when_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1602 · prototype

```
BOOST_THREAD_FUTURE<csbl::tuple<typename decay<T0>::type,typename decay<T>::type...>> boost::when_all(BOOST_THREAD_FWD_REF (T0)f,BOOST_THREAD_FWD_REF (T)...futures)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758437)

<a id="sym-1758094"></a>

## boost::when_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1609 · prototype

```
boost::disable_if<is_future_type<InputIterator>,BOOST_THREAD_FUTURE<csbl::vector<typename InputIterator::value_type>>>::type boost::when_any(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758438)

<a id="sym-1758095"></a>

## boost::when_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1611 · prototype

```
BOOST_THREAD_FUTURE<csbl::tuple<>> boost::when_any()
```

[Разбор связанной реализации](symbols-1759.md#sym-1758439)

<a id="sym-1758096"></a>

## boost::when_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1616 · prototype

```
BOOST_THREAD_FUTURE<csbl::tuple<typename decay<T0>::type,typename decay<T>::type...>> boost::when_any(BOOST_THREAD_FWD_REF (T0)f,BOOST_THREAD_FWD_REF (T)...futures)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758440)

<a id="sym-1758097"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1727 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(future_ptr a_future)
```

AST · строки 1727–1730

```
1727 Инициализирует — : base_type(a_future)
1729 Пустое тело функции.
```

<a id="sym-1758098"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1737 · function

```
BOOST_CONSTEXPR boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE()
```

AST · строки 1737–1737

```
1737 Пустое тело функции.
```

<a id="sym-1758099"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1739 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(exceptional_ptr const & ex)
```

AST · строки 1739–1740

```
1739 Инициализирует — : base_type(ex)
1740 Пустое тело функции.
```

<a id="sym-1758100"></a>

## boost::BOOST_THREAD_FUTURE::~BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1742 · function

```
boost::BOOST_THREAD_FUTURE::~BOOST_THREAD_FUTURE()
```

AST · строки 1742–1743

```
1742 Пустое тело функции.
```

<a id="sym-1758101"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1745 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE)other)
```

Границы Ctags · строки 1745–1748

```
1747 Пустое тело функции.
```

<a id="sym-1758102"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1750 · prototype

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE<BOOST_THREAD_FUTURE<R>>)other)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758401)

<a id="sym-1758103"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1753 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(BOOST_THREAD_RV_REF (shared_future<R>)other)
```

AST · строки 1753–1755

```
1753 Инициализирует — : base_type(boost::move(static_cast<base_type&>(BOOST_THREAD_RV(other))))
1755 Пустое тело функции.
```

<a id="sym-1758104"></a>

## boost::BOOST_THREAD_FUTURE::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1757 · function

```
BOOST_THREAD_FUTURE & boost::BOOST_THREAD_FUTURE::operator =(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE)other)
```

Границы Ctags с фрагментами · строки 1757–1761

```
1759 Вызывает this->base_type::operator=(boost::move(static_cast<base_type&>(BOOST_THREAD_RV(other)))
1760 Возвращает *this
```

<a id="sym-1758105"></a>

## boost::BOOST_THREAD_FUTURE::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1763 · function

```
shared_future<R> boost::BOOST_THREAD_FUTURE::share()
```

AST · строки 1763–1766

```
1765 Возвращает shared_future<R>(::boost::move(*this))
```

<a id="sym-1758106"></a>

## boost::BOOST_THREAD_FUTURE::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1768 · function

```
void boost::BOOST_THREAD_FUTURE::swap(BOOST_THREAD_FUTURE & other)
```

AST · строки 1768–1771

```
1770 Вызывает static_cast<base_type*>(this)->swap(other)
```

<a id="sym-1758107"></a>

## boost::BOOST_THREAD_FUTURE::set_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1774 · function

```
void boost::BOOST_THREAD_FUTURE::set_async()
```

Передаёт управление this->future_->set_async без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1774–1777

```
1776 Вызывает this->future_->set_async()
```

<a id="sym-1758108"></a>

## boost::BOOST_THREAD_FUTURE::set_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1779 · function

```
void boost::BOOST_THREAD_FUTURE::set_deferred()
```

Передаёт управление this->future_->set_deferred без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1779–1782

```
1781 Вызывает this->future_->set_deferred()
```

<a id="sym-1758109"></a>

## boost::BOOST_THREAD_FUTURE::run_if_is_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1783 · function

```
bool boost::BOOST_THREAD_FUTURE::run_if_is_deferred()
```

Возвращает результат this->future_->run_if_is_deferred без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1783–1785

```
1784 Возвращает this->future_->run_if_is_deferred()
```

<a id="sym-1758110"></a>

## boost::BOOST_THREAD_FUTURE::run_if_is_deferred_or_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1786 · function

```
bool boost::BOOST_THREAD_FUTURE::run_if_is_deferred_or_ready()
```

Возвращает результат this->future_->run_if_is_deferred_or_ready без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1786–1788

```
1787 Возвращает this->future_->run_if_is_deferred_or_ready()
```

<a id="sym-1758111"></a>

## boost::BOOST_THREAD_FUTURE::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1790 · function

```
move_dest_type boost::BOOST_THREAD_FUTURE::get()
```

AST · строки 1790–1805

```
1792 Если (this->future_.get() == 0)
1794   Вызывает boost::throw_exception(future_uninitialized())
1796 Объявляет — unique_lock<boost::mutex> lk(this->future_->mutex);
1797 Если (! this->future_->valid(lk))
1799   Вызывает boost::throw_exception(future_uninitialized())
1801 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_FUTURE_INVALID_AFTER_GET
1802   Вызывает this->future_->invalidate(lk)
1804 Возвращает this->future_->get(lk)
```

<a id="sym-1758112"></a>

## boost::BOOST_THREAD_FUTURE::get_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1809 · function

```
boost::disable_if<is_void<R2>,move_dest_type>::type boost::BOOST_THREAD_FUTURE::get_or(BOOST_THREAD_RV_REF (R2)v)
```

Границы Ctags · строки 1809–1832

```
1812 Если (this->future_.get() == 0)
1814   Вызывает boost::throw_exception(future_uninitialized())
1816 Объявляет — unique_lock<boost::mutex> lk(this->future_->mutex);
1817 Если (! this->future_->valid(lk))
1819   Вызывает boost::throw_exception(future_uninitialized())
1821 Вызывает this->future_->wait(lk, false)
1822 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_FUTURE_INVALID_AFTER_GET
1823   Вызывает this->future_->invalidate(lk)
1826 Если (this->future_->has_value(lk))
1827   Возвращает this->future_->get(lk)
1829 Иначе
1830   Возвращает boost::move(v)
```

<a id="sym-1758113"></a>

## boost::BOOST_THREAD_FUTURE::get_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1836 · function

```
boost::disable_if<is_void<R2>,move_dest_type>::type boost::BOOST_THREAD_FUTURE::get_or(R2 const & v)
```

AST · строки 1836–1857

```
1838 Если (this->future_.get() == 0)
1840   Вызывает boost::throw_exception(future_uninitialized())
1842 Объявляет — unique_lock<boost::mutex> lk(this->future_->mutex);
1843 Если (! this->future_->valid(lk))
1845   Вызывает boost::throw_exception(future_uninitialized())
1847 Вызывает this->future_->wait(lk, false)
1848 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_FUTURE_INVALID_AFTER_GET
1849   Вызывает this->future_->invalidate(lk)
1851 Если (this->future_->has_value(lk))
1852   Возвращает this->future_->get(lk)
1854 Иначе
1855   Возвращает v
```

<a id="sym-1758114"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1862 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE)>::type> boost::BOOST_THREAD_FUTURE::then(BOOST_THREAD_FWD_REF (F)func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5379](symbols-1759.md#sym-1758394) · [строка 5386](symbols-1759.md#sym-1758395)

<a id="sym-1758115"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1865 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE)>::type> boost::BOOST_THREAD_FUTURE::then(launch policy,BOOST_THREAD_FWD_REF (F)func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5379](symbols-1759.md#sym-1758394) · [строка 5386](symbols-1759.md#sym-1758395)

<a id="sym-1758116"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1869 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE)>::type> boost::BOOST_THREAD_FUTURE::then(Ex & ex,BOOST_THREAD_FWD_REF (F)func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5379](symbols-1759.md#sym-1758394) · [строка 5386](symbols-1759.md#sym-1758395)

<a id="sym-1758117"></a>

## boost::BOOST_THREAD_FUTURE::fallback_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1874 · prototype

```
boost::disable_if<is_void<R2>,BOOST_THREAD_FUTURE<R>>::type boost::BOOST_THREAD_FUTURE::fallback_to(BOOST_THREAD_RV_REF (R2)v)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758394)

<a id="sym-1758118"></a>

## boost::BOOST_THREAD_FUTURE::fallback_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1877 · prototype

```
boost::disable_if<is_void<R2>,BOOST_THREAD_FUTURE<R>>::type boost::BOOST_THREAD_FUTURE::fallback_to(R2 const & v)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758395)

<a id="sym-1758119"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 1995 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(future_ptr a_future)
```

AST · строки 1995–1998

```
1995 Инициализирует — : base_type(a_future)
1997 Пустое тело функции.
```

<a id="sym-1758120"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2005 · function

```
BOOST_CONSTEXPR boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE()
```

AST · строки 2005–2005

```
2005 Пустое тело функции.
```

<a id="sym-1758121"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2007 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(exceptional_ptr const & ex)
```

AST · строки 2007–2008

```
2007 Инициализирует — : base_type(ex)
2008 Пустое тело функции.
```

<a id="sym-1758122"></a>

## boost::BOOST_THREAD_FUTURE::~BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2010 · function

```
boost::BOOST_THREAD_FUTURE::~BOOST_THREAD_FUTURE()
```

AST · строки 2010–2011

```
2010 Пустое тело функции.
```

<a id="sym-1758123"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2013 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE)other)
```

Границы Ctags · строки 2013–2016

```
2015 Пустое тело функции.
```

<a id="sym-1758124"></a>

## boost::BOOST_THREAD_FUTURE::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2018 · function

```
BOOST_THREAD_FUTURE & boost::BOOST_THREAD_FUTURE::operator =(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE)other)
```

Границы Ctags с фрагментами · строки 2018–2022

```
2020 Вызывает this->base_type::operator=(boost::move(static_cast<base_type&>(BOOST_THREAD_RV(other)))
2021 Возвращает *this
```

<a id="sym-1758125"></a>

## boost::BOOST_THREAD_FUTURE::share

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2024 · function

```
shared_future<R> boost::BOOST_THREAD_FUTURE::share()
```

AST · строки 2024–2027

```
2026 Возвращает shared_future<R>(::boost::move(*this))
```

<a id="sym-1758126"></a>

## boost::BOOST_THREAD_FUTURE::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2029 · function

```
void boost::BOOST_THREAD_FUTURE::swap(BOOST_THREAD_FUTURE & other)
```

AST · строки 2029–2032

```
2031 Вызывает static_cast<base_type*>(this)->swap(other)
```

<a id="sym-1758127"></a>

## boost::BOOST_THREAD_FUTURE::set_async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2035 · function

```
void boost::BOOST_THREAD_FUTURE::set_async()
```

Передаёт управление this->future_->set_async без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2035–2038

```
2037 Вызывает this->future_->set_async()
```

<a id="sym-1758128"></a>

## boost::BOOST_THREAD_FUTURE::set_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2040 · function

```
void boost::BOOST_THREAD_FUTURE::set_deferred()
```

Передаёт управление this->future_->set_deferred без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2040–2043

```
2042 Вызывает this->future_->set_deferred()
```

<a id="sym-1758129"></a>

## boost::BOOST_THREAD_FUTURE::run_if_is_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2044 · function

```
bool boost::BOOST_THREAD_FUTURE::run_if_is_deferred()
```

Возвращает результат this->future_->run_if_is_deferred без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2044–2046

```
2045 Возвращает this->future_->run_if_is_deferred()
```

<a id="sym-1758130"></a>

## boost::BOOST_THREAD_FUTURE::run_if_is_deferred_or_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2047 · function

```
bool boost::BOOST_THREAD_FUTURE::run_if_is_deferred_or_ready()
```

Возвращает результат this->future_->run_if_is_deferred_or_ready без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2047–2049

```
2048 Возвращает this->future_->run_if_is_deferred_or_ready()
```

<a id="sym-1758131"></a>

## boost::BOOST_THREAD_FUTURE::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2051 · function

```
move_dest_type boost::BOOST_THREAD_FUTURE::get()
```

AST · строки 2051–2066

```
2053 Если (this->future_.get() == 0)
2055   Вызывает boost::throw_exception(future_uninitialized())
2057 Объявляет — unique_lock<boost::mutex> lk(this->future_->mutex);
2058 Если (! this->future_->valid(lk))
2060   Вызывает boost::throw_exception(future_uninitialized())
2062 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_FUTURE_INVALID_AFTER_GET
2063   Вызывает this->future_->invalidate(lk)
2065 Возвращает this->future_->get(lk)
```

<a id="sym-1758132"></a>

## boost::BOOST_THREAD_FUTURE::get_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2067 · function

```
move_dest_type boost::BOOST_THREAD_FUTURE::get_or(BOOST_THREAD_RV_REF (R)v)
```

AST · строки 2067–2084

```
2069 Если (this->future_.get() == 0)
2071   Вызывает boost::throw_exception(future_uninitialized())
2073 Объявляет — unique_lock<boost::mutex> lk(this->future_->mutex);
2074 Если (! this->future_->valid(lk))
2076   Вызывает boost::throw_exception(future_uninitialized())
2078 Вызывает this->future_->wait(lk, false)
2079 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_FUTURE_INVALID_AFTER_GET
2080   Вызывает this->future_->invalidate(lk)
2082 Если (this->future_->has_value(lk))
2082   Возвращает this->future_->get(lk)
2083 Иначе
2083   Возвращает boost::move(v)
```

<a id="sym-1758133"></a>

## boost::BOOST_THREAD_FUTURE::get_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2086 · function

```
move_dest_type boost::BOOST_THREAD_FUTURE::get_or(R const & v)
```

AST · строки 2086–2103

```
2088 Если (this->future_.get() == 0)
2090   Вызывает boost::throw_exception(future_uninitialized())
2092 Объявляет — unique_lock<boost::mutex> lk(this->future_->mutex);
2093 Если (! this->future_->valid(lk))
2095   Вызывает boost::throw_exception(future_uninitialized())
2097 Вызывает this->future_->wait(lk, false)
2098 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_FUTURE_INVALID_AFTER_GET
2099   Вызывает this->future_->invalidate(lk)
2101 Если (this->future_->has_value(lk))
2101   Возвращает this->future_->get(lk)
2102 Иначе
2102   Возвращает v
```

<a id="sym-1758134"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2109 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE)>::type> boost::BOOST_THREAD_FUTURE::then(BOOST_THREAD_FWD_REF (F)func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5379](symbols-1759.md#sym-1758394) · [строка 5386](symbols-1759.md#sym-1758395)

<a id="sym-1758135"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2112 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE)>::type> boost::BOOST_THREAD_FUTURE::then(launch policy,BOOST_THREAD_FWD_REF (F)func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5379](symbols-1759.md#sym-1758394) · [строка 5386](symbols-1759.md#sym-1758395)

<a id="sym-1758136"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2116 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE)>::type> boost::BOOST_THREAD_FUTURE::then(Ex & ex,BOOST_THREAD_FWD_REF (F)func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5379](symbols-1759.md#sym-1758394) · [строка 5386](symbols-1759.md#sym-1758395)

<a id="sym-1758137"></a>

## boost::BOOST_THREAD_FUTURE::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2123 · prototype

```
BOOST_THREAD_FUTURE<R2> boost::BOOST_THREAD_FUTURE::unwrap()
```

[Разбор связанной реализации](symbols-1759.md#sym-1758402)

<a id="sym-1758138"></a>

## boost::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2160 · function

```
boost::shared_future::shared_future(future_ptr a_future)
```

AST · строки 2160–2162

```
2160 Инициализирует — : base_type(a_future)
2162 Пустое тело функции.
```

<a id="sym-1758139"></a>

## boost::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2168 · function

```
boost::shared_future::shared_future(shared_future const & other)
```

AST · строки 2168–2170

```
2168 Инициализирует — : base_type(other.future_)
2170 Пустое тело функции.
```

<a id="sym-1758140"></a>

## boost::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2174 · function

```
BOOST_CONSTEXPR boost::shared_future::shared_future()
```

AST · строки 2174–2175

```
2175 Пустое тело функции.
```

<a id="sym-1758141"></a>

## boost::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2177 · function

```
boost::shared_future::shared_future(exceptional_ptr const & ex)
```

AST · строки 2177–2178

```
2177 Инициализирует — : base_type(ex)
2178 Пустое тело функции.
```

<a id="sym-1758142"></a>

## boost::shared_future::~shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2179 · function

```
boost::shared_future::~shared_future()
```

AST · строки 2179–2180

```
2180 Пустое тело функции.
```

<a id="sym-1758143"></a>

## boost::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2182 · function

```
shared_future & boost::shared_future::operator =(BOOST_THREAD_COPY_ASSIGN_REF (shared_future)other)
```

Границы Ctags · строки 2182–2186

```
2184 Записывает в this->future_ значение other.future_
2185 Возвращает *this
```

<a id="sym-1758144"></a>

## boost::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2188 · function

```
boost::shared_future::shared_future(BOOST_THREAD_RV_REF (shared_future)other)
```

Границы Ctags · строки 2188–2191

```
2190 Пустое тело функции.
```

<a id="sym-1758145"></a>

## boost::shared_future::shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2192 · function

```
boost::shared_future::shared_future(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE<R>)other)
```

Границы Ctags · строки 2192–2195

```
2194 Пустое тело функции.
```

<a id="sym-1758146"></a>

## boost::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2197 · function

```
shared_future & boost::shared_future::operator =(BOOST_THREAD_RV_REF (shared_future)other)
```

Границы Ctags · строки 2197–2201

```
2199 Вызывает base_type::operator=(boost::move(static_cast<base_type&>(BOOST_THREAD_RV(other))))
2200 Возвращает *this
```

<a id="sym-1758147"></a>

## boost::shared_future::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2202 · function

```
shared_future & boost::shared_future::operator =(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE<R>)other)
```

Границы Ctags · строки 2202–2206

```
2204 Вызывает base_type::operator=(boost::move(static_cast<base_type&>(BOOST_THREAD_RV(other))))
2205 Возвращает *this
```

<a id="sym-1758148"></a>

## boost::shared_future::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2208 · function

```
void boost::shared_future::swap(shared_future & other)
```

AST · строки 2208–2211

```
2210 Вызывает static_cast<base_type*>(this)->swap(other)
```

<a id="sym-1758149"></a>

## boost::shared_future::run_if_is_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2212 · function

```
bool boost::shared_future::run_if_is_deferred()
```

Возвращает результат this->future_->run_if_is_deferred без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2212–2214

```
2213 Возвращает this->future_->run_if_is_deferred()
```

<a id="sym-1758150"></a>

## boost::shared_future::run_if_is_deferred_or_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2215 · function

```
bool boost::shared_future::run_if_is_deferred_or_ready()
```

Возвращает результат this->future_->run_if_is_deferred_or_ready без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2215–2217

```
2216 Возвращает this->future_->run_if_is_deferred_or_ready()
```

<a id="sym-1758151"></a>

## boost::shared_future::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2219 · function

```
detail::shared_state<R>::shared_future_get_result_type boost::shared_future::get() const
```

AST · строки 2219–2226

```
2221 Если (!this->future_)
2223   Вызывает boost::throw_exception(future_uninitialized())
2225 Возвращает this->future_->get_sh()
```

<a id="sym-1758152"></a>

## boost::shared_future::get_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2230 · function

```
boost::disable_if<is_void<R2>,typename detail::shared_state<R>::shared_future_get_result_type>::type boost::shared_future::get_or(BOOST_THREAD_RV_REF (R2)v) const
```

Границы Ctags · строки 2230–2239

```
2232 Если (!this->future_)
2234   Вызывает boost::throw_exception(future_uninitialized())
2236 Вызывает this->future_->wait()
2237 Если (this->future_->has_value())
2237   Возвращает this->future_->get_sh()
2238 Иначе
2238   Возвращает boost::move(v)
```

<a id="sym-1758153"></a>

## boost::shared_future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2244 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (shared_future)>::type> boost::shared_future::then(BOOST_THREAD_FWD_REF (F)func) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1758154"></a>

## boost::shared_future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2247 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (shared_future)>::type> boost::shared_future::then(launch policy,BOOST_THREAD_FWD_REF (F)func) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1758155"></a>

## boost::shared_future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2251 · prototype

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (shared_future)>::type> boost::shared_future::then(Ex & ex,BOOST_THREAD_FWD_REF (F)func) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1758156"></a>

## boost::promise::lazy_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2272 · function

```
void boost::promise::lazy_init()
```

AST · строки 2272–2283

```
2274 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_PROMISE_LAZY
2275   Операция — #include <boost/thread/detail/atomic_undef_macros.hpp>
2276   Если (!atomic_load(&future_))
2278     Объявляет — future_ptr blank;
2279     Вызывает atomic_compare_exchange(&future_,&blank,future_ptr(new detail::shared_state<R>))
2281   Операция — #include <boost/thread/detail/atomic_redef_macros.hpp>
```

<a id="sym-1758157"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2289 · function

```
promise boost::promise::promise(boost::allocator_arg_t,Allocator a)
```

AST · строки 2289–2297

```
2291 Операция — typedef typename Allocator::template rebind<detail::shared_state<R> >::other A2;
2292 Объявляет — A2 a2(a);
2293 Операция — typedef thread_detail::allocator_destructor<A2> D;
2295 Записывает в future_ значение future_ptr(::new(a2.allocate(1)) detail::shared_state<R>(), D(a2, 1) )
2296 Записывает в future_obtained значение false
```

<a id="sym-1758158"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2299 · function

```
boost::promise::promise()
```

Границы Ctags · строки 2299–2306

```
2306 Пустое тело функции.
```

<a id="sym-1758159"></a>

## boost::promise::~promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2308 · function

```
boost::promise::~promise()
```

AST · строки 2308–2319

```
2310 Если (future_)
2312   Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2314   Если (!future_->done && !future_->is_constructed)
2316     Вызывает future_->mark_exceptional_finish_internal(boost::copy_exception(broken_promise()), lock)
```

<a id="sym-1758160"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2322 · function

```
boost::promise::promise(BOOST_THREAD_RV_REF (promise)rhs)
```

Границы Ctags · строки 2322–2327

```
2325 Вызывает BOOST_THREAD_RV(rhs).future_.reset()
2326 Записывает в BOOST_THREAD_RV(rhs).future_obtained значение false
```

<a id="sym-1758161"></a>

## boost::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2328 · function

```
promise & boost::promise::operator =(BOOST_THREAD_RV_REF (promise)rhs)
```

Границы Ctags · строки 2328–2335

```
2330 Записывает в future_ значение BOOST_THREAD_RV(rhs).future_
2331 Записывает в future_obtained значение BOOST_THREAD_RV(rhs).future_obtained
2332 Вызывает BOOST_THREAD_RV(rhs).future_.reset()
2333 Записывает в BOOST_THREAD_RV(rhs).future_obtained значение false
2334 Возвращает *this
```

<a id="sym-1758162"></a>

## boost::promise::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2337 · function

```
void boost::promise::swap(promise & other)
```

AST · строки 2337–2341

```
2339 Вызывает future_.swap(other.future_)
2340 Вызывает std::swap(future_obtained,other.future_obtained)
```

<a id="sym-1758163"></a>

## boost::promise::set_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2344 · function

```
void boost::promise::set_executor(executor_ptr_type aex)
```

AST · строки 2344–2353

```
2346 Вызывает lazy_init()
2347 Если (future_.get()==0)
2349   Вызывает boost::throw_exception(promise_moved())
2351 Объявляет — boost::lock_guard<boost::mutex> lk(future_->mutex);
2352 Вызывает future_->set_executor_policy(aex, lk)
```

<a id="sym-1758164"></a>

## boost::promise::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2356 · function

```
BOOST_THREAD_FUTURE<R> boost::promise::get_future()
```

AST · строки 2356–2369

```
2358 Вызывает lazy_init()
2359 Если (future_.get()==0)
2361   Вызывает boost::throw_exception(promise_moved())
2363 Если (future_obtained)
2365   Вызывает boost::throw_exception(future_already_retrieved())
2367 Записывает в future_obtained значение true
2368 Возвращает BOOST_THREAD_FUTURE<R>(future_)
```

<a id="sym-1758165"></a>

## boost::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2374 · function

```
boost::enable_if_c<is_copy_constructible<TR>::value && is_same<R,TR>::value,void>::type boost::promise::set_value(TR const & r)
```

AST · строки 2374–2383

```
2376 Вызывает lazy_init()
2377 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2378 Если (future_->done)
2380   Вызывает boost::throw_exception(promise_already_satisfied())
2382 Вызывает future_->mark_finished_with_result_internal(r, lock)
```

<a id="sym-1758166"></a>

## boost::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2385 · function

```
void boost::promise::set_value(source_reference_type r)
```

AST · строки 2385–2394

```
2387 Вызывает lazy_init()
2388 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2389 Если (future_->done)
2391   Вызывает boost::throw_exception(promise_already_satisfied())
2393 Вызывает future_->mark_finished_with_result_internal(r, lock)
```

<a id="sym-1758167"></a>

## boost::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2397 · function

```
void boost::promise::set_value(rvalue_source_type r)
```

AST · строки 2397–2410

```
2399 Вызывает lazy_init()
2400 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2401 Если (future_->done)
2403   Вызывает boost::throw_exception(promise_already_satisfied())
2405 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
2406   Вызывает future_->mark_finished_with_result_internal(boost::move(r), lock)
2407   Ветка препроцессора — #else
2408     Вызывает future_->mark_finished_with_result_internal(static_cast<rvalue_source_type>(r), lock)
```

<a id="sym-1758168"></a>

## boost::promise::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2415 · function

```
boost::enable_if_c<is_copy_constructible<TR>::value && is_same<R,TR>::value,void>::type boost::promise::set_value_deferred(TR const & r)
```

AST · строки 2415–2423

```
2417 Вызывает lazy_init()
2418 Если (future_.get()==0)
2420   Вызывает boost::throw_exception(promise_moved())
2422 Вызывает future_->set_value_deferred(r)
```

<a id="sym-1758169"></a>

## boost::promise::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2425 · function

```
void boost::promise::set_value_deferred(source_reference_type r)
```

AST · строки 2425–2433

```
2427 Вызывает lazy_init()
2428 Если (future_.get()==0)
2430   Вызывает boost::throw_exception(promise_moved())
2432 Вызывает future_->set_value_deferred(r)
```

<a id="sym-1758170"></a>

## boost::promise::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2436 · function

```
void boost::promise::set_value_deferred(rvalue_source_type r)
```

AST · строки 2436–2448

```
2438 Вызывает lazy_init()
2439 Если (future_.get()==0)
2441   Вызывает boost::throw_exception(promise_moved())
2443 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
2444   Вызывает future_->set_value_deferred(boost::move(r))
2445   Ветка препроцессора — #else
2446     Вызывает future_->set_value_deferred(static_cast<rvalue_source_type>(r))
```

<a id="sym-1758171"></a>

## boost::promise::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2452 · function

```
void boost::promise::emplace(BOOST_THREAD_FWD_REF (Args)...args)
```

AST · строки 2452–2461

```
2454 Вызывает lazy_init()
2455 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2456 Если (future_->done)
2458   Вызывает boost::throw_exception(promise_already_satisfied())
2460 Вызывает future_->mark_finished_with_result_internal(lock, boost::forward<Args>(args)...)
```

<a id="sym-1758172"></a>

## boost::promise::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2465 · function

```
void boost::promise::set_exception(boost::exception_ptr p)
```

AST · строки 2465–2474

```
2467 Вызывает lazy_init()
2468 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2469 Если (future_->done)
2471   Вызывает boost::throw_exception(promise_already_satisfied())
2473 Вызывает future_->mark_exceptional_finish_internal(p, lock)
```

<a id="sym-1758173"></a>

## boost::promise::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2476 · function

```
void boost::promise::set_exception(E ex)
```

AST · строки 2476–2479

```
2478 Вызывает set_exception(boost::copy_exception(ex))
```

<a id="sym-1758174"></a>

## boost::promise::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2480 · function

```
void boost::promise::set_exception_deferred(boost::exception_ptr p)
```

AST · строки 2480–2488

```
2482 Вызывает lazy_init()
2483 Если (future_.get()==0)
2485   Вызывает boost::throw_exception(promise_moved())
2487 Вызывает future_->set_exception_deferred(p)
```

<a id="sym-1758175"></a>

## boost::promise::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2490 · function

```
void boost::promise::set_exception_deferred(E ex)
```

AST · строки 2490–2493

```
2492 Вызывает set_exception_deferred(boost::copy_exception(ex))
```

<a id="sym-1758176"></a>

## boost::promise::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2498 · function

```
boost::enable_if_c<is_copy_constructible<TR>::value && is_same<R,TR>::value,void>::type boost::promise::set_value_at_thread_exit(TR const & r)
```

AST · строки 2498–2505

```
2500 Если (future_.get()==0)
2502   Вызывает boost::throw_exception(promise_moved())
2504 Вызывает future_->set_value_at_thread_exit(r)
```

<a id="sym-1758177"></a>

## boost::promise::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2507 · function

```
void boost::promise::set_value_at_thread_exit(source_reference_type r)
```

AST · строки 2507–2514

```
2509 Если (future_.get()==0)
2511   Вызывает boost::throw_exception(promise_moved())
2513 Вызывает future_->set_value_at_thread_exit(r)
```

<a id="sym-1758178"></a>

## boost::promise::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2516 · function

```
void boost::promise::set_value_at_thread_exit(BOOST_THREAD_RV_REF (R)r)
```

AST · строки 2516–2523

```
2518 Если (future_.get()==0)
2520   Вызывает boost::throw_exception(promise_moved())
2522 Вызывает future_->set_value_at_thread_exit(boost::move(r))
```

<a id="sym-1758179"></a>

## boost::promise::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2524 · function

```
void boost::promise::set_exception_at_thread_exit(exception_ptr e)
```

AST · строки 2524–2531

```
2526 Если (future_.get()==0)
2528   Вызывает boost::throw_exception(promise_moved())
2530 Вызывает future_->set_exception_at_thread_exit(e)
```

<a id="sym-1758180"></a>

## boost::promise::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2533 · function

```
void boost::promise::set_exception_at_thread_exit(E ex)
```

AST · строки 2533–2536

```
2535 Вызывает set_exception_at_thread_exit(boost::copy_exception(ex))
```

<a id="sym-1758181"></a>

## boost::promise::set_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2539 · function

```
void boost::promise::set_wait_callback(F f)
```

AST · строки 2539–2543

```
2541 Вызывает lazy_init()
2542 Вызывает future_->set_wait_callback(f,this)
```

<a id="sym-1758182"></a>

## boost::promise::notify_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2544 · function

```
void boost::promise::notify_deferred()
```

AST · строки 2544–2551

```
2546 Если (future_.get()==0)
2548   Вызывает boost::throw_exception(promise_moved())
2550 Вызывает future_->notify_deferred()
```

<a id="sym-1758183"></a>

## boost::promise::lazy_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2563 · function

```
void boost::promise::lazy_init()
```

AST · строки 2563–2574

```
2565 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_PROMISE_LAZY
2566   Операция — #include <boost/thread/detail/atomic_undef_macros.hpp>
2567   Если (!atomic_load(&future_))
2569     Объявляет — future_ptr blank;
2570     Вызывает atomic_compare_exchange(&future_,&blank,future_ptr(new detail::shared_state<R&>))
2572   Операция — #include <boost/thread/detail/atomic_redef_macros.hpp>
```

<a id="sym-1758184"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2580 · function

```
promise boost::promise::promise(boost::allocator_arg_t,Allocator a)
```

AST · строки 2580–2588

```
2582 Операция — typedef typename Allocator::template rebind<detail::shared_state<R&> >::other A2;
2583 Объявляет — A2 a2(a);
2584 Операция — typedef thread_detail::allocator_destructor<A2> D;
2586 Записывает в future_ значение future_ptr(::new(a2.allocate(1)) detail::shared_state<R&>(), D(a2, 1) )
2587 Записывает в future_obtained значение false
```

<a id="sym-1758185"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2590 · function

```
boost::promise::promise()
```

Границы Ctags · строки 2590–2597

```
2597 Пустое тело функции.
```

<a id="sym-1758186"></a>

## boost::promise::~promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2599 · function

```
boost::promise::~promise()
```

AST · строки 2599–2610

```
2601 Если (future_)
2603   Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2605   Если (!future_->done && !future_->is_constructed)
2607     Вызывает future_->mark_exceptional_finish_internal(boost::copy_exception(broken_promise()), lock)
```

<a id="sym-1758187"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2613 · function

```
boost::promise::promise(BOOST_THREAD_RV_REF (promise)rhs)
```

Границы Ctags · строки 2613–2618

```
2616 Вызывает BOOST_THREAD_RV(rhs).future_.reset()
2617 Записывает в BOOST_THREAD_RV(rhs).future_obtained значение false
```

<a id="sym-1758188"></a>

## boost::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2619 · function

```
promise & boost::promise::operator =(BOOST_THREAD_RV_REF (promise)rhs)
```

Границы Ctags · строки 2619–2626

```
2621 Записывает в future_ значение BOOST_THREAD_RV(rhs).future_
2622 Записывает в future_obtained значение BOOST_THREAD_RV(rhs).future_obtained
2623 Вызывает BOOST_THREAD_RV(rhs).future_.reset()
2624 Записывает в BOOST_THREAD_RV(rhs).future_obtained значение false
2625 Возвращает *this
```

<a id="sym-1758189"></a>

## boost::promise::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2628 · function

```
void boost::promise::swap(promise & other)
```

AST · строки 2628–2632

```
2630 Вызывает future_.swap(other.future_)
2631 Вызывает std::swap(future_obtained,other.future_obtained)
```

<a id="sym-1758190"></a>

## boost::promise::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2635 · function

```
BOOST_THREAD_FUTURE<R &> boost::promise::get_future()
```

AST · строки 2635–2648

```
2637 Вызывает lazy_init()
2638 Если (future_.get()==0)
2640   Вызывает boost::throw_exception(promise_moved())
2642 Если (future_obtained)
2644   Вызывает boost::throw_exception(future_already_retrieved())
2646 Записывает в future_obtained значение true
2647 Возвращает BOOST_THREAD_FUTURE<R&>(future_)
```

<a id="sym-1758191"></a>

## boost::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2650 · function

```
void boost::promise::set_value(R & r)
```

AST · строки 2650–2659

```
2652 Вызывает lazy_init()
2653 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2654 Если (future_->done)
2656   Вызывает boost::throw_exception(promise_already_satisfied())
2658 Вызывает future_->mark_finished_with_result_internal(r, lock)
```

<a id="sym-1758192"></a>

## boost::promise::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2660 · function

```
void boost::promise::set_value_deferred(R & r)
```

AST · строки 2660–2668

```
2662 Вызывает lazy_init()
2663 Если (future_.get()==0)
2665   Вызывает boost::throw_exception(promise_already_satisfied())
2667 Вызывает future_->set_value_deferred(r)
```

<a id="sym-1758193"></a>

## boost::promise::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2669 · function

```
void boost::promise::set_exception(boost::exception_ptr p)
```

AST · строки 2669–2678

```
2671 Вызывает lazy_init()
2672 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2673 Если (future_->done)
2675   Вызывает boost::throw_exception(promise_already_satisfied())
2677 Вызывает future_->mark_exceptional_finish_internal(p, lock)
```

<a id="sym-1758194"></a>

## boost::promise::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2680 · function

```
void boost::promise::set_exception(E ex)
```

AST · строки 2680–2683

```
2682 Вызывает set_exception(boost::copy_exception(ex))
```

<a id="sym-1758195"></a>

## boost::promise::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2684 · function

```
void boost::promise::set_exception_deferred(boost::exception_ptr p)
```

AST · строки 2684–2692

```
2686 Вызывает lazy_init()
2687 Если (future_.get()==0)
2689   Вызывает boost::throw_exception(promise_moved())
2691 Вызывает future_->set_exception_deferred(p)
```

<a id="sym-1758196"></a>

## boost::promise::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2694 · function

```
void boost::promise::set_exception_deferred(E ex)
```

AST · строки 2694–2697

```
2696 Вызывает set_exception_deferred(boost::copy_exception(ex))
```

<a id="sym-1758197"></a>

## boost::promise::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2699 · function

```
void boost::promise::set_value_at_thread_exit(R & r)
```

AST · строки 2699–2706

```
2701 Если (future_.get()==0)
2703   Вызывает boost::throw_exception(promise_moved())
2705 Вызывает future_->set_value_at_thread_exit(r)
```

<a id="sym-1758198"></a>

## boost::promise::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2708 · function

```
void boost::promise::set_exception_at_thread_exit(exception_ptr e)
```

AST · строки 2708–2715

```
2710 Если (future_.get()==0)
2712   Вызывает boost::throw_exception(promise_moved())
2714 Вызывает future_->set_exception_at_thread_exit(e)
```

<a id="sym-1758199"></a>

## boost::promise::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2717 · function

```
void boost::promise::set_exception_at_thread_exit(E ex)
```

AST · строки 2717–2720

```
2719 Вызывает set_exception_at_thread_exit(boost::copy_exception(ex))
```

<a id="sym-1758200"></a>

## boost::promise::set_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2723 · function

```
void boost::promise::set_wait_callback(F f)
```

AST · строки 2723–2727

```
2725 Вызывает lazy_init()
2726 Вызывает future_->set_wait_callback(f,this)
```

<a id="sym-1758201"></a>

## boost::promise::notify_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2728 · function

```
void boost::promise::notify_deferred()
```

AST · строки 2728–2735

```
2730 Если (future_.get()==0)
2732   Вызывает boost::throw_exception(promise_moved())
2734 Вызывает future_->notify_deferred()
```

<a id="sym-1758202"></a>

## boost::promise::lazy_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2746 · function

```
void boost::promise::lazy_init()
```

AST · строки 2746–2755

```
2748 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_PROMISE_LAZY
2749   Если (!atomic_load(&future_))
2751     Объявляет — future_ptr blank;
2752     Вызывает atomic_compare_exchange(&future_,&blank,future_ptr(new detail::shared_state<void>))
```

<a id="sym-1758203"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2761 · function

```
promise boost::promise::promise(boost::allocator_arg_t,Allocator a)
```

AST · строки 2761–2769

```
2763 Операция — typedef typename Allocator::template rebind<detail::shared_state<void> >::other A2;
2764 Объявляет — A2 a2(a);
2765 Операция — typedef thread_detail::allocator_destructor<A2> D;
2767 Записывает в future_ значение future_ptr(::new(a2.allocate(1)) detail::shared_state<void>(), D(a2, 1) )
2768 Записывает в future_obtained значение false
```

<a id="sym-1758204"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2771 · function

```
boost::promise::promise()
```

Границы Ctags · строки 2771–2778

```
2778 Пустое тело функции.
```

<a id="sym-1758205"></a>

## boost::promise::~promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2780 · function

```
boost::promise::~promise()
```

AST · строки 2780–2791

```
2782 Если (future_)
2784   Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2786   Если (!future_->done && !future_->is_constructed)
2788     Вызывает future_->mark_exceptional_finish_internal(boost::copy_exception(broken_promise()), lock)
```

<a id="sym-1758206"></a>

## boost::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2794 · function

```
boost::promise::promise(BOOST_THREAD_RV_REF (promise)rhs)
```

Границы Ctags · строки 2794–2800

```
2798 Вызывает BOOST_THREAD_RV(rhs).future_.reset()
2799 Записывает в BOOST_THREAD_RV(rhs).future_obtained значение false
```

<a id="sym-1758207"></a>

## boost::promise::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2802 · function

```
promise & boost::promise::operator =(BOOST_THREAD_RV_REF (promise)rhs)
```

Границы Ctags · строки 2802–2809

```
2804 Записывает в future_ значение BOOST_THREAD_RV(rhs).future_
2805 Записывает в future_obtained значение BOOST_THREAD_RV(rhs).future_obtained
2806 Вызывает BOOST_THREAD_RV(rhs).future_.reset()
2807 Записывает в BOOST_THREAD_RV(rhs).future_obtained значение false
2808 Возвращает *this
```

<a id="sym-1758208"></a>

## boost::promise::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2811 · function

```
void boost::promise::swap(promise & other)
```

AST · строки 2811–2815

```
2813 Вызывает future_.swap(other.future_)
2814 Вызывает std::swap(future_obtained,other.future_obtained)
```

<a id="sym-1758209"></a>

## boost::promise::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2818 · function

```
BOOST_THREAD_FUTURE<void> boost::promise::get_future()
```

AST · строки 2818–2833

```
2820 Вызывает lazy_init()
2822 Если (future_.get()==0)
2824   Вызывает boost::throw_exception(promise_moved())
2826 Если (future_obtained)
2828   Вызывает boost::throw_exception(future_already_retrieved())
2830 Записывает в future_obtained значение true
2832 Возвращает BOOST_THREAD_FUTURE<void>(future_)
```

<a id="sym-1758210"></a>

## boost::promise::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2835 · function

```
void boost::promise::set_value()
```

AST · строки 2835–2844

```
2837 Вызывает lazy_init()
2838 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2839 Если (future_->done)
2841   Вызывает boost::throw_exception(promise_already_satisfied())
2843 Вызывает future_->mark_finished_with_result_internal(lock)
```

<a id="sym-1758211"></a>

## boost::promise::set_value_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2845 · function

```
void boost::promise::set_value_deferred()
```

AST · строки 2845–2853

```
2847 Вызывает lazy_init()
2848 Если (future_.get()==0)
2850   Вызывает boost::throw_exception(promise_moved())
2852 Вызывает future_->set_value_deferred()
```

<a id="sym-1758212"></a>

## boost::promise::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2855 · function

```
void boost::promise::set_exception(boost::exception_ptr p)
```

AST · строки 2855–2864

```
2857 Вызывает lazy_init()
2858 Объявляет — boost::unique_lock<boost::mutex> lock(future_->mutex);
2859 Если (future_->done)
2861   Вызывает boost::throw_exception(promise_already_satisfied())
2863 Вызывает future_->mark_exceptional_finish_internal(p,lock)
```

<a id="sym-1758213"></a>

## boost::promise::set_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2866 · function

```
void boost::promise::set_exception(E ex)
```

AST · строки 2866–2869

```
2868 Вызывает set_exception(boost::copy_exception(ex))
```

<a id="sym-1758214"></a>

## boost::promise::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2870 · function

```
void boost::promise::set_exception_deferred(boost::exception_ptr p)
```

AST · строки 2870–2878

```
2872 Вызывает lazy_init()
2873 Если (future_.get()==0)
2875   Вызывает boost::throw_exception(promise_moved())
2877 Вызывает future_->set_exception_deferred(p)
```

<a id="sym-1758215"></a>

## boost::promise::set_exception_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2880 · function

```
void boost::promise::set_exception_deferred(E ex)
```

AST · строки 2880–2883

```
2882 Вызывает set_exception_deferred(boost::copy_exception(ex))
```

<a id="sym-1758216"></a>

## boost::promise::set_value_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2885 · function

```
void boost::promise::set_value_at_thread_exit()
```

AST · строки 2885–2892

```
2887 Если (future_.get()==0)
2889   Вызывает boost::throw_exception(promise_moved())
2891 Вызывает future_->set_value_at_thread_exit()
```

<a id="sym-1758217"></a>

## boost::promise::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2894 · function

```
void boost::promise::set_exception_at_thread_exit(exception_ptr e)
```

AST · строки 2894–2901

```
2896 Если (future_.get()==0)
2898   Вызывает boost::throw_exception(promise_moved())
2900 Вызывает future_->set_exception_at_thread_exit(e)
```

<a id="sym-1758218"></a>

## boost::promise::set_exception_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2903 · function

```
void boost::promise::set_exception_at_thread_exit(E ex)
```

AST · строки 2903–2906

```
2905 Вызывает set_exception_at_thread_exit(boost::copy_exception(ex))
```

<a id="sym-1758219"></a>

## boost::promise::set_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2909 · function

```
void boost::promise::set_wait_callback(F f)
```

AST · строки 2909–2913

```
2911 Вызывает lazy_init()
2912 Вызывает future_->set_wait_callback(f,this)
```

<a id="sym-1758220"></a>

## boost::promise::notify_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2914 · function

```
void boost::promise::notify_deferred()
```

AST · строки 2914–2921

```
2916 Если (future_.get()==0)
2918   Вызывает boost::throw_exception(promise_moved())
2920 Вызывает future_->notify_deferred()
```

<a id="sym-1758221"></a>

## boost::detail::task_base_shared_state::task_base_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2966 · function

```
boost::detail::task_base_shared_state::task_base_shared_state()
```

AST · строки 2966–2968

```
2966 Инициализирует — : started(false)
2968 Пустое тело функции.
```

<a id="sym-1758222"></a>

## boost::detail::task_base_shared_state::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2970 · function

```
void boost::detail::task_base_shared_state::reset()
```

AST · строки 2970–2976

```
2974 Записывает в started значение false
2975 Вызывает this->validate()
```

<a id="sym-1758223"></a>

## boost::detail::task_base_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2978 · prototype

```
void boost::detail::task_base_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

Явное объявление · строки 2978–2978

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758224"></a>

## boost::detail::task_base_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 2979 · function

```
void boost::detail::task_base_shared_state::run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST · строки 2979–2998

```
2986 Объявляет — boost::lock_guard<boost::mutex> lk(this->mutex);
2987 Если (started)
2989   Вызывает boost::throw_exception(task_already_started())
2991 Записывает в started значение true
2993 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK && defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
2994   Вызывает do_run(boost::move(args)...)
2995   Ветка препроцессора — #else
2996     Вызывает do_run()
```

<a id="sym-1758225"></a>

## boost::detail::task_base_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3001 · prototype

```
void boost::detail::task_base_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

Явное объявление · строки 3001–3001

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758226"></a>

## boost::detail::task_base_shared_state::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3002 · function

```
void boost::detail::task_base_shared_state::apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST · строки 3002–3021

```
3009 Объявляет — boost::lock_guard<boost::mutex> lk(this->mutex);
3010 Если (started)
3012   Вызывает boost::throw_exception(task_already_started())
3014 Записывает в started значение true
3016 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK && defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3017   Вызывает do_apply(boost::move(args)...)
3018   Ветка препроцессора — #else
3019     Вызывает do_apply()
```

<a id="sym-1758227"></a>

## boost::detail::task_base_shared_state::owner_destroyed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3023 · function

```
void boost::detail::task_base_shared_state::owner_destroyed()
```

AST · строки 3023–3031

```
3025 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
3026 Если (!started)
3028   Записывает в started значение true
3029   Вызывает this->mark_exceptional_finish_internal(boost::copy_exception(boost::broken_promise()), lk)
```

<a id="sym-1758228"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3053 · prototype

```
boost::detail::task_shared_state::task_shared_state(task_shared_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758229"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3056 · function

```
boost::detail::task_shared_state::task_shared_state(F const & f_)
```

AST · строки 3056–3058

```
3056 Инициализирует — : f(f_)
3058 Пустое тело функции.
```

<a id="sym-1758230"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3059 · function

```
boost::detail::task_shared_state::task_shared_state(BOOST_THREAD_RV_REF (F)f_)
```

Границы Ctags · строки 3059–3061

```
3061 Пустое тело функции.
```

<a id="sym-1758231"></a>

## boost::detail::task_shared_state::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3063 · function

```
F boost::detail::task_shared_state::callable()
```

Возвращает результат boost::move с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3063–3066

```
3065 Возвращает boost::move(f)
```

<a id="sym-1758232"></a>

## boost::detail::task_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3069 · function

```
void boost::detail::task_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3069–3087

```
3071 Фрагмент с неоднозначным синтаксисом — try { this->set_value_at_thread_exit(f(boost::move(args)...)); }
3075 Операция — #else
3076 Вложенное определение — void do_apply()
```

<a id="sym-1758233"></a>

## boost::detail::task_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3090 · function

```
void boost::detail::task_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3090–3113

```
3092 Фрагмент с неоднозначным синтаксисом — try { this->mark_finished_with_result(f(boost::move(args)...)); }
3096 Операция — #else
3097 Вложенное определение — void do_run()
```

<a id="sym-1758234"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3133 · prototype

```
boost::detail::task_shared_state::task_shared_state(task_shared_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758235"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3136 · function

```
boost::detail::task_shared_state::task_shared_state(F const & f_)
```

AST · строки 3136–3138

```
3136 Инициализирует — : f(f_)
3138 Пустое тело функции.
```

<a id="sym-1758236"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3139 · function

```
boost::detail::task_shared_state::task_shared_state(BOOST_THREAD_RV_REF (F)f_)
```

Границы Ctags · строки 3139–3141

```
3141 Пустое тело функции.
```

<a id="sym-1758237"></a>

## boost::detail::task_shared_state::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3143 · function

```
F boost::detail::task_shared_state::callable()
```

AST · строки 3143–3146

```
3145 Возвращает f
```

<a id="sym-1758238"></a>

## boost::detail::task_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3149 · function

```
void boost::detail::task_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3149–3167

```
3151 Фрагмент с неоднозначным синтаксисом — try { this->set_value_at_thread_exit(f(boost::move(args)...)); }
3155 Операция — #else
3156 Вложенное определение — void do_apply()
```

<a id="sym-1758239"></a>

## boost::detail::task_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3170 · function

```
void boost::detail::task_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3170–3189

```
3172 Фрагмент с неоднозначным синтаксисом — try { this->mark_finished_with_result(f(boost::move(args)...)); }
3176 Операция — #else
3177 Вложенное определение — void do_run()
```

<a id="sym-1758240"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3211 · prototype

```
boost::detail::task_shared_state::task_shared_state(task_shared_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758241"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3219 · function

```
boost::detail::task_shared_state::task_shared_state(CallableType f_)
```

AST · строки 3219–3221

```
3219 Инициализирует — : f(f_)
3221 Пустое тело функции.
```

<a id="sym-1758242"></a>

## boost::detail::task_shared_state::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3223 · function

```
CallableType boost::detail::task_shared_state::callable()
```

AST · строки 3223–3226

```
3225 Возвращает f
```

<a id="sym-1758243"></a>

## boost::detail::task_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3229 · function

```
void boost::detail::task_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3229–3248

```
3231 Фрагмент с неоднозначным синтаксисом — try { this->set_value_at_thread_exit(f(boost::move(args)...)); }
3235 Операция — #else
3236 Вложенное определение — void do_apply()
```

<a id="sym-1758244"></a>

## boost::detail::task_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3252 · function

```
void boost::detail::task_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3252–3271

```
3254 Фрагмент с неоднозначным синтаксисом — try { this->mark_finished_with_result(f(boost::move(args)...)); }
3258 Операция — #else
3259 Вложенное определение — void do_run()
```

<a id="sym-1758245"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3290 · prototype

```
boost::detail::task_shared_state::task_shared_state(task_shared_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758246"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3298 · function

```
boost::detail::task_shared_state::task_shared_state(CallableType f_)
```

AST · строки 3298–3300

```
3298 Инициализирует — : f(f_)
3300 Пустое тело функции.
```

<a id="sym-1758247"></a>

## boost::detail::task_shared_state::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3302 · function

```
CallableType boost::detail::task_shared_state::callable()
```

Возвращает результат boost::move с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3302–3305

```
3304 Возвращает boost::move(f)
```

<a id="sym-1758248"></a>

## boost::detail::task_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3308 · function

```
void boost::detail::task_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3308–3326

```
3310 Фрагмент с неоднозначным синтаксисом — try { this->set_value_at_thread_exit(f(boost::move(args)...)); }
3314 Операция — #else
3315 Вложенное определение — void do_apply()
```

<a id="sym-1758249"></a>

## boost::detail::task_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3330 · function

```
void boost::detail::task_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3330–3348

```
3332 Фрагмент с неоднозначным синтаксисом — try { this->mark_finished_with_result(f(boost::move(args)...)); }
3336 Операция — #else
3337 Вложенное определение — void do_run()
```

<a id="sym-1758250"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3368 · prototype

```
boost::detail::task_shared_state::task_shared_state(task_shared_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758251"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3372 · function

```
boost::detail::task_shared_state::task_shared_state(F const & f_)
```

AST · строки 3372–3374

```
3372 Инициализирует — : f(f_)
3374 Пустое тело функции.
```

<a id="sym-1758252"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3375 · function

```
boost::detail::task_shared_state::task_shared_state(BOOST_THREAD_RV_REF (F)f_)
```

Границы Ctags · строки 3375–3377

```
3377 Пустое тело функции.
```

<a id="sym-1758253"></a>

## boost::detail::task_shared_state::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3378 · function

```
F boost::detail::task_shared_state::callable()
```

Возвращает результат boost::move с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3378–3381

```
3380 Возвращает boost::move(f)
```

<a id="sym-1758254"></a>

## boost::detail::task_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3383 · function

```
void boost::detail::task_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST · строки 3383–3401

```
3391 Защищённый блок — try
3393   Вызывает f()
3394   Операция — #endif
3395   Вызывает this->set_value_at_thread_exit()
3397   Обработчик исключения — catch(...)
3399     Вызывает this->set_exception_at_thread_exit(current_exception())
```

<a id="sym-1758255"></a>

## boost::detail::task_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3404 · function

```
void boost::detail::task_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST · строки 3404–3422

```
3412 Защищённый блок — try
3414   Вызывает f()
3415   Операция — #endif
3416   Вызывает this->mark_finished_with_result()
3418   Обработчик исключения — catch(...)
3420     Вызывает this->mark_exceptional_finish()
```

<a id="sym-1758256"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3442 · prototype

```
boost::detail::task_shared_state::task_shared_state(task_shared_state &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758257"></a>

## boost::detail::task_shared_state::task_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3450 · function

```
boost::detail::task_shared_state::task_shared_state(CallableType f_)
```

AST · строки 3450–3452

```
3450 Инициализирует — : f(f_)
3452 Пустое тело функции.
```

<a id="sym-1758258"></a>

## boost::detail::task_shared_state::callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3453 · function

```
CallableType boost::detail::task_shared_state::callable()
```

AST · строки 3453–3456

```
3455 Возвращает f
```

<a id="sym-1758259"></a>

## boost::detail::task_shared_state::do_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3458 · function

```
void boost::detail::task_shared_state::do_apply(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST · строки 3458–3476

```
3466 Защищённый блок — try
3468   Вызывает f()
3469   Операция — #endif
3470   Вызывает this->set_value_at_thread_exit()
3472   Обработчик исключения — catch(...)
3474     Вызывает this->set_exception_at_thread_exit(current_exception())
```

<a id="sym-1758260"></a>

## boost::detail::task_shared_state::do_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3479 · function

```
void boost::detail::task_shared_state::do_run(BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST · строки 3479–3497

```
3487 Защищённый блок — try
3489   Вызывает f()
3490   Операция — #endif
3491   Вызывает this->mark_finished_with_result()
3493   Обработчик исключения — catch(...)
3495     Вызывает this->mark_exceptional_finish()
```

<a id="sym-1758261"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3529 · function

```
packaged_task boost::packaged_task::packaged_task()
```

AST · строки 3529–3531

```
3529 Инициализирует — : future_obtained(false)
3531 Пустое тело функции.
```

<a id="sym-1758262"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3538 · function

```
boost::packaged_task::packaged_task(R (* f)(),BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3538–3544

```
3540 Операция — typedef R(*FR)(BOOST_THREAD_FWD_REF(ArgTypes)...);
3541 Операция — typedef detail::task_shared_state<FR,R(ArgTypes...)> task_shared_state_type;
3542 Записывает в task значение task_ptr(new task_shared_state_type(f, boost::move(args)...))
3543 Записывает в future_obtained значение false
```

<a id="sym-1758263"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3546 · function

```
boost::packaged_task::packaged_task(R (* f)())
```

AST · строки 3546–3552

```
3548 Операция — typedef R(*FR)();
3549 Операция — typedef detail::task_shared_state<FR,R()> task_shared_state_type;
3550 Записывает в task значение task_ptr(new task_shared_state_type(f))
3551 Записывает в future_obtained значение false
```

<a id="sym-1758264"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3555 · function

```
boost::packaged_task::packaged_task(R (* f)())
```

AST · строки 3555–3561

```
3557 Операция — typedef R(*FR)();
3558 Операция — typedef detail::task_shared_state<FR,R> task_shared_state_type;
3559 Записывает в task значение task_ptr(new task_shared_state_type(f))
3560 Записывает в future_obtained значение false
```

<a id="sym-1758265"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3566 · function

```
boost::packaged_task::packaged_task(BOOST_THREAD_FWD_REF (F)f,typename boost::disable_if<is_same<typename decay<F>::type,packaged_task>,dummy * >::type=0)
```

AST · строки 3566–3583

```
3570 Операция — typedef typename decay<F>::type FR;
3571 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3572   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3573     Операция — typedef detail::task_shared_state<FR,R(ArgTypes...)> task_shared_state_type;
3574     Ветка препроцессора — #else
3575       Операция — typedef detail::task_shared_state<FR,R()> task_shared_state_type;
3577   Ветка препроцессора — #else
3578     Операция — typedef detail::task_shared_state<FR,R> task_shared_state_type;
3580 Записывает в task значение task_ptr(new task_shared_state_type(boost::forward<F>(f)))
3581 Записывает в future_obtained значение false
```

<a id="sym-1758266"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3587 · function

```
boost::packaged_task::packaged_task(F const & f,typename boost::disable_if<is_same<typename decay<F>::type,packaged_task>,dummy * >::type=0)
```

AST · строки 3587–3602

```
3591 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3592   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3593     Операция — typedef detail::task_shared_state<F,R(ArgTypes...)> task_shared_state_type;
3594     Ветка препроцессора — #else
3595       Операция — typedef detail::task_shared_state<F,R()> task_shared_state_type;
3597   Ветка препроцессора — #else
3598     Операция — typedef detail::task_shared_state<F,R> task_shared_state_type;
3600 Записывает в task значение task_ptr(new task_shared_state_type(f))
3601 Записывает в future_obtained значение false
```

<a id="sym-1758267"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3604 · function

```
boost::packaged_task::packaged_task(BOOST_THREAD_RV_REF (F)f)
```

AST · строки 3604–3620

```
3606 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3607   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3608     Операция — typedef detail::task_shared_state<F,R(ArgTypes...)> task_shared_state_type;
3609     Записывает в task значение task_ptr(new task_shared_state_type(boost::move(f)))
3610     Ветка препроцессора — #else
3611       Операция — typedef detail::task_shared_state<F,R()> task_shared_state_type;
3612       Записывает в task значение task_ptr(new task_shared_state_type(boost::move(f)))
3614   Ветка препроцессора — #else
3615     Операция — typedef detail::task_shared_state<F,R> task_shared_state_type;
3616     Записывает в task значение task_ptr(new task_shared_state_type(boost::move(f)))
3618 Записывает в future_obtained значение false
```

<a id="sym-1758268"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3626 · function

```
boost::packaged_task::packaged_task(boost::allocator_arg_t,Allocator a,R (* f)())
```

AST · строки 3626–3644

```
3628 Операция — typedef R(*FR)();
3629 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3630   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3631     Операция — typedef detail::task_shared_state<FR,R(ArgTypes...)> task_shared_state_type;
3632     Ветка препроцессора — #else
3633       Операция — typedef detail::task_shared_state<FR,R()> task_shared_state_type;
3635   Ветка препроцессора — #else
3636     Операция — typedef detail::task_shared_state<FR,R> task_shared_state_type;
3638 Операция — typedef typename Allocator::template rebind<task_shared_state_type>::other A2;
3639 Объявляет — A2 a2(a);
3640 Операция — typedef thread_detail::allocator_destructor<A2> D;
3642 Записывает в task значение task_ptr(::new(a2.allocate(1)) task_shared_state_type(f), D(a2, 1) )
3643 Записывает в future_obtained значение false
```

<a id="sym-1758269"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3649 · function

```
boost::packaged_task::packaged_task(boost::allocator_arg_t,Allocator a,BOOST_THREAD_FWD_REF (F)f)
```

AST · строки 3649–3668

```
3651 Операция — typedef typename decay<F>::type FR;
3653 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3654   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3655     Операция — typedef detail::task_shared_state<FR,R(ArgTypes...)> task_shared_state_type;
3656     Ветка препроцессора — #else
3657       Операция — typedef detail::task_shared_state<FR,R()> task_shared_state_type;
3659   Ветка препроцессора — #else
3660     Операция — typedef detail::task_shared_state<FR,R> task_shared_state_type;
3662 Операция — typedef typename Allocator::template rebind<task_shared_state_type>::other A2;
3663 Объявляет — A2 a2(a);
3664 Операция — typedef thread_detail::allocator_destructor<A2> D;
3666 Записывает в task значение task_ptr(::new(a2.allocate(1)) task_shared_state_type(boost::forward<F>(f)), D(a2, 1) )
3667 Записывает в future_obtained значение false
```

<a id="sym-1758270"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3671 · function

```
boost::packaged_task::packaged_task(boost::allocator_arg_t,Allocator a,const F & f)
```

AST · строки 3671–3688

```
3673 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3674   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3675     Операция — typedef detail::task_shared_state<F,R(ArgTypes...)> task_shared_state_type;
3676     Ветка препроцессора — #else
3677       Операция — typedef detail::task_shared_state<F,R()> task_shared_state_type;
3679   Ветка препроцессора — #else
3680     Операция — typedef detail::task_shared_state<F,R> task_shared_state_type;
3682 Операция — typedef typename Allocator::template rebind<task_shared_state_type>::other A2;
3683 Объявляет — A2 a2(a);
3684 Операция — typedef thread_detail::allocator_destructor<A2> D;
3686 Записывает в task значение task_ptr(::new(a2.allocate(1)) task_shared_state_type(f), D(a2, 1) )
3687 Записывает в future_obtained значение false
```

<a id="sym-1758271"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3690 · function

```
boost::packaged_task::packaged_task(boost::allocator_arg_t,Allocator a,BOOST_THREAD_RV_REF (F)f)
```

AST · строки 3690–3707

```
3692 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3693   Ветка препроцессора — #if defined(BOOST_THREAD_PROVIDES_VARIADIC_THREAD)
3694     Операция — typedef detail::task_shared_state<F,R(ArgTypes...)> task_shared_state_type;
3695     Ветка препроцессора — #else
3696       Операция — typedef detail::task_shared_state<F,R()> task_shared_state_type;
3698   Ветка препроцессора — #else
3699     Операция — typedef detail::task_shared_state<F,R> task_shared_state_type;
3701 Операция — typedef typename Allocator::template rebind<task_shared_state_type>::other A2;
3702 Объявляет — A2 a2(a);
3703 Операция — typedef thread_detail::allocator_destructor<A2> D;
3705 Записывает в task значение task_ptr(::new(a2.allocate(1)) task_shared_state_type(boost::move(f)), D(a2, 1) )
3706 Записывает в future_obtained значение false
```

<a id="sym-1758272"></a>

## boost::packaged_task::~packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3712 · function

```
boost::packaged_task::~packaged_task()
```

AST · строки 3712–3716

```
3713 Если (task)
3714   Вызывает task->owner_destroyed()
```

<a id="sym-1758273"></a>

## boost::packaged_task::packaged_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3719 · function

```
boost::packaged_task::packaged_task(BOOST_THREAD_RV_REF (packaged_task)other)
```

Границы Ctags · строки 3719–3723

```
3721 Вызывает task.swap(BOOST_THREAD_RV(other).task)
3722 Записывает в BOOST_THREAD_RV(other).future_obtained значение false
```

<a id="sym-1758274"></a>

## boost::packaged_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3724 · function

```
packaged_task & boost::packaged_task::operator =(BOOST_THREAD_RV_REF (packaged_task)other)
```

Границы Ctags · строки 3724–3733

```
3726 Ветка препроцессора — #if ! defined BOOST_NO_CXX11_RVALUE_REFERENCES
3727   Объявляет — packaged_task temp(boost::move(other));
3728   Ветка препроцессора — #else
3729     Объявляет — packaged_task temp(static_cast<BOOST_THREAD_RV_REF(packaged_task)>(other));
3731 Вызывает swap(temp)
3732 Возвращает *this
```

<a id="sym-1758275"></a>

## boost::packaged_task::set_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3736 · function

```
void boost::packaged_task::set_executor(executor_ptr_type aex)
```

AST · строки 3736–3742

```
3738 Если (!valid())
3739   Вызывает boost::throw_exception(task_moved())
3740 Объявляет — boost::lock_guard<boost::mutex> lk(task->mutex);
3741 Вызывает task->set_executor_policy(aex, lk)
```

<a id="sym-1758276"></a>

## boost::packaged_task::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3744 · function

```
void boost::packaged_task::reset()
```

AST · строки 3744–3752

```
3745 Если (!valid())
3746   Вызывает boost::throw_exception(future_error(system::make_error_code(future_errc::no_state)))
3750 Вызывает task->reset()
3751 Записывает в future_obtained значение false
```

<a id="sym-1758277"></a>

## boost::packaged_task::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3754 · function

```
void boost::packaged_task::swap(packaged_task & other)
```

AST · строки 3754–3757

```
3755 Вызывает task.swap(other.task)
3756 Вызывает std::swap(future_obtained,other.future_obtained)
```

<a id="sym-1758278"></a>

## boost::packaged_task::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3758 · function

```
bool boost::packaged_task::valid() const
```

Границы Ctags · строки 3758–3760

```
3759 Возвращает task.get()!=0
```

<a id="sym-1758279"></a>

## boost::packaged_task::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3763 · function

```
BOOST_THREAD_FUTURE<R> boost::packaged_task::get_future()
```

AST · строки 3763–3772

```
3764 Если (!task)
3765   Вызывает boost::throw_exception(task_moved())
3766 Иначе
3766   Если (!future_obtained)
3767     Записывает в future_obtained значение true
3768     Возвращает BOOST_THREAD_FUTURE<R>(task)
3769   Иначе
3770     Вызывает boost::throw_exception(future_already_retrieved())
```

<a id="sym-1758280"></a>

## boost::packaged_task::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3776 · function

```
void boost::packaged_task::operator ()(ArgTypes...args)
```

AST · строки 3776–3781

```
3777 Если (!task)
3778   Вызывает boost::throw_exception(task_moved())
3780 Вызывает task->run(boost::move(args)...)
```

<a id="sym-1758281"></a>

## boost::packaged_task::make_ready_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3782 · function

```
void boost::packaged_task::make_ready_at_thread_exit(ArgTypes...args)
```

AST · строки 3782–3790

```
3783 Если (!task)
3784   Вызывает boost::throw_exception(task_moved())
3786 Если (task->has_value())
3787   Вызывает boost::throw_exception(promise_already_satisfied())
3789 Вызывает task->apply(boost::move(args)...)
```

<a id="sym-1758282"></a>

## boost::packaged_task::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3792 · function

```
void boost::packaged_task::operator ()()
```

AST · строки 3792–3797

```
3793 Если (!task)
3794   Вызывает boost::throw_exception(task_moved())
3796 Вызывает task->run()
```

<a id="sym-1758283"></a>

## boost::packaged_task::make_ready_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3798 · function

```
void boost::packaged_task::make_ready_at_thread_exit()
```

AST · строки 3798–3804

```
3799 Если (!task)
3800   Вызывает boost::throw_exception(task_moved())
3802 Если (task->has_value())
3802   Вызывает boost::throw_exception(promise_already_satisfied())
3803 Вызывает task->apply()
```

<a id="sym-1758284"></a>

## boost::packaged_task::set_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3807 · function

```
void boost::packaged_task::set_wait_callback(F f)
```

Передаёт управление task->set_wait_callback с аргументами f,this. Сам вызов записан как отдельная инструкция.

AST · строки 3807–3809

```
3808 Вызывает task->set_wait_callback(f,this)
```

<a id="sym-1758285"></a>

## boost::detail::make_future_deferred_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3838 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_deferred_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

Границы Ctags · строки 3838–3842

```
3839 Объявляет — shared_ptr<future_deferred_shared_state<Rp, Fp> > h(new future_deferred_shared_state<Rp, Fp>(boost::forward<Fp>(f)));
3841 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758286"></a>

## boost::detail::make_future_async_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3849 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_async_shared_state(BOOST_THREAD_FWD_REF (Fp)f)
```

Границы Ctags · строки 3849–3854

```
3850 Объявляет — shared_ptr<future_async_shared_state<Rp, Fp> > h(new future_async_shared_state<Rp, Fp>());
3852 Вызывает h->init(boost::forward<Fp>(f))
3853 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758287"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3867 · function

```
BOOST_THREAD_FUTURE<R> boost::async(launch policy,R (* f)(BOOST_THREAD_FWD_REF (ArgTypes)...),BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

AST с фрагментами · строки 3867–3891

```
3868 Операция — typedef R(*F)(BOOST_THREAD_FWD_REF(ArgTypes)...);
3869 Операция — typedef detail::invoker<typename decay<F>::type, typename decay<ArgTypes>::type...> BF;
3870 Операция — typedef typename BF::result_type Rp;
3872 Если (underlying_cast<int>(policy) & int(launch::async))
3873   Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_async_shared_state<Rp>( BF( f , thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) ))
3879 Иначе
3879   Если (underlying_cast<int>(policy) & int(launch::deferred))
3880     Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_deferred_shared_state<Rp>( BF( f , thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) ))
3886   Иначе
3887     Вызывает std::terminate()
```

<a id="sym-1758288"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3897 · function

```
BOOST_THREAD_FUTURE<R> boost::async(launch policy,R (* f)())
```

AST · строки 3897–3919

```
3898 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3899   Операция — typedef packaged_task<R()> packaged_task_type;
3900   Ветка препроцессора — #else
3901     Операция — typedef packaged_task<R> packaged_task_type;
3904 Если (underlying_cast<int>(policy) & int(launch::async))
3905   Объявляет — packaged_task_type pt( f );
3906   Объявляет — BOOST_THREAD_FUTURE<R> ret = BOOST_THREAD_MAKE_RV_REF(pt.get_future());
3907   Вызывает ret.set_async()
3908   Вызывает boost::thread( boost::move(pt) ).detach()
3909   Возвращает ::boost::move(ret)
3910 Иначе
3910   Если (underlying_cast<int>(policy) & int(launch::deferred))
3911     Вызывает std::terminate()
3914   Иначе
3915     Вызывает std::terminate()
```

<a id="sym-1758289"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3929 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type (typename decay<ArgTypes>::type...)>::type> boost::async(launch policy,BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

AST · строки 3929–3952

```
3930 Операция — typedef detail::invoker<typename decay<F>::type, typename decay<ArgTypes>::type...> BF;
3931 Операция — typedef typename BF::result_type Rp;
3933 Если (underlying_cast<int>(policy) & int(launch::async))
3934   Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_async_shared_state<Rp>( BF( thread_detail::decay_copy(boost::forward<F>(f)) , thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) ))
3940 Иначе
3940   Если (underlying_cast<int>(policy) & int(launch::deferred))
3941     Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_deferred_shared_state<Rp>( BF( thread_detail::decay_copy(boost::forward<F>(f)) , thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) ))
3947   Иначе
3948     Вызывает std::terminate()
```

<a id="sym-1758290"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 3958 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type ()>::type> boost::async(launch policy,BOOST_THREAD_FWD_REF (F)f)
```

AST · строки 3958–3986

```
3959 Операция — typedef typename boost::result_of<typename decay<F>::type()>::type R;
3960 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3961   Операция — typedef packaged_task<R()> packaged_task_type;
3962   Ветка препроцессора — #else // defined BOOST_THREAD_PROVIDES_SIGNATURE_PACKAGED_TASK
3963     Операция — typedef packaged_task<R> packaged_task_type;
3966 Если (underlying_cast<int>(policy) & int(launch::async))
3967   Объявляет — packaged_task_type pt( boost::forward<F>(f) );
3968   Объявляет — BOOST_THREAD_FUTURE<R> ret = pt.get_future();
3969   Вызывает ret.set_async()
3970   Вызывает boost::thread( boost::move(pt) ).detach()
3971   Возвращает ::boost::move(ret)
3972 Иначе
3972   Если (underlying_cast<int>(policy) & int(launch::deferred))
3973     Вызывает std::terminate()
3981   Иначе
3982     Вызывает std::terminate()
```

<a id="sym-1758291"></a>

## boost::detail::shared_state_nullary_task::shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4004 · function

```
boost::detail::shared_state_nullary_task::shared_state_nullary_task(storage_type st,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 4004–4006

```
4005 Инициализирует — : that(st), f_(boost::move(f))
4006 Пустое тело функции.
```

<a id="sym-1758292"></a>

## boost::detail::shared_state_nullary_task::shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4010 · function

```
shared_state_nullary_task boost::detail::shared_state_nullary_task::shared_state_nullary_task(shared_state_nullary_task const & x)
```

AST · строки 4010–4012

```
4011 Инициализирует — : that(x.that), f_(x.f_)
4012 Пустое тело функции.
```

<a id="sym-1758293"></a>

## boost::detail::shared_state_nullary_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4013 · function

```
shared_state_nullary_task & boost::detail::shared_state_nullary_task::operator =(BOOST_THREAD_COPY_ASSIGN_REF (shared_state_nullary_task)x)
```

Границы Ctags · строки 4013–4020

```
4015 Если (this != &x)
4016   Записывает в that значение x.that
4017   Записывает в f_ значение x.f_
4019 Возвращает *this
```

<a id="sym-1758294"></a>

## boost::detail::shared_state_nullary_task::shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4022 · function

```
boost::detail::shared_state_nullary_task::shared_state_nullary_task(BOOST_THREAD_RV_REF (shared_state_nullary_task)x)
```

Передаёт управление x.that.reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4022–4026

```
4025 Вызывает x.that.reset()
```

<a id="sym-1758295"></a>

## boost::detail::shared_state_nullary_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4027 · function

```
shared_state_nullary_task & boost::detail::shared_state_nullary_task::operator =(BOOST_THREAD_RV_REF (shared_state_nullary_task)x)
```

Границы Ctags · строки 4027–4035

```
4029 Если (this != &x)
4030   Записывает в that значение x.that
4031   Записывает в f_ значение boost::move(x.f_)
4032   Вызывает x.that.reset()
4034 Возвращает *this
```

<a id="sym-1758296"></a>

## boost::detail::shared_state_nullary_task::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4037 · function

```
void boost::detail::shared_state_nullary_task::operator ()()
```

AST · строки 4037–4044

```
4038 Объявляет — shared_ptr<shared_state<Rp> > that_ = static_pointer_cast<shared_state<Rp> >(that);
4039 Защищённый блок — try
4040   Вызывает that_->mark_finished_with_result(f_())
4041   Обработчик исключения — catch(...)
4042     Вызывает that_->mark_exceptional_finish()
```

<a id="sym-1758297"></a>

## boost::detail::shared_state_nullary_task::~shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4045 · function

```
boost::detail::shared_state_nullary_task::~shared_state_nullary_task()
```

AST · строки 4045–4047

```
4046 Пустое тело функции.
```

<a id="sym-1758298"></a>

## boost::detail::shared_state_nullary_task::shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4057 · function

```
boost::detail::shared_state_nullary_task::shared_state_nullary_task(storage_type st,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 4057–4059

```
4058 Инициализирует — : that(st), f_(boost::move(f))
4059 Пустое тело функции.
```

<a id="sym-1758299"></a>

## boost::detail::shared_state_nullary_task::shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4063 · function

```
shared_state_nullary_task boost::detail::shared_state_nullary_task::shared_state_nullary_task(shared_state_nullary_task const & x)
```

AST · строки 4063–4065

```
4064 Инициализирует — : that(x.that), f_(x.f_)
4065 Пустое тело функции.
```

<a id="sym-1758300"></a>

## boost::detail::shared_state_nullary_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4066 · function

```
shared_state_nullary_task & boost::detail::shared_state_nullary_task::operator =(BOOST_THREAD_COPY_ASSIGN_REF (shared_state_nullary_task)x)
```

Границы Ctags · строки 4066–4073

```
4068 Если (this != &x)
4069   Записывает в that значение x.that
4070   Записывает в f_ значение x.f_
4072 Возвращает *this
```

<a id="sym-1758301"></a>

## boost::detail::shared_state_nullary_task::shared_state_nullary_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4075 · function

```
boost::detail::shared_state_nullary_task::shared_state_nullary_task(BOOST_THREAD_RV_REF (shared_state_nullary_task)x)
```

Передаёт управление x.that.reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4075–4079

```
4078 Вызывает x.that.reset()
```

<a id="sym-1758302"></a>

## boost::detail::shared_state_nullary_task::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4080 · function

```
shared_state_nullary_task & boost::detail::shared_state_nullary_task::operator =(BOOST_THREAD_RV_REF (shared_state_nullary_task)x)
```

Границы Ctags · строки 4080–4087

```
4081 Если (this != &x)
4082   Записывает в that значение x.that
4083   Записывает в f_ значение boost::move(x.f_)
4084   Вызывает x.that.reset()
4086 Возвращает *this
```

<a id="sym-1758303"></a>

## boost::detail::shared_state_nullary_task::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4089 · function

```
void boost::detail::shared_state_nullary_task::operator ()()
```

AST · строки 4089–4097

```
4090 Объявляет — shared_ptr<shared_state<void> > that_ = static_pointer_cast<shared_state<void> >(that);
4091 Защищённый блок — try
4092   Вызывает f_()
4093   Вызывает that_->mark_finished_with_result()
4094   Обработчик исключения — catch(...)
4095     Вызывает that_->mark_exceptional_finish()
```

<a id="sym-1758304"></a>

## boost::detail::future_executor_shared_state::future_executor_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4113 · function

```
boost::detail::future_executor_shared_state::future_executor_shared_state()
```

AST · строки 4113–4114

```
4113 Пустое тело функции.
```

<a id="sym-1758305"></a>

## boost::detail::future_executor_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4117 · function

```
void boost::detail::future_executor_shared_state::init(Executor & ex,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 4117–4123

```
4119 Операция — typedef typename decay<Fp>::type Cont;
4120 Вызывает this->set_executor_policy(executor_ptr_type(new executor_ref<Executor>(ex)))
4121 Объявляет — shared_state_nullary_task<Rp,Cont> t(this->shared_from_this(), boost::forward<Fp>(f));
4122 Вызывает ex.submit(boost::move(t))
```

<a id="sym-1758306"></a>

## boost::detail::future_executor_shared_state::~future_executor_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4125 · function

```
boost::detail::future_executor_shared_state::~future_executor_shared_state()
```

AST · строки 4125–4125

```
4125 Пустое тело функции.
```

<a id="sym-1758307"></a>

## boost::detail::make_future_executor_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4133 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_executor_shared_state(Executor & ex,BOOST_THREAD_FWD_REF (Fp)f)
```

AST · строки 4133–4138

```
4134 Объявляет — shared_ptr<future_executor_shared_state<Rp> > h(new future_executor_shared_state<Rp>());
4136 Вызывает h->init(ex, boost::forward<Fp>(f))
4137 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758308"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4154 · function

```
BOOST_THREAD_FUTURE<R> boost::async(Executor & ex,R (* f)(BOOST_THREAD_FWD_REF (ArgTypes)...),BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

Границы Ctags с фрагментами · строки 4154–4165

```
4155 Операция — typedef R(*F)(BOOST_THREAD_FWD_REF(ArgTypes)...);
4156 Операция — typedef detail::invoker<typename decay<F>::type, typename decay<ArgTypes>::type...> BF;
4157 Операция — typedef typename BF::result_type Rp;
4159 Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_executor_shared_state<Rp>(ex, BF( f , thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) ))
```

<a id="sym-1758309"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4172 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type (typename decay<ArgTypes>::type...)>::type> boost::async(Executor & ex,BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

AST · строки 4172–4182

```
4173 Операция — typedef detail::invoker<typename decay<F>::type, typename decay<ArgTypes>::type...> BF;
4174 Операция — typedef typename BF::result_type Rp;
4176 Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_executor_shared_state<Rp>(ex, BF( thread_detail::decay_copy(boost::forward<F>(f)) , thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) ))
```

<a id="sym-1758310"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4189 · function

```
BOOST_THREAD_FUTURE<R> boost::async(Executor & ex,R (* f)())
```

AST · строки 4189–4199

```
4190 Операция — typedef R(*F)();
4191 Операция — typedef detail::invoker<F> BF;
4192 Операция — typedef typename BF::result_type Rp;
4194 Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_executor_shared_state<Rp>(ex, BF( f ) ))
```

<a id="sym-1758311"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4203 · function

```
BOOST_THREAD_FUTURE<R> boost::async(Executor & ex,R (* f)(BOOST_THREAD_FWD_REF (A1)),BOOST_THREAD_FWD_REF (A1)a1)
```

Границы Ctags · строки 4203–4214

```
4204 Операция — typedef R(*F)(BOOST_THREAD_FWD_REF(A1));
4205 Операция — typedef detail::invoker<F, typename decay<A1>::type> BF;
4206 Операция — typedef typename BF::result_type Rp;
4208 Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_executor_shared_state<Rp>(ex, BF( f , thread_detail::decay_copy(boost::forward<A1>(a1)) ) ))
```

<a id="sym-1758312"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4219 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type ()>::type> boost::async(Executor & ex,BOOST_THREAD_FWD_REF (F)f)
```

AST · строки 4219–4228

```
4220 Операция — typedef detail::invoker<typename decay<F>::type> BF;
4221 Операция — typedef typename BF::result_type Rp;
4223 Возвращает boost::detail::make_future_executor_shared_state<Rp>(ex, BF( thread_detail::decay_copy(boost::forward<F>(f)) ) )
```

<a id="sym-1758313"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4234 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type (typename decay<A1>::type)>::type> boost::async(Executor & ex,BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (A1)a1)
```

AST · строки 4234–4244

```
4235 Операция — typedef detail::invoker<typename decay<F>::type, typename decay<A1>::type> BF;
4236 Операция — typedef typename BF::result_type Rp;
4238 Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_executor_shared_state<Rp>(ex, BF( thread_detail::decay_copy(boost::forward<F>(f)) , thread_detail::decay_copy(boost::forward<A1>(a1)) ) ))
```

<a id="sym-1758314"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4250 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type (typename decay<A1>::type,typename decay<A2>::type)>::type> boost::async(Executor & ex,BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (A1)a1,BOOST_THREAD_FWD_REF (A2)a2)
```

AST · строки 4250–4261

```
4251 Операция — typedef detail::invoker<typename decay<F>::type, typename decay<A1>::type, typename decay<A2>::type> BF;
4252 Операция — typedef typename BF::result_type Rp;
4254 Возвращает BOOST_THREAD_MAKE_RV_REF(boost::detail::make_future_executor_shared_state<Rp>(ex, BF( thread_detail::decay_copy(boost::forward<F>(f)) , thread_detail::decay_copy(boost::forward<A1>(a1)) , thread_detail::decay_copy(boost::forward<A2>(a2)) ) ))
```

<a id="sym-1758315"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4275 · function

```
BOOST_THREAD_FUTURE<R> boost::async(R (* f)(BOOST_THREAD_FWD_REF (ArgTypes)...),BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

Границы Ctags · строки 4275–4277

```
4276 Возвращает BOOST_THREAD_MAKE_RV_REF(async(launch(launch::any), f, boost::forward<ArgTypes>(args)...))
```

<a id="sym-1758316"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4281 · function

```
BOOST_THREAD_FUTURE<R> boost::async(R (* f)())
```

AST · строки 4281–4283

```
4282 Возвращает BOOST_THREAD_MAKE_RV_REF(async(launch(launch::any), f))
```

<a id="sym-1758317"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4292 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<typename decay<F>::type (typename decay<ArgTypes>::type...)>::type> boost::async(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (ArgTypes)...args)
```

Границы Ctags · строки 4292–4294

```
4293 Возвращает BOOST_THREAD_MAKE_RV_REF(async(launch(launch::any), boost::forward<F>(f), boost::forward<ArgTypes>(args)...))
```

<a id="sym-1758318"></a>

## boost::async

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4298 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F ()>::type> boost::async(BOOST_THREAD_FWD_REF (F)f)
```

Границы Ctags · строки 4298–4300

```
4299 Возвращает BOOST_THREAD_MAKE_RV_REF(async(launch(launch::any), boost::forward<F>(f)))
```

<a id="sym-1758319"></a>

## boost::make_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4307 · function

```
BOOST_THREAD_FUTURE<typename decay<T>::type> boost::make_future(BOOST_THREAD_FWD_REF (T)value)
```

AST · строки 4307–4312

```
4308 Операция — typedef typename decay<T>::type future_value_type;
4309 Объявляет — promise<future_value_type> p;
4310 Вызывает p.set_value(boost::forward<future_value_type>(value))
4311 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758320"></a>

## boost::make_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4315 · function

```
BOOST_THREAD_FUTURE<void> boost::make_future()
```

AST · строки 4315–4319

```
4316 Объявляет — promise<void> p;
4317 Вызывает p.set_value()
4318 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758321"></a>

## boost::make_ready_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4363 · function

```
BOOST_THREAD_FUTURE<typename detail::deduced_type<T>::type> boost::make_ready_future(BOOST_THREAD_FWD_REF (T)value)
```

AST · строки 4363–4368

```
4364 Операция — typedef typename detail::deduced_type<T>::type future_value_type;
4365 Объявляет — promise<future_value_type> p;
4366 Вызывает p.set_value(boost::forward<T>(value))
4367 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758322"></a>

## boost::make_ready_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4372 · function

```
BOOST_THREAD_FUTURE<T> boost::make_ready_future(typename remove_reference<T>::type & x)
```

AST · строки 4372–4377

```
4374 Объявляет — promise<T> p;
4375 Вызывает p.set_value(x)
4376 Возвращает p.get_future()
```

<a id="sym-1758323"></a>

## boost::make_ready_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4380 · function

```
BOOST_THREAD_FUTURE<T> boost::make_ready_future(BOOST_THREAD_FWD_REF (typename remove_reference<T>::type)x)
```

AST · строки 4380–4385

```
4382 Объявляет — promise<T> p;
4383 Вызывает p.set_value(forward<typename remove_reference<T>::type>(x))
4384 Возвращает p.get_future()
```

<a id="sym-1758324"></a>

## boost::make_ready_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4390 · function

```
BOOST_THREAD_FUTURE<T> boost::make_ready_future(Args &&...args)
```

AST · строки 4390–4396

```
4392 Объявляет — promise<T> p;
4393 Вызывает p.emplace(forward<Args>(args)...)
4394 Возвращает p.get_future()
```

<a id="sym-1758325"></a>

## boost::make_ready_no_decay_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4400 · function

```
BOOST_THREAD_FUTURE<T> boost::make_ready_no_decay_future(T1 value)
```

AST · строки 4400–4405

```
4401 Операция — typedef T future_value_type;
4402 Объявляет — promise<future_value_type> p;
4403 Вызывает p.set_value(value)
4404 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758326"></a>

## boost::make_ready_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4408 · function

```
BOOST_THREAD_FUTURE<void> boost::make_ready_future()
```

AST · строки 4408–4412

```
4409 Объявляет — promise<void> p;
4410 Вызывает p.set_value()
4411 Возвращает p.get_future()
```

<a id="sym-1758327"></a>

## boost::make_exceptional_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4417 · function

```
BOOST_THREAD_FUTURE<T> boost::make_exceptional_future(exception_ptr ex)
```

AST · строки 4417–4421

```
4418 Объявляет — promise<T> p;
4419 Вызывает p.set_exception(ex)
4420 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758328"></a>

## boost::make_exceptional_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4424 · function

```
BOOST_THREAD_FUTURE<T> boost::make_exceptional_future(E ex)
```

AST · строки 4424–4428

```
4425 Объявляет — promise<T> p;
4426 Вызывает p.set_exception(boost::copy_exception(ex))
4427 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758329"></a>

## boost::make_exceptional_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4431 · function

```
BOOST_THREAD_FUTURE<T> boost::make_exceptional_future()
```

AST · строки 4431–4435

```
4432 Объявляет — promise<T> p;
4433 Вызывает p.set_exception(boost::current_exception())
4434 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future())
```

<a id="sym-1758330"></a>

## boost::make_ready_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4437 · function

```
BOOST_THREAD_FUTURE<T> boost::make_ready_future(exception_ptr ex)
```

AST · строки 4437–4439

```
4438 Возвращает make_exceptional_future<T>(ex)
```

<a id="sym-1758331"></a>

## boost::make_shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4459 · function

```
shared_future<typename decay<T>::type> boost::make_shared_future(BOOST_THREAD_FWD_REF (T)value)
```

AST · строки 4459–4464

```
4460 Операция — typedef typename decay<T>::type future_type;
4461 Объявляет — promise<future_type> p;
4462 Вызывает p.set_value(boost::forward<T>(value))
4463 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future().share())
```

<a id="sym-1758332"></a>

## boost::make_shared_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4466 · function

```
shared_future<void> boost::make_shared_future()
```

AST · строки 4466–4469

```
4467 Объявляет — promise<void> p;
4468 Возвращает BOOST_THREAD_MAKE_RV_REF(p.get_future().share())
```

<a id="sym-1758333"></a>

## boost::detail::continuation_shared_state::continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4488 · function

```
boost::detail::continuation_shared_state::continuation_shared_state(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

Границы Ctags · строки 4488–4492

```
4491 Пустое тело функции.
```

<a id="sym-1758334"></a>

## boost::detail::continuation_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4494 · function

```
void boost::detail::continuation_shared_state::init(boost::unique_lock<boost::mutex> & lock)
```

AST · строки 4494–4497

```
4496 Вызывает parent.future_->set_continuation_ptr(this->shared_from_this(), lock)
```

<a id="sym-1758335"></a>

## boost::detail::continuation_shared_state::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4499 · function

```
void boost::detail::continuation_shared_state::call()
```

AST · строки 4499–4507

```
4500 Защищённый блок — try
4501   Вызывает this->mark_finished_with_result(this->continuation(boost::move(this->parent)))
4502   Обработчик исключения — catch(...)
4503     Вызывает this->mark_exceptional_finish()
4506 Записывает в this->parent значение F()
```

<a id="sym-1758336"></a>

## boost::detail::continuation_shared_state::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4509 · function

```
void boost::detail::continuation_shared_state::call(boost::unique_lock<boost::mutex> & lck)
```

AST · строки 4509–4530

```
4510 Защищённый блок — try
4511   Объявляет — relocker relock(lck);
4515   Объявляет — Rp res = this->continuation(boost::move(this->parent));
4518   Записывает в this->parent значение F()
4520   Вызывает relock.lock()
4522   Вызывает this->mark_finished_with_result_internal(boost::move(res), lck)
4523   Обработчик исключения — catch (...)
4524     Вызывает this->mark_exceptional_finish_internal(current_exception(), lck)
4527     Объявляет — relocker relock(lck);
4528     Записывает в this->parent значение F()
```

<a id="sym-1758337"></a>

## boost::detail::continuation_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4532 · function

```
void boost::detail::continuation_shared_state::run(shared_ptr<boost::detail::shared_state_base> that_)
```

AST · строки 4532–4536

```
4534 Объявляет — continuation_shared_state* that = static_cast<continuation_shared_state*>(that_.get());
4535 Вызывает that->call()
```

<a id="sym-1758338"></a>

## boost::detail::continuation_shared_state::~continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4538 · function

```
boost::detail::continuation_shared_state::~continuation_shared_state()
```

AST · строки 4538–4538

```
4538 Пустое тело функции.
```

<a id="sym-1758339"></a>

## boost::detail::continuation_shared_state::continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4548 · function

```
boost::detail::continuation_shared_state::continuation_shared_state(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

Границы Ctags · строки 4548–4552

```
4551 Пустое тело функции.
```

<a id="sym-1758340"></a>

## boost::detail::continuation_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4554 · function

```
void boost::detail::continuation_shared_state::init(boost::unique_lock<boost::mutex> & lock)
```

AST · строки 4554–4557

```
4556 Вызывает parent.future_->set_continuation_ptr(this->shared_from_this(), lock)
```

<a id="sym-1758341"></a>

## boost::detail::continuation_shared_state::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4559 · function

```
void boost::detail::continuation_shared_state::call()
```

AST · строки 4559–4569

```
4561 Защищённый блок — try
4562   Вызывает this->continuation(boost::move(this->parent))
4563   Вызывает this->mark_finished_with_result()
4564   Обработчик исключения — catch(...)
4565     Вызывает this->mark_exceptional_finish()
4568 Записывает в this->parent значение F()
```

<a id="sym-1758342"></a>

## boost::detail::continuation_shared_state::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4571 · function

```
void boost::detail::continuation_shared_state::call(boost::unique_lock<boost::mutex> & lck)
```

AST · строки 4571–4590

```
4572 Защищённый блок — try
4574   Объявляет — relocker relock(lck);
4577   Вызывает this->continuation(boost::move(this->parent))
4580   Записывает в this->parent значение F()
4582   Вызывает this->mark_finished_with_result_internal(lck)
4583   Обработчик исключения — catch (...)
4584     Вызывает this->mark_exceptional_finish_internal(current_exception(), lck)
4587     Объявляет — relocker relock(lck);
4588     Записывает в this->parent значение F()
```

<a id="sym-1758343"></a>

## boost::detail::continuation_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4592 · function

```
void boost::detail::continuation_shared_state::run(shared_ptr<boost::detail::shared_state_base> that_)
```

AST · строки 4592–4596

```
4594 Объявляет — continuation_shared_state* that = static_cast<continuation_shared_state*>(that_.get());
4595 Вызывает that->call()
```

<a id="sym-1758344"></a>

## boost::detail::continuation_shared_state::~continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4598 · function

```
boost::detail::continuation_shared_state::~continuation_shared_state()
```

AST · строки 4598–4598

```
4598 Пустое тело функции.
```

<a id="sym-1758345"></a>

## boost::detail::future_async_continuation_shared_state::future_async_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4609 · function

```
boost::detail::future_async_continuation_shared_state::future_async_continuation_shared_state(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

Границы Ctags · строки 4609–4611

```
4611 Пустое тело функции.
```

<a id="sym-1758346"></a>

## boost::detail::future_async_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4613 · function

```
void boost::detail::future_async_continuation_shared_state::launch_continuation()
```

AST · строки 4613–4620

```
4614 Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_BLOCKING
4615   Объявляет — boost::lock_guard<boost::mutex> lk(this->mutex);
4616   Записывает в this->thr_ значение boost::thread(&future_async_continuation_shared_state::run, static_shared_from_this(this))
4617   Ветка препроцессора — #else
4618     Вызывает boost::thread(&base_type::run, static_shared_from_this(this)).detach()
```

<a id="sym-1758347"></a>

## boost::detail::future_sync_continuation_shared_state::future_sync_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4632 · function

```
boost::detail::future_sync_continuation_shared_state::future_sync_continuation_shared_state(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

Границы Ctags · строки 4632–4634

```
4634 Пустое тело функции.
```

<a id="sym-1758348"></a>

## boost::detail::future_sync_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4636 · function

```
void boost::detail::future_sync_continuation_shared_state::launch_continuation()
```

Передаёт управление this->call без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4636–4638

```
4637 Вызывает this->call()
```

<a id="sym-1758349"></a>

## boost::detail::run_it::run_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4653 · function

```
run_it boost::detail::run_it::run_it(run_it const & x)
```

AST · строки 4653–4655

```
4654 Инициализирует — : that_(x.that_)
4655 Пустое тело функции.
```

<a id="sym-1758350"></a>

## boost::detail::run_it::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4656 · function

```
run_it & boost::detail::run_it::operator =(BOOST_THREAD_COPY_ASSIGN_REF (run_it)x)
```

Границы Ctags · строки 4656–4662

```
4658 Если (this != &x)
4659   Записывает в that_ значение x.that_
4661 Возвращает *this
```

<a id="sym-1758351"></a>

## boost::detail::run_it::run_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4664 · function

```
boost::detail::run_it::run_it(BOOST_THREAD_RV_REF (run_it)x)
```

Передаёт управление x.that_.reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4664–4668

```
4667 Вызывает x.that_.reset()
```

<a id="sym-1758352"></a>

## boost::detail::run_it::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4669 · function

```
run_it & boost::detail::run_it::operator =(BOOST_THREAD_RV_REF (run_it)x)
```

Границы Ctags · строки 4669–4675

```
4670 Если (this != &x)
4671   Записывает в that_ значение x.that_
4672   Вызывает x.that_.reset()
4674 Возвращает *this
```

<a id="sym-1758353"></a>

## boost::detail::run_it::run_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4677 · function

```
boost::detail::run_it::run_it(shared_ptr<FutureExecutorContinuationSharedState> that)
```

AST · строки 4677–4677

```
4677 Инициализирует — : that_ (that)
4677 Пустое тело функции.
```

<a id="sym-1758354"></a>

## boost::detail::run_it::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4679 · function

```
void boost::detail::run_it::operator ()()
```

Передаёт управление that_->run с аргументами that_. Сам вызов записан как отдельная инструкция.

AST · строки 4679–4682

```
4681 Вызывает that_->run(that_)
```

<a id="sym-1758355"></a>

## boost::detail::future_executor_continuation_shared_state::future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4696 · function

```
boost::detail::future_executor_continuation_shared_state::future_executor_continuation_shared_state(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

Границы Ctags · строки 4696–4699

```
4698 Пустое тело функции.
```

<a id="sym-1758356"></a>

## boost::detail::future_executor_continuation_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4702 · function

```
void boost::detail::future_executor_continuation_shared_state::init(boost::unique_lock<boost::mutex> & lk,Ex & ex)
```

AST · строки 4702–4706

```
4704 Вызывает this->set_executor_policy(executor_ptr_type(new executor_ref<Ex>(ex)), lk)
4705 Вызывает this->base_type::init(lk)
```

<a id="sym-1758357"></a>

## boost::detail::future_executor_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4708 · function

```
void boost::detail::future_executor_continuation_shared_state::launch_continuation()
```

AST · строки 4708–4711

```
4709 Объявляет — run_it<base_type> fct(static_shared_from_this(this));
4710 Вызывает this->get_executor()->submit(boost::move(fct))
```

<a id="sym-1758358"></a>

## boost::detail::future_executor_continuation_shared_state::~future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4713 · function

```
boost::detail::future_executor_continuation_shared_state::~future_executor_continuation_shared_state()
```

AST · строки 4713–4713

```
4713 Пустое тело функции.
```

<a id="sym-1758359"></a>

## boost::detail::shared_future_async_continuation_shared_state::shared_future_async_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4727 · function

```
boost::detail::shared_future_async_continuation_shared_state::shared_future_async_continuation_shared_state(F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4727–4730

```
4728 Инициализирует — : base_type(boost::move(f), boost::forward<Fp>(c))
4729 Пустое тело функции.
```

<a id="sym-1758360"></a>

## boost::detail::shared_future_async_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4732 · function

```
void boost::detail::shared_future_async_continuation_shared_state::launch_continuation()
```

AST · строки 4732–4739

```
4733 Ветка препроцессора — #if defined BOOST_THREAD_FUTURE_BLOCKING
4734   Объявляет — boost::lock_guard<boost::mutex> lk(this->mutex);
4735   Записывает в this->thr_ значение boost::thread(&base_type::run, static_shared_from_this(this))
4736   Ветка препроцессора — #else
4737     Вызывает boost::thread(&base_type::run, static_shared_from_this(this)).detach()
```

<a id="sym-1758361"></a>

## boost::detail::shared_future_sync_continuation_shared_state::shared_future_sync_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4752 · function

```
boost::detail::shared_future_sync_continuation_shared_state::shared_future_sync_continuation_shared_state(F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4752–4755

```
4753 Инициализирует — : base_type(boost::move(f), boost::forward<Fp>(c))
4754 Пустое тело функции.
```

<a id="sym-1758362"></a>

## boost::detail::shared_future_sync_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4757 · function

```
void boost::detail::shared_future_sync_continuation_shared_state::launch_continuation()
```

Передаёт управление this->call без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4757–4759

```
4758 Вызывает this->call()
```

<a id="sym-1758363"></a>

## boost::detail::shared_future_executor_continuation_shared_state::shared_future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4775 · function

```
boost::detail::shared_future_executor_continuation_shared_state::shared_future_executor_continuation_shared_state(F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4775–4778

```
4776 Инициализирует — : base_type(boost::move(f), boost::forward<Fp>(c))
4777 Пустое тело функции.
```

<a id="sym-1758364"></a>

## boost::detail::shared_future_executor_continuation_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4781 · function

```
void boost::detail::shared_future_executor_continuation_shared_state::init(boost::unique_lock<boost::mutex> & lk,Ex & ex)
```

AST · строки 4781–4785

```
4783 Вызывает this->set_executor_policy(executor_ptr_type(new executor_ref<Ex>(ex)), lk)
4784 Вызывает this->base_type::init(lk)
```

<a id="sym-1758365"></a>

## boost::detail::shared_future_executor_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4787 · function

```
void boost::detail::shared_future_executor_continuation_shared_state::launch_continuation()
```

AST · строки 4787–4790

```
4788 Объявляет — run_it<base_type> fct(static_shared_from_this(this));
4789 Вызывает this->get_executor()->submit(boost::move(fct))
```

<a id="sym-1758366"></a>

## boost::detail::shared_future_executor_continuation_shared_state::~shared_future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4792 · function

```
boost::detail::shared_future_executor_continuation_shared_state::~shared_future_executor_continuation_shared_state()
```

AST · строки 4792–4792

```
4792 Пустое тело функции.
```

<a id="sym-1758367"></a>

## boost::detail::future_deferred_continuation_shared_state::future_deferred_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4804 · function

```
boost::detail::future_deferred_continuation_shared_state::future_deferred_continuation_shared_state(BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

Передаёт управление this->set_deferred без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4804–4808

```
4807 Вызывает this->set_deferred()
```

<a id="sym-1758368"></a>

## boost::detail::future_deferred_continuation_shared_state::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4810 · function

```
void boost::detail::future_deferred_continuation_shared_state::execute(boost::unique_lock<boost::mutex> & lk)
```

AST · строки 4810–4813

```
4811 Вызывает this->parent.wait()
4812 Вызывает this->call(lk)
```

<a id="sym-1758369"></a>

## boost::detail::future_deferred_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4815 · function

```
void boost::detail::future_deferred_continuation_shared_state::launch_continuation()
```

AST · строки 4815–4815

```
4815 Пустое тело функции.
```

<a id="sym-1758370"></a>

## boost::detail::shared_future_deferred_continuation_shared_state::shared_future_deferred_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4827 · function

```
boost::detail::shared_future_deferred_continuation_shared_state::shared_future_deferred_continuation_shared_state(F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4827–4831

```
4828 Инициализирует — : base_type(boost::move(f), boost::forward<Fp>(c))
4830 Вызывает this->set_deferred()
```

<a id="sym-1758371"></a>

## boost::detail::shared_future_deferred_continuation_shared_state::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4833 · function

```
void boost::detail::shared_future_deferred_continuation_shared_state::execute(boost::unique_lock<boost::mutex> & lk)
```

AST · строки 4833–4836

```
4834 Вызывает this->parent.wait()
4835 Вызывает this->call(lk)
```

<a id="sym-1758372"></a>

## boost::detail::shared_future_deferred_continuation_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4838 · function

```
void boost::detail::shared_future_deferred_continuation_shared_state::launch_continuation()
```

AST · строки 4838–4838

```
4838 Пустое тело функции.
```

<a id="sym-1758373"></a>

## boost::detail::make_future_deferred_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4846 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_deferred_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4846–4854

```
4849 Операция — typedef typename decay<Fp>::type Cont;
4850 Объявляет — shared_ptr<future_deferred_continuation_shared_state<F, Rp, Cont> > h(new future_deferred_continuation_shared_state<F, Rp, Cont>(boost::move(f), boost::forward<Fp>(c)));
4852 Вызывает h->init(lock)
4853 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758374"></a>

## boost::detail::make_future_async_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4861 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_async_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4861–4870

```
4864 Операция — typedef typename decay<Fp>::type Cont;
4865 Объявляет — shared_ptr<future_async_continuation_shared_state<F,Rp, Cont> > h(new future_async_continuation_shared_state<F,Rp, Cont>(boost::move(f), boost::forward<Fp>(c)));
4867 Вызывает h->init(lock)
4869 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758375"></a>

## boost::detail::make_future_sync_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4876 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_sync_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4876–4885

```
4879 Операция — typedef typename decay<Fp>::type Cont;
4880 Объявляет — shared_ptr<future_sync_continuation_shared_state<F,Rp, Cont> > h(new future_sync_continuation_shared_state<F,Rp, Cont>(boost::move(f), boost::forward<Fp>(c)));
4882 Вызывает h->init(lock)
4884 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758376"></a>

## boost::detail::make_future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4894 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_executor_continuation_shared_state(Ex & ex,boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4894–4903

```
4897 Операция — typedef typename decay<Fp>::type Cont;
4898 Объявляет — shared_ptr<future_executor_continuation_shared_state<F,Rp, Cont> > h(new future_executor_continuation_shared_state<F,Rp, Cont>(boost::move(f), boost::forward<Fp>(c)));
4900 Вызывает h->init(lock, ex)
4902 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758377"></a>

## boost::detail::make_shared_future_deferred_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4911 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_deferred_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4911–4920

```
4914 Операция — typedef typename decay<Fp>::type Cont;
4915 Объявляет — shared_ptr<shared_future_deferred_continuation_shared_state<F, Rp, Cont> > h(new shared_future_deferred_continuation_shared_state<F, Rp, Cont>(f, boost::forward<Fp>(c)));
4917 Вызывает h->init(lock)
4919 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758378"></a>

## boost::detail::make_shared_future_async_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4926 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_async_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4926–4935

```
4929 Операция — typedef typename decay<Fp>::type Cont;
4930 Объявляет — shared_ptr<shared_future_async_continuation_shared_state<F,Rp, Cont> > h(new shared_future_async_continuation_shared_state<F,Rp, Cont>(f, boost::forward<Fp>(c)));
4932 Вызывает h->init(lock)
4934 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758379"></a>

## boost::detail::make_shared_future_sync_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4941 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_sync_continuation_shared_state(boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4941–4950

```
4944 Операция — typedef typename decay<Fp>::type Cont;
4945 Объявляет — shared_ptr<shared_future_sync_continuation_shared_state<F,Rp, Cont> > h(new shared_future_sync_continuation_shared_state<F,Rp, Cont>(f, boost::forward<Fp>(c)));
4947 Вызывает h->init(lock)
4949 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758380"></a>

## boost::detail::make_shared_future_executor_continuation_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4957 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_shared_future_executor_continuation_shared_state(Ex & ex,boost::unique_lock<boost::mutex> & lock,F f,BOOST_THREAD_FWD_REF (Fp)c)
```

AST · строки 4957–4966

```
4960 Операция — typedef typename decay<Fp>::type Cont;
4961 Объявляет — shared_ptr<shared_future_executor_continuation_shared_state<F, Rp, Cont> > h(new shared_future_executor_continuation_shared_state<F, Rp, Cont>(f, boost::forward<Fp>(c)));
4963 Вызывает h->init(lock, ex)
4965 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758381"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 4977 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE<R>)>::type> boost::BOOST_THREAD_FUTURE::then(launch policy,BOOST_THREAD_FWD_REF (F)func)
```

AST с фрагментами · строки 4977–5040

```
4978 Операция — typedef typename boost::result_of<F(BOOST_THREAD_FUTURE<R>)>::type future_type;
4979 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
4982 Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
4983 Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
4985 Если (underlying_cast<int>(policy) & int(launch::async))
4986   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
4989 Иначе
4989   Если (underlying_cast<int>(policy) & int(launch::deferred))
4990     Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_deferred_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
4993   Иначе
4993     Если (underlying_cast<int>(policy) & int(launch::sync))
4994       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_sync_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
4997       Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_EXECUTORS
4998     Иначе
4998       Если (underlying_cast<int>(policy) & int(launch::executor))
4999         Вызывает assert(this->future_->get_executor())
5000         Операция — typedef executor Ex;
5001         Объявляет — Ex& ex = *(this->future_->get_executor());
5002         Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_executor_continuation_shared_state<Ex, BOOST_THREAD_FUTURE<R>, future_type>(ex, lock, boost::move(*this), boost::forward<F>(func) )))
5005         Операция — #endif
5006       Иначе
5006         Если (underlying_cast<int>(policy) & int(launch::inherit))
5008           Объявляет — launch policy_ = this->launch_policy(lock);
5009           Если (underlying_cast<int>(policy_) & int(launch::async))
5010             Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5013           Иначе
5013             Если (underlying_cast<int>(policy_) & int(launch::deferred))
5014               Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_deferred_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5017             Иначе
5017               Если (underlying_cast<int>(policy_) & int(launch::sync))
5018                 Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_sync_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5021                 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_EXECUTORS
5022               Иначе
5022                 Если (underlying_cast<int>(policy_) & int(launch::executor))
5023                   Вызывает assert(this->future_->get_executor())
5024                   Операция — typedef executor Ex;
5025                   Объявляет — Ex& ex = *(this->future_->get_executor());
5026                   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_executor_continuation_shared_state<Ex, BOOST_THREAD_FUTURE<R>, future_type>(ex, lock, boost::move(*this), boost::forward<F>(func) )))
5029                   Операция — #endif
5030                 Иначе
5031                   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5035         Иначе
5036           Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
```

<a id="sym-1758382"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5049 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE<R>)>::type> boost::BOOST_THREAD_FUTURE::then(Ex & ex,BOOST_THREAD_FWD_REF (F)func)
```

AST · строки 5049–5060

```
5050 Операция — typedef typename boost::result_of<F(BOOST_THREAD_FUTURE<R>)>::type future_type;
5051 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5054 Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
5055 Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
5057 Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_executor_continuation_shared_state<Ex, BOOST_THREAD_FUTURE<R>, future_type>(ex, lock, boost::move(*this), boost::forward<F>(func) )))
```

<a id="sym-1758383"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5069 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE<R>)>::type> boost::BOOST_THREAD_FUTURE::then(BOOST_THREAD_FWD_REF (F)func)
```

AST · строки 5069–5093

```
5071 Ветка препроцессора — #ifndef BOOST_THREAD_CONTINUATION_SYNC
5072   Возвращает this->then(this->launch_policy(), boost::forward<F>(func))
5073   Ветка препроцессора — #else
5074     Операция — typedef typename boost::result_of<F(BOOST_THREAD_FUTURE<R>)>::type future_type;
5075     Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5078     Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
5079     Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
5081     Объявляет — launch policy = this->launch_policy(lock);
5082     Если (underlying_cast<int>(policy) & int(launch::deferred))
5083       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_deferred_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5086     Иначе
5087       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
```

<a id="sym-1758384"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5102 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE<BOOST_THREAD_FUTURE<R2>>)>::type> boost::BOOST_THREAD_FUTURE::then(launch policy,BOOST_THREAD_FWD_REF (F)func)
```

AST с фрагментами · строки 5102–5166

```
5103 Операция — typedef BOOST_THREAD_FUTURE<R2> R;
5104 Операция — typedef typename boost::result_of<F(BOOST_THREAD_FUTURE<R>)>::type future_type;
5105 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5108 Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
5109 Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
5111 Если (underlying_cast<int>(policy) & int(launch::async))
5112   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5115 Иначе
5115   Если (underlying_cast<int>(policy) & int(launch::deferred))
5116     Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_deferred_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5119   Иначе
5119     Если (underlying_cast<int>(policy) & int(launch::sync))
5120       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_sync_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5123       Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_EXECUTORS
5124     Иначе
5124       Если (underlying_cast<int>(policy) & int(launch::executor))
5125         Вызывает assert(this->future_->get_executor())
5126         Операция — typedef executor Ex;
5127         Объявляет — Ex& ex = *(this->future_->get_executor());
5128         Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_executor_continuation_shared_state<Ex, BOOST_THREAD_FUTURE<R>, future_type>(ex, lock, boost::move(*this), boost::forward<F>(func) )))
5131         Операция — #endif
5132       Иначе
5132         Если (underlying_cast<int>(policy) & int(launch::inherit))
5133           Объявляет — launch policy_ = this->launch_policy(lock);
5135           Если (underlying_cast<int>(policy_) & int(launch::async))
5136             Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5139           Иначе
5139             Если (underlying_cast<int>(policy_) & int(launch::deferred))
5140               Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_deferred_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5143             Иначе
5143               Если (underlying_cast<int>(policy_) & int(launch::sync))
5144                 Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_sync_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5147                 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_EXECUTORS
5148               Иначе
5148                 Если (underlying_cast<int>(policy_) & int(launch::executor))
5149                   Вызывает assert(this->future_->get_executor())
5150                   Операция — typedef executor Ex;
5151                   Объявляет — Ex& ex = *(this->future_->get_executor());
5152                   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_executor_continuation_shared_state<Ex, BOOST_THREAD_FUTURE<R>, future_type>(ex, lock, boost::move(*this), boost::forward<F>(func) )))
5155                   Операция — #endif
5156                 Иначе
5157                   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5161         Иначе
5162           Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_async_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
```

<a id="sym-1758385"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5176 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE<BOOST_THREAD_FUTURE<R2>>)>::type> boost::BOOST_THREAD_FUTURE::then(Ex & ex,BOOST_THREAD_FWD_REF (F)func)
```

AST · строки 5176–5188

```
5177 Операция — typedef BOOST_THREAD_FUTURE<R2> R;
5178 Операция — typedef typename boost::result_of<F(BOOST_THREAD_FUTURE<R>)>::type future_type;
5179 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5182 Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
5183 Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
5185 Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_executor_continuation_shared_state<Ex, BOOST_THREAD_FUTURE<R>, future_type>(ex, lock, boost::move(*this), boost::forward<F>(func) )))
```

<a id="sym-1758386"></a>

## boost::BOOST_THREAD_FUTURE::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5198 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (BOOST_THREAD_FUTURE<BOOST_THREAD_FUTURE<R2>>)>::type> boost::BOOST_THREAD_FUTURE::then(BOOST_THREAD_FWD_REF (F)func)
```

AST · строки 5198–5223

```
5200 Ветка препроцессора — #ifndef BOOST_THREAD_CONTINUATION_SYNC
5201   Возвращает this->then(this->launch_policy(), boost::forward<F>(func))
5202   Ветка препроцессора — #else
5203     Операция — typedef BOOST_THREAD_FUTURE<R2> R;
5204     Операция — typedef typename boost::result_of<F(BOOST_THREAD_FUTURE<R>)>::type future_type;
5205     Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5208     Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
5209     Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
5211     Объявляет — launch policy = this->launch_policy(lock);
5213     Если (underlying_cast<int>(policy) & int(launch::deferred))
5214       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_deferred_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
5217     Иначе
5218       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_future_sync_continuation_shared_state<BOOST_THREAD_FUTURE<R>, future_type>( lock, boost::move(*this), boost::forward<F>(func) )))
```

<a id="sym-1758387"></a>

## boost::shared_future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5232 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (shared_future<R>)>::type> boost::shared_future::then(launch policy,BOOST_THREAD_FWD_REF (F)func) const
```

AST с фрагментами · строки 5232–5292

```
5234 Операция — typedef typename boost::result_of<F(shared_future<R>)>::type future_type;
5235 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5237 Объявляет — boost::unique_lock<boost::mutex> lock(this->future_->mutex);
5238 Если (underlying_cast<int>(policy) & int(launch::async))
5239   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_async_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5242 Иначе
5242   Если (underlying_cast<int>(policy) & int(launch::deferred))
5243     Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_deferred_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5246   Иначе
5246     Если (underlying_cast<int>(policy) & int(launch::sync))
5247       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_sync_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5250       Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_EXECUTORS
5251     Иначе
5251       Если (underlying_cast<int>(policy) & int(launch::executor))
5252         Операция — typedef executor Ex;
5253         Объявляет — Ex& ex = *(this->future_->get_executor());
5254         Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_executor_continuation_shared_state<Ex, shared_future<R>, future_type>(ex, lock, *this, boost::forward<F>(func) )))
5257         Операция — #endif
5258       Иначе
5258         Если (underlying_cast<int>(policy) & int(launch::inherit))
5260           Объявляет — launch policy_ = this->launch_policy(lock);
5261           Если (underlying_cast<int>(policy_) & int(launch::async))
5262             Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_async_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5265           Иначе
5265             Если (underlying_cast<int>(policy_) & int(launch::deferred))
5266               Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_deferred_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5269             Иначе
5269               Если (underlying_cast<int>(policy_) & int(launch::sync))
5270                 Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_sync_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5273                 Ветка препроцессора — #ifdef BOOST_THREAD_PROVIDES_EXECUTORS
5274               Иначе
5274                 Если (underlying_cast<int>(policy_) & int(launch::executor))
5275                   Операция — typedef executor Ex;
5276                   Объявляет — Ex& ex = *(this->future_->get_executor());
5277                   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_executor_continuation_shared_state<Ex, shared_future<R>, future_type>(ex, lock, *this, boost::forward<F>(func) )))
5280                   Операция — #endif
5281                 Иначе
5282                   Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_async_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5287         Иначе
5288           Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_async_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
```

<a id="sym-1758388"></a>

## boost::shared_future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5301 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (shared_future<R>)>::type> boost::shared_future::then(Ex & ex,BOOST_THREAD_FWD_REF (F)func) const
```

AST · строки 5301–5310

```
5303 Операция — typedef typename boost::result_of<F(shared_future<R>)>::type future_type;
5304 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5306 Объявляет — boost::unique_lock<boost::mutex> lock(this->future_->mutex);
5307 Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_executor_continuation_shared_state<Ex, shared_future<R>, future_type>(ex, lock, *this, boost::forward<F>(func) )))
```

<a id="sym-1758389"></a>

## boost::shared_future::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5320 · function

```
BOOST_THREAD_FUTURE<typename boost::result_of<F (shared_future<R>)>::type> boost::shared_future::then(BOOST_THREAD_FWD_REF (F)func) const
```

AST · строки 5320–5339

```
5321 Ветка препроцессора — #ifndef BOOST_THREAD_CONTINUATION_SYNC
5322   Возвращает this->then(this->launch_policy(), boost::forward<F>(func))
5323   Ветка препроцессора — #else
5324     Операция — typedef typename boost::result_of<F(shared_future<R>)>::type future_type;
5325     Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5327     Объявляет — boost::unique_lock<boost::mutex> lock(this->future_->mutex);
5328     Объявляет — launch policy = this->launch_policy(lock);
5329     Если (underlying_cast<int>(policy) & int(launch::deferred))
5330       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_deferred_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
5333     Иначе
5334       Возвращает BOOST_THREAD_MAKE_RV_REF((boost::detail::make_shared_future_sync_continuation_shared_state<shared_future<R>, future_type>( lock, *this, boost::forward<F>(func) )))
```

<a id="sym-1758390"></a>

## boost::detail::mfallbacker_to::mfallbacker_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5348 · function

```
boost::detail::mfallbacker_to::mfallbacker_to(BOOST_THREAD_RV_REF (T)v)
```

Границы Ctags · строки 5348–5350

```
5350 Пустое тело функции.
```

<a id="sym-1758391"></a>

## boost::detail::mfallbacker_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5352 · function

```
T boost::detail::mfallbacker_to::operator ()(BOOST_THREAD_FUTURE<T> fut)
```

AST · строки 5352–5354

```
5353 Возвращает fut.get_or(boost::move(value_))
```

<a id="sym-1758392"></a>

## boost::detail::cfallbacker_to::cfallbacker_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5361 · function

```
boost::detail::cfallbacker_to::cfallbacker_to(T const & v)
```

AST · строки 5361–5363

```
5362 Инициализирует — : value_(v)
5363 Пустое тело функции.
```

<a id="sym-1758393"></a>

## boost::detail::cfallbacker_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5365 · function

```
T boost::detail::cfallbacker_to::operator ()(BOOST_THREAD_FUTURE<T> fut) const
```

Возвращает результат fut.get_or с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5365–5368

```
5366 Возвращает fut.get_or(value_)
```

<a id="sym-1758394"></a>

## boost::BOOST_THREAD_FUTURE::fallback_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5378 · function

```
boost::disable_if<is_void<R2>,BOOST_THREAD_FUTURE<R>>::type boost::BOOST_THREAD_FUTURE::fallback_to(BOOST_THREAD_RV_REF (R2)v)
```

Границы Ctags · строки 5378–5380

```
5379 Возвращает then(detail::mfallbacker_to<R>(boost::move(v)))
```

<a id="sym-1758395"></a>

## boost::BOOST_THREAD_FUTURE::fallback_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5385 · function

```
boost::disable_if<is_void<R2>,BOOST_THREAD_FUTURE<R>>::type boost::BOOST_THREAD_FUTURE::fallback_to(R2 const & v)
```

AST · строки 5385–5387

```
5386 Возвращает then(detail::cfallbacker_to<R>(v))
```

<a id="sym-1758396"></a>

## boost::detail::future_unwrap_shared_state::future_unwrap_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5404 · function

```
boost::detail::future_unwrap_shared_state::future_unwrap_shared_state(BOOST_THREAD_RV_REF (F)f)
```

AST · строки 5404–5406

```
5405 Инициализирует — : wrapped(boost::move(f))
5405 Пустое тело функции.
```

<a id="sym-1758397"></a>

## boost::detail::future_unwrap_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5408 · function

```
void boost::detail::future_unwrap_shared_state::launch_continuation()
```

AST · строки 5408–5435

```
5410 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
5412 Если (! unwrapped.valid() )
5414   Если (wrapped.has_exception())
5415     Вызывает this->mark_exceptional_finish_internal(wrapped.get_exception_ptr(), lk)
5416   Иначе
5417     Записывает в unwrapped значение wrapped.get()
5418     Если (unwrapped.valid())
5420       Вызывает lk.unlock()
5421       Объявляет — boost::unique_lock<boost::mutex> lk2(unwrapped.future_->mutex);
5422       Вызывает unwrapped.future_->set_continuation_ptr(this->shared_from_this(), lk2)
5423     Иначе
5424       Вызывает this->mark_exceptional_finish_internal(boost::copy_exception(future_uninitialized()), lk)
5427 Иначе
5429   Если (unwrapped.has_exception())
5430     Вызывает this->mark_exceptional_finish_internal(unwrapped.get_exception_ptr(), lk)
5431   Иначе
5432     Вызывает this->mark_finished_with_result_internal(unwrapped.get(), lk)
```

<a id="sym-1758398"></a>

## boost::detail::future_unwrap_shared_state::future_unwrap_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5444 · function

```
boost::detail::future_unwrap_shared_state::future_unwrap_shared_state(BOOST_THREAD_RV_REF (F)f)
```

AST · строки 5444–5446

```
5445 Инициализирует — : wrapped(boost::move(f))
5445 Пустое тело функции.
```

<a id="sym-1758399"></a>

## boost::detail::future_unwrap_shared_state::launch_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5448 · function

```
void boost::detail::future_unwrap_shared_state::launch_continuation()
```

AST · строки 5448–5475

```
5450 Объявляет — boost::unique_lock<boost::mutex> lk(this->mutex);
5452 Если (! unwrapped.valid() )
5454   Если (wrapped.has_exception())
5455     Вызывает this->mark_exceptional_finish_internal(wrapped.get_exception_ptr(), lk)
5456   Иначе
5457     Записывает в unwrapped значение wrapped.get()
5458     Если (unwrapped.valid())
5460       Вызывает lk.unlock()
5461       Объявляет — boost::unique_lock<boost::mutex> lk2(unwrapped.future_->mutex);
5462       Вызывает unwrapped.future_->set_continuation_ptr(this->shared_from_this(), lk2)
5463     Иначе
5464       Вызывает this->mark_exceptional_finish_internal(boost::copy_exception(future_uninitialized()), lk)
5467 Иначе
5469   Если (unwrapped.has_exception())
5470     Вызывает this->mark_exceptional_finish_internal(unwrapped.get_exception_ptr(), lk)
5471   Иначе
5472     Вызывает this->mark_finished_with_result_internal(lk)
```

<a id="sym-1758400"></a>

## boost::detail::make_future_unwrap_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5480 · function

```
BOOST_THREAD_FUTURE<Rp> boost::detail::make_future_unwrap_shared_state(boost::unique_lock<boost::mutex> & lock,BOOST_THREAD_RV_REF (F)f)
```

AST · строки 5480–5486

```
5481 Объявляет — shared_ptr<future_unwrap_shared_state<F, Rp> > h(new future_unwrap_shared_state<F, Rp>(boost::move(f)));
5483 Вызывает h->wrapped.future_->set_continuation_ptr(h, lock)
5485 Возвращает BOOST_THREAD_FUTURE<Rp>(h)
```

<a id="sym-1758401"></a>

## boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5490 · function

```
boost::BOOST_THREAD_FUTURE::BOOST_THREAD_FUTURE(BOOST_THREAD_RV_REF (BOOST_THREAD_FUTURE<BOOST_THREAD_FUTURE<R>>)other)
```

AST · строки 5490–5491

```
5491 Инициализирует — : base_type(other.unwrap())
5491 Пустое тело функции.
```

<a id="sym-1758402"></a>

## boost::BOOST_THREAD_FUTURE::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5495 · function

```
BOOST_THREAD_FUTURE<R2> boost::BOOST_THREAD_FUTURE::unwrap()
```

AST · строки 5495–5504

```
5497 Вызывает BOOST_THREAD_ASSERT_PRECONDITION(this->future_.get()!=0, future_uninitialized())
5500 Объявляет — shared_ptr<detail::shared_state_base> sentinel(this->future_);
5501 Объявляет — boost::unique_lock<boost::mutex> lock(sentinel->mutex);
5503 Возвращает boost::detail::make_future_unwrap_shared_state<BOOST_THREAD_FUTURE<BOOST_THREAD_FUTURE<R2> >, R2>(lock, boost::move(*this))
```

<a id="sym-1758403"></a>

## boost::detail::future_when_all_vector_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5529 · function

```
void boost::detail::future_when_all_vector_shared_state::run(shared_ptr<boost::detail::shared_state_base> that_)
```

AST · строки 5529–5537

```
5530 Объявляет — future_when_all_vector_shared_state* that = static_cast<future_when_all_vector_shared_state*>(that_.get());
5531 Защищённый блок — try
5532   Вызывает boost::wait_for_all(that->vec_.begin(), that->vec_.end())
5533   Вызывает that->mark_finished_with_result(boost::move(that->vec_))
5534   Обработчик исключения — catch(...)
5535     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758404"></a>

## boost::detail::future_when_all_vector_shared_state::run_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5538 · function

```
bool boost::detail::future_when_all_vector_shared_state::run_deferred()
```

AST · строки 5538–5548

```
5540 Объявляет — bool res = false;
5541 Цикл — for (typename csbl::vector<F>::iterator it = vec_.begin(); it != vec_.end(); ++it)
5542   Если (! it->run_if_is_deferred())
5544     Записывает в res значение true
5547 Возвращает res
```

<a id="sym-1758405"></a>

## boost::detail::future_when_all_vector_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5549 · function

```
void boost::detail::future_when_all_vector_shared_state::init()
```

AST · строки 5549–5560

```
5550 Если (! run_deferred())
5552   Вызывает future_when_all_vector_shared_state::run(this->shared_from_this())
5553   Завершает вызов без значения
5555 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
5556   Записывает в this->thr_ значение boost::thread(&future_when_all_vector_shared_state::run, this->shared_from_this())
5557   Ветка препроцессора — #else
5558     Вызывает boost::thread(&future_when_all_vector_shared_state::run, this->shared_from_this()).detach()
```

<a id="sym-1758406"></a>

## boost::detail::future_when_all_vector_shared_state::future_when_all_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5564 · function

```
boost::detail::future_when_all_vector_shared_state::future_when_all_vector_shared_state(input_iterator_tag,InputIterator first,InputIterator last)
```

AST · строки 5564–5567

```
5565 Инициализирует — : vec_(std::make_move_iterator(first), std::make_move_iterator(last))
5566 Пустое тело функции.
```

<a id="sym-1758407"></a>

## boost::detail::future_when_all_vector_shared_state::future_when_all_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5569 · function

```
boost::detail::future_when_all_vector_shared_state::future_when_all_vector_shared_state(vector_tag,BOOST_THREAD_RV_REF (csbl::vector<F>)v)
```

Границы Ctags · строки 5569–5572

```
5571 Пустое тело функции.
```

<a id="sym-1758408"></a>

## boost::detail::future_when_all_vector_shared_state::future_when_all_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5576 · function

```
boost::detail::future_when_all_vector_shared_state::future_when_all_vector_shared_state(values_tag,BOOST_THREAD_FWD_REF (T0)f,BOOST_THREAD_FWD_REF (T)...futures)
```

Границы Ctags с фрагментами · строки 5576–5583

```
5577 Вызывает vec_.push_back(boost::forward<T0>(f))
5578 Операция — typename alias_t<char[]>::type
5579 Операция — ( //first part of magic unpacker vec_.push_back(boost::forward<T>(futures)),'0' )..., '0'
5582 Операция — ;
```

<a id="sym-1758409"></a>

## boost::detail::future_when_all_vector_shared_state::~future_when_all_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5586 · function

```
boost::detail::future_when_all_vector_shared_state::~future_when_all_vector_shared_state()
```

AST · строки 5586–5586

```
5586 Пустое тело функции.
```

<a id="sym-1758410"></a>

## boost::detail::future_when_any_vector_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5599 · function

```
void boost::detail::future_when_any_vector_shared_state::run(shared_ptr<boost::detail::shared_state_base> that_)
```

AST · строки 5599–5608

```
5601 Объявляет — future_when_any_vector_shared_state* that = static_cast<future_when_any_vector_shared_state*>(that_.get());
5602 Защищённый блок — try
5603   Вызывает boost::wait_for_any(that->vec_.begin(), that->vec_.end())
5604   Вызывает that->mark_finished_with_result(boost::move(that->vec_))
5605   Обработчик исключения — catch(...)
5606     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758411"></a>

## boost::detail::future_when_any_vector_shared_state::run_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5609 · function

```
bool boost::detail::future_when_any_vector_shared_state::run_deferred()
```

AST · строки 5609–5618

```
5611 Цикл — for (typename csbl::vector<F>::iterator it = vec_.begin(); it != vec_.end(); ++it)
5612   Если (it->run_if_is_deferred_or_ready())
5614     Возвращает true
5617 Возвращает false
```

<a id="sym-1758412"></a>

## boost::detail::future_when_any_vector_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5619 · function

```
void boost::detail::future_when_any_vector_shared_state::init()
```

AST · строки 5619–5631

```
5620 Если (run_deferred())
5622   Вызывает future_when_any_vector_shared_state::run(this->shared_from_this())
5623   Завершает вызов без значения
5626 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
5627   Записывает в this->thr_ значение boost::thread(&future_when_any_vector_shared_state::run, this->shared_from_this())
5628   Ветка препроцессора — #else
5629     Вызывает boost::thread(&future_when_any_vector_shared_state::run, this->shared_from_this()).detach()
```

<a id="sym-1758413"></a>

## boost::detail::future_when_any_vector_shared_state::future_when_any_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5635 · function

```
boost::detail::future_when_any_vector_shared_state::future_when_any_vector_shared_state(input_iterator_tag,InputIterator first,InputIterator last)
```

AST · строки 5635–5638

```
5636 Инициализирует — : vec_(std::make_move_iterator(first), std::make_move_iterator(last))
5637 Пустое тело функции.
```

<a id="sym-1758414"></a>

## boost::detail::future_when_any_vector_shared_state::future_when_any_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5640 · function

```
boost::detail::future_when_any_vector_shared_state::future_when_any_vector_shared_state(vector_tag,BOOST_THREAD_RV_REF (csbl::vector<F>)v)
```

Границы Ctags · строки 5640–5643

```
5642 Пустое тело функции.
```

<a id="sym-1758415"></a>

## boost::detail::future_when_any_vector_shared_state::future_when_any_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5647 · function

```
boost::detail::future_when_any_vector_shared_state::future_when_any_vector_shared_state(values_tag,BOOST_THREAD_FWD_REF (T0)f,BOOST_THREAD_FWD_REF (T)...futures)
```

Границы Ctags с фрагментами · строки 5647–5658

```
5650 Вызывает vec_.push_back(boost::forward<T0>(f))
5651 Операция — typename alias_t<char[]>::type
5652 Операция — ( //first part of magic unpacker vec_.push_back(boost::forward<T>(futures)) ,'0' )..., '0'
5657 Операция — ;
```

<a id="sym-1758416"></a>

## boost::detail::future_when_any_vector_shared_state::~future_when_any_vector_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5661 · function

```
boost::detail::future_when_any_vector_shared_state::~future_when_any_vector_shared_state()
```

AST · строки 5661–5661

```
5661 Пустое тело функции.
```

<a id="sym-1758417"></a>

## boost::detail::wait_for_all_fctr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5667 · function

```
void boost::detail::wait_for_all_fctr::operator ()(T &&...v)
```

AST · строки 5667–5669

```
5668 Вызывает boost::wait_for_all(boost::forward<T>(v)...)
```

<a id="sym-1758418"></a>

## boost::detail::wait_for_any_fctr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5674 · function

```
void boost::detail::wait_for_any_fctr::operator ()(T &&...v)
```

AST · строки 5674–5676

```
5675 Вызывает boost::wait_for_any(boost::forward<T>(v)...)
```

<a id="sym-1758419"></a>

## boost::detail::accumulate_run_if_is_deferred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5682 · function

```
bool boost::detail::accumulate_run_if_is_deferred::operator ()(Tuple & t)
```

AST · строки 5682–5685

```
5684 Возвращает (! csbl::get<i-1>(t).run_if_is_deferred()) || accumulate_run_if_is_deferred<Tuple,i-1>()(t)
```

<a id="sym-1758420"></a>

## boost::detail::accumulate_run_if_is_deferred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5689 · function

```
bool boost::detail::accumulate_run_if_is_deferred::operator ()(Tuple &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5689–5692

```
5691 Возвращает false
```

<a id="sym-1758421"></a>

## boost::detail::future_when_all_tuple_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5702 · function

```
void boost::detail::future_when_all_tuple_shared_state::run(shared_ptr<boost::detail::shared_state_base> that_)
```

AST · строки 5702–5712

```
5703 Объявляет — future_when_all_tuple_shared_state* that = static_cast<future_when_all_tuple_shared_state*>(that_.get());
5704 Защищённый блок — try
5706   Вызывает that->wait_for_all(Index())
5708   Вызывает that->mark_finished_with_result(boost::move(that->tup_))
5709   Обработчик исключения — catch(...)
5710     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758422"></a>

## boost::detail::future_when_all_tuple_shared_state::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5715 · function

```
void boost::detail::future_when_all_tuple_shared_state::wait_for_all(tuple_indices<Indices...>)
```

AST · строки 5715–5721

```
5716 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INVOKE
5717   Возвращает invoke<void>(wait_for_all_fctr(), csbl::get<Indices>(tup_)...)
5718   Ветка препроцессора — #else
5719     Возвращает wait_for_all_fctr()(csbl::get<Indices>(tup_)...)
```

<a id="sym-1758423"></a>

## boost::detail::future_when_all_tuple_shared_state::run_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5723 · function

```
bool boost::detail::future_when_all_tuple_shared_state::run_deferred()
```

AST · строки 5723–5726

```
5725 Возвращает accumulate_run_if_is_deferred<Tuple>()(tup_)
```

<a id="sym-1758424"></a>

## boost::detail::future_when_all_tuple_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5727 · function

```
void boost::detail::future_when_all_tuple_shared_state::init()
```

AST · строки 5727–5739

```
5728 Если (! run_deferred())
5730   Вызывает future_when_all_tuple_shared_state::run(this->shared_from_this())
5731   Завершает вызов без значения
5733 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
5734   Записывает в this->thr_ значение boost::thread(&future_when_all_tuple_shared_state::run, this->shared_from_this())
5735   Ветка препроцессора — #else
5736     Вызывает boost::thread(&future_when_all_tuple_shared_state::run, this->shared_from_this()).detach()
```

<a id="sym-1758425"></a>

## boost::detail::future_when_all_tuple_shared_state::future_when_all_tuple_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5742 · function

```
boost::detail::future_when_all_tuple_shared_state::future_when_all_tuple_shared_state(values_tag,BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (Fs)...futures)
```

Границы Ctags · строки 5742–5745

```
5744 Пустое тело функции.
```

<a id="sym-1758426"></a>

## boost::detail::future_when_all_tuple_shared_state::~future_when_all_tuple_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5747 · function

```
boost::detail::future_when_all_tuple_shared_state::~future_when_all_tuple_shared_state()
```

AST · строки 5747–5747

```
5747 Пустое тело функции.
```

<a id="sym-1758427"></a>

## boost::detail::apply_any_run_if_is_deferred_or_ready::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5754 · function

```
bool boost::detail::apply_any_run_if_is_deferred_or_ready::operator ()(Tuple & t)
```

AST · строки 5754–5758

```
5756 Если (csbl::get<i-1>(t).run_if_is_deferred_or_ready())
5756   Возвращает true
5757 Возвращает apply_any_run_if_is_deferred_or_ready<Tuple,i-1>()(t)
```

<a id="sym-1758428"></a>

## boost::detail::apply_any_run_if_is_deferred_or_ready::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5762 · function

```
bool boost::detail::apply_any_run_if_is_deferred_or_ready::operator ()(Tuple &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5762–5765

```
5764 Возвращает false
```

<a id="sym-1758429"></a>

## boost::detail::future_when_any_tuple_shared_state::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5774 · function

```
void boost::detail::future_when_any_tuple_shared_state::run(shared_ptr<boost::detail::shared_state_base> that_)
```

AST · строки 5774–5785

```
5776 Объявляет — future_when_any_tuple_shared_state* that = static_cast<future_when_any_tuple_shared_state*>(that_.get());
5777 Защищённый блок — try
5779   Вызывает that->wait_for_any(Index())
5781   Вызывает that->mark_finished_with_result(boost::move(that->tup_))
5782   Обработчик исключения — catch(...)
5783     Вызывает that->mark_exceptional_finish()
```

<a id="sym-1758430"></a>

## boost::detail::future_when_any_tuple_shared_state::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5787 · function

```
void boost::detail::future_when_any_tuple_shared_state::wait_for_any(tuple_indices<Indices...>)
```

AST · строки 5787–5793

```
5788 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INVOKE
5789   Возвращает invoke<void>(wait_for_any_fctr(), csbl::get<Indices>(tup_)...)
5790   Ветка препроцессора — #else
5791     Возвращает wait_for_any_fctr()(csbl::get<Indices>(tup_)...)
```

<a id="sym-1758431"></a>

## boost::detail::future_when_any_tuple_shared_state::run_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5794 · function

```
bool boost::detail::future_when_any_tuple_shared_state::run_deferred()
```

AST · строки 5794–5796

```
5795 Возвращает apply_any_run_if_is_deferred_or_ready<Tuple>()(tup_)
```

<a id="sym-1758432"></a>

## boost::detail::future_when_any_tuple_shared_state::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5797 · function

```
void boost::detail::future_when_any_tuple_shared_state::init()
```

AST · строки 5797–5809

```
5798 Если (run_deferred())
5800   Вызывает future_when_any_tuple_shared_state::run(this->shared_from_this())
5801   Завершает вызов без значения
5804 Ветка препроцессора — #ifdef BOOST_THREAD_FUTURE_BLOCKING
5805   Записывает в this->thr_ значение boost::thread(&future_when_any_tuple_shared_state::run, this->shared_from_this())
5806   Ветка препроцессора — #else
5807     Вызывает boost::thread(&future_when_any_tuple_shared_state::run, this->shared_from_this()).detach()
```

<a id="sym-1758433"></a>

## boost::detail::future_when_any_tuple_shared_state::future_when_any_tuple_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5813 · function

```
boost::detail::future_when_any_tuple_shared_state::future_when_any_tuple_shared_state(values_tag,BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (Fs)...futures)
```

Границы Ctags · строки 5813–5818

```
5817 Пустое тело функции.
```

<a id="sym-1758434"></a>

## boost::detail::future_when_any_tuple_shared_state::~future_when_any_tuple_shared_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5820 · function

```
boost::detail::future_when_any_tuple_shared_state::~future_when_any_tuple_shared_state()
```

AST · строки 5820–5820

```
5820 Пустое тело функции.
```

<a id="sym-1758435"></a>

## boost::when_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5830 · function

```
boost::disable_if<is_future_type<InputIterator>,BOOST_THREAD_FUTURE<csbl::vector<typename InputIterator::value_type>>>::type boost::when_all(InputIterator first,InputIterator last)
```

AST · строки 5830–5840

```
5831 Операция — typedef typename InputIterator::value_type value_type;
5832 Операция — typedef csbl::vector<value_type> container_type;
5833 Операция — typedef detail::future_when_all_vector_shared_state<value_type> factory_type;
5835 Если (first==last)
5835   Возвращает make_ready_future(container_type())
5836 Объявляет — shared_ptr<factory_type > h(new factory_type(detail::input_iterator_tag_value, first,last));
5838 Вызывает h->init()
5839 Возвращает BOOST_THREAD_FUTURE<container_type>(h)
```

<a id="sym-1758436"></a>

## boost::when_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5842 · function

```
BOOST_THREAD_FUTURE<csbl::tuple<>> boost::when_all()
```

AST · строки 5842–5844

```
5843 Возвращает make_ready_future(csbl::tuple<>())
```

<a id="sym-1758437"></a>

## boost::when_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5849 · function

```
BOOST_THREAD_FUTURE<csbl::tuple<typename decay<T0>::type,typename decay<T>::type...>> boost::when_all(BOOST_THREAD_FWD_REF (T0)f,BOOST_THREAD_FWD_REF (T)...futures)
```

Границы Ctags · строки 5849–5857

```
5850 Операция — typedef csbl::tuple<typename decay<T0>::type, typename decay<T>::type...> container_type;
5851 Операция — typedef detail::future_when_all_tuple_shared_state<container_type, typename decay<T0>::type, typename decay<T>::type...> factory_type;
5853 Объявляет — shared_ptr<factory_type> h(new factory_type(detail::values_tag_value, boost::forward<T0>(f), boost::forward<T>(futures)...));
5855 Вызывает h->init()
5856 Возвращает BOOST_THREAD_FUTURE<container_type>(h)
```

<a id="sym-1758438"></a>

## boost::when_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5864 · function

```
boost::disable_if<is_future_type<InputIterator>,BOOST_THREAD_FUTURE<csbl::vector<typename InputIterator::value_type>>>::type boost::when_any(InputIterator first,InputIterator last)
```

AST · строки 5864–5874

```
5865 Операция — typedef typename InputIterator::value_type value_type;
5866 Операция — typedef csbl::vector<value_type> container_type;
5867 Операция — typedef detail::future_when_any_vector_shared_state<value_type> factory_type;
5869 Если (first==last)
5869   Возвращает make_ready_future(container_type())
5870 Объявляет — shared_ptr<factory_type > h(new factory_type(detail::input_iterator_tag_value, first,last));
5872 Вызывает h->init()
5873 Возвращает BOOST_THREAD_FUTURE<container_type>(h)
```

<a id="sym-1758439"></a>

## boost::when_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5876 · function

```
BOOST_THREAD_FUTURE<csbl::tuple<>> boost::when_any()
```

AST · строки 5876–5878

```
5877 Возвращает make_ready_future(csbl::tuple<>())
```

<a id="sym-1758440"></a>

## boost::when_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/future.hpp, строка 5883 · function

```
BOOST_THREAD_FUTURE<csbl::tuple<typename decay<T0>::type,typename decay<T>::type...>> boost::when_any(BOOST_THREAD_FWD_REF (T0)f,BOOST_THREAD_FWD_REF (T)...futures)
```

Границы Ctags · строки 5883–5891

```
5884 Операция — typedef csbl::tuple<typename decay<T0>::type, typename decay<T>::type...> container_type;
5885 Операция — typedef detail::future_when_any_tuple_shared_state<container_type, typename decay<T0>::type, typename decay<T>::type...> factory_type;
5887 Объявляет — shared_ptr<factory_type> h(new factory_type(detail::values_tag_value, boost::forward<T0>(f), boost::forward<T>(futures)...));
5889 Вызывает h->init()
5890 Возвращает BOOST_THREAD_FUTURE<container_type>(h)
```

<a id="sym-1758441"></a>

## boost::future_error::future_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 25 · function

```
boost::future_error::future_error(system::error_code ec)
```

AST · строки 25–29

```
26 Инициализирует — : logic_error(ec.message()), ec_(ec)
28 Пустое тело функции.
```

<a id="sym-1758442"></a>

## boost::future_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 31 · function

```
const system::error_code & boost::future_error::code() const
```

Границы Ctags · строки 31–34

```
33 Возвращает ec_
```

<a id="sym-1758443"></a>

## boost::future_uninitialized::future_uninitialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 41 · function

```
boost::future_uninitialized::future_uninitialized()
```

AST · строки 41–43

```
41 Инициализирует — : future_error(system::make_error_code(future_errc::no_state))
43 Пустое тело функции.
```

<a id="sym-1758444"></a>

## boost::broken_promise::broken_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 49 · function

```
boost::broken_promise::broken_promise()
```

AST · строки 49–51

```
49 Инициализирует — : future_error(system::make_error_code(future_errc::broken_promise))
51 Пустое тело функции.
```

<a id="sym-1758445"></a>

## boost::future_already_retrieved::future_already_retrieved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 57 · function

```
boost::future_already_retrieved::future_already_retrieved()
```

AST · строки 57–59

```
57 Инициализирует — : future_error(system::make_error_code(future_errc::future_already_retrieved))
59 Пустое тело функции.
```

<a id="sym-1758446"></a>

## boost::promise_already_satisfied::promise_already_satisfied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 65 · function

```
boost::promise_already_satisfied::promise_already_satisfied()
```

AST · строки 65–67

```
65 Инициализирует — : future_error(system::make_error_code(future_errc::promise_already_satisfied))
67 Пустое тело функции.
```

<a id="sym-1758447"></a>

## boost::task_already_started::task_already_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 74 · function

```
boost::task_already_started::task_already_started()
```

AST · строки 74–76

```
74 Инициализирует — : future_error(system::make_error_code(future_errc::promise_already_satisfied))
76 Пустое тело функции.
```

<a id="sym-1758448"></a>

## boost::task_moved::task_moved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 83 · function

```
boost::task_moved::task_moved()
```

AST · строки 83–85

```
83 Инициализирует — : future_error(system::make_error_code(future_errc::no_state))
85 Пустое тело функции.
```

<a id="sym-1758449"></a>

## boost::promise_moved::promise_moved

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error.hpp, строка 92 · function

```
boost::promise_moved::promise_moved()
```

AST · строки 92–94

```
92 Инициализирует — : future_error(system::make_error_code(future_errc::no_state))
94 Пустое тело функции.
```

<a id="sym-1758450"></a>

## boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error_code.hpp, строка 20 · function

```
boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN(future_errc)
```

Текст тела в диапазоне Ctags · строки 20–26

```
22 Строка реализации — broken_promise = 1,
23 Строка реализации — future_already_retrieved,
24 Строка реализации — promise_already_satisfied,
25 Строка реализации — no_state
```

<a id="sym-1758451"></a>

## boost::future_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error_code.hpp, строка 41 · prototype

```
BOOST_THREAD_DECL const system::error_category & boost::future_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1758452"></a>

## boost::system::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error_code.hpp, строка 47 · function

```
error_code boost::system::make_error_code(future_errc e)
```

AST · строки 47–50

```
49 Возвращает error_code(underlying_cast<int>(e), boost::future_category())
```

<a id="sym-1758453"></a>

## boost::system::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_error_code.hpp, строка 54 · function

```
error_condition boost::system::make_error_condition(future_errc e)
```

AST · строки 54–57

```
56 Возвращает error_condition(underlying_cast<int>(e), boost::future_category())
```

<a id="sym-1758454"></a>

## boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/future_status.hpp, строка 17 · function

```
boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN(future_status)
```

Текст тела в диапазоне Ctags · строки 17–22

```
19 Строка реализации — ready,
20 Строка реализации — timeout,
21 Строка реализации — deferred
```

<a id="sym-1758455"></a>

## boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/launch.hpp, строка 17 · function

```
boost::BOOST_SCOPED_ENUM_DECLARE_BEGIN(launch)
```

AST с фрагментами · строки 17–28

```
19 Операция — none = 0, async = 1, deferred = 2, #ifdef BOOST_THREAD_PROVIDES_EXECUTORS executor = 4, #endif inherit = 8, sync = 16, any = async | deferred
```

<a id="sym-1758456"></a>

## boost::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_all.hpp, строка 19 · function

```
boost::disable_if<is_future_type<Iterator>,void>::type boost::wait_for_all(Iterator begin,Iterator end)
```

AST · строки 19–25

```
21 Цикл — for(Iterator current=begin;current!=end;++current)
23   Вызывает current->wait()
```

<a id="sym-1758457"></a>

## boost::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_all.hpp, строка 29 · function

```
boost::enable_if<is_future_type<F1>,void>::type boost::wait_for_all(F1 & f1,F2 & f2)
```

AST · строки 29–33

```
31 Вызывает f1.wait()
32 Вызывает f2.wait()
```

<a id="sym-1758458"></a>

## boost::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_all.hpp, строка 36 · function

```
void boost::wait_for_all(F1 & f1,F2 & f2,F3 & f3)
```

AST · строки 36–41

```
38 Вызывает f1.wait()
39 Вызывает f2.wait()
40 Вызывает f3.wait()
```

<a id="sym-1758459"></a>

## boost::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_all.hpp, строка 44 · function

```
void boost::wait_for_all(F1 & f1,F2 & f2,F3 & f3,F4 & f4)
```

AST · строки 44–50

```
46 Вызывает f1.wait()
47 Вызывает f2.wait()
48 Вызывает f3.wait()
49 Вызывает f4.wait()
```

<a id="sym-1758460"></a>

## boost::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_all.hpp, строка 53 · function

```
void boost::wait_for_all(F1 & f1,F2 & f2,F3 & f3,F4 & f4,F5 & f5)
```

AST · строки 53–60

```
55 Вызывает f1.wait()
56 Вызывает f2.wait()
57 Вызывает f3.wait()
58 Вызывает f4.wait()
59 Вызывает f5.wait()
```

<a id="sym-1758461"></a>

## boost::wait_for_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_all.hpp, строка 63 · function

```
boost::enable_if<is_future_type<F1>,void>::type boost::wait_for_all(F1 & f1,Fs &...fs)
```

AST · строки 63–69

```
65 Объявляет — bool dummy[] = { (f1.wait(), true), (fs.wait(), true)... };
68 Операция — (void) dummy
```

<a id="sym-1758462"></a>

## boost::detail::waiter_for_any_in_seq::registered_waiter::registered_waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 43 · function

```
boost::detail::waiter_for_any_in_seq::registered_waiter::registered_waiter(future_type & a_future,notify_when_ready_handle handle_,count_type index_)
```

AST · строки 43–47

```
44 Инициализирует — : future_(&a_future), handle(handle_), index(index_)
46 Пустое тело функции.
```

<a id="sym-1758463"></a>

## boost::detail::waiter_for_any_in_seq::all_futures_lock::all_futures_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 60 · function

```
boost::detail::waiter_for_any_in_seq::all_futures_lock::all_futures_lock(std::vector<registered_waiter> & waiters)
```

AST · строки 60–67

```
60 Инициализирует — : count(waiters.size()), locks(new boost::unique_lock<boost::mutex>[count])
63 Цикл — for (count_type_portable i = 0; i < count; ++i)
65   Записывает в locks[i] значение BOOST_THREAD_MAKE_RV_REF(boost::unique_lock<boost::mutex>(waiters[i].future_->mutex()))
```

<a id="sym-1758464"></a>

## boost::detail::waiter_for_any_in_seq::all_futures_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 69 · function

```
void boost::detail::waiter_for_any_in_seq::all_futures_lock::lock()
```

AST · строки 69–72

```
71 Вызывает boost::lock(locks.get(), locks.get() + count)
```

<a id="sym-1758465"></a>

## boost::detail::waiter_for_any_in_seq::all_futures_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 74 · function

```
void boost::detail::waiter_for_any_in_seq::all_futures_lock::unlock()
```

AST · строки 74–80

```
76 Цикл — for (count_type_portable i = 0; i < count; ++i)
78   Вызывает locks[i].unlock()
```

<a id="sym-1758466"></a>

## boost::detail::waiter_for_any_in_seq::waiter_for_any_in_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 88 · function

```
boost::detail::waiter_for_any_in_seq::waiter_for_any_in_seq()
```

AST · строки 88–91

```
88 Инициализирует — : future_count(0)
90 Пустое тело функции.
```

<a id="sym-1758467"></a>

## boost::detail::waiter_for_any_in_seq::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 94 · function

```
void boost::detail::waiter_for_any_in_seq::add(F & f)
```

AST · строки 94–110

```
96 Если (f.valid())
98   Объявляет — registered_waiter waiter(f, f.notify_when_ready(cv), future_count);
99   Защищённый блок — try
101     Вызывает waiters_.push_back(waiter)
103     Обработчик исключения — catch (...)
105       Вызывает f.future_->unnotify_when_ready(waiter.handle)
106       Выбрасывает исключение — throw;
108   Операция — ++future_count
```

<a id="sym-1758468"></a>

## boost::detail::waiter_for_any_in_seq::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 114 · function

```
void boost::detail::waiter_for_any_in_seq::add(F1 & f1,Fs &...fs)
```

AST · строки 114–118

```
116 Вызывает add(f1)
117 Вызывает add(fs...)
```

<a id="sym-1758469"></a>

## boost::detail::waiter_for_any_in_seq::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 121 · function

```
count_type boost::detail::waiter_for_any_in_seq::wait()
```

AST · строки 121–135

```
123 Объявляет — all_futures_lock lk(waiters_);
124 Цикл — for (;;)
126   Цикл — for (count_type i = 0; i < waiters_.size(); ++i)
128     Если (waiters_[i].future_->is_ready(lk.locks[i]))
130       Возвращает waiters_[i].index
133   Вызывает cv.wait(lk)
```

<a id="sym-1758470"></a>

## boost::detail::waiter_for_any_in_seq::~waiter_for_any_in_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 137 · function

```
boost::detail::waiter_for_any_in_seq::~waiter_for_any_in_seq()
```

AST · строки 137–143

```
139 Цикл — for (count_type i = 0; i < waiters_.size(); ++i)
141   Вызывает waiters_[i].future_->unnotify_when_ready(waiters_[i].handle)
```

<a id="sym-1758471"></a>

## boost::wait_for_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/futures/wait_for_any.hpp, строка 148 · function

```
boost::disable_if<is_future_type<Iterator>,Iterator>::type boost::wait_for_any(Iterator begin,Iterator end)
```

AST · строки 148–160

```
150 Если (begin == end)
150   Возвращает end
152 Объявляет — detail::waiter_for_any_in_seq<typename std::iterator_traits<Iterator>::value_type> waiter;
153 Цикл — for (Iterator current = begin; current != end; ++current)
155   Вызывает waiter.add(*current)
158 Вызывает std::advance( begin, waiter.wait() )
159 Возвращает begin
```

<a id="sym-1758472"></a>

## boost::this_thread::interruption_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/interruption.hpp, строка 16 · prototype

```
void BOOST_THREAD_DECL boost::this_thread::interruption_point()
```

Реализация для этой записи пока не установлена.

<a id="sym-1758473"></a>

## boost::this_thread::interruption_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/interruption.hpp, строка 17 · prototype

```
bool BOOST_THREAD_DECL boost::this_thread::interruption_enabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1758474"></a>

## boost::this_thread::interruption_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/interruption.hpp, строка 18 · prototype

```
bool BOOST_THREAD_DECL boost::this_thread::interruption_requested()
```

Реализация для этой записи пока не установлена.

<a id="sym-1758475"></a>

## boost::is_locked_by_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/is_locked_by_this_thread.hpp, строка 26 · function

```
bool boost::is_locked_by_this_thread(testable_mutex<Lockable> const & mtx)
```

Возвращает результат mtx.is_locked_by_this_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает mtx.is_locked_by_this_thread()
```

<a id="sym-1758476"></a>

## boost::is_locked_by_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/is_locked_by_this_thread.hpp, строка 31 · function

```
bool boost::is_locked_by_this_thread(Lockable const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-1758477"></a>

## boost::latch::count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 30 · function

```
bool boost::latch::count_down(unique_lock<mutex> &)
```

AST · строки 30–42

```
33 Вызывает BOOST_ASSERT(count_ > 0)
34 Если (--count_ == 0)
36   Операция — ++generation_
38   Вызывает cond_.notify_all()
39   Возвращает true
41 Возвращает false
```

<a id="sym-1758478"></a>

## boost::latch::try_count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 46 · function

```
bool boost::latch::try_count_down(unique_lock<mutex> & lk)
```

AST · строки 46–53

```
48 Если (count_ > 0)
50   Возвращает count_down(lk)
52 Возвращает true
```

<a id="sym-1758479"></a>

## boost::latch::latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 58 · function

```
latch boost::latch::latch(std::size_t count)
```

AST · строки 58–61

```
58 Инициализирует — : count_(count), generation_(0)
60 Пустое тело функции.
```

<a id="sym-1758480"></a>

## boost::latch::~latch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 66 · function

```
boost::latch::~latch()
```

AST · строки 66–69

```
67 Пустое тело функции.
```

<a id="sym-1758481"></a>

## boost::latch::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 72 · function

```
void boost::latch::wait()
```

AST · строки 72–78

```
74 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
75 Если (count_ == 0)
75   Завершает вызов без значения
76 Объявляет — std::size_t generation(generation_);
77 Вызывает cond_.wait(lk, detail::not_equal(generation, generation_))
```

<a id="sym-1758482"></a>

## boost::latch::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 81 · function

```
bool boost::latch::try_wait()
```

AST · строки 81–85

```
83 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
84 Возвращает (count_ == 0)
```

<a id="sym-1758483"></a>

## boost::latch::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 90 · function

```
cv_status boost::latch::wait_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 90–98

```
92 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
93 Если (count_ == 0)
93   Возвращает cv_status::no_timeout
94 Объявляет — std::size_t generation(generation_);
95 Возвращает cond_.wait_for(lk, rel_time, detail::not_equal(generation, generation_)) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1758484"></a>

## boost::latch::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 103 · function

```
cv_status boost::latch::wait_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 103–111

```
105 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
106 Если (count_ == 0)
106   Возвращает cv_status::no_timeout
107 Объявляет — std::size_t generation(generation_);
108 Возвращает cond_.wait_until(lk, abs_time, detail::not_equal(generation, generation_)) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1758485"></a>

## boost::latch::count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 115 · function

```
void boost::latch::count_down()
```

AST · строки 115–119

```
117 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
118 Вызывает count_down(lk)
```

<a id="sym-1758486"></a>

## boost::latch::try_count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 122 · function

```
bool boost::latch::try_count_down()
```

AST · строки 122–126

```
124 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
125 Возвращает try_count_down(lk)
```

<a id="sym-1758487"></a>

## boost::latch::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 127 · function

```
void boost::latch::signal()
```

Передаёт управление count_down без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает count_down()
```

<a id="sym-1758488"></a>

## boost::latch::count_down_and_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 135 · function

```
void boost::latch::count_down_and_wait()
```

AST · строки 135–144

```
137 Объявляет — boost::unique_lock<boost::mutex> lk(mutex_);
138 Объявляет — std::size_t generation(generation_);
139 Если (count_down(lk))
141   Завершает вызов без значения
143 Вызывает cond_.wait(lk, detail::not_equal(generation, generation_))
```

<a id="sym-1758489"></a>

## boost::latch::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 145 · function

```
void boost::latch::sync()
```

Передаёт управление count_down_and_wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает count_down_and_wait()
```

<a id="sym-1758490"></a>

## boost::latch::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/latch.hpp, строка 152 · function

```
void boost::latch::reset(std::size_t count)
```

AST · строки 152–157

```
154 Объявляет — boost::lock_guard<boost::mutex> lk(mutex_);
156 Записывает в count_ значение count
```

<a id="sym-1758491"></a>

## boost::detail::try_lock_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 24 · function

```
unsigned boost::detail::try_lock_internal(MutexType1 & m1,MutexType2 & m2)
```

AST · строки 24–37

```
26 Объявляет — boost::unique_lock<MutexType1> l1(m1, boost::try_to_lock);
27 Если (!l1)
29   Возвращает 1
31 Если (!m2.try_lock())
33   Возвращает 2
35 Вызывает l1.release()
36 Возвращает 0
```

<a id="sym-1758492"></a>

## boost::detail::try_lock_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 40 · function

```
unsigned boost::detail::try_lock_internal(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3)
```

AST · строки 40–53

```
42 Объявляет — boost::unique_lock<MutexType1> l1(m1, boost::try_to_lock);
43 Если (!l1)
45   Возвращает 1
47 Если (unsigned const failed_lock=try_lock_internal(m2,m3))
49   Возвращает failed_lock + 1
51 Вызывает l1.release()
52 Возвращает 0
```

<a id="sym-1758493"></a>

## boost::detail::try_lock_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 56 · function

```
unsigned boost::detail::try_lock_internal(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4)
```

AST · строки 56–69

```
58 Объявляет — boost::unique_lock<MutexType1> l1(m1, boost::try_to_lock);
59 Если (!l1)
61   Возвращает 1
63 Если (unsigned const failed_lock=try_lock_internal(m2,m3,m4))
65   Возвращает failed_lock + 1
67 Вызывает l1.release()
68 Возвращает 0
```

<a id="sym-1758494"></a>

## boost::detail::try_lock_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 72 · function

```
unsigned boost::detail::try_lock_internal(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4,MutexType5 & m5)
```

AST · строки 72–85

```
74 Объявляет — boost::unique_lock<MutexType1> l1(m1, boost::try_to_lock);
75 Если (!l1)
77   Возвращает 1
79 Если (unsigned const failed_lock=try_lock_internal(m2,m3,m4,m5))
81   Возвращает failed_lock + 1
83 Вызывает l1.release()
84 Возвращает 0
```

<a id="sym-1758495"></a>

## boost::detail::lock_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 88 · function

```
unsigned boost::detail::lock_helper(MutexType1 & m1,MutexType2 & m2)
```

AST · строки 88–97

```
90 Объявляет — boost::unique_lock<MutexType1> l1(m1);
91 Если (!m2.try_lock())
93   Возвращает 1
95 Вызывает l1.release()
96 Возвращает 0
```

<a id="sym-1758496"></a>

## boost::detail::lock_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 100 · function

```
unsigned boost::detail::lock_helper(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3)
```

AST · строки 100–109

```
102 Объявляет — boost::unique_lock<MutexType1> l1(m1);
103 Если (unsigned const failed_lock=try_lock_internal(m2,m3))
105   Возвращает failed_lock
107 Вызывает l1.release()
108 Возвращает 0
```

<a id="sym-1758497"></a>

## boost::detail::lock_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 112 · function

```
unsigned boost::detail::lock_helper(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4)
```

AST · строки 112–121

```
114 Объявляет — boost::unique_lock<MutexType1> l1(m1);
115 Если (unsigned const failed_lock=try_lock_internal(m2,m3,m4))
117   Возвращает failed_lock
119 Вызывает l1.release()
120 Возвращает 0
```

<a id="sym-1758498"></a>

## boost::detail::lock_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 124 · function

```
unsigned boost::detail::lock_helper(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4,MutexType5 & m5)
```

AST · строки 124–133

```
126 Объявляет — boost::unique_lock<MutexType1> l1(m1);
127 Если (unsigned const failed_lock=try_lock_internal(m2,m3,m4,m5))
129   Возвращает failed_lock
131 Вызывает l1.release()
132 Возвращает 0
```

<a id="sym-1758499"></a>

## boost::detail::lock_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 144 · function

```
void boost::detail::lock_impl(MutexType1 & m1,MutexType2 & m2,is_mutex_type_wrapper<true>)
```

AST · строки 144–163

```
146 Объявляет — unsigned const lock_count = 2;
147 Объявляет — unsigned lock_first = 0;
148 Цикл — for (;;)
150   Выбор ветви — switch (lock_first)
152     Ветка 0
153       Записывает в lock_first значение detail::lock_helper(m1, m2)
154       Если (!lock_first)
154         Завершает вызов без значения
155       Выходит из ближайшего цикла или switch — break;
156     Ветка 1
157       Записывает в lock_first значение detail::lock_helper(m2, m1)
158       Если (!lock_first)
158         Завершает вызов без значения
159       Записывает в lock_first значение (lock_first + 1) % lock_count
160       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1758500"></a>

## boost::detail::lock_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 166 · prototype

```
void boost::detail::lock_impl(Iterator begin,Iterator end,is_mutex_type_wrapper<false>)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758521)

<a id="sym-1758501"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 170 · function

```
void boost::lock(MutexType1 & m1,MutexType2 & m2)
```

AST · строки 170–173

```
172 Вызывает detail::lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758502"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 176 · function

```
void boost::lock(const MutexType1 & m1,MutexType2 & m2)
```

AST · строки 176–179

```
178 Вызывает detail::lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758503"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 182 · function

```
void boost::lock(MutexType1 & m1,const MutexType2 & m2)
```

AST · строки 182–185

```
184 Вызывает detail::lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758504"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 188 · function

```
void boost::lock(const MutexType1 & m1,const MutexType2 & m2)
```

AST · строки 188–191

```
190 Вызывает detail::lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758505"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 194 · function

```
void boost::lock(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3)
```

AST · строки 194–218

```
196 Объявляет — unsigned const lock_count = 3;
197 Объявляет — unsigned lock_first = 0;
198 Цикл — for (;;)
200   Выбор ветви — switch (lock_first)
202     Ветка 0
203       Записывает в lock_first значение detail::lock_helper(m1, m2, m3)
204       Если (!lock_first)
204         Завершает вызов без значения
205       Выходит из ближайшего цикла или switch — break;
206     Ветка 1
207       Записывает в lock_first значение detail::lock_helper(m2, m3, m1)
208       Если (!lock_first)
208         Завершает вызов без значения
209       Записывает в lock_first значение (lock_first + 1) % lock_count
210       Выходит из ближайшего цикла или switch — break;
211     Ветка 2
212       Записывает в lock_first значение detail::lock_helper(m3, m1, m2)
213       Если (!lock_first)
213         Завершает вызов без значения
214       Записывает в lock_first значение (lock_first + 2) % lock_count
215       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1758506"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 221 · function

```
void boost::lock(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4)
```

AST · строки 221–250

```
223 Объявляет — unsigned const lock_count = 4;
224 Объявляет — unsigned lock_first = 0;
225 Цикл — for (;;)
227   Выбор ветви — switch (lock_first)
229     Ветка 0
230       Записывает в lock_first значение detail::lock_helper(m1, m2, m3, m4)
231       Если (!lock_first)
231         Завершает вызов без значения
232       Выходит из ближайшего цикла или switch — break;
233     Ветка 1
234       Записывает в lock_first значение detail::lock_helper(m2, m3, m4, m1)
235       Если (!lock_first)
235         Завершает вызов без значения
236       Записывает в lock_first значение (lock_first + 1) % lock_count
237       Выходит из ближайшего цикла или switch — break;
238     Ветка 2
239       Записывает в lock_first значение detail::lock_helper(m3, m4, m1, m2)
240       Если (!lock_first)
240         Завершает вызов без значения
241       Записывает в lock_first значение (lock_first + 2) % lock_count
242       Выходит из ближайшего цикла или switch — break;
243     Ветка 3
244       Записывает в lock_first значение detail::lock_helper(m4, m1, m2, m3)
245       Если (!lock_first)
245         Завершает вызов без значения
246       Записывает в lock_first значение (lock_first + 3) % lock_count
247       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1758507"></a>

## boost::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 253 · function

```
void boost::lock(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4,MutexType5 & m5)
```

AST · строки 253–287

```
255 Объявляет — unsigned const lock_count = 5;
256 Объявляет — unsigned lock_first = 0;
257 Цикл — for (;;)
259   Выбор ветви — switch (lock_first)
261     Ветка 0
262       Записывает в lock_first значение detail::lock_helper(m1, m2, m3, m4, m5)
263       Если (!lock_first)
263         Завершает вызов без значения
264       Выходит из ближайшего цикла или switch — break;
265     Ветка 1
266       Записывает в lock_first значение detail::lock_helper(m2, m3, m4, m5, m1)
267       Если (!lock_first)
267         Завершает вызов без значения
268       Записывает в lock_first значение (lock_first + 1) % lock_count
269       Выходит из ближайшего цикла или switch — break;
270     Ветка 2
271       Записывает в lock_first значение detail::lock_helper(m3, m4, m5, m1, m2)
272       Если (!lock_first)
272         Завершает вызов без значения
273       Записывает в lock_first значение (lock_first + 2) % lock_count
274       Выходит из ближайшего цикла или switch — break;
275     Ветка 3
276       Записывает в lock_first значение detail::lock_helper(m4, m5, m1, m2, m3)
277       Если (!lock_first)
277         Завершает вызов без значения
278       Записывает в lock_first значение (lock_first + 3) % lock_count
279       Выходит из ближайшего цикла или switch — break;
280     Ветка 4
281       Записывает в lock_first значение detail::lock_helper(m5, m1, m2, m3, m4)
282       Если (!lock_first)
282         Завершает вызов без значения
283       Записывает в lock_first значение (lock_first + 4) % lock_count
284       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1758508"></a>

## boost::detail::try_lock_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 304 · function

```
int boost::detail::try_lock_impl(MutexType1 & m1,MutexType2 & m2,is_mutex_type_wrapper<true>)
```

AST · строки 304–307

```
306 Возвращает ((int) detail::try_lock_internal(m1, m2)) - 1
```

<a id="sym-1758509"></a>

## boost::detail::try_lock_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 310 · prototype

```
Iterator boost::detail::try_lock_impl(Iterator begin,Iterator end,is_mutex_type_wrapper<false>)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758520)

<a id="sym-1758510"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 314 · function

```
detail::try_lock_impl_return<MutexType1>::type boost::try_lock(MutexType1 & m1,MutexType2 & m2)
```

AST · строки 314–317

```
316 Возвращает detail::try_lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758511"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 320 · function

```
detail::try_lock_impl_return<MutexType1>::type boost::try_lock(const MutexType1 & m1,MutexType2 & m2)
```

AST · строки 320–323

```
322 Возвращает detail::try_lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758512"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 326 · function

```
detail::try_lock_impl_return<MutexType1>::type boost::try_lock(MutexType1 & m1,const MutexType2 & m2)
```

AST · строки 326–329

```
328 Возвращает detail::try_lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758513"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 332 · function

```
detail::try_lock_impl_return<MutexType1>::type boost::try_lock(const MutexType1 & m1,const MutexType2 & m2)
```

AST · строки 332–335

```
334 Возвращает detail::try_lock_impl(m1, m2, detail::is_mutex_type_wrapper<is_mutex_type<MutexType1>::value>())
```

<a id="sym-1758514"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 338 · function

```
int boost::try_lock(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3)
```

AST · строки 338–341

```
340 Возвращает ((int) detail::try_lock_internal(m1, m2, m3)) - 1
```

<a id="sym-1758515"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 344 · function

```
int boost::try_lock(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4)
```

AST · строки 344–347

```
346 Возвращает ((int) detail::try_lock_internal(m1, m2, m3, m4)) - 1
```

<a id="sym-1758516"></a>

## boost::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 350 · function

```
int boost::try_lock(MutexType1 & m1,MutexType2 & m2,MutexType3 & m3,MutexType4 & m4,MutexType5 & m5)
```

AST · строки 350–353

```
352 Возвращает ((int) detail::try_lock_internal(m1, m2, m3, m4, m5)) - 1
```

<a id="sym-1758517"></a>

## boost::detail::range_lock_guard::range_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 363 · function

```
boost::detail::range_lock_guard::range_lock_guard(Iterator begin_,Iterator end_)
```

AST · строки 363–367

```
363 Инициализирует — : begin(begin_), end(end_)
366 Вызывает boost::lock(begin, end)
```

<a id="sym-1758518"></a>

## boost::detail::range_lock_guard::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 369 · function

```
void boost::detail::range_lock_guard::release()
```

Выполняет присваивание begin из end. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–372

```
371 Записывает в begin значение end
```

<a id="sym-1758519"></a>

## boost::detail::range_lock_guard::~range_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 374 · function

```
boost::detail::range_lock_guard::~range_lock_guard()
```

AST · строки 374–380

```
376 Цикл — for (; begin != end; ++begin)
378   Вызывает begin->unlock()
```

<a id="sym-1758520"></a>

## boost::detail::try_lock_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 384 · function

```
Iterator boost::detail::try_lock_impl(Iterator begin,Iterator end,is_mutex_type_wrapper<false>)
```

AST · строки 384–405

```
387 Если (begin == end)
389   Возвращает end
391 Операция — typedef typename std::iterator_traits<Iterator>::value_type lock_type;
392 Объявляет — unique_lock<lock_type> guard(*begin, try_to_lock);
394 Если (!guard.owns_lock())
396   Возвращает begin
398 Объявляет — Iterator const failed = boost::try_lock(++begin, end);
399 Если (failed == end)
401   Вызывает guard.release()
404 Возвращает failed
```

<a id="sym-1758521"></a>

## boost::detail::lock_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_algorithms.hpp, строка 411 · function

```
void boost::detail::lock_impl(Iterator begin,Iterator end,is_mutex_type_wrapper<false>)
```

AST · строки 411–461

```
413 Операция — typedef typename std::iterator_traits<Iterator>::value_type lock_type;
415 Если (begin == end)
417   Завершает вызов без значения
419 Объявляет — bool start_with_begin = true;
420 Объявляет — Iterator second = begin;
421 Операция — ++second
422 Объявляет — Iterator next = second;
424 Цикл — for (;;)
426   Объявляет — unique_lock<lock_type> begin_lock(*begin, defer_lock);
427   Если (start_with_begin)
429     Вызывает begin_lock.lock()
430     Объявляет — Iterator const failed_lock = boost::try_lock(next, end);
431     Если (failed_lock == end)
433       Вызывает begin_lock.release()
434       Завершает вызов без значения
436     Записывает в start_with_begin значение false
437     Записывает в next значение failed_lock
439   Иначе
441     Объявляет — detail::range_lock_guard<Iterator> guard(next, end);
442     Если (begin_lock.try_lock())
444       Объявляет — Iterator const failed_lock = boost::try_lock(second, next);
445       Если (failed_lock == next)
447         Вызывает begin_lock.release()
448         Вызывает guard.release()
449         Завершает вызов без значения
451       Записывает в start_with_begin значение false
452       Записывает в next значение failed_lock
454     Иначе
456       Записывает в start_with_begin значение true
457       Записывает в next значение second
```

<a id="sym-1758522"></a>

## boost::BasicLock::cvt_mutex_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 33 · function

```
void boost::BasicLock::cvt_mutex_ptr(mutex_type *)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1758523"></a>

## boost::BasicLock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 36 · function

```
boost::BasicLock::BOOST_CONCEPT_USAGE(BasicLock)
```

AST · строки 36–52

```
38 Объявляет — const Lk l1(mtx);
39 Объявляет — Lk l2(mtx, defer_lock);
40 Объявляет — Lk l3(mtx, adopt_lock);
41 Объявляет — Lk l4(( Lk()));
42 Объявляет — Lk l5(( boost::move(l2)));
43 Вызывает cvt_mutex_ptr(l1.mutex())
44 Если (l1.owns_lock())
44   Завершает вызов без значения
45 Если (l1)
45   Завершает вызов без значения
46 Если (!l1)
46   Завершает вызов без значения
48 Вызывает l2.lock()
49 Вызывает l2.unlock()
50 Вызывает l2.release()
```

<a id="sym-1758524"></a>

## boost::BasicLock::BasicLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 53 · function

```
boost::BasicLock::BasicLock()
```

AST · строки 53–55

```
53 Инициализирует — : mtx(*static_cast<mutex_type*>(0))
55 Пустое тело функции.
```

<a id="sym-1758525"></a>

## boost::BasicLock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 57 · prototype

```
BasicLock boost::BasicLock::operator =(BasicLock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758526"></a>

## boost::Lock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 69 · function

```
boost::Lock::BOOST_CONCEPT_USAGE(Lock)
```

AST · строки 69–73

```
71 Объявляет — Lk l1(mtx, try_to_lock);
72 Если (l1.try_lock())
72   Завершает вызов без значения
```

<a id="sym-1758527"></a>

## boost::Lock::Lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 74 · function

```
boost::Lock::Lock()
```

AST · строки 74–76

```
74 Инициализирует — : mtx(*static_cast<mutex_type*>(0))
76 Пустое тело функции.
```

<a id="sym-1758528"></a>

## boost::Lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 78 · prototype

```
Lock boost::Lock::operator =(Lock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758529"></a>

## boost::TimedLock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 89 · function

```
boost::TimedLock::BOOST_CONCEPT_USAGE(TimedLock)
```

AST · строки 89–95

```
91 Объявляет — const Lk l1(mtx, t);
92 Объявляет — Lk l2(mtx, d);
93 Если (l1.try_lock_until(t))
93   Завершает вызов без значения
94 Если (l1.try_lock_for(d))
94   Завершает вызов без значения
```

<a id="sym-1758530"></a>

## boost::TimedLock::TimedLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 96 · function

```
boost::TimedLock::TimedLock()
```

AST · строки 96–98

```
96 Инициализирует — : mtx(*static_cast<mutex_type*>(0))
98 Пустое тело функции.
```

<a id="sym-1758531"></a>

## boost::TimedLock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 100 · prototype

```
TimedLock boost::TimedLock::operator =(TimedLock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758532"></a>

## boost::UniqueLock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 112 · function

```
boost::UniqueLock::BOOST_CONCEPT_USAGE(UniqueLock)
```

AST · строки 112–115

```
113 Пустое тело функции.
```

<a id="sym-1758533"></a>

## boost::UniqueLock::UniqueLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 116 · function

```
boost::UniqueLock::UniqueLock()
```

AST · строки 116–118

```
116 Инициализирует — : mtx(*static_cast<mutex_type*>(0))
118 Пустое тело функции.
```

<a id="sym-1758534"></a>

## boost::UniqueLock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 120 · prototype

```
UniqueLock boost::UniqueLock::operator =(UniqueLock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758535"></a>

## boost::SharedLock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 130 · function

```
boost::SharedLock::BOOST_CONCEPT_USAGE(SharedLock)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1758536"></a>

## boost::SharedLock::SharedLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 133 · function

```
boost::SharedLock::SharedLock()
```

AST · строки 133–135

```
133 Инициализирует — : mtx(*static_cast<mutex_type*>(0))
135 Пустое тело функции.
```

<a id="sym-1758537"></a>

## boost::SharedLock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 137 · prototype

```
SharedLock boost::SharedLock::operator =(SharedLock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758538"></a>

## boost::UpgradeLock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 148 · function

```
boost::UpgradeLock::BOOST_CONCEPT_USAGE(UpgradeLock)
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-1758539"></a>

## boost::UpgradeLock::UpgradeLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 151 · function

```
boost::UpgradeLock::UpgradeLock()
```

AST · строки 151–153

```
151 Инициализирует — : mtx(*static_cast<mutex_type*>(0))
153 Пустое тело функции.
```

<a id="sym-1758540"></a>

## boost::UpgradeLock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 155 · prototype

```
UpgradeLock boost::UpgradeLock::operator =(UpgradeLock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758541"></a>

## boost::StrictLock::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 180 · function

```
boost::StrictLock::BOOST_CONCEPT_USAGE(StrictLock)
```

AST · строки 180–183

```
182 Если (l1.owns_lock(&mtx))
182   Завершает вызов без значения
```

<a id="sym-1758542"></a>

## boost::StrictLock::StrictLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 184 · function

```
boost::StrictLock::StrictLock()
```

AST · строки 184–187

```
184 Инициализирует — : l1(*static_cast<Lk*>(0)), mtx(*static_cast<mutex_type*>(0))
187 Пустое тело функции.
```

<a id="sym-1758543"></a>

## boost::StrictLock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_concepts.hpp, строка 189 · prototype

```
StrictLock boost::StrictLock::operator =(StrictLock const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758544"></a>

## boost::make_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 20 · function

```
unique_lock<Lockable> boost::make_unique_lock(Lockable & mtx)
```

AST · строки 20–23

```
22 Возвращает unique_lock<Lockable> (mtx)
```

<a id="sym-1758545"></a>

## boost::make_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 26 · function

```
unique_lock<Lockable> boost::make_unique_lock(Lockable & mtx,adopt_lock_t)
```

AST · строки 26–29

```
28 Возвращает unique_lock<Lockable> (mtx, adopt_lock)
```

<a id="sym-1758546"></a>

## boost::make_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 32 · function

```
unique_lock<Lockable> boost::make_unique_lock(Lockable & mtx,defer_lock_t)
```

AST · строки 32–35

```
34 Возвращает unique_lock<Lockable> (mtx, defer_lock)
```

<a id="sym-1758547"></a>

## boost::make_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 38 · function

```
unique_lock<Lockable> boost::make_unique_lock(Lockable & mtx,try_to_lock_t)
```

AST · строки 38–41

```
40 Возвращает unique_lock<Lockable> (mtx, try_to_lock)
```

<a id="sym-1758548"></a>

## boost::make_unique_locks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 46 · function

```
std::tuple<unique_lock<Lockable>...> boost::make_unique_locks(Lockable &...mtx)
```

AST · строки 46–50

```
48 Вызывает boost::lock(mtx...)
49 Возвращает std::tuple<unique_lock<Lockable> ...>(unique_lock<Lockable>(mtx, adopt_lock)...)
```

<a id="sym-1758549"></a>

## boost::make_unique_locks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 53 · function

```
std::tuple<unique_lock<L1>,unique_lock<L2>> boost::make_unique_locks(L1 & m1,L2 & m2)
```

AST · строки 53–60

```
55 Вызывает boost::lock(m1, m2)
56 Возвращает std::tuple<unique_lock<L1>,unique_lock<L2> >( unique_lock<L1>(m1, adopt_lock), unique_lock<L2>(m2, adopt_lock) )
```

<a id="sym-1758550"></a>

## boost::make_unique_locks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_factories.hpp, строка 62 · function

```
std::tuple<unique_lock<L1>,unique_lock<L2>,unique_lock<L3>> boost::make_unique_locks(L1 & m1,L2 & m2,L3 & m3)
```

AST · строки 62–70

```
64 Вызывает boost::lock(m1, m2, m3)
65 Возвращает std::tuple<unique_lock<L1>,unique_lock<L2>,unique_lock<L3> >( unique_lock<L1>(m1, adopt_lock), unique_lock<L2>(m2, adopt_lock), unique_lock<L3>(m3, adopt_lock) )
```

<a id="sym-1758551"></a>

## boost::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 35 · function

```
lock_guard boost::lock_guard::lock_guard(Mutex & m_)
```

Передаёт управление m.lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 35–39

```
38 Вызывает m.lock()
```

<a id="sym-1758552"></a>

## boost::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 41 · function

```
boost::lock_guard::lock_guard(Mutex & m_,adopt_lock_t)
```

Границы Ctags · строки 41–47

```
44 Ветка препроцессора — #if ! defined BOOST_THREAD_PROVIDES_NESTED_LOCKS
45   Вызывает BOOST_ASSERT(is_locked_by_this_thread(m))
```

<a id="sym-1758553"></a>

## boost::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 50 · function

```
boost::lock_guard::lock_guard(std::initializer_list<thread_detail::lockable_wrapper<Mutex>> l_)
```

AST · строки 50–54

```
50 Инициализирует — : m(*(const_cast<thread_detail::lockable_wrapper<Mutex>*>(l_.begin())->m))
53 Вызывает m.lock()
```

<a id="sym-1758554"></a>

## boost::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 56 · function

```
boost::lock_guard::lock_guard(std::initializer_list<thread_detail::lockable_adopt_wrapper<Mutex>> l_)
```

AST · строки 56–62

```
56 Инициализирует — : m(*(const_cast<thread_detail::lockable_adopt_wrapper<Mutex>*>(l_.begin())->m))
59 Ветка препроцессора — #if ! defined BOOST_THREAD_PROVIDES_NESTED_LOCKS
60   Вызывает BOOST_ASSERT(is_locked_by_this_thread(m))
```

<a id="sym-1758555"></a>

## boost::lock_guard::BOOST_THREAD_RELEASE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 65 · function

```
~lock_guard () boost::lock_guard::BOOST_THREAD_RELEASE()
```

Передаёт управление m.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает m.unlock()
```

<a id="sym-1758556"></a>

## boost::make_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 74 · function

```
lock_guard<Lockable> boost::make_lock_guard(Lockable & mtx)
```

AST · строки 74–77

```
76 Возвращает { thread_detail::lockable_wrapper<Lockable>(mtx) }
```

<a id="sym-1758557"></a>

## boost::make_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_guard.hpp, строка 79 · function

```
lock_guard<Lockable> boost::make_lock_guard(Lockable & mtx,adopt_lock_t)
```

AST · строки 79–82

```
81 Возвращает { thread_detail::lockable_adopt_wrapper<Lockable>(mtx) }
```

<a id="sym-1758558"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 54 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758559"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 59 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758560"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 65 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758561"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 70 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758562"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 76 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758563"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 81 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758564"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 87 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758565"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 92 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758566"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 106 · prototype

```
boost::unique_lock::unique_lock(upgrade_lock<Mutex> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758567"></a>

## boost::unique_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 107 · prototype

```
unique_lock & boost::unique_lock::operator =(upgrade_lock<Mutex> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758568"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 117 · function

```
unique_lock boost::unique_lock::unique_lock()
```

Границы Ctags · строки 117–119

```
119 Пустое тело функции.
```

<a id="sym-1758569"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 121 · function

```
boost::unique_lock::unique_lock(Mutex & m_)
```

AST · строки 121–125

```
121 Инициализирует — : m(&m_), is_locked(false)
124 Вызывает lock()
```

<a id="sym-1758570"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 126 · function

```
boost::unique_lock::unique_lock(Mutex & m_,adopt_lock_t)
```

AST · строки 126–132

```
126 Инициализирует — : m(&m_), is_locked(true)
129 Ветка препроцессора — #if ! defined BOOST_THREAD_PROVIDES_NESTED_LOCKS
130   Вызывает BOOST_ASSERT(is_locked_by_this_thread(m))
```

<a id="sym-1758571"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 133 · function

```
boost::unique_lock::unique_lock(Mutex & m_,defer_lock_t)
```

AST · строки 133–135

```
133 Инициализирует — : m(&m_),is_locked(false)
135 Пустое тело функции.
```

<a id="sym-1758572"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 136 · function

```
boost::unique_lock::unique_lock(Mutex & m_,try_to_lock_t)
```

AST · строки 136–140

```
136 Инициализирует — : m(&m_), is_locked(false)
139 Вызывает try_lock()
```

<a id="sym-1758573"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 143 · function

```
boost::unique_lock::unique_lock(Mutex & m_,TimeDuration const & target_time)
```

AST · строки 143–147

```
143 Инициализирует — : m(&m_),is_locked(false)
146 Вызывает timed_lock(target_time)
```

<a id="sym-1758574"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 148 · function

```
boost::unique_lock::unique_lock(Mutex & m_,system_time const & target_time)
```

AST · строки 148–152

```
148 Инициализирует — : m(&m_),is_locked(false)
151 Вызывает timed_lock(target_time)
```

<a id="sym-1758575"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 156 · function

```
boost::unique_lock::unique_lock(Mutex & mtx,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 156–159

```
157 Инициализирует — : m(&mtx), is_locked(mtx.try_lock_until(t))
158 Пустое тело функции.
```

<a id="sym-1758576"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 161 · function

```
boost::unique_lock::unique_lock(Mutex & mtx,const chrono::duration<Rep,Period> & d)
```

AST · строки 161–164

```
162 Инициализирует — : m(&mtx), is_locked(mtx.try_lock_for(d))
163 Пустое тело функции.
```

<a id="sym-1758577"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 167 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF (unique_lock)other)
```

Границы Ctags · строки 167–172

```
170 Записывает в BOOST_THREAD_RV(other).is_locked значение false
171 Записывает в BOOST_THREAD_RV(other).m значение 0
```

<a id="sym-1758578"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 174 · prototype

```
BOOST_THREAD_EXPLICIT_LOCK_CONVERSION boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG upgrade_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758579"></a>

## boost::unique_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 178 · function

```
unique_lock & boost::unique_lock::operator =(BOOST_THREAD_RV_REF_BEG upgrade_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 178–183

```
180 Объявляет — unique_lock temp(::boost::move(other));
181 Вызывает swap(temp)
182 Возвращает *this
```

<a id="sym-1758580"></a>

## boost::unique_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 187 · function

```
unique_lock & boost::unique_lock::operator =(BOOST_THREAD_RV_REF (unique_lock)other)
```

Границы Ctags · строки 187–192

```
189 Объявляет — unique_lock temp(::boost::move(other));
190 Вызывает swap(temp)
191 Возвращает *this
```

<a id="sym-1758581"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 204 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG upgrade_lock<mutex_type> BOOST_THREAD_RV_REF_END ul,try_to_lock_t)
```

AST · строки 204–219

```
205 Инициализирует — : m(0),is_locked(false)
207 Если (BOOST_THREAD_RV(ul).owns_lock())
209   Если (BOOST_THREAD_RV(ul).mutex()->try_unlock_upgrade_and_lock())
211     Записывает в m значение BOOST_THREAD_RV(ul).release()
212     Записывает в is_locked значение true
215 Иначе
217   Записывает в m значение BOOST_THREAD_RV(ul).release()
```

<a id="sym-1758582"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 223 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG upgrade_lock<mutex_type> BOOST_THREAD_RV_REF_END ul,const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 223–239

```
225 Инициализирует — : m(0),is_locked(false)
227 Если (BOOST_THREAD_RV(ul).owns_lock())
229   Если (BOOST_THREAD_RV(ul).mutex()->try_unlock_upgrade_and_lock_until(abs_time))
231     Записывает в m значение BOOST_THREAD_RV(ul).release()
232     Записывает в is_locked значение true
235 Иначе
237   Записывает в m значение BOOST_THREAD_RV(ul).release()
```

<a id="sym-1758583"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 242 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG upgrade_lock<mutex_type> BOOST_THREAD_RV_REF_END ul,const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 242–258

```
244 Инициализирует — : m(0),is_locked(false)
246 Если (BOOST_THREAD_RV(ul).owns_lock())
248   Если (BOOST_THREAD_RV(ul).mutex()->try_unlock_upgrade_and_lock_for(rel_time))
250     Записывает в m значение BOOST_THREAD_RV(ul).release()
251     Записывает в is_locked значение true
254 Иначе
256   Записывает в m значение BOOST_THREAD_RV(ul).release()
```

<a id="sym-1758584"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 263 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG shared_lock<mutex_type> BOOST_THREAD_RV_REF_END sl,try_to_lock_t)
```

AST · строки 263–278

```
264 Инициализирует — : m(0),is_locked(false)
266 Если (BOOST_THREAD_RV(sl).owns_lock())
268   Если (BOOST_THREAD_RV(sl).mutex()->try_unlock_shared_and_lock())
270     Записывает в m значение BOOST_THREAD_RV(sl).release()
271     Записывает в is_locked значение true
274 Иначе
276   Записывает в m значение BOOST_THREAD_RV(sl).release()
```

<a id="sym-1758585"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 282 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG shared_lock<mutex_type> BOOST_THREAD_RV_REF_END sl,const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 282–298

```
284 Инициализирует — : m(0),is_locked(false)
286 Если (BOOST_THREAD_RV(sl).owns_lock())
288   Если (BOOST_THREAD_RV(sl).mutex()->try_unlock_shared_and_lock_until(abs_time))
290     Записывает в m значение BOOST_THREAD_RV(sl).release()
291     Записывает в is_locked значение true
294 Иначе
296   Записывает в m значение BOOST_THREAD_RV(sl).release()
```

<a id="sym-1758586"></a>

## boost::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 301 · function

```
boost::unique_lock::unique_lock(BOOST_THREAD_RV_REF_BEG shared_lock<mutex_type> BOOST_THREAD_RV_REF_END sl,const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 301–317

```
303 Инициализирует — : m(0),is_locked(false)
305 Если (BOOST_THREAD_RV(sl).owns_lock())
307   Если (BOOST_THREAD_RV(sl).mutex()->try_unlock_shared_and_lock_for(rel_time))
309     Записывает в m значение BOOST_THREAD_RV(sl).release()
310     Записывает в is_locked значение true
313 Иначе
315   Записывает в m значение BOOST_THREAD_RV(sl).release()
```

<a id="sym-1758587"></a>

## boost::unique_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 321 · function

```
void boost::unique_lock::swap(unique_lock & other)
```

AST · строки 321–325

```
323 Вызывает std::swap(m,other.m)
324 Вызывает std::swap(is_locked,other.is_locked)
```

<a id="sym-1758588"></a>

## boost::unique_lock::~unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 327 · function

```
boost::unique_lock::~unique_lock()
```

AST · строки 327–333

```
329 Если (owns_lock())
331   Вызывает m->unlock()
```

<a id="sym-1758589"></a>

## boost::unique_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 334 · function

```
void boost::unique_lock::lock()
```

AST · строки 334–348

```
336 Если (m == 0)
338   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
341 Если (owns_lock())
343   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
346 Вызывает m->lock()
347 Записывает в is_locked значение true
```

<a id="sym-1758590"></a>

## boost::unique_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 349 · function

```
bool boost::unique_lock::try_lock()
```

AST · строки 349–363

```
351 Если (m == 0)
353   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
356 Если (owns_lock())
358   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
361 Записывает в is_locked значение m->try_lock()
362 Возвращает is_locked
```

<a id="sym-1758591"></a>

## boost::unique_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 366 · function

```
bool boost::unique_lock::timed_lock(TimeDuration const & relative_time)
```

AST · строки 366–378

```
368 Если (m==0)
370   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
372 Если (owns_lock())
374   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
376 Записывает в is_locked значение m->timed_lock(relative_time)
377 Возвращает is_locked
```

<a id="sym-1758592"></a>

## boost::unique_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 380 · function

```
bool boost::unique_lock::timed_lock(::boost::system_time const & absolute_time)
```

AST · строки 380–392

```
382 Если (m==0)
384   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
386 Если (owns_lock())
388   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
390 Записывает в is_locked значение m->timed_lock(absolute_time)
391 Возвращает is_locked
```

<a id="sym-1758593"></a>

## boost::unique_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 393 · function

```
bool boost::unique_lock::timed_lock(::boost::xtime const & absolute_time)
```

AST · строки 393–405

```
395 Если (m==0)
397   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
399 Если (owns_lock())
401   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
403 Записывает в is_locked значение m->timed_lock(absolute_time)
404 Возвращает is_locked
```

<a id="sym-1758594"></a>

## boost::unique_lock::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 410 · function

```
bool boost::unique_lock::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 410–422

```
412 Если (m==0)
414   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
416 Если (owns_lock())
418   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
420 Записывает в is_locked значение m->try_lock_for(rel_time)
421 Возвращает is_locked
```

<a id="sym-1758595"></a>

## boost::unique_lock::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 424 · function

```
bool boost::unique_lock::try_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 424–436

```
426 Если (m==0)
428   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
430 Если (owns_lock())
432   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost unique_lock owns already the mutex"))
434 Записывает в is_locked значение m->try_lock_until(abs_time)
435 Возвращает is_locked
```

<a id="sym-1758596"></a>

## boost::unique_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 439 · function

```
void boost::unique_lock::unlock()
```

AST · строки 439–453

```
441 Если (m == 0)
443   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock has no mutex"))
446 Если (!owns_lock())
448   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost unique_lock doesn't own the mutex"))
451 Вызывает m->unlock()
452 Записывает в is_locked значение false
```

<a id="sym-1758597"></a>

## boost::unique_lock::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 457 · function

```
boost::unique_lock::operator bool_type() const
```

Границы Ctags · строки 457–460

```
459 Возвращает is_locked?&unique_lock::lock:0
```

<a id="sym-1758598"></a>

## boost::unique_lock::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 461 · function

```
bool boost::unique_lock::operator !() const
```

AST · строки 461–464

```
463 Возвращает !owns_lock()
```

<a id="sym-1758599"></a>

## boost::unique_lock::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 466 · function

```
boost::unique_lock::operator bool() const
```

Возвращает результат owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 466–469

```
468 Возвращает owns_lock()
```

<a id="sym-1758600"></a>

## boost::unique_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 471 · function

```
bool boost::unique_lock::owns_lock() const
```

AST · строки 471–474

```
473 Возвращает is_locked
```

<a id="sym-1758601"></a>

## boost::unique_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 476 · function

```
Mutex * boost::unique_lock::mutex() const
```

Границы Ctags · строки 476–479

```
478 Возвращает m
```

<a id="sym-1758602"></a>

## boost::unique_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 481 · function

```
Mutex * boost::unique_lock::release()
```

Границы Ctags · строки 481–487

```
483 Объявляет — Mutex* const res=m;
484 Записывает в m значение 0
485 Записывает в is_locked значение false
486 Возвращает res
```

<a id="sym-1758603"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 494 · function

```
void boost::swap(unique_lock<Mutex> & lhs,unique_lock<Mutex> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 494–498

```
497 Вызывает lhs.swap(rhs)
```

<a id="sym-1758604"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 513 · function

```
shared_lock boost::shared_lock::shared_lock()
```

Границы Ctags · строки 513–515

```
515 Пустое тело функции.
```

<a id="sym-1758605"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 517 · function

```
boost::shared_lock::shared_lock(Mutex & m_)
```

AST · строки 517–521

```
517 Инициализирует — : m(&m_),is_locked(false)
520 Вызывает lock()
```

<a id="sym-1758606"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 522 · function

```
boost::shared_lock::shared_lock(Mutex & m_,adopt_lock_t)
```

AST · строки 522–528

```
522 Инициализирует — : m(&m_),is_locked(true)
525 Ветка препроцессора — #if ! defined BOOST_THREAD_PROVIDES_NESTED_LOCKS
526   Вызывает BOOST_ASSERT(is_locked_by_this_thread(m))
```

<a id="sym-1758607"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 529 · function

```
boost::shared_lock::shared_lock(Mutex & m_,defer_lock_t)
```

AST · строки 529–531

```
529 Инициализирует — : m(&m_),is_locked(false)
531 Пустое тело функции.
```

<a id="sym-1758608"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 532 · function

```
boost::shared_lock::shared_lock(Mutex & m_,try_to_lock_t)
```

AST · строки 532–536

```
532 Инициализирует — : m(&m_),is_locked(false)
535 Вызывает try_lock()
```

<a id="sym-1758609"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 538 · function

```
boost::shared_lock::shared_lock(Mutex & m_,system_time const & target_time)
```

AST · строки 538–542

```
538 Инициализирует — : m(&m_),is_locked(false)
541 Вызывает timed_lock(target_time)
```

<a id="sym-1758610"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 546 · function

```
boost::shared_lock::shared_lock(Mutex & mtx,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 546–549

```
547 Инициализирует — : m(&mtx), is_locked(mtx.try_lock_shared_until(t))
548 Пустое тело функции.
```

<a id="sym-1758611"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 551 · function

```
boost::shared_lock::shared_lock(Mutex & mtx,const chrono::duration<Rep,Period> & d)
```

AST · строки 551–554

```
552 Инициализирует — : m(&mtx), is_locked(mtx.try_lock_shared_for(d))
553 Пустое тело функции.
```

<a id="sym-1758612"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 557 · function

```
boost::shared_lock::shared_lock(BOOST_THREAD_RV_REF_BEG shared_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

AST · строки 557–562

```
557 Инициализирует — : m(BOOST_THREAD_RV(other).m),is_locked(BOOST_THREAD_RV(other).is_locked)
560 Записывает в BOOST_THREAD_RV(other).is_locked значение false
561 Записывает в BOOST_THREAD_RV(other).m значение 0
```

<a id="sym-1758613"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 564 · function

```
BOOST_THREAD_EXPLICIT_LOCK_CONVERSION boost::shared_lock::shared_lock(BOOST_THREAD_RV_REF_BEG unique_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 564–573

```
567 Если (is_locked)
569   Вызывает m->unlock_and_lock_shared()
571 Записывает в BOOST_THREAD_RV(other).is_locked значение false
572 Записывает в BOOST_THREAD_RV(other).m значение 0
```

<a id="sym-1758614"></a>

## boost::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 575 · function

```
BOOST_THREAD_EXPLICIT_LOCK_CONVERSION boost::shared_lock::shared_lock(BOOST_THREAD_RV_REF_BEG upgrade_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 575–584

```
578 Если (is_locked)
580   Вызывает m->unlock_upgrade_and_lock_shared()
582 Записывает в BOOST_THREAD_RV(other).is_locked значение false
583 Записывает в BOOST_THREAD_RV(other).m значение 0
```

<a id="sym-1758615"></a>

## boost::shared_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 587 · function

```
shared_lock & boost::shared_lock::operator =(BOOST_THREAD_RV_REF_BEG shared_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 587–592

```
589 Объявляет — shared_lock temp(::boost::move(other));
590 Вызывает swap(temp)
591 Возвращает *this
```

<a id="sym-1758616"></a>

## boost::shared_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 594 · function

```
shared_lock & boost::shared_lock::operator =(BOOST_THREAD_RV_REF_BEG unique_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 594–599

```
596 Объявляет — shared_lock temp(::boost::move(other));
597 Вызывает swap(temp)
598 Возвращает *this
```

<a id="sym-1758617"></a>

## boost::shared_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 601 · function

```
shared_lock & boost::shared_lock::operator =(BOOST_THREAD_RV_REF_BEG upgrade_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 601–606

```
603 Объявляет — shared_lock temp(::boost::move(other));
604 Вызывает swap(temp)
605 Возвращает *this
```

<a id="sym-1758618"></a>

## boost::shared_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 609 · function

```
void boost::shared_lock::swap(shared_lock & other)
```

AST · строки 609–613

```
611 Вызывает std::swap(m,other.m)
612 Вызывает std::swap(is_locked,other.is_locked)
```

<a id="sym-1758619"></a>

## boost::shared_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 615 · function

```
Mutex * boost::shared_lock::mutex() const
```

Границы Ctags · строки 615–618

```
617 Возвращает m
```

<a id="sym-1758620"></a>

## boost::shared_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 620 · function

```
Mutex * boost::shared_lock::release()
```

Границы Ctags · строки 620–626

```
622 Объявляет — Mutex* const res=m;
623 Записывает в m значение 0
624 Записывает в is_locked значение false
625 Возвращает res
```

<a id="sym-1758621"></a>

## boost::shared_lock::~shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 628 · function

```
boost::shared_lock::~shared_lock()
```

AST · строки 628–634

```
630 Если (owns_lock())
632   Вызывает m->unlock_shared()
```

<a id="sym-1758622"></a>

## boost::shared_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 635 · function

```
void boost::shared_lock::lock()
```

AST · строки 635–647

```
637 Если (m==0)
639   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
641 Если (owns_lock())
643   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost shared_lock owns already the mutex"))
645 Вызывает m->lock_shared()
646 Записывает в is_locked значение true
```

<a id="sym-1758623"></a>

## boost::shared_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 648 · function

```
bool boost::shared_lock::try_lock()
```

AST · строки 648–660

```
650 Если (m==0)
652   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
654 Если (owns_lock())
656   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost shared_lock owns already the mutex"))
658 Записывает в is_locked значение m->try_lock_shared()
659 Возвращает is_locked
```

<a id="sym-1758624"></a>

## boost::shared_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 662 · function

```
bool boost::shared_lock::timed_lock(boost::system_time const & target_time)
```

AST · строки 662–674

```
664 Если (m==0)
666   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
668 Если (owns_lock())
670   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost shared_lock owns already the mutex"))
672 Записывает в is_locked значение m->timed_lock_shared(target_time)
673 Возвращает is_locked
```

<a id="sym-1758625"></a>

## boost::shared_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 676 · function

```
bool boost::shared_lock::timed_lock(Duration const & target_time)
```

AST · строки 676–688

```
678 Если (m==0)
680   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
682 Если (owns_lock())
684   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost shared_lock owns already the mutex"))
686 Записывает в is_locked значение m->timed_lock_shared(target_time)
687 Возвращает is_locked
```

<a id="sym-1758626"></a>

## boost::shared_lock::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 692 · function

```
bool boost::shared_lock::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 692–704

```
694 Если (m==0)
696   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
698 Если (owns_lock())
700   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost shared_lock owns already the mutex"))
702 Записывает в is_locked значение m->try_lock_shared_for(rel_time)
703 Возвращает is_locked
```

<a id="sym-1758627"></a>

## boost::shared_lock::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 706 · function

```
bool boost::shared_lock::try_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 706–718

```
708 Если (m==0)
710   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
712 Если (owns_lock())
714   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost shared_lock owns already the mutex"))
716 Записывает в is_locked значение m->try_lock_shared_until(abs_time)
717 Возвращает is_locked
```

<a id="sym-1758628"></a>

## boost::shared_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 720 · function

```
void boost::shared_lock::unlock()
```

AST · строки 720–732

```
722 Если (m==0)
724   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock has no mutex"))
726 Если (!owns_lock())
728   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost shared_lock doesn't own the mutex"))
730 Вызывает m->unlock_shared()
731 Записывает в is_locked значение false
```

<a id="sym-1758629"></a>

## boost::shared_lock::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 736 · function

```
boost::shared_lock::operator bool_type() const
```

Границы Ctags · строки 736–739

```
738 Возвращает is_locked?&shared_lock::lock:0
```

<a id="sym-1758630"></a>

## boost::shared_lock::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 740 · function

```
bool boost::shared_lock::operator !() const
```

AST · строки 740–743

```
742 Возвращает !owns_lock()
```

<a id="sym-1758631"></a>

## boost::shared_lock::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 745 · function

```
boost::shared_lock::operator bool() const
```

Возвращает результат owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 745–748

```
747 Возвращает owns_lock()
```

<a id="sym-1758632"></a>

## boost::shared_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 750 · function

```
bool boost::shared_lock::owns_lock() const
```

AST · строки 750–753

```
752 Возвращает is_locked
```

<a id="sym-1758633"></a>

## boost::BOOST_THREAD_DCL_MOVABLE_BEG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 757 · function

```
boost::BOOST_THREAD_DCL_MOVABLE_BEG(Mutex)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 757–763

```
762 Вызывает lhs.swap(rhs)
```

<a id="sym-1758634"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 776 · function

```
upgrade_lock boost::upgrade_lock::upgrade_lock()
```

Границы Ctags · строки 776–778

```
778 Пустое тело функции.
```

<a id="sym-1758635"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 780 · function

```
boost::upgrade_lock::upgrade_lock(Mutex & m_)
```

AST · строки 780–784

```
780 Инициализирует — : m(&m_), is_locked(false)
783 Вызывает lock()
```

<a id="sym-1758636"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 785 · function

```
boost::upgrade_lock::upgrade_lock(Mutex & m_,adopt_lock_t)
```

AST · строки 785–791

```
785 Инициализирует — : m(&m_), is_locked(true)
788 Ветка препроцессора — #if ! defined BOOST_THREAD_PROVIDES_NESTED_LOCKS
789   Вызывает BOOST_ASSERT(is_locked_by_this_thread(m))
```

<a id="sym-1758637"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 792 · function

```
boost::upgrade_lock::upgrade_lock(Mutex & m_,defer_lock_t)
```

AST · строки 792–794

```
792 Инициализирует — : m(&m_),is_locked(false)
794 Пустое тело функции.
```

<a id="sym-1758638"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 795 · function

```
boost::upgrade_lock::upgrade_lock(Mutex & m_,try_to_lock_t)
```

AST · строки 795–799

```
795 Инициализирует — : m(&m_), is_locked(false)
798 Вызывает try_lock()
```

<a id="sym-1758639"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 803 · function

```
boost::upgrade_lock::upgrade_lock(Mutex & mtx,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 803–806

```
804 Инициализирует — : m(&mtx), is_locked(mtx.try_lock_upgrade_until(t))
805 Пустое тело функции.
```

<a id="sym-1758640"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 808 · function

```
boost::upgrade_lock::upgrade_lock(Mutex & mtx,const chrono::duration<Rep,Period> & d)
```

AST · строки 808–811

```
809 Инициализирует — : m(&mtx), is_locked(mtx.try_lock_upgrade_for(d))
810 Пустое тело функции.
```

<a id="sym-1758641"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 814 · function

```
boost::upgrade_lock::upgrade_lock(BOOST_THREAD_RV_REF_BEG upgrade_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

AST · строки 814–819

```
814 Инициализирует — : m(BOOST_THREAD_RV(other).m),is_locked(BOOST_THREAD_RV(other).is_locked)
817 Записывает в BOOST_THREAD_RV(other).is_locked значение false
818 Записывает в BOOST_THREAD_RV(other).m значение 0
```

<a id="sym-1758642"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 821 · function

```
BOOST_THREAD_EXPLICIT_LOCK_CONVERSION boost::upgrade_lock::upgrade_lock(BOOST_THREAD_RV_REF_BEG unique_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 821–830

```
824 Если (is_locked)
826   Вызывает m->unlock_and_lock_upgrade()
828 Записывает в BOOST_THREAD_RV(other).is_locked значение false
829 Записывает в BOOST_THREAD_RV(other).m значение 0
```

<a id="sym-1758643"></a>

## boost::upgrade_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 833 · function

```
upgrade_lock & boost::upgrade_lock::operator =(BOOST_THREAD_RV_REF_BEG upgrade_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 833–838

```
835 Объявляет — upgrade_lock temp(::boost::move(other));
836 Вызывает swap(temp)
837 Возвращает *this
```

<a id="sym-1758644"></a>

## boost::upgrade_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 841 · function

```
upgrade_lock & boost::upgrade_lock::operator =(BOOST_THREAD_RV_REF_BEG unique_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 841–846

```
843 Объявляет — upgrade_lock temp(::boost::move(other));
844 Вызывает swap(temp)
845 Возвращает *this
```

<a id="sym-1758645"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 851 · function

```
boost::upgrade_lock::upgrade_lock(BOOST_THREAD_RV_REF_BEG shared_lock<mutex_type> BOOST_THREAD_RV_REF_END sl,try_to_lock_t)
```

AST · строки 851–866

```
852 Инициализирует — : m(0),is_locked(false)
854 Если (BOOST_THREAD_RV(sl).owns_lock())
856   Если (BOOST_THREAD_RV(sl).mutex()->try_unlock_shared_and_lock_upgrade())
858     Записывает в m значение BOOST_THREAD_RV(sl).release()
859     Записывает в is_locked значение true
862 Иначе
864   Записывает в m значение BOOST_THREAD_RV(sl).release()
```

<a id="sym-1758646"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 870 · function

```
boost::upgrade_lock::upgrade_lock(BOOST_THREAD_RV_REF_BEG shared_lock<mutex_type> BOOST_THREAD_RV_REF_END sl,const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 870–886

```
872 Инициализирует — : m(0),is_locked(false)
874 Если (BOOST_THREAD_RV(sl).owns_lock())
876   Если (BOOST_THREAD_RV(sl).mutex()->try_unlock_shared_and_lock_upgrade_until(abs_time))
878     Записывает в m значение BOOST_THREAD_RV(sl).release()
879     Записывает в is_locked значение true
882 Иначе
884   Записывает в m значение BOOST_THREAD_RV(sl).release()
```

<a id="sym-1758647"></a>

## boost::upgrade_lock::upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 889 · function

```
boost::upgrade_lock::upgrade_lock(BOOST_THREAD_RV_REF_BEG shared_lock<mutex_type> BOOST_THREAD_RV_REF_END sl,const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 889–905

```
891 Инициализирует — : m(0),is_locked(false)
893 Если (BOOST_THREAD_RV(sl).owns_lock())
895   Если (BOOST_THREAD_RV(sl).mutex()->try_unlock_shared_and_lock_upgrade_for(rel_time))
897     Записывает в m значение BOOST_THREAD_RV(sl).release()
898     Записывает в is_locked значение true
901 Иначе
903   Записывает в m значение BOOST_THREAD_RV(sl).release()
```

<a id="sym-1758648"></a>

## boost::upgrade_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 908 · function

```
void boost::upgrade_lock::swap(upgrade_lock & other)
```

AST · строки 908–912

```
910 Вызывает std::swap(m,other.m)
911 Вызывает std::swap(is_locked,other.is_locked)
```

<a id="sym-1758649"></a>

## boost::upgrade_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 913 · function

```
Mutex * boost::upgrade_lock::mutex() const
```

Границы Ctags · строки 913–916

```
915 Возвращает m
```

<a id="sym-1758650"></a>

## boost::upgrade_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 918 · function

```
Mutex * boost::upgrade_lock::release()
```

Границы Ctags · строки 918–924

```
920 Объявляет — Mutex* const res=m;
921 Записывает в m значение 0
922 Записывает в is_locked значение false
923 Возвращает res
```

<a id="sym-1758651"></a>

## boost::upgrade_lock::~upgrade_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 925 · function

```
boost::upgrade_lock::~upgrade_lock()
```

AST · строки 925–931

```
927 Если (owns_lock())
929   Вызывает m->unlock_upgrade()
```

<a id="sym-1758652"></a>

## boost::upgrade_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 932 · function

```
void boost::upgrade_lock::lock()
```

AST · строки 932–946

```
934 Если (m == 0)
936   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost upgrade_lock has no mutex"))
939 Если (owns_lock())
941   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost upgrade_lock owns already the mutex"))
944 Вызывает m->lock_upgrade()
945 Записывает в is_locked значение true
```

<a id="sym-1758653"></a>

## boost::upgrade_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 947 · function

```
bool boost::upgrade_lock::try_lock()
```

AST · строки 947–961

```
949 Если (m == 0)
951   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost upgrade_lock has no mutex"))
954 Если (owns_lock())
956   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost upgrade_lock owns already the mutex"))
959 Записывает в is_locked значение m->try_lock_upgrade()
960 Возвращает is_locked
```

<a id="sym-1758654"></a>

## boost::upgrade_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 962 · function

```
void boost::upgrade_lock::unlock()
```

AST · строки 962–976

```
964 Если (m == 0)
966   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost upgrade_lock has no mutex"))
969 Если (!owns_lock())
971   Вызывает boost::throw_exception( boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost upgrade_lock doesn't own the mutex"))
974 Вызывает m->unlock_upgrade()
975 Записывает в is_locked значение false
```

<a id="sym-1758655"></a>

## boost::upgrade_lock::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 979 · function

```
bool boost::upgrade_lock::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 979–991

```
981 Если (m==0)
983   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost upgrade_lock has no mutex"))
985 Если (owns_lock())
987   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost upgrade_lock owns already the mutex"))
989 Записывает в is_locked значение m->try_lock_upgrade_for(rel_time)
990 Возвращает is_locked
```

<a id="sym-1758656"></a>

## boost::upgrade_lock::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 993 · function

```
bool boost::upgrade_lock::try_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 993–1005

```
995 Если (m==0)
997   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::operation_not_permitted), "boost upgrade_lock has no mutex"))
999 Если (owns_lock())
1001   Вызывает boost::throw_exception(boost::lock_error(static_cast<int>(system::errc::resource_deadlock_would_occur), "boost upgrade_lock owns already the mutex"))
1003 Записывает в is_locked значение m->try_lock_upgrade_until(abs_time)
1004 Возвращает is_locked
```

<a id="sym-1758657"></a>

## boost::upgrade_lock::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1009 · function

```
boost::upgrade_lock::operator bool_type() const
```

Границы Ctags · строки 1009–1012

```
1011 Возвращает is_locked?&upgrade_lock::lock:0
```

<a id="sym-1758658"></a>

## boost::upgrade_lock::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1013 · function

```
bool boost::upgrade_lock::operator !() const
```

AST · строки 1013–1016

```
1015 Возвращает !owns_lock()
```

<a id="sym-1758659"></a>

## boost::upgrade_lock::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1018 · function

```
boost::upgrade_lock::operator bool() const
```

Возвращает результат owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1018–1021

```
1020 Возвращает owns_lock()
```

<a id="sym-1758660"></a>

## boost::upgrade_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1023 · function

```
bool boost::upgrade_lock::owns_lock() const
```

AST · строки 1023–1026

```
1025 Возвращает is_locked
```

<a id="sym-1758661"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1032 · function

```
void boost::swap(upgrade_lock<Mutex> & lhs,upgrade_lock<Mutex> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1036

```
1035 Вызывает lhs.swap(rhs)
```

<a id="sym-1758662"></a>

## boost::BOOST_THREAD_DCL_MOVABLE_BEG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1038 · function

```
boost::BOOST_THREAD_DCL_MOVABLE_BEG(Mutex)
```

Границы Ctags · строки 1038–1049

```
1044 Если (is_locked)
1046   Вызывает m->unlock_upgrade_and_lock()
1048 Вызывает BOOST_THREAD_RV(other).release()
```

<a id="sym-1758663"></a>

## boost::upgrade_to_unique_lock::upgrade_to_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1062 · function

```
upgrade_to_unique_lock boost::upgrade_to_unique_lock::upgrade_to_unique_lock(upgrade_lock<Mutex> & m_)
```

AST · строки 1062–1065

```
1062 Инициализирует — : source(&m_), exclusive(::boost::move(*source))
1064 Пустое тело функции.
```

<a id="sym-1758664"></a>

## boost::upgrade_to_unique_lock::~upgrade_to_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1066 · function

```
boost::upgrade_to_unique_lock::~upgrade_to_unique_lock()
```

AST · строки 1066–1072

```
1068 Если (source)
1070   Записывает в *source значение BOOST_THREAD_MAKE_RV_REF(upgrade_lock<Mutex> (::boost::move(exclusive)))
```

<a id="sym-1758665"></a>

## boost::upgrade_to_unique_lock::upgrade_to_unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1074 · function

```
boost::upgrade_to_unique_lock::upgrade_to_unique_lock(BOOST_THREAD_RV_REF_BEG upgrade_to_unique_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

AST · строки 1074–1078

```
1074 Инициализирует — : source(BOOST_THREAD_RV(other).source),exclusive(::boost::move(BOOST_THREAD_RV(other).exclusive))
1077 Записывает в BOOST_THREAD_RV(other).source значение 0
```

<a id="sym-1758666"></a>

## boost::upgrade_to_unique_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1081 · function

```
upgrade_to_unique_lock & boost::upgrade_to_unique_lock::operator =(BOOST_THREAD_RV_REF_BEG upgrade_to_unique_lock<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 1081–1086

```
1083 Объявляет — upgrade_to_unique_lock temp(::boost::move(other));
1084 Вызывает swap(temp)
1085 Возвращает *this
```

<a id="sym-1758667"></a>

## boost::upgrade_to_unique_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1088 · function

```
void boost::upgrade_to_unique_lock::swap(upgrade_to_unique_lock & other)
```

AST · строки 1088–1092

```
1090 Вызывает std::swap(source,other.source)
1091 Вызывает exclusive.swap(other.exclusive)
```

<a id="sym-1758668"></a>

## boost::upgrade_to_unique_lock::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1096 · function

```
boost::upgrade_to_unique_lock::operator bool_type() const
```

Границы Ctags · строки 1096–1099

```
1098 Возвращает exclusive.owns_lock()?&upgrade_to_unique_lock::swap:0
```

<a id="sym-1758669"></a>

## boost::upgrade_to_unique_lock::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1100 · function

```
bool boost::upgrade_to_unique_lock::operator !() const
```

AST · строки 1100–1103

```
1102 Возвращает !owns_lock()
```

<a id="sym-1758670"></a>

## boost::upgrade_to_unique_lock::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1105 · function

```
boost::upgrade_to_unique_lock::operator bool() const
```

Возвращает результат owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1105–1108

```
1107 Возвращает owns_lock()
```

<a id="sym-1758671"></a>

## boost::upgrade_to_unique_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1111 · function

```
bool boost::upgrade_to_unique_lock::owns_lock() const
```

Возвращает результат exclusive.owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1114

```
1113 Возвращает exclusive.owns_lock()
```

<a id="sym-1758672"></a>

## boost::upgrade_to_unique_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1115 · function

```
Mutex * boost::upgrade_to_unique_lock::mutex() const
```

Возвращает результат exclusive.mutex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1115–1118

```
1117 Возвращает exclusive.mutex()
```

<a id="sym-1758673"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1133 · function

```
try_lock_wrapper boost::detail::try_lock_wrapper::try_lock_wrapper()
```

AST · строки 1133–1134

```
1134 Пустое тело функции.
```

<a id="sym-1758674"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1136 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(Mutex & m)
```

AST · строки 1136–1138

```
1136 Инициализирует — : base(m,try_to_lock)
1138 Пустое тело функции.
```

<a id="sym-1758675"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1140 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(Mutex & m_,adopt_lock_t)
```

AST · строки 1140–1146

```
1140 Инициализирует — : base(m_,adopt_lock)
1143 Ветка препроцессора — #if ! defined BOOST_THREAD_PROVIDES_NESTED_LOCKS
1144   Вызывает BOOST_ASSERT(is_locked_by_this_thread(m_))
```

<a id="sym-1758676"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1147 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(Mutex & m_,defer_lock_t)
```

AST · строки 1147–1149

```
1147 Инициализирует — : base(m_,defer_lock)
1149 Пустое тело функции.
```

<a id="sym-1758677"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1150 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(Mutex & m_,try_to_lock_t)
```

AST · строки 1150–1152

```
1150 Инициализирует — : base(m_,try_to_lock)
1152 Пустое тело функции.
```

<a id="sym-1758678"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1154 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(BOOST_THREAD_RV_REF (try_lock_wrapper)other)
```

Границы Ctags · строки 1154–1156

```
1156 Пустое тело функции.
```

<a id="sym-1758679"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1159 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(BOOST_THREAD_RV_REF (try_lock_wrapper)other)
```

Границы Ctags · строки 1159–1161

```
1161 Пустое тело функции.
```

<a id="sym-1758680"></a>

## boost::detail::try_lock_wrapper::try_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1164 · function

```
boost::detail::try_lock_wrapper::try_lock_wrapper(BOOST_THREAD_RV_REF (try_lock_wrapper)other)
```

Границы Ctags · строки 1164–1166

```
1166 Пустое тело функции.
```

<a id="sym-1758681"></a>

## boost::detail::try_lock_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1168 · function

```
try_lock_wrapper & boost::detail::try_lock_wrapper::operator =(BOOST_THREAD_RV_REF_BEG try_lock_wrapper<Mutex> BOOST_THREAD_RV_REF_END other)
```

Границы Ctags · строки 1168–1173

```
1170 Объявляет — try_lock_wrapper temp(::boost::move(other));
1171 Вызывает swap(temp)
1172 Возвращает *this
```

<a id="sym-1758682"></a>

## boost::detail::try_lock_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1174 · function

```
void boost::detail::try_lock_wrapper::swap(try_lock_wrapper & other)
```

Передаёт управление base::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1174–1177

```
1176 Вызывает base::swap(other)
```

<a id="sym-1758683"></a>

## boost::detail::try_lock_wrapper::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1178 · function

```
void boost::detail::try_lock_wrapper::lock()
```

Передаёт управление base::lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1178–1181

```
1180 Вызывает base::lock()
```

<a id="sym-1758684"></a>

## boost::detail::try_lock_wrapper::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1182 · function

```
bool boost::detail::try_lock_wrapper::try_lock()
```

Возвращает результат base::try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает base::try_lock()
```

<a id="sym-1758685"></a>

## boost::detail::try_lock_wrapper::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1186 · function

```
void boost::detail::try_lock_wrapper::unlock()
```

Передаёт управление base::unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1186–1189

```
1188 Вызывает base::unlock()
```

<a id="sym-1758686"></a>

## boost::detail::try_lock_wrapper::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1190 · function

```
bool boost::detail::try_lock_wrapper::owns_lock() const
```

Возвращает результат base::owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1193

```
1192 Возвращает base::owns_lock()
```

<a id="sym-1758687"></a>

## boost::detail::try_lock_wrapper::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1194 · function

```
Mutex * boost::detail::try_lock_wrapper::mutex() const
```

Возвращает результат base::mutex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1194–1197

```
1196 Возвращает base::mutex()
```

<a id="sym-1758688"></a>

## boost::detail::try_lock_wrapper::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1198 · function

```
Mutex * boost::detail::try_lock_wrapper::release()
```

Возвращает результат base::release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает base::release()
```

<a id="sym-1758689"></a>

## boost::detail::try_lock_wrapper::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1205 · function

```
boost::detail::try_lock_wrapper::operator bool_type() const
```

Границы Ctags с фрагментами · строки 1205–1208

```
1207 Возвращает base::operator bool_type()
```

<a id="sym-1758690"></a>

## boost::detail::try_lock_wrapper::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1209 · function

```
bool boost::detail::try_lock_wrapper::operator !() const
```

AST · строки 1209–1212

```
1211 Возвращает !this->owns_lock()
```

<a id="sym-1758691"></a>

## boost::detail::try_lock_wrapper::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1214 · function

```
boost::detail::try_lock_wrapper::operator bool() const
```

Возвращает результат owns_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1214–1217

```
1216 Возвращает owns_lock()
```

<a id="sym-1758692"></a>

## boost::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lock_types.hpp, строка 1222 · function

```
void boost::detail::swap(try_lock_wrapper<Mutex> & lhs,try_lock_wrapper<Mutex> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1222–1225

```
1224 Вызывает lhs.swap(rhs)
```

<a id="sym-1758693"></a>

## boost::basic_lockable_adapter::lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 28 · function

```
mutex_type & boost::basic_lockable_adapter::lockable() const
```

Границы Ctags · строки 28–31

```
30 Возвращает lockable_
```

<a id="sym-1758694"></a>

## boost::basic_lockable_adapter::basic_lockable_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 37 · function

```
basic_lockable_adapter boost::basic_lockable_adapter::basic_lockable_adapter()
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-1758695"></a>

## boost::basic_lockable_adapter::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 40 · function

```
void boost::basic_lockable_adapter::lock() const
```

AST · строки 40–43

```
42 Вызывает lockable().lock()
```

<a id="sym-1758696"></a>

## boost::basic_lockable_adapter::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 44 · function

```
void boost::basic_lockable_adapter::unlock() const
```

AST · строки 44–47

```
46 Вызывает lockable().unlock()
```

<a id="sym-1758697"></a>

## boost::lockable_adapter::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 59 · function

```
bool boost::lockable_adapter::try_lock() const
```

AST · строки 59–62

```
61 Возвращает this->lockable().try_lock()
```

<a id="sym-1758698"></a>

## boost::timed_lockable_adapter::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 74 · function

```
bool boost::timed_lockable_adapter::try_lock_until(chrono::time_point<Clock,Duration> const & abs_time) const
```

AST · строки 74–77

```
76 Возвращает this->lockable().try_lock_until(abs_time)
```

<a id="sym-1758699"></a>

## boost::timed_lockable_adapter::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 79 · function

```
bool boost::timed_lockable_adapter::try_lock_for(chrono::duration<Rep,Period> const & rel_time) const
```

AST · строки 79–82

```
81 Возвращает this->lockable().try_lock_for(rel_time)
```

<a id="sym-1758700"></a>

## boost::shared_lockable_adapter::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 94 · function

```
void boost::shared_lockable_adapter::lock_shared() const
```

AST · строки 94–97

```
96 Вызывает this->lockable().lock_shared()
```

<a id="sym-1758701"></a>

## boost::shared_lockable_adapter::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 98 · function

```
bool boost::shared_lockable_adapter::try_lock_shared() const
```

AST · строки 98–101

```
100 Возвращает this->lockable().try_lock_shared()
```

<a id="sym-1758702"></a>

## boost::shared_lockable_adapter::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 102 · function

```
void boost::shared_lockable_adapter::unlock_shared() const
```

AST · строки 102–105

```
104 Вызывает this->lockable().unlock_shared()
```

<a id="sym-1758703"></a>

## boost::shared_lockable_adapter::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 108 · function

```
bool boost::shared_lockable_adapter::try_lock_shared_until(chrono::time_point<Clock,Duration> const & abs_time) const
```

AST · строки 108–111

```
110 Возвращает this->lockable().try_lock_shared_until(abs_time)
```

<a id="sym-1758704"></a>

## boost::shared_lockable_adapter::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 113 · function

```
bool boost::shared_lockable_adapter::try_lock_shared_for(chrono::duration<Rep,Period> const & rel_time) const
```

AST · строки 113–116

```
115 Возвращает this->lockable().try_lock_shared_for(rel_time)
```

<a id="sym-1758705"></a>

## boost::upgrade_lockable_adapter::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 129 · function

```
void boost::upgrade_lockable_adapter::lock_upgrade() const
```

AST · строки 129–132

```
131 Вызывает this->lockable().lock_upgrade()
```

<a id="sym-1758706"></a>

## boost::upgrade_lockable_adapter::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 134 · function

```
bool boost::upgrade_lockable_adapter::try_lock_upgrade() const
```

AST · строки 134–137

```
136 Возвращает this->lockable().try_lock_upgrade()
```

<a id="sym-1758707"></a>

## boost::upgrade_lockable_adapter::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 139 · function

```
void boost::upgrade_lockable_adapter::unlock_upgrade() const
```

AST · строки 139–142

```
141 Вызывает this->lockable().unlock_upgrade()
```

<a id="sym-1758708"></a>

## boost::upgrade_lockable_adapter::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 145 · function

```
bool boost::upgrade_lockable_adapter::try_lock_upgrade_until(chrono::time_point<Clock,Duration> const & abs_time) const
```

AST · строки 145–148

```
147 Возвращает this->lockable().try_lock_upgrade_until(abs_time)
```

<a id="sym-1758709"></a>

## boost::upgrade_lockable_adapter::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 150 · function

```
bool boost::upgrade_lockable_adapter::try_lock_upgrade_for(chrono::duration<Rep,Period> const & rel_time) const
```

AST · строки 150–153

```
152 Возвращает this->lockable().try_lock_upgrade_for(rel_time)
```

<a id="sym-1758710"></a>

## boost::upgrade_lockable_adapter::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 155 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_shared_and_lock() const
```

AST · строки 155–158

```
157 Возвращает this->lockable().try_unlock_shared_and_lock()
```

<a id="sym-1758711"></a>

## boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 161 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_until(chrono::time_point<Clock,Duration> const & abs_time) const
```

AST · строки 161–164

```
163 Возвращает this->lockable().try_unlock_shared_and_lock_until(abs_time)
```

<a id="sym-1758712"></a>

## boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 166 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_for(chrono::duration<Rep,Period> const & rel_time) const
```

AST · строки 166–169

```
168 Возвращает this->lockable().try_unlock_shared_and_lock_for(rel_time)
```

<a id="sym-1758713"></a>

## boost::upgrade_lockable_adapter::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 171 · function

```
void boost::upgrade_lockable_adapter::unlock_and_lock_shared() const
```

AST · строки 171–174

```
173 Вызывает this->lockable().unlock_and_lock_shared()
```

<a id="sym-1758714"></a>

## boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 176 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade() const
```

AST · строки 176–179

```
178 Возвращает this->lockable().try_unlock_shared_and_lock_upgrade()
```

<a id="sym-1758715"></a>

## boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 182 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_until(chrono::time_point<Clock,Duration> const & abs_time) const
```

AST · строки 182–185

```
184 Возвращает this->lockable().try_unlock_shared_and_lock_upgrade_until(abs_time)
```

<a id="sym-1758716"></a>

## boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 187 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_for(chrono::duration<Rep,Period> const & rel_time) const
```

AST · строки 187–190

```
189 Возвращает this->lockable().try_unlock_shared_and_lock_upgrade_for(rel_time)
```

<a id="sym-1758717"></a>

## boost::upgrade_lockable_adapter::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 192 · function

```
void boost::upgrade_lockable_adapter::unlock_and_lock_upgrade() const
```

AST · строки 192–195

```
194 Вызывает this->lockable().unlock_and_lock_upgrade()
```

<a id="sym-1758718"></a>

## boost::upgrade_lockable_adapter::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 197 · function

```
void boost::upgrade_lockable_adapter::unlock_upgrade_and_lock() const
```

AST · строки 197–200

```
199 Вызывает this->lockable().unlock_upgrade_and_lock()
```

<a id="sym-1758719"></a>

## boost::upgrade_lockable_adapter::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 202 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_upgrade_and_lock() const
```

AST · строки 202–205

```
204 Возвращает this->lockable().try_unlock_upgrade_and_lock()
```

<a id="sym-1758720"></a>

## boost::upgrade_lockable_adapter::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 207 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_upgrade_and_lock_until(chrono::time_point<Clock,Duration> const & abs_time) const
```

AST · строки 207–210

```
209 Возвращает this->lockable().try_unlock_upgrade_and_lock_until(abs_time)
```

<a id="sym-1758721"></a>

## boost::upgrade_lockable_adapter::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 212 · function

```
bool boost::upgrade_lockable_adapter::try_unlock_upgrade_and_lock_for(chrono::duration<Rep,Period> const & rel_time) const
```

AST · строки 212–215

```
214 Возвращает this->lockable().try_unlock_upgrade_and_lock_for(rel_time)
```

<a id="sym-1758722"></a>

## boost::upgrade_lockable_adapter::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_adapter.hpp, строка 217 · function

```
void boost::upgrade_lockable_adapter::unlock_upgrade_and_lock_shared() const
```

AST · строки 217–220

```
219 Вызывает this->lockable().unlock_upgrade_and_lock_shared()
```

<a id="sym-1758723"></a>

## boost::BasicLockable::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 26 · function

```
boost::BasicLockable::BOOST_CONCEPT_USAGE(BasicLockable)
```

AST · строки 26–30

```
28 Вызывает l.lock()
29 Вызывает l.unlock()
```

<a id="sym-1758724"></a>

## boost::BasicLockable::BasicLockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 31 · function

```
boost::BasicLockable::BasicLockable()
```

AST · строки 31–31

```
31 Инициализирует — : l(*static_cast<Mutex*>(0))
31 Пустое тело функции.
```

<a id="sym-1758725"></a>

## boost::BasicLockable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 33 · prototype

```
BasicLockable boost::BasicLockable::operator =(BasicLockable const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758726"></a>

## boost::Lockable::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 50 · function

```
boost::Lockable::BOOST_CONCEPT_USAGE(Lockable)
```

AST · строки 50–53

```
52 Если (l.try_lock())
52   Завершает вызов без значения
```

<a id="sym-1758727"></a>

## boost::Lockable::Lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 54 · function

```
boost::Lockable::Lockable()
```

AST · строки 54–54

```
54 Инициализирует — : l(*static_cast<Mutex*>(0))
54 Пустое тело функции.
```

<a id="sym-1758728"></a>

## boost::Lockable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 56 · prototype

```
Lockable boost::Lockable::operator =(Lockable const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758729"></a>

## boost::TimedLockable::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 72 · function

```
boost::TimedLockable::BOOST_CONCEPT_USAGE(TimedLockable)
```

AST · строки 72–76

```
74 Если (l.try_lock_until(t))
74   Завершает вызов без значения
75 Если (l.try_lock_for(d))
75   Завершает вызов без значения
```

<a id="sym-1758730"></a>

## boost::TimedLockable::TimedLockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 77 · function

```
boost::TimedLockable::TimedLockable()
```

AST · строки 77–77

```
77 Инициализирует — : l(*static_cast<Mutex*>(0))
77 Пустое тело функции.
```

<a id="sym-1758731"></a>

## boost::TimedLockable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 79 · prototype

```
TimedLockable boost::TimedLockable::operator =(TimedLockable const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758732"></a>

## boost::SharedLockable::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 97 · function

```
boost::SharedLockable::BOOST_CONCEPT_USAGE(SharedLockable)
```

AST · строки 97–104

```
99 Вызывает l.lock_shared()
100 Вызывает l.unlock_shared()
101 Если (l.try_lock_shared())
101   Завершает вызов без значения
102 Если (l.try_lock_shared_until(t))
102   Завершает вызов без значения
103 Если (l.try_lock_shared_for(d))
103   Завершает вызов без значения
```

<a id="sym-1758733"></a>

## boost::SharedLockable::SharedLockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 105 · function

```
boost::SharedLockable::SharedLockable()
```

AST · строки 105–105

```
105 Инициализирует — : l(*static_cast<Mutex*>(0))
105 Пустое тело функции.
```

<a id="sym-1758734"></a>

## boost::SharedLockable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 107 · prototype

```
SharedLockable boost::SharedLockable::operator =(SharedLockable const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758735"></a>

## boost::UpgradeLockable::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 126 · function

```
boost::UpgradeLockable::BOOST_CONCEPT_USAGE(UpgradeLockable)
```

AST · строки 126–146

```
128 Вызывает l.lock_upgrade()
129 Вызывает l.unlock_upgrade()
130 Если (l.try_lock_upgrade())
130   Завершает вызов без значения
131 Если (l.try_lock_upgrade_until(t))
131   Завершает вызов без значения
132 Если (l.try_lock_upgrade_for(d))
132   Завершает вызов без значения
133 Если (l.try_unlock_shared_and_lock())
133   Завершает вызов без значения
134 Если (l.try_unlock_shared_and_lock_until(t))
134   Завершает вызов без значения
135 Если (l.try_unlock_shared_and_lock_for(d))
135   Завершает вызов без значения
136 Вызывает l.unlock_and_lock_shared()
137 Если (l.try_unlock_shared_and_lock_upgrade())
137   Завершает вызов без значения
138 Если (l.try_unlock_shared_and_lock_upgrade_until(t))
138   Завершает вызов без значения
139 Если (l.try_unlock_shared_and_lock_upgrade_for(d))
139   Завершает вызов без значения
140 Вызывает l.unlock_and_lock_upgrade()
141 Вызывает l.unlock_upgrade_and_lock()
142 Если (l.try_unlock_upgrade_and_lock())
142   Завершает вызов без значения
143 Если (l.try_unlock_upgrade_and_lock_until(t))
143   Завершает вызов без значения
144 Если (l.try_unlock_upgrade_and_lock_for(d))
144   Завершает вызов без значения
145 Вызывает l.unlock_upgrade_and_lock_shared()
```

<a id="sym-1758736"></a>

## boost::UpgradeLockable::UpgradeLockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 147 · function

```
boost::UpgradeLockable::UpgradeLockable()
```

AST · строки 147–147

```
147 Инициализирует — : l(*static_cast<Mutex*>(0))
147 Пустое тело функции.
```

<a id="sym-1758737"></a>

## boost::UpgradeLockable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_concepts.hpp, строка 149 · prototype

```
UpgradeLockable boost::UpgradeLockable::operator =(UpgradeLockable const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758738"></a>

## boost::sync::detail::BOOST_THREAD_DEFINE_HAS_MEMBER_CALLED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 76 · prototype

```
boost::sync::detail::BOOST_THREAD_DEFINE_HAS_MEMBER_CALLED(lock)
```

[Одноимённые определения макроса](macros.md#macro-147)

<a id="sym-1758739"></a>

## boost::sync::detail::BOOST_THREAD_DEFINE_HAS_MEMBER_CALLED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 77 · prototype

```
boost::sync::detail::BOOST_THREAD_DEFINE_HAS_MEMBER_CALLED(unlock)
```

[Одноимённые определения макроса](macros.md#macro-147)

<a id="sym-1758740"></a>

## boost::sync::detail::BOOST_THREAD_DEFINE_HAS_MEMBER_CALLED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 78 · prototype

```
boost::sync::detail::BOOST_THREAD_DEFINE_HAS_MEMBER_CALLED(try_lock)
```

[Одноимённые определения макроса](macros.md#macro-147)

<a id="sym-1758741"></a>

## boost::sync::detail::has_member_lock::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 83 · prototype

```
boost::sync::detail::has_member_lock::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758742"></a>

## boost::sync::detail::has_member_lock::has_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 96 · prototype

```
true_type boost::sync::detail::has_member_lock::has_member(V (U::*)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1758743"></a>

## boost::sync::detail::has_member_lock::has_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 98 · prototype

```
false_type boost::sync::detail::has_member_lock::has_member(U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758744"></a>

## boost::sync::detail::has_member_lock::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 100 · prototype

```
boost::sync::detail::has_member_lock::BOOST_STATIC_CONSTANT(bool,value=sizeof (has_member_lock<T>::has_member (& T::lock))==sizeof (true_type))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758745"></a>

## boost::sync::detail::has_member_unlock::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 107 · prototype

```
boost::sync::detail::has_member_unlock::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758746"></a>

## boost::sync::detail::has_member_unlock::has_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 120 · prototype

```
true_type boost::sync::detail::has_member_unlock::has_member(V (U::*)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1758747"></a>

## boost::sync::detail::has_member_unlock::has_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 122 · prototype

```
false_type boost::sync::detail::has_member_unlock::has_member(U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758748"></a>

## boost::sync::detail::has_member_unlock::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 124 · prototype

```
boost::sync::detail::has_member_unlock::BOOST_STATIC_CONSTANT(bool,value=sizeof (has_member_unlock<T>::has_member (& T::unlock))==sizeof (true_type))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758749"></a>

## boost::sync::detail::has_member_try_lock::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 131 · prototype

```
boost::sync::detail::has_member_try_lock::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758750"></a>

## boost::sync::detail::has_member_try_lock::has_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 144 · prototype

```
true_type boost::sync::detail::has_member_try_lock::has_member(bool (U::*)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1758751"></a>

## boost::sync::detail::has_member_try_lock::has_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 146 · prototype

```
false_type boost::sync::detail::has_member_try_lock::has_member(U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758752"></a>

## boost::sync::detail::has_member_try_lock::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 148 · prototype

```
boost::sync::detail::has_member_try_lock::BOOST_STATIC_CONSTANT(bool,value=sizeof (has_member_try_lock<T>::has_member (& T::try_lock))==sizeof (true_type))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758753"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 182 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=detail::has_member_lock<T>::value && detail::has_member_unlock<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758754"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 188 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=is_basic_lockable<T>::value && detail::has_member_try_lock<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758755"></a>

## boost::sync::is_recursive_mutex_sur_parole::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 209 · prototype

```
boost::sync::is_recursive_mutex_sur_parole::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758756"></a>

## boost::sync::is_recursive_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 219 · prototype

```
boost::sync::is_recursive_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=is_basic_lockable<T>::value && is_recursive_mutex_sur_parolle<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758757"></a>

## boost::sync::is_recursive_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 225 · prototype

```
boost::sync::is_recursive_lockable::BOOST_STATIC_CONSTANT(bool,value=is_lockable<T>::value && is_recursive_mutex_sur_parolle<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758758"></a>

## boost::is_mutex_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/lockable_traits.hpp, строка 232 · prototype

```
boost::is_mutex_type::BOOST_STATIC_CONSTANT(bool,value=sync::is_lockable<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758759"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/mutex.hpp, строка 32 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758760"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/mutex.hpp, строка 37 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758761"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/mutex.hpp, строка 42 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758762"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/mutex.hpp, строка 47 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1758763"></a>

## boost::null_mutex::null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 32 · function

```
null_mutex boost::null_mutex::null_mutex()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1758764"></a>

## boost::null_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 35 · function

```
void boost::null_mutex::lock()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1758765"></a>

## boost::null_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 41 · function

```
bool boost::null_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-1758766"></a>

## boost::null_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 48 · function

```
void boost::null_mutex::unlock()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1758767"></a>

## boost::null_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 56 · function

```
bool boost::null_mutex::try_lock_until(chrono::time_point<Clock,Duration> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-1758768"></a>

## boost::null_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 64 · function

```
bool boost::null_mutex::try_lock_for(chrono::duration<Rep,Period> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-1758769"></a>

## boost::null_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 72 · function

```
void boost::null_mutex::lock_shared()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1758770"></a>

## boost::null_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 78 · function

```
bool boost::null_mutex::try_lock_shared()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-1758771"></a>

## boost::null_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 85 · function

```
void boost::null_mutex::unlock_shared()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1758772"></a>

## boost::null_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 92 · function

```
bool boost::null_mutex::try_lock_shared_until(chrono::time_point<Clock,Duration> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–95

```
94 Возвращает true
```

<a id="sym-1758773"></a>

## boost::null_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 99 · function

```
bool boost::null_mutex::try_lock_shared_for(chrono::duration<Rep,Period> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–102

```
101 Возвращает true
```

<a id="sym-1758774"></a>

## boost::null_mutex::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 106 · function

```
void boost::null_mutex::lock_upgrade()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1758775"></a>

## boost::null_mutex::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 112 · function

```
bool boost::null_mutex::try_lock_upgrade()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–115

```
114 Возвращает true
```

<a id="sym-1758776"></a>

## boost::null_mutex::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 119 · function

```
void boost::null_mutex::unlock_upgrade()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1758777"></a>

## boost::null_mutex::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 126 · function

```
bool boost::null_mutex::try_lock_upgrade_until(chrono::time_point<Clock,Duration> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–129

```
128 Возвращает true
```

<a id="sym-1758778"></a>

## boost::null_mutex::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 134 · function

```
bool boost::null_mutex::try_lock_upgrade_for(chrono::duration<Rep,Period> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–137

```
136 Возвращает true
```

<a id="sym-1758779"></a>

## boost::null_mutex::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 141 · function

```
bool boost::null_mutex::try_unlock_shared_and_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–144

```
143 Возвращает true
```

<a id="sym-1758780"></a>

## boost::null_mutex::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 150 · function

```
bool boost::null_mutex::try_unlock_shared_and_lock_until(chrono::time_point<Clock,Duration> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–153

```
152 Возвращает true
```

<a id="sym-1758781"></a>

## boost::null_mutex::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 158 · function

```
bool boost::null_mutex::try_unlock_shared_and_lock_for(chrono::duration<Rep,Period> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–161

```
160 Возвращает true
```

<a id="sym-1758782"></a>

## boost::null_mutex::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 166 · function

```
void boost::null_mutex::unlock_and_lock_shared()
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-1758783"></a>

## boost::null_mutex::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 172 · function

```
bool boost::null_mutex::try_unlock_shared_and_lock_upgrade()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–175

```
174 Возвращает true
```

<a id="sym-1758784"></a>

## boost::null_mutex::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 181 · function

```
bool boost::null_mutex::try_unlock_shared_and_lock_upgrade_until(chrono::time_point<Clock,Duration> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–184

```
183 Возвращает true
```

<a id="sym-1758785"></a>

## boost::null_mutex::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 189 · function

```
bool boost::null_mutex::try_unlock_shared_and_lock_upgrade_for(chrono::duration<Rep,Period> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 189–192

```
191 Возвращает true
```

<a id="sym-1758786"></a>

## boost::null_mutex::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 197 · function

```
void boost::null_mutex::unlock_and_lock_upgrade()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-1758787"></a>

## boost::null_mutex::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 203 · function

```
void boost::null_mutex::unlock_upgrade_and_lock()
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-1758788"></a>

## boost::null_mutex::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 209 · function

```
bool boost::null_mutex::try_unlock_upgrade_and_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–212

```
211 Возвращает true
```

<a id="sym-1758789"></a>

## boost::null_mutex::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 218 · function

```
bool boost::null_mutex::try_unlock_upgrade_and_lock_until(chrono::time_point<Clock,Duration> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–221

```
220 Возвращает true
```

<a id="sym-1758790"></a>

## boost::null_mutex::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 226 · function

```
bool boost::null_mutex::try_unlock_upgrade_and_lock_for(chrono::duration<Rep,Period> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–229

```
228 Возвращает true
```

<a id="sym-1758791"></a>

## boost::null_mutex::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/null_mutex.hpp, строка 234 · function

```
void boost::null_mutex::unlock_upgrade_and_lock_shared()
```

AST · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-1758792"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/once.hpp, строка 41 · function

```
void boost::call_once(Function func,once_flag & flag)
```

Передаёт управление call_once с аргументами flag,func. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает call_once(flag,func)
```

<a id="sym-1758793"></a>

## boost::ostream_buffer::ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/ostream_buffer.hpp, строка 24 · function

```
boost::ostream_buffer::ostream_buffer(OStream & os)
```

AST · строки 24–27

```
24 Инициализирует — : os_(os)
26 Пустое тело функции.
```

<a id="sym-1758794"></a>

## boost::ostream_buffer::~ostream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/ostream_buffer.hpp, строка 28 · function

```
boost::ostream_buffer::~ostream_buffer()
```

AST · строки 28–31

```
30 Операция — os_ << o_str_.str()
```

<a id="sym-1758795"></a>

## boost::ostream_buffer::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/ostream_buffer.hpp, строка 32 · function

```
stream_type & boost::ostream_buffer::stream()
```

Границы Ctags · строки 32–35

```
34 Возвращает o_str_
```

<a id="sym-1758796"></a>

## boost::basic_poly_lockable::~basic_poly_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 25 · prototype

```
boost::basic_poly_lockable::~basic_poly_lockable()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758797"></a>

## boost::basic_poly_lockable::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 27 · prototype

```
void boost::basic_poly_lockable::lock()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758798"></a>

## boost::basic_poly_lockable::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 28 · prototype

```
void boost::basic_poly_lockable::unlock()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758799"></a>

## boost::poly_lockable::~poly_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 41 · prototype

```
boost::poly_lockable::~poly_lockable()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758800"></a>

## boost::poly_lockable::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 42 · prototype

```
bool boost::poly_lockable::try_lock()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758801"></a>

## boost::timed_poly_lockable::~timed_poly_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 50 · prototype

```
boost::timed_poly_lockable::~timed_poly_lockable()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758802"></a>

## boost::timed_poly_lockable::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 52 · prototype

```
bool boost::timed_poly_lockable::try_lock_until(chrono::system_clock::time_point const & abs_time)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758803"></a>

## boost::timed_poly_lockable::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 53 · prototype

```
bool boost::timed_poly_lockable::try_lock_until(chrono::steady_clock::time_point const & abs_time)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758804"></a>

## boost::timed_poly_lockable::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 55 · function

```
bool boost::timed_poly_lockable::try_lock_until(chrono::time_point<Clock,Duration> const & abs_time)
```

AST · строки 55–58

```
57 Возвращает try_lock_until(chrono::time_point_cast<Clock::time_point>(abs_time))
```

<a id="sym-1758805"></a>

## boost::timed_poly_lockable::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 60 · prototype

```
bool boost::timed_poly_lockable::try_lock_for(chrono::nanoseconds const & relative_time)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758806"></a>

## boost::timed_poly_lockable::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable.hpp, строка 62 · function

```
bool boost::timed_poly_lockable::try_lock_for(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 62–65

```
64 Возвращает try_lock_for(chrono::duration_cast<chrono::nanoseconds>(rel_time))
```

<a id="sym-1758807"></a>

## boost::poly_basic_lockable_adapter::mtx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 27 · function

```
mutex_type & boost::poly_basic_lockable_adapter::mtx() const
```

Границы Ctags · строки 27–30

```
29 Возвращает mtx_
```

<a id="sym-1758808"></a>

## boost::poly_basic_lockable_adapter::poly_basic_lockable_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 36 · function

```
poly_basic_lockable_adapter boost::poly_basic_lockable_adapter::poly_basic_lockable_adapter()
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-1758809"></a>

## boost::poly_basic_lockable_adapter::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 39 · function

```
void boost::poly_basic_lockable_adapter::lock()
```

AST · строки 39–42

```
41 Вызывает mtx().lock()
```

<a id="sym-1758810"></a>

## boost::poly_basic_lockable_adapter::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 43 · function

```
void boost::poly_basic_lockable_adapter::unlock()
```

AST · строки 43–46

```
45 Вызывает mtx().unlock()
```

<a id="sym-1758811"></a>

## boost::poly_lockable_adapter::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 58 · function

```
bool boost::poly_lockable_adapter::try_lock()
```

AST · строки 58–61

```
60 Возвращает this->mtx().try_lock()
```

<a id="sym-1758812"></a>

## boost::poly_timed_lockable_adapter::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 72 · function

```
bool boost::poly_timed_lockable_adapter::try_lock_until(chrono::system_clock::time_point const & abs_time)
```

AST · строки 72–75

```
74 Возвращает this->mtx().try_lock_until(abs_time)
```

<a id="sym-1758813"></a>

## boost::poly_timed_lockable_adapter::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 76 · function

```
bool boost::poly_timed_lockable_adapter::try_lock_until(chrono::steady_clock::time_point const & abs_time)
```

AST · строки 76–79

```
78 Возвращает this->mtx().try_lock_until(abs_time)
```

<a id="sym-1758814"></a>

## boost::poly_timed_lockable_adapter::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_lockable_adapter.hpp, строка 80 · function

```
bool boost::poly_timed_lockable_adapter::try_lock_for(chrono::nanoseconds const & rel_time)
```

AST · строки 80–83

```
82 Возвращает this->mtx().try_lock_for(rel_time)
```

<a id="sym-1758815"></a>

## boost::shared_poly_lockable::~shared_poly_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 25 · prototype

```
boost::shared_poly_lockable::~shared_poly_lockable()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758816"></a>

## boost::shared_poly_lockable::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 27 · prototype

```
void boost::shared_poly_lockable::lock_shared()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758817"></a>

## boost::shared_poly_lockable::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 28 · prototype

```
bool boost::shared_poly_lockable::try_lock_shared()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758818"></a>

## boost::shared_poly_lockable::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 29 · prototype

```
void boost::shared_poly_lockable::unlock_shared()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758819"></a>

## boost::shared_poly_lockable::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 31 · prototype

```
bool boost::shared_poly_lockable::try_lock_shared_until(chrono::system_clock::time_point const & abs_time)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758820"></a>

## boost::shared_poly_lockable::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 32 · prototype

```
bool boost::shared_poly_lockable::try_lock_shared_until(chrono::steady_clock::time_point const & abs_time)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758821"></a>

## boost::shared_poly_lockable::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 34 · function

```
bool boost::shared_poly_lockable::try_lock_shared_until(chrono::time_point<Clock,Duration> const & abs_time)
```

AST · строки 34–37

```
36 Возвращает try_lock_shared_until(chrono::time_point_cast<Clock::time_point>(abs_time))
```

<a id="sym-1758822"></a>

## boost::shared_poly_lockable::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 39 · prototype

```
bool boost::shared_poly_lockable::try_lock_shared_for(chrono::nanoseconds const & relative_time)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758823"></a>

## boost::shared_poly_lockable::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 41 · function

```
bool boost::shared_poly_lockable::try_lock_shared_for(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 41–44

```
43 Возвращает try_lock_shared_for(chrono::duration_cast<chrono::nanoseconds>(rel_time))
```

<a id="sym-1758824"></a>

## boost::upgrade_poly_lockable::~upgrade_poly_lockable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 56 · prototype

```
boost::upgrade_poly_lockable::~upgrade_poly_lockable()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758825"></a>

## boost::upgrade_poly_lockable::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 58 · prototype

```
void boost::upgrade_poly_lockable::lock_upgrade()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758826"></a>

## boost::upgrade_poly_lockable::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 59 · prototype

```
bool boost::upgrade_poly_lockable::try_lock_upgrade()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758827"></a>

## boost::upgrade_poly_lockable::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 60 · prototype

```
void boost::upgrade_poly_lockable::unlock_upgrade()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758828"></a>

## boost::upgrade_poly_lockable::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 62 · prototype

```
bool boost::upgrade_poly_lockable::try_lock_upgrade_until(chrono::system_clock::time_point const & abs_time)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758829"></a>

## boost::upgrade_poly_lockable::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 63 · prototype

```
bool boost::upgrade_poly_lockable::try_lock_upgrade_until(chrono::steady_clock::time_point const & abs_time)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758830"></a>

## boost::upgrade_poly_lockable::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 65 · function

```
bool boost::upgrade_poly_lockable::try_lock_upgrade_until(chrono::time_point<Clock,Duration> const & abs_time)
```

AST · строки 65–68

```
67 Возвращает try_lock_upgrade_until(chrono::time_point_cast<Clock::time_point>(abs_time))
```

<a id="sym-1758831"></a>

## boost::upgrade_poly_lockable::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 70 · prototype

```
bool boost::upgrade_poly_lockable::try_lock_upgrade_for(chrono::nanoseconds const & relative_time)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758832"></a>

## boost::upgrade_poly_lockable::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 72 · function

```
bool boost::upgrade_poly_lockable::try_lock_upgrade_for(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 72–75

```
74 Возвращает try_lock_upgrade_for(chrono::duration_cast<chrono::nanoseconds>(rel_time))
```

<a id="sym-1758833"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 77 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758834"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 79 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_until(chrono::system_clock::time_point const & abs_time)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758835"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 80 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_until(chrono::steady_clock::time_point const & abs_time)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758836"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 82 · function

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_until(chrono::time_point<Clock,Duration> const & abs_time)
```

AST · строки 82–85

```
84 Возвращает try_unlock_shared_and_lock_until(chrono::time_point_cast<Clock::time_point>(abs_time))
```

<a id="sym-1758837"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 87 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_for(chrono::nanoseconds const & relative_time)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758838"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 89 · function

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_for(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 89–92

```
91 Возвращает try_unlock_shared_and_lock_for(chrono::duration_cast<chrono::nanoseconds>(rel_time))
```

<a id="sym-1758839"></a>

## boost::upgrade_poly_lockable::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 94 · prototype

```
void boost::upgrade_poly_lockable::unlock_and_lock_shared()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758840"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 95 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758841"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 97 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_until(chrono::system_clock::time_point const & abs_time)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758842"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 98 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_until(chrono::steady_clock::time_point const & abs_time)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758843"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 100 · function

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_until(chrono::time_point<Clock,Duration> const & abs_time)
```

AST · строки 100–103

```
102 Возвращает try_unlock_shared_and_lock_upgrade_until(chrono::time_point_cast<Clock::time_point>(abs_time))
```

<a id="sym-1758844"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 105 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_for(chrono::nanoseconds const & relative_time)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758845"></a>

## boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 107 · function

```
bool boost::upgrade_poly_lockable::try_unlock_shared_and_lock_upgrade_for(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 107–110

```
109 Возвращает try_unlock_shared_and_lock_upgrade_for(chrono::duration_cast<chrono::nanoseconds>(rel_time))
```

<a id="sym-1758846"></a>

## boost::upgrade_poly_lockable::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 112 · prototype

```
void boost::upgrade_poly_lockable::unlock_and_lock_upgrade()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758847"></a>

## boost::upgrade_poly_lockable::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 113 · prototype

```
void boost::upgrade_poly_lockable::unlock_upgrade_and_lock()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758848"></a>

## boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 114 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758849"></a>

## boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 116 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_until(chrono::system_clock::time_point const & abs_time)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758850"></a>

## boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 117 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_until(chrono::steady_clock::time_point const & abs_time)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758851"></a>

## boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 119 · function

```
bool boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_until(chrono::time_point<Clock,Duration> const & abs_time)
```

AST · строки 119–122

```
121 Возвращает try_unlock_upgrade_and_lock_until(chrono::time_point_cast<Clock::time_point>(abs_time))
```

<a id="sym-1758852"></a>

## boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 124 · prototype

```
bool boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_for(chrono::nanoseconds const & relative_time)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758853"></a>

## boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 126 · function

```
bool boost::upgrade_poly_lockable::try_unlock_upgrade_and_lock_for(chrono::duration<Rep,Period> const & rel_time)
```

AST · строки 126–129

```
128 Возвращает try_unlock_upgrade_and_lock_for(chrono::duration_cast<chrono::nanoseconds>(rel_time))
```

<a id="sym-1758854"></a>

## boost::upgrade_poly_lockable::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable.hpp, строка 131 · prototype

```
void boost::upgrade_poly_lockable::unlock_upgrade_and_lock_shared()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1758855"></a>

## boost::poly_shared_lockable_adapter::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 27 · function

```
void boost::poly_shared_lockable_adapter::lock_shared()
```

AST · строки 27–30

```
29 Вызывает this->mtx().lock_shared()
```

<a id="sym-1758856"></a>

## boost::poly_shared_lockable_adapter::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 31 · function

```
bool boost::poly_shared_lockable_adapter::try_lock_shared()
```

AST · строки 31–34

```
33 Возвращает this->mtx().try_lock_shared()
```

<a id="sym-1758857"></a>

## boost::poly_shared_lockable_adapter::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 35 · function

```
void boost::poly_shared_lockable_adapter::unlock_shared()
```

AST · строки 35–38

```
37 Вызывает this->mtx().unlock_shared()
```

<a id="sym-1758858"></a>

## boost::poly_shared_lockable_adapter::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 40 · function

```
bool boost::poly_shared_lockable_adapter::try_lock_shared_until(chrono::system_clock::time_point const & abs_time)
```

AST · строки 40–43

```
42 Возвращает this->mtx().try_lock_shared_until(abs_time)
```

<a id="sym-1758859"></a>

## boost::poly_shared_lockable_adapter::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 44 · function

```
bool boost::poly_shared_lockable_adapter::try_lock_shared_until(chrono::steady_clock::time_point const & abs_time)
```

AST · строки 44–47

```
46 Возвращает this->mtx().try_lock_shared_until(abs_time)
```

<a id="sym-1758860"></a>

## boost::poly_shared_lockable_adapter::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 48 · function

```
bool boost::poly_shared_lockable_adapter::try_lock_shared_for(chrono::nanoseconds const & rel_time)
```

AST · строки 48–51

```
50 Возвращает this->mtx().try_lock_shared_for(rel_time)
```

<a id="sym-1758861"></a>

## boost::poly_upgrade_lockable_adapter::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 64 · function

```
void boost::poly_upgrade_lockable_adapter::lock_upgrade()
```

AST · строки 64–67

```
66 Вызывает this->mtx().lock_upgrade()
```

<a id="sym-1758862"></a>

## boost::poly_upgrade_lockable_adapter::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 69 · function

```
bool boost::poly_upgrade_lockable_adapter::try_lock_upgrade()
```

AST · строки 69–72

```
71 Возвращает this->mtx().try_lock_upgrade()
```

<a id="sym-1758863"></a>

## boost::poly_upgrade_lockable_adapter::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 74 · function

```
void boost::poly_upgrade_lockable_adapter::unlock_upgrade()
```

AST · строки 74–77

```
76 Вызывает this->mtx().unlock_upgrade()
```

<a id="sym-1758864"></a>

## boost::poly_upgrade_lockable_adapter::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 79 · function

```
bool boost::poly_upgrade_lockable_adapter::try_lock_upgrade_until(chrono::system_clock::time_point const & abs_time)
```

AST · строки 79–82

```
81 Возвращает this->mtx().try_lock_upgrade_until(abs_time)
```

<a id="sym-1758865"></a>

## boost::poly_upgrade_lockable_adapter::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 83 · function

```
bool boost::poly_upgrade_lockable_adapter::try_lock_upgrade_until(chrono::steady_clock::time_point const & abs_time)
```

AST · строки 83–86

```
85 Возвращает this->mtx().try_lock_upgrade_until(abs_time)
```

<a id="sym-1758866"></a>

## boost::poly_upgrade_lockable_adapter::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 87 · function

```
bool boost::poly_upgrade_lockable_adapter::try_lock_upgrade_for(chrono::nanoseconds const & rel_time)
```

AST · строки 87–90

```
89 Возвращает this->mtx().try_lock_upgrade_for(rel_time)
```

<a id="sym-1758867"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 92 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock()
```

AST · строки 92–95

```
94 Возвращает this->mtx().try_unlock_shared_and_lock()
```

<a id="sym-1758868"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 97 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_until(chrono::system_clock::time_point const & abs_time)
```

AST · строки 97–100

```
99 Возвращает this->mtx().try_unlock_shared_and_lock_until(abs_time)
```

<a id="sym-1758869"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 101 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_until(chrono::steady_clock::time_point const & abs_time)
```

AST · строки 101–104

```
103 Возвращает this->mtx().try_unlock_shared_and_lock_until(abs_time)
```

<a id="sym-1758870"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 105 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_for(chrono::nanoseconds const & rel_time)
```

AST · строки 105–108

```
107 Возвращает this->mtx().try_unlock_shared_and_lock_for(rel_time)
```

<a id="sym-1758871"></a>

## boost::poly_upgrade_lockable_adapter::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 110 · function

```
void boost::poly_upgrade_lockable_adapter::unlock_and_lock_shared()
```

AST · строки 110–113

```
112 Вызывает this->mtx().unlock_and_lock_shared()
```

<a id="sym-1758872"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 115 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade()
```

AST · строки 115–118

```
117 Возвращает this->mtx().try_unlock_shared_and_lock_upgrade()
```

<a id="sym-1758873"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 120 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_until(chrono::system_clock::time_point const & abs_time)
```

AST · строки 120–123

```
122 Возвращает this->mtx().try_unlock_shared_and_lock_upgrade_until(abs_time)
```

<a id="sym-1758874"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 124 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_until(chrono::steady_clock::time_point const & abs_time)
```

AST · строки 124–127

```
126 Возвращает this->mtx().try_unlock_shared_and_lock_upgrade_until(abs_time)
```

<a id="sym-1758875"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 128 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_shared_and_lock_upgrade_for(chrono::nanoseconds const & rel_time)
```

AST · строки 128–131

```
130 Возвращает this->mtx().try_unlock_shared_and_lock_upgrade_for(rel_time)
```

<a id="sym-1758876"></a>

## boost::poly_upgrade_lockable_adapter::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 133 · function

```
void boost::poly_upgrade_lockable_adapter::unlock_and_lock_upgrade()
```

AST · строки 133–136

```
135 Вызывает this->mtx().unlock_and_lock_upgrade()
```

<a id="sym-1758877"></a>

## boost::poly_upgrade_lockable_adapter::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 138 · function

```
void boost::poly_upgrade_lockable_adapter::unlock_upgrade_and_lock()
```

AST · строки 138–141

```
140 Вызывает this->mtx().unlock_upgrade_and_lock()
```

<a id="sym-1758878"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 143 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock()
```

AST · строки 143–146

```
145 Возвращает this->mtx().try_unlock_upgrade_and_lock()
```

<a id="sym-1758879"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 147 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock_until(chrono::system_clock::time_point const & abs_time)
```

AST · строки 147–150

```
149 Возвращает this->mtx().try_unlock_upgrade_and_lock_until(abs_time)
```

<a id="sym-1758880"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 151 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock_until(chrono::steady_clock::time_point const & abs_time)
```

AST · строки 151–154

```
153 Возвращает this->mtx().try_unlock_upgrade_and_lock_until(abs_time)
```

<a id="sym-1758881"></a>

## boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 155 · function

```
bool boost::poly_upgrade_lockable_adapter::try_unlock_upgrade_and_lock_for(chrono::nanoseconds const & rel_time)
```

AST · строки 155–158

```
157 Возвращает this->mtx().try_unlock_upgrade_and_lock_for(rel_time)
```

<a id="sym-1758882"></a>

## boost::poly_upgrade_lockable_adapter::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/poly_shared_lockable_adapter.hpp, строка 160 · function

```
void boost::poly_upgrade_lockable_adapter::unlock_upgrade_and_lock_shared()
```

AST · строки 160–163

```
162 Вызывает this->mtx().unlock_upgrade_and_lock_shared()
```

<a id="sym-1758883"></a>

## boost::thread_cv_detail::lock_on_exit::lock_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 37 · function

```
boost::thread_cv_detail::lock_on_exit::lock_on_exit()
```

AST · строки 37–39

```
37 Инициализирует — : m(0)
39 Пустое тело функции.
```

<a id="sym-1758884"></a>

## boost::thread_cv_detail::lock_on_exit::activate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 41 · function

```
void boost::thread_cv_detail::lock_on_exit::activate(MutexType & m_)
```

AST · строки 41–45

```
43 Вызывает m_.unlock()
44 Записывает в m значение &m_
```

<a id="sym-1758885"></a>

## boost::thread_cv_detail::lock_on_exit::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 46 · function

```
void boost::thread_cv_detail::lock_on_exit::deactivate()
```

AST · строки 46–53

```
48 Если (m)
50   Вызывает m->lock()
52 Записывает в m значение 0
```

<a id="sym-1758886"></a>

## boost::thread_cv_detail::lock_on_exit::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 54 · function

```
~lock_on_exit () boost::thread_cv_detail::lock_on_exit::BOOST_NOEXCEPT_IF(false)
```

AST · строки 54–60

```
56 Если (m)
58   Вызывает m->lock()
```

<a id="sym-1758887"></a>

## boost::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 64 · function

```
void boost::condition_variable::wait(unique_lock<mutex> & m)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_CONDITION_VARIABLE_PTHREAD_HPP
```

AST · строки 64–94

```
66 Ветка препроцессора — #if defined BOOST_THREAD_THROW_IF_PRECONDITION_NOT_SATISFIED
67   Если (! m.owns_lock())
69     Вызывает boost::throw_exception(condition_error(-1, "boost::condition_variable::wait() failed precondition mutex not owned"))
72 Объявляет — int res=0;
74 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
75   Объявляет — thread_cv_detail::lock_on_exit<unique_lock<mutex> > guard;
76   Объявляет — detail::interruption_checker check_for_interruption(&internal_mutex,&cond);
77   Объявляет — pthread_mutex_t* the_mutex = &internal_mutex;
78   Вызывает guard.activate(m)
79   Записывает в res значение posix::pthread_cond_wait(&cond,the_mutex)
80   Вызывает check_for_interruption.unlock_if_locked()
81   Вызывает guard.deactivate()
82   Ветка препроцессора — #else
83     Объявляет — pthread_mutex_t* the_mutex = m.mutex()->native_handle();
84     Записывает в res значение posix::pthread_cond_wait(&cond,the_mutex)
87 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
88   Вызывает this_thread::interruption_point()
90 Если (res)
92   Вызывает boost::throw_exception(condition_error(res, "boost::condition_variable::wait failed in pthread_cond_wait"))
```

<a id="sym-1758888"></a>

## boost::condition_variable::do_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 105 · function

```
bool boost::condition_variable::do_wait_until(unique_lock<mutex> & m,detail::internal_platform_timepoint const & timeout)
```

AST · строки 105–142

```
109 Ветка препроцессора — #if defined BOOST_THREAD_THROW_IF_PRECONDITION_NOT_SATISFIED
110   Если (!m.owns_lock())
112     Вызывает boost::throw_exception(condition_error(EPERM, "boost::condition_variable::do_wait_until() failed precondition mutex not owned"))
115 Объявляет — int cond_res;
117 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
118   Объявляет — thread_cv_detail::lock_on_exit<unique_lock<mutex> > guard;
119   Объявляет — detail::interruption_checker check_for_interruption(&internal_mutex,&cond);
120   Объявляет — pthread_mutex_t* the_mutex = &internal_mutex;
121   Вызывает guard.activate(m)
122   Записывает в cond_res значение posix::pthread_cond_timedwait(&cond,the_mutex,&timeout.getTs())
123   Вызывает check_for_interruption.unlock_if_locked()
124   Вызывает guard.deactivate()
125   Ветка препроцессора — #else
126     Объявляет — pthread_mutex_t* the_mutex = m.mutex()->native_handle();
127     Записывает в cond_res значение posix::pthread_cond_timedwait(&cond,the_mutex,&timeout.getTs())
130 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
131   Вызывает this_thread::interruption_point()
133 Если (cond_res==ETIMEDOUT)
135   Возвращает false
137 Если (cond_res)
139   Вызывает boost::throw_exception(condition_error(cond_res, "boost::condition_variable::do_wait_until failed in pthread_cond_timedwait"))
141 Возвращает true
```

<a id="sym-1758889"></a>

## boost::condition_variable::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 144 · function

```
void boost::condition_variable::notify_one()
```

AST · строки 144–150

```
146 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
147   Объявляет — boost::pthread::pthread_mutex_scoped_lock internal_lock(&internal_mutex);
149 Вызывает BOOST_VERIFY(!posix::pthread_cond_signal(&cond))
```

<a id="sym-1758890"></a>

## boost::condition_variable::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 152 · function

```
void boost::condition_variable::notify_all()
```

AST · строки 152–158

```
154 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
155   Объявляет — boost::pthread::pthread_mutex_scoped_lock internal_lock(&internal_mutex);
157 Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&cond))
```

<a id="sym-1758891"></a>

## boost::condition_variable_any::condition_variable_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 167 · function

```
condition_variable_any boost::condition_variable_any::condition_variable_any()
```

AST · строки 167–180

```
169 Объявляет — int const res=posix::pthread_mutex_init(&internal_mutex);
170 Если (res)
172   Вызывает boost::throw_exception(thread_resource_error(res, "boost::condition_variable_any::condition_variable_any() failed in pthread_mutex_init"))
174 Объявляет — int const res2 = posix::pthread_cond_init(&cond);
175 Если (res2)
177   Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&internal_mutex))
178   Вызывает boost::throw_exception(thread_resource_error(res2, "boost::condition_variable_any::condition_variable_any() failed in pthread_cond_init"))
```

<a id="sym-1758892"></a>

## boost::condition_variable_any::~condition_variable_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 181 · function

```
boost::condition_variable_any::~condition_variable_any()
```

AST · строки 181–185

```
183 Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&internal_mutex))
184 Вызывает BOOST_VERIFY(!posix::pthread_cond_destroy(&cond))
```

<a id="sym-1758893"></a>

## boost::condition_variable_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 188 · function

```
void boost::condition_variable_any::wait(lock_type & m)
```

AST · строки 188–210

```
190 Объявляет — int res=0;
192 Объявляет — thread_cv_detail::lock_on_exit<lock_type> guard;
193 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
194   Объявляет — detail::interruption_checker check_for_interruption(&internal_mutex,&cond);
195   Ветка препроцессора — #else
196     Объявляет — boost::pthread::pthread_mutex_scoped_lock check_for_interruption(&internal_mutex);
198 Вызывает guard.activate(m)
199 Записывает в res значение posix::pthread_cond_wait(&cond,&internal_mutex)
200 Вызывает check_for_interruption.unlock_if_locked()
201 Вызывает guard.deactivate()
203 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
204   Вызывает this_thread::interruption_point()
206 Если (res)
208   Вызывает boost::throw_exception(condition_error(res, "boost::condition_variable_any::wait() failed in pthread_cond_wait"))
```

<a id="sym-1758894"></a>

## boost::condition_variable_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 213 · function

```
void boost::condition_variable_any::wait(lock_type & m,predicate_type pred)
```

AST · строки 213–219

```
215 Цикл с условием — while (!pred())
217   Вызывает wait(m)
```

<a id="sym-1758895"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 223 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,boost::system_time const & abs_time)
```

AST · строки 223–244

```
225 Ветка препроцессора — #if defined BOOST_THREAD_WAIT_BUG
226   Объявляет — const detail::real_platform_timepoint ts(abs_time + BOOST_THREAD_WAIT_BUG);
227   Ветка препроцессора — #else
228     Объявляет — const detail::real_platform_timepoint ts(abs_time);
230 Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
238   Объявляет — const detail::platform_duration d(ts - detail::real_platform_clock::now());
239   Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
240   Возвращает ts > detail::real_platform_clock::now()
241   Ветка препроцессора — #else
242     Возвращает do_wait_until(m, ts)
```

<a id="sym-1758896"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 246 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,::boost::xtime const & abs_time)
```

AST · строки 246–249

```
248 Возвращает timed_wait(m,system_time(abs_time))
```

<a id="sym-1758897"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 252 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,duration_type const & wait_duration)
```

AST · строки 252–278

```
254 Если (wait_duration.is_pos_infinity())
256   Вызывает wait(m)
257   Возвращает true
259 Если (wait_duration.is_special())
261   Возвращает true
263 Объявляет — detail::platform_duration d(wait_duration);
264 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
272   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
273   Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
274   Возвращает ts > detail::mono_platform_clock::now()
275   Ветка препроцессора — #else
276     Возвращает do_wait_until(m, detail::internal_platform_clock::now() + d)
```

<a id="sym-1758898"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 281 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,boost::system_time const & abs_time,predicate_type pred)
```

AST · строки 281–303

```
283 Ветка препроцессора — #if defined BOOST_THREAD_WAIT_BUG
284   Объявляет — const detail::real_platform_timepoint ts(abs_time + BOOST_THREAD_WAIT_BUG);
285   Ветка препроцессора — #else
286     Объявляет — const detail::real_platform_timepoint ts(abs_time);
288 Цикл с условием — while (!pred())
290   Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
294     Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
295     Если (d <= detail::platform_duration::zero())
295       Выходит из ближайшего цикла или switch — break;
296     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
297     Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
298     Ветка препроцессора — #else
299       Если (!do_wait_until(m, ts))
299         Выходит из ближайшего цикла или switch — break;
302 Возвращает pred()
```

<a id="sym-1758899"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 306 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,::boost::xtime const & abs_time,predicate_type pred)
```

AST · строки 306–309

```
308 Возвращает timed_wait(m,system_time(abs_time),pred)
```

<a id="sym-1758900"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 312 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,duration_type const & wait_duration,predicate_type pred)
```

AST · строки 312–347

```
314 Если (wait_duration.is_pos_infinity())
316   Цикл с условием — while (!pred())
318     Вызывает wait(m)
320   Возвращает true
322 Если (wait_duration.is_special())
324   Возвращает pred()
326 Объявляет — detail::platform_duration d(wait_duration);
327 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
331   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
332   Цикл с условием — while (!pred())
334     Если (d <= detail::platform_duration::zero())
334       Выходит из ближайшего цикла или switch — break;
335     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
336     Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
337     Записывает в d значение ts - detail::mono_platform_clock::now()
339   Ветка препроцессора — #else
340     Объявляет — const detail::internal_platform_timepoint ts(detail::internal_platform_clock::now() + d);
341     Цикл с условием — while (!pred())
343       Если (!do_wait_until(m, ts))
343         Выходит из ближайшего цикла или switch — break;
346 Возвращает pred()
```

<a id="sym-1758901"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 353 · function

```
cv_status boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 353–360

```
357 Объявляет — const boost::detail::internal_platform_timepoint ts(t);
358 Если (do_wait_until(lock, ts))
358   Возвращает cv_status::no_timeout
359 Иначе
359   Возвращает cv_status::timeout
```

<a id="sym-1758902"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 364 · function

```
cv_status boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 364–380

```
375 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
376 Объявляет — common_duration d(t - Clock::now());
377 Вызывает do_wait_until(lock, detail::internal_chrono_clock::now() + d)
378 Если (t > Clock::now())
378   Возвращает cv_status::no_timeout
379 Иначе
379   Возвращает cv_status::timeout
```

<a id="sym-1758903"></a>

## boost::condition_variable_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 384 · function

```
cv_status boost::condition_variable_any::wait_for(lock_type & lock,const chrono::duration<Rep,Period> & d)
```

AST · строки 384–389

```
388 Возвращает wait_until(lock, chrono::steady_clock::now() + d)
```

<a id="sym-1758904"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 393 · function

```
bool boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t,Predicate pred)
```

AST · строки 393–404

```
398 Объявляет — const detail::internal_platform_timepoint ts(t);
399 Цикл с условием — while (!pred())
401   Если (!do_wait_until(lock, ts))
401     Выходит из ближайшего цикла или switch — break;
403 Возвращает pred()
```

<a id="sym-1758905"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 408 · function

```
bool boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<Clock,Duration> & t,Predicate pred)
```

AST · строки 408–425

```
416 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
417 Цикл с условием — while (!pred())
419   Объявляет — common_duration d(t - Clock::now());
420   Если (d <= common_duration::zero())
420     Выходит из ближайшего цикла или switch — break;
421   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
422   Вызывает do_wait_until(lock, detail::internal_platform_clock::now() + detail::platform_duration(d))
424 Возвращает pred()
```

<a id="sym-1758906"></a>

## boost::condition_variable_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 429 · function

```
bool boost::condition_variable_any::wait_for(lock_type & lock,const chrono::duration<Rep,Period> & d,Predicate pred)
```

AST · строки 429–435

```
434 Возвращает wait_until(lock, chrono::steady_clock::now() + d, boost::move(pred))
```

<a id="sym-1758907"></a>

## boost::condition_variable_any::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 438 · function

```
void boost::condition_variable_any::notify_one()
```

Границы Ctags · строки 438–442

```
440 Объявляет — boost::pthread::pthread_mutex_scoped_lock internal_lock(&internal_mutex);
441 Вызывает BOOST_VERIFY(!posix::pthread_cond_signal(&cond))
```

<a id="sym-1758908"></a>

## boost::condition_variable_any::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 444 · function

```
void boost::condition_variable_any::notify_all()
```

Границы Ctags · строки 444–448

```
446 Объявляет — boost::pthread::pthread_mutex_scoped_lock internal_lock(&internal_mutex);
447 Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&cond))
```

<a id="sym-1758909"></a>

## boost::condition_variable_any::do_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable.hpp, строка 461 · function

```
bool boost::condition_variable_any::do_wait_until(lock_type & m,detail::internal_platform_timepoint const & timeout)
```

AST · строки 461–490

```
465 Объявляет — int res=0;
467 Объявляет — thread_cv_detail::lock_on_exit<lock_type> guard;
468 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
469   Объявляет — detail::interruption_checker check_for_interruption(&internal_mutex,&cond);
470   Ветка препроцессора — #else
471     Объявляет — boost::pthread::pthread_mutex_scoped_lock check_for_interruption(&internal_mutex);
473 Вызывает guard.activate(m)
474 Записывает в res значение posix::pthread_cond_timedwait(&cond,&internal_mutex,&timeout.getTs())
475 Вызывает check_for_interruption.unlock_if_locked()
476 Вызывает guard.deactivate()
478 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
479   Вызывает this_thread::interruption_point()
481 Если (res==ETIMEDOUT)
483   Возвращает false
485 Если (res)
487   Вызывает boost::throw_exception(condition_error(res, "boost::condition_variable_any::do_wait_until() failed in pthread_cond_timedwait"))
489 Возвращает true
```

<a id="sym-1758910"></a>

## boost::condition_variable::do_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 47 · prototype

```
bool boost::condition_variable::do_wait_until(unique_lock<mutex> & lock,detail::internal_platform_timepoint const & timeout)
```

[Разбор связанной реализации](symbols-1759.md#sym-1758888)

<a id="sym-1758911"></a>

## boost::condition_variable::condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 53 · function

```
condition_variable boost::condition_variable::condition_variable()
```

AST · строки 53–76

```
55 Объявляет — int res;
61 Записывает в res значение posix::pthread_mutex_init(&internal_mutex)
62 Если (res)
64   Вызывает boost::throw_exception(thread_resource_error(res, "boost::condition_variable::condition_variable() constructor failed in pthread_mutex_init"))
67 Записывает в res значение posix::pthread_cond_init(&cond)
68 Если (res)
72   Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&internal_mutex))
74   Вызывает boost::throw_exception(thread_resource_error(res, "boost::condition_variable::condition_variable() constructor failed in pthread_cond_init"))
```

<a id="sym-1758912"></a>

## boost::condition_variable::~condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 77 · function

```
boost::condition_variable::~condition_variable()
```

AST · строки 77–84

```
81 Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&internal_mutex))
83 Вызывает BOOST_VERIFY(!posix::pthread_cond_destroy(&cond))
```

<a id="sym-1758913"></a>

## boost::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 86 · prototype

```
void boost::condition_variable::wait(unique_lock<mutex> & m)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758887) · [вариант 2](symbols-1760.md#sym-1759532)

Употребления имени в той же области · [строка 136](symbols-1759.md#sym-1758917) · [строка 204](symbols-1759.md#sym-1758920) · [строка 373](symbols-1760.md#sym-1759536) · [строка 412](symbols-1760.md#sym-1759539)

<a id="sym-1758914"></a>

## boost::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 89 · function

```
void boost::condition_variable::wait(unique_lock<mutex> & m,predicate_type pred)
```

AST · строки 89–95

```
91 Цикл с условием — while (!pred())
93   Вызывает wait(m)
```

<a id="sym-1758915"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 98 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,boost::system_time const & abs_time)
```

AST · строки 98–121

```
102 Ветка препроцессора — #if defined BOOST_THREAD_WAIT_BUG
103   Объявляет — const detail::real_platform_timepoint ts(abs_time + BOOST_THREAD_WAIT_BUG);
104   Ветка препроцессора — #else
105     Объявляет — const detail::real_platform_timepoint ts(abs_time);
107 Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
115   Объявляет — const detail::platform_duration d(ts - detail::real_platform_clock::now());
116   Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
117   Возвращает ts > detail::real_platform_clock::now()
118   Ветка препроцессора — #else
119     Возвращает do_wait_until(m, ts)
```

<a id="sym-1758916"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 122 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,::boost::xtime const & abs_time)
```

AST · строки 122–127

```
126 Возвращает timed_wait(m,system_time(abs_time))
```

<a id="sym-1758917"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 130 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,duration_type const & wait_duration)
```

AST · строки 130–158

```
134 Если (wait_duration.is_pos_infinity())
136   Вызывает wait(m)
137   Возвращает true
139 Если (wait_duration.is_special())
141   Возвращает true
143 Объявляет — detail::platform_duration d(wait_duration);
144 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
152   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
153   Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
154   Возвращает ts > detail::mono_platform_clock::now()
155   Ветка препроцессора — #else
156     Возвращает do_wait_until(m, detail::internal_platform_clock::now() + d)
```

<a id="sym-1758918"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 161 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,boost::system_time const & abs_time,predicate_type pred)
```

AST · строки 161–185

```
165 Ветка препроцессора — #if defined BOOST_THREAD_WAIT_BUG
166   Объявляет — const detail::real_platform_timepoint ts(abs_time + BOOST_THREAD_WAIT_BUG);
167   Ветка препроцессора — #else
168     Объявляет — const detail::real_platform_timepoint ts(abs_time);
170 Цикл с условием — while (!pred())
172   Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
176     Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
177     Если (d <= detail::platform_duration::zero())
177       Выходит из ближайшего цикла или switch — break;
178     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
179     Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
180     Ветка препроцессора — #else
181       Если (!do_wait_until(m, ts))
181         Выходит из ближайшего цикла или switch — break;
184 Возвращает pred()
```

<a id="sym-1758919"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 188 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,::boost::xtime const & abs_time,predicate_type pred)
```

AST · строки 188–193

```
192 Возвращает timed_wait(m,system_time(abs_time),pred)
```

<a id="sym-1758920"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 196 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,duration_type const & wait_duration,predicate_type pred)
```

AST · строки 196–233

```
200 Если (wait_duration.is_pos_infinity())
202   Цикл с условием — while (!pred())
204     Вызывает wait(m)
206   Возвращает true
208 Если (wait_duration.is_special())
210   Возвращает pred()
212 Объявляет — detail::platform_duration d(wait_duration);
213 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
217   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
218   Цикл с условием — while (!pred())
220     Если (d <= detail::platform_duration::zero())
220       Выходит из ближайшего цикла или switch — break;
221     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
222     Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
223     Записывает в d значение ts - detail::mono_platform_clock::now()
225   Ветка препроцессора — #else
226     Объявляет — const detail::internal_platform_timepoint ts(detail::internal_platform_clock::now() + d);
227     Цикл с условием — while (!pred())
229       Если (!do_wait_until(m, ts))
229         Выходит из ближайшего цикла или switch — break;
232 Возвращает pred()
```

<a id="sym-1758921"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 240 · function

```
cv_status boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 240–247

```
244 Объявляет — const detail::internal_platform_timepoint ts(t);
245 Если (do_wait_until(lock, ts))
245   Возвращает cv_status::no_timeout
246 Иначе
246   Возвращает cv_status::timeout
```

<a id="sym-1758922"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 251 · function

```
cv_status boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 251–267

```
262 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
263 Объявляет — common_duration d(t - Clock::now());
264 Вызывает do_wait_until(lock, detail::internal_chrono_clock::now() + d)
265 Если (t > Clock::now())
265   Возвращает cv_status::no_timeout
266 Иначе
266   Возвращает cv_status::timeout
```

<a id="sym-1758923"></a>

## boost::condition_variable::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 271 · function

```
cv_status boost::condition_variable::wait_for(unique_lock<mutex> & lock,const chrono::duration<Rep,Period> & d)
```

AST · строки 271–276

```
275 Возвращает wait_until(lock, chrono::steady_clock::now() + d)
```

<a id="sym-1758924"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 280 · function

```
bool boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t,Predicate pred)
```

AST · строки 280–291

```
285 Объявляет — const detail::internal_platform_timepoint ts(t);
286 Цикл с условием — while (!pred())
288   Если (!do_wait_until(lock, ts))
288     Выходит из ближайшего цикла или switch — break;
290 Возвращает pred()
```

<a id="sym-1758925"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 295 · function

```
bool boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<Clock,Duration> & t,Predicate pred)
```

AST · строки 295–312

```
303 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
304 Цикл с условием — while (!pred())
306   Объявляет — common_duration d(t - Clock::now());
307   Если (d <= common_duration::zero())
307     Выходит из ближайшего цикла или switch — break;
308   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
309   Вызывает do_wait_until(lock, detail::internal_platform_clock::now() + detail::platform_duration(d))
311 Возвращает pred()
```

<a id="sym-1758926"></a>

## boost::condition_variable::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 316 · function

```
bool boost::condition_variable::wait_for(unique_lock<mutex> & lock,const chrono::duration<Rep,Period> & d,Predicate pred)
```

AST · строки 316–322

```
321 Возвращает wait_until(lock, chrono::steady_clock::now() + d, boost::move(pred))
```

<a id="sym-1758927"></a>

## boost::condition_variable::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 327 · function

```
native_handle_type boost::condition_variable::native_handle()
```

Применяет унарный оператор & к cond и возвращает результат.

AST · строки 327–330

```
329 Возвращает &cond
```

<a id="sym-1758928"></a>

## boost::condition_variable::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 332 · prototype

```
void boost::condition_variable::notify_one()
```

[Разбор связанной реализации](symbols-1759.md#sym-1758889)

<a id="sym-1758929"></a>

## boost::condition_variable::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 333 · prototype

```
void boost::condition_variable::notify_all()
```

[Разбор связанной реализации](symbols-1759.md#sym-1758890)

<a id="sym-1758930"></a>

## boost::notify_all_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/condition_variable_fwd.hpp, строка 336 · prototype

```
BOOST_THREAD_DECL void boost::notify_all_at_thread_exit(condition_variable & cond,unique_lock<mutex> lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758931"></a>

## boost::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 46 · function

```
mutex boost::mutex::mutex()
```

AST · строки 46–53

```
48 Объявляет — int const res=posix::pthread_mutex_init(&m);
49 Если (res)
51   Вызывает boost::throw_exception(thread_resource_error(res, "boost:: mutex constructor failed in pthread_mutex_init"))
```

<a id="sym-1758932"></a>

## boost::mutex::~mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 54 · function

```
boost::mutex::~mutex()
```

AST · строки 54–57

```
56 Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
```

<a id="sym-1758933"></a>

## boost::mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 59 · function

```
void boost::mutex::lock()
```

Границы Ctags · строки 59–66

```
61 Объявляет — int res = posix::pthread_mutex_lock(&m);
62 Если (res)
64   Вызывает boost::throw_exception(lock_error(res,"boost: mutex lock failed in pthread_mutex_lock"))
```

<a id="sym-1758934"></a>

## boost::mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 68 · function

```
void boost::mutex::unlock()
```

Границы Ctags · строки 68–71

```
70 Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(&m))
```

<a id="sym-1758935"></a>

## boost::mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 73 · function

```
bool boost::mutex::try_lock()
```

Границы Ctags · строки 73–82

```
75 Объявляет — int res = posix::pthread_mutex_trylock(&m);
76 Если (res==EBUSY)
78   Возвращает false
81 Возвращает !res
```

<a id="sym-1758936"></a>

## boost::mutex::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 86 · function

```
native_handle_type boost::mutex::native_handle()
```

Применяет унарный оператор & к m и возвращает результат.

AST · строки 86–89

```
88 Возвращает &m
```

<a id="sym-1758937"></a>

## boost::timed_mutex::timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 109 · function

```
timed_mutex boost::timed_mutex::timed_mutex()
```

AST · строки 109–125

```
111 Объявляет — int const res=posix::pthread_mutex_init(&m);
112 Если (res)
114   Вызывает boost::throw_exception(thread_resource_error(res, "boost:: timed_mutex constructor failed in pthread_mutex_init"))
116 Ветка препроцессора — #ifndef BOOST_THREAD_USES_PTHREAD_TIMEDLOCK
117   Объявляет — int const res2=posix::pthread_cond_init(&cond);
118   Если (res2)
120     Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
121     Вызывает boost::throw_exception(thread_resource_error(res2, "boost:: timed_mutex constructor failed in pthread_cond_init"))
123   Записывает в is_locked значение false
```

<a id="sym-1758938"></a>

## boost::timed_mutex::~timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 126 · function

```
boost::timed_mutex::~timed_mutex()
```

AST · строки 126–132

```
128 Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
129 Ветка препроцессора — #ifndef BOOST_THREAD_USES_PTHREAD_TIMEDLOCK
130   Вызывает BOOST_VERIFY(!posix::pthread_cond_destroy(&cond))
```

<a id="sym-1758939"></a>

## boost::timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 136 · function

```
bool boost::timed_mutex::timed_lock(TimeDuration const & relative_time)
```

AST · строки 136–161

```
138 Если (relative_time.is_pos_infinity())
140   Вызывает lock()
141   Возвращает true
143 Если (relative_time.is_special())
145   Возвращает true
147 Объявляет — detail::platform_duration d(relative_time);
148 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
149   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
150   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
151   Цикл с условием — while ( ! do_try_lock_until(detail::internal_platform_clock::now() + d) )
153     Записывает в d значение ts - detail::mono_platform_clock::now()
154     Если ( d <= detail::platform_duration::zero() )
154       Возвращает false
155     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
157   Возвращает true
158   Ветка препроцессора — #else
159     Возвращает do_try_lock_until(detail::internal_platform_clock::now() + d)
```

<a id="sym-1758940"></a>

## boost::timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 162 · function

```
bool boost::timed_mutex::timed_lock(boost::xtime const & absolute_time)
```

AST · строки 162–165

```
164 Возвращает timed_lock(system_time(absolute_time))
```

<a id="sym-1758941"></a>

## boost::timed_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 168 · function

```
void boost::timed_mutex::lock()
```

AST · строки 168–175

```
170 Объявляет — int res = posix::pthread_mutex_lock(&m);
171 Если (res)
173   Вызывает boost::throw_exception(lock_error(res,"boost: mutex lock failed in pthread_mutex_lock"))
```

<a id="sym-1758942"></a>

## boost::timed_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 177 · function

```
void boost::timed_mutex::unlock()
```

AST · строки 177–180

```
179 Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(&m))
```

<a id="sym-1758943"></a>

## boost::timed_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 182 · function

```
bool boost::timed_mutex::try_lock()
```

AST · строки 182–191

```
184 Объявляет — int res = posix::pthread_mutex_trylock(&m);
185 Если (res==EBUSY)
187   Возвращает false
190 Возвращает !res
```

<a id="sym-1758944"></a>

## boost::timed_mutex::do_try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 195 · function

```
bool boost::timed_mutex::do_try_lock_until(detail::internal_platform_timepoint const & timeout)
```

AST · строки 195–200

```
197 Объявляет — int const res=pthread_mutex_timedlock(&m,&timeout.getTs());
198 Вызывает BOOST_ASSERT(!res || res==ETIMEDOUT)
199 Возвращает !res
```

<a id="sym-1758945"></a>

## boost::timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 256 · function

```
bool boost::timed_mutex::timed_lock(system_time const & abs_time)
```

AST · строки 256–272

```
258 Объявляет — const detail::real_platform_timepoint ts(abs_time);
259 Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
260   Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
261   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
262   Цикл с условием — while ( ! do_try_lock_until(detail::internal_platform_clock::now() + d) )
264     Записывает в d значение ts - detail::real_platform_clock::now()
265     Если ( d <= detail::platform_duration::zero() )
265       Возвращает false
266     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
268   Возвращает true
269   Ветка препроцессора — #else
270     Возвращает do_try_lock_until(ts)
```

<a id="sym-1758946"></a>

## boost::timed_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 276 · function

```
bool boost::timed_mutex::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 276–279

```
278 Возвращает try_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1758947"></a>

## boost::timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 281 · function

```
bool boost::timed_mutex::try_lock_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 281–293

```
283 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
284 Объявляет — common_duration d(t - Clock::now());
285 Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
286 Цикл с условием — while ( ! try_lock_until(detail::internal_chrono_clock::now() + d))
288   Записывает в d значение t - Clock::now()
289   Если ( d <= common_duration::zero() )
289     Возвращает false
290   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
292 Возвращает true
```

<a id="sym-1758948"></a>

## boost::timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 295 · function

```
bool boost::timed_mutex::try_lock_until(const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 295–299

```
297 Объявляет — detail::internal_platform_timepoint ts(t);
298 Возвращает do_try_lock_until(ts)
```

<a id="sym-1758949"></a>

## boost::timed_mutex::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/mutex.hpp, строка 304 · function

```
native_handle_type boost::timed_mutex::native_handle()
```

Применяет унарный оператор & к m и возвращает результат.

AST · строки 304–307

```
306 Возвращает &m
```

<a id="sym-1758950"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 48 · prototype

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (ArgTypes)...args)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758957) · [вариант 2](symbols-1759.md#sym-1758973)

Употребления имени в той же области · [строка 145](symbols-1748.md#sym-1747110) · [строка 72](symbols-1748.md#sym-1747127) · [строка 428](symbols-1749.md#sym-1748309)

<a id="sym-1758951"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 51 · prototype

```
void boost::call_once(once_flag & flag,Function f)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758958) · [вариант 2](symbols-1759.md#sym-1758974) · [вариант 3](symbols-1760.md#sym-1759606)

Употребления имени в той же области · [строка 145](symbols-1748.md#sym-1747110) · [строка 72](symbols-1748.md#sym-1747127) · [строка 428](symbols-1749.md#sym-1748309)

<a id="sym-1758952"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 53 · prototype

```
void boost::call_once(once_flag & flag,Function f,T1 p1)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758959) · [вариант 2](symbols-1759.md#sym-1758975) · [вариант 3](symbols-1760.md#sym-1759607)

Употребления имени в той же области · [строка 145](symbols-1748.md#sym-1747110) · [строка 72](symbols-1748.md#sym-1747127) · [строка 428](symbols-1749.md#sym-1748309)

<a id="sym-1758953"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 55 · prototype

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758960) · [вариант 2](symbols-1759.md#sym-1758976) · [вариант 3](symbols-1760.md#sym-1759608)

Употребления имени в той же области · [строка 145](symbols-1748.md#sym-1747110) · [строка 72](symbols-1748.md#sym-1747127) · [строка 428](symbols-1749.md#sym-1748309)

<a id="sym-1758954"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 57 · prototype

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2,T3 p3)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758961) · [вариант 2](symbols-1759.md#sym-1758977) · [вариант 3](symbols-1760.md#sym-1759609)

Употребления имени в той же области · [строка 145](symbols-1748.md#sym-1747110) · [строка 72](symbols-1748.md#sym-1747127) · [строка 428](symbols-1749.md#sym-1748309)

<a id="sym-1758955"></a>

## boost::once_flag::BOOST_THREAD_NO_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 62 · function

```
boost::once_flag::BOOST_THREAD_NO_COPYABLE(once_flag)
```

Границы Ctags · строки 62–65

```
65 Пустое тело функции.
```

<a id="sym-1758956"></a>

## boost::thread_detail::get_once_per_thread_epoch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 112 · prototype

```
BOOST_THREAD_DECL uintmax_atomic_t & boost::thread_detail::get_once_per_thread_epoch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1758957"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 126 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (ArgTypes)...args)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
```

AST с фрагментами · строки 126–171

```
128 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
129 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
130 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
131 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
133 Если (epoch<this_thread_epoch)
135   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
137   Цикл с условием — while(flag.epoch<=being_initialized)
139     Если (flag.epoch==uninitialized_flag)
141       Записывает в flag.epoch значение being_initialized
142       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
150       Вложенное определение — BOOST_CATCH (...)
156       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
158       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
160     Иначе
162       Цикл с условием — while(flag.epoch==being_initialized)
164         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
168   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758958"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 174 · function

```
void boost::call_once(once_flag & flag,Function f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 174–215

```
176 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
177 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
178 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
179 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
181 Если (epoch<this_thread_epoch)
183   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
185   Цикл с условием — while(flag.epoch<=being_initialized)
187     Если (flag.epoch==uninitialized_flag)
189       Записывает в flag.epoch значение being_initialized
190       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); f()
195     Вложенное определение — BOOST_CATCH (...)
201     Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
203     Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
205   Операция — else { while(flag.epoch==being_initialized) { BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex)); } }
213 Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758959"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 218 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 218–259

```
220 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
221 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
222 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
223 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
225 Если (epoch<this_thread_epoch)
227   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
229   Цикл с условием — while(flag.epoch<=being_initialized)
231     Если (flag.epoch==uninitialized_flag)
233       Записывает в flag.epoch значение being_initialized
234       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID(f,p1) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
239       Вложенное определение — BOOST_CATCH (...)
245       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
247       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
249     Иначе
251       Цикл с условием — while(flag.epoch==being_initialized)
253         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
257   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758960"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 261 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 261–302

```
263 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
264 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
265 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
266 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
268 Если (epoch<this_thread_epoch)
270   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
272   Цикл с условием — while(flag.epoch<=being_initialized)
274     Если (flag.epoch==uninitialized_flag)
276       Записывает в flag.epoch значение being_initialized
277       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID(f,p1, p2) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
282       Вложенное определение — BOOST_CATCH (...)
288       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
290       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
292     Иначе
294       Цикл с условием — while(flag.epoch==being_initialized)
296         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
300   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758961"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 305 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2,T3 p3)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 305–346

```
307 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
308 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
309 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
310 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
312 Если (epoch<this_thread_epoch)
314   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
316   Цикл с условием — while(flag.epoch<=being_initialized)
318     Если (flag.epoch==uninitialized_flag)
320       Записывает в flag.epoch значение being_initialized
321       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID(f,p1, p2, p3) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
326       Вложенное определение — BOOST_CATCH (...)
332       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
334       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
336     Иначе
338       Цикл с условием — while(flag.epoch==being_initialized)
340         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
344   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758962"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 349 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f)
```

AST с фрагментами · строки 349–390

```
351 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
352 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
353 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
354 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
356 Если (epoch<this_thread_epoch)
358   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
360   Цикл с условием — while(flag.epoch<=being_initialized)
362     Если (flag.epoch==uninitialized_flag)
364       Записывает в flag.epoch значение being_initialized
365       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); f()
370     Вложенное определение — BOOST_CATCH (...)
376     Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
378     Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
380   Операция — else { while(flag.epoch==being_initialized) { BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex)); } }
388 Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758963"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 393 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1)
```

AST с фрагментами · строки 393–437

```
395 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
396 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
397 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
398 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
400 Если (epoch<this_thread_epoch)
402   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
404   Цикл с условием — while(flag.epoch<=being_initialized)
406     Если (flag.epoch==uninitialized_flag)
408       Записывает в flag.epoch значение being_initialized
409       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
417       Вложенное определение — BOOST_CATCH (...)
423       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
425       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
427     Иначе
429       Цикл с условием — while(flag.epoch==being_initialized)
431         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
435   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758964"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 439 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2)
```

AST с фрагментами · строки 439–484

```
441 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
442 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
443 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
444 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
446 Если (epoch<this_thread_epoch)
448   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
450   Цикл с условием — while(flag.epoch<=being_initialized)
452     Если (flag.epoch==uninitialized_flag)
454       Записывает в flag.epoch значение being_initialized
455       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T1>(p2)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
464       Вложенное определение — BOOST_CATCH (...)
470       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
472       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
474     Иначе
476       Цикл с условием — while(flag.epoch==being_initialized)
478         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
482   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758965"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once.hpp, строка 487 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2,BOOST_THREAD_RV_REF (T3)p3)
```

AST с фрагментами · строки 487–533

```
489 Объявляет — static thread_detail::uintmax_atomic_t const uninitialized_flag=BOOST_ONCE_INITIAL_FLAG_VALUE;
490 Объявляет — static thread_detail::uintmax_atomic_t const being_initialized=uninitialized_flag+1;
491 Объявляет — thread_detail::uintmax_atomic_t const epoch=flag.epoch;
492 Объявляет — thread_detail::uintmax_atomic_t& this_thread_epoch=thread_detail::get_once_per_thread_epoch();
494 Если (epoch<this_thread_epoch)
496   Объявляет — pthread::pthread_mutex_scoped_lock lk(&thread_detail::once_epoch_mutex);
498   Цикл с условием — while(flag.epoch<=being_initialized)
500     Если (flag.epoch==uninitialized_flag)
502       Записывает в flag.epoch значение being_initialized
503       Операция — BOOST_TRY { pthread::pthread_mutex_scoped_unlock relocker(&thread_detail::once_epoch_mutex); BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T1>(p2)), thread_detail::decay_copy(boost::forward<T1>(p3)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
513       Вложенное определение — BOOST_CATCH (...)
519       Объявляет — BOOST_CATCH_END flag.epoch=--thread_detail::once_global_epoch;
521       Вызывает BOOST_VERIFY(!posix::pthread_cond_broadcast(&thread_detail::once_epoch_cv))
523     Иначе
525       Цикл с условием — while(flag.epoch==being_initialized)
527         Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&thread_detail::once_epoch_cv,&thread_detail::once_epoch_mutex))
531   Записывает в this_thread_epoch значение thread_detail::once_global_epoch
```

<a id="sym-1758966"></a>

## boost::thread_detail::enter_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 49 · prototype

```
BOOST_THREAD_DECL bool boost::thread_detail::enter_once_region(once_flag & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758967"></a>

## boost::thread_detail::commit_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 50 · prototype

```
BOOST_THREAD_DECL void boost::thread_detail::commit_once_region(once_flag & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758968"></a>

## boost::thread_detail::rollback_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 51 · prototype

```
BOOST_THREAD_DECL void boost::thread_detail::rollback_once_region(once_flag & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1758969"></a>

## boost::thread_detail::get_atomic_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 52 · prototype

```
atomic_type & boost::thread_detail::get_atomic_storage(once_flag & flag)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1759.md#sym-1758971) · [вариант 2](symbols-1759.md#sym-1758972)

<a id="sym-1758970"></a>

## boost::once_flag::BOOST_THREAD_NO_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 59 · function

```
boost::once_flag::BOOST_THREAD_NO_COPYABLE(once_flag)
```

Границы Ctags · строки 59–62

```
61 Пустое тело функции.
```

<a id="sym-1758971"></a>

## boost::thread_detail::get_atomic_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 77 · function

```
atomic_type & boost::thread_detail::get_atomic_storage(once_flag & flag)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#ifdef BOOST_THREAD_PROVIDES_ONCE_CXX11
```

Границы Ctags · строки 77–81

```
80 Возвращает flag.storage
```

<a id="sym-1758972"></a>

## boost::thread_detail::get_atomic_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 97 · function

```
atomic_type & boost::thread_detail::get_atomic_storage(once_flag & flag)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#ifdef BOOST_THREAD_PROVIDES_ONCE_CXX11 → #else // BOOST_THREAD_PROVIDES_ONCE_CXX11
```

Границы Ctags · строки 97–100

```
99 Возвращает reinterpret_cast< atomic_type& >(flag.storage)
```

<a id="sym-1758973"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 121 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (ArgTypes)...args)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES)
```

AST с фрагментами · строки 121–140

```
123 Если (thread_detail::enter_once_region(flag))
125   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
132   Вложенное определение — BOOST_CATCH (...)
137   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758974"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 143 · function

```
void boost::call_once(once_flag & flag,Function f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 143–159

```
145 Если (thread_detail::enter_once_region(flag))
147   Операция — BOOST_TRY { f()
151 Вложенное определение — BOOST_CATCH (...)
156 Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758975"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 162 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 162–178

```
164 Если (thread_detail::enter_once_region(flag))
166   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f, p1) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
170   Вложенное определение — BOOST_CATCH (...)
175   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758976"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 181 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 181–197

```
183 Если (thread_detail::enter_once_region(flag))
185   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f, p1, p2) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
189   Вложенное определение — BOOST_CATCH (...)
194   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758977"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 200 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2,T3 p3)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_ONCE_ATOMIC_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
```

AST с фрагментами · строки 200–216

```
202 Если (thread_detail::enter_once_region(flag))
204   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f, p1, p2, p3) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
208   Вложенное определение — BOOST_CATCH (...)
213   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758978"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 219 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f)
```

AST с фрагментами · строки 219–235

```
221 Если (thread_detail::enter_once_region(flag))
223   Операция — BOOST_TRY { f()
227 Вложенное определение — BOOST_CATCH (...)
232 Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758979"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 238 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1)
```

AST с фрагментами · строки 238–257

```
240 Если (thread_detail::enter_once_region(flag))
242   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
249   Вложенное определение — BOOST_CATCH (...)
254   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758980"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 259 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2)
```

AST с фрагментами · строки 259–279

```
261 Если (thread_detail::enter_once_region(flag))
263   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T1>(p2)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
271   Вложенное определение — BOOST_CATCH (...)
276   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758981"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/once_atomic.hpp, строка 281 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2,BOOST_THREAD_RV_REF (T3)p3)
```

AST с фрагментами · строки 281–303

```
283 Если (thread_detail::enter_once_region(flag))
285   Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T1>(p2)), thread_detail::decay_copy(boost::forward<T1>(p3)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
295   Вложенное определение — BOOST_CATCH (...)
300   Объявляет — BOOST_CATCH_END thread_detail::commit_once_region(flag);
```

<a id="sym-1758982"></a>

## boost::posix::pthread_mutex_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 26 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_init(pthread_mutex_t * m,const pthread_mutexattr_t * attr=NULL)
```

AST · строки 26–29

```
28 Возвращает ::pthread_mutex_init(m, attr)
```

<a id="sym-1758983"></a>

## boost::posix::pthread_cond_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 32 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_init(pthread_cond_t * c)
```

AST · строки 32–48

```
34 Ветка препроцессора — #ifdef BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
35   Объявляет — pthread_condattr_t attr;
36   Объявляет — int res = pthread_condattr_init(&attr);
37   Если (res)
39     Возвращает res
41   Вызывает BOOST_VERIFY(!pthread_condattr_setclock(&attr, CLOCK_MONOTONIC))
42   Записывает в res значение ::pthread_cond_init(c, &attr)
43   Вызывает BOOST_VERIFY(!pthread_condattr_destroy(&attr))
44   Возвращает res
45   Ветка препроцессора — #else
46     Возвращает ::pthread_cond_init(c, NULL)
```

<a id="sym-1758984"></a>

## boost::posix::pthread_mutex_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 52 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_destroy(pthread_mutex_t * m)
```

AST · строки 52–60

```
54 Объявляет — int ret;
55 Тело цикла — do
57   Записывает в ret значение ::pthread_mutex_destroy(m)
55 Условие продолжения — (ret == EINTR)
59 Возвращает ret
```

<a id="sym-1758985"></a>

## boost::posix::pthread_cond_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 63 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_destroy(pthread_cond_t * c)
```

AST · строки 63–71

```
65 Объявляет — int ret;
66 Тело цикла — do
68   Записывает в ret значение ::pthread_cond_destroy(c)
66 Условие продолжения — (ret == EINTR)
70 Возвращает ret
```

<a id="sym-1758986"></a>

## boost::posix::pthread_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 74 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_lock(pthread_mutex_t * m)
```

AST · строки 74–82

```
76 Объявляет — int ret;
77 Тело цикла — do
79   Записывает в ret значение ::pthread_mutex_lock(m)
77 Условие продолжения — (ret == EINTR)
81 Возвращает ret
```

<a id="sym-1758987"></a>

## boost::posix::pthread_mutex_trylock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 85 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_trylock(pthread_mutex_t * m)
```

AST · строки 85–93

```
87 Объявляет — int ret;
88 Тело цикла — do
90   Записывает в ret значение ::pthread_mutex_trylock(m)
88 Условие продолжения — (ret == EINTR)
92 Возвращает ret
```

<a id="sym-1758988"></a>

## boost::posix::pthread_mutex_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 96 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_unlock(pthread_mutex_t * m)
```

AST · строки 96–104

```
98 Объявляет — int ret;
99 Тело цикла — do
101   Записывает в ret значение ::pthread_mutex_unlock(m)
99 Условие продолжения — (ret == EINTR)
103 Возвращает ret
```

<a id="sym-1758989"></a>

## boost::posix::pthread_cond_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 107 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_wait(pthread_cond_t * c,pthread_mutex_t * m)
```

AST · строки 107–115

```
109 Объявляет — int ret;
110 Тело цикла — do
112   Записывает в ret значение ::pthread_cond_wait(c, m)
110 Условие продолжения — (ret == EINTR)
114 Возвращает ret
```

<a id="sym-1758990"></a>

## boost::posix::pthread_cond_timedwait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 118 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_timedwait(pthread_cond_t * c,pthread_mutex_t * m,const struct timespec * t)
```

AST · строки 118–126

```
120 Объявляет — int ret;
121 Тело цикла — do
123   Записывает в ret значение ::pthread_cond_timedwait(c, m, t)
121 Условие продолжения — (ret == EINTR)
125 Возвращает ret
```

<a id="sym-1758991"></a>

## boost::posix::pthread_mutex_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 129 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_destroy(pthread_mutex_t * m)
```

AST · строки 129–132

```
131 Возвращает ::pthread_mutex_destroy(m)
```

<a id="sym-1758992"></a>

## boost::posix::pthread_cond_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 135 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_destroy(pthread_cond_t * c)
```

AST · строки 135–138

```
137 Возвращает ::pthread_cond_destroy(c)
```

<a id="sym-1758993"></a>

## boost::posix::pthread_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 141 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_lock(pthread_mutex_t * m)
```

AST · строки 141–144

```
143 Возвращает ::pthread_mutex_lock(m)
```

<a id="sym-1758994"></a>

## boost::posix::pthread_mutex_trylock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 147 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_trylock(pthread_mutex_t * m)
```

AST · строки 147–150

```
149 Возвращает ::pthread_mutex_trylock(m)
```

<a id="sym-1758995"></a>

## boost::posix::pthread_mutex_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 153 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_mutex_unlock(pthread_mutex_t * m)
```

AST · строки 153–156

```
155 Возвращает ::pthread_mutex_unlock(m)
```

<a id="sym-1758996"></a>

## boost::posix::pthread_cond_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 159 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_wait(pthread_cond_t * c,pthread_mutex_t * m)
```

AST · строки 159–162

```
161 Возвращает ::pthread_cond_wait(c, m)
```

<a id="sym-1758997"></a>

## boost::posix::pthread_cond_timedwait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 165 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_timedwait(pthread_cond_t * c,pthread_mutex_t * m,const struct timespec * t)
```

AST · строки 165–168

```
167 Возвращает ::pthread_cond_timedwait(c, m, t)
```

<a id="sym-1758998"></a>

## boost::posix::pthread_cond_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 172 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_signal(pthread_cond_t * c)
```

AST · строки 172–175

```
174 Возвращает ::pthread_cond_signal(c)
```

<a id="sym-1758999"></a>

## boost::posix::pthread_cond_broadcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_helpers.hpp, строка 178 · function

```
BOOST_FORCEINLINE BOOST_THREAD_DISABLE_THREAD_SAFETY_ANALYSIS int boost::posix::pthread_cond_broadcast(pthread_cond_t * c)
```

AST · строки 178–181

```
180 Возвращает ::pthread_cond_broadcast(c)
```

<a id="sym-1759000"></a>

## boost::pthread::pthread_mutex_scoped_lock::pthread_mutex_scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_mutex_scoped_lock.hpp, строка 24 · function

```
boost::pthread::pthread_mutex_scoped_lock::pthread_mutex_scoped_lock(pthread_mutex_t * m_)
```

AST · строки 24–28

```
24 Инициализирует — : m(m_),locked(true)
27 Вызывает BOOST_VERIFY(!posix::pthread_mutex_lock(m))
```

