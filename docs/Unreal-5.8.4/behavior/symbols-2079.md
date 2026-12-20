# Записи 2078001–2079000

[По модулям](README.md) · [Предыдущий том](symbols-2078.md) · [Следующий том](symbols-2080.md)

<a id="sym-2078001"></a>

## asio::detail::spawned_fiber_thread::destroy

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 248 · function

```
void asio::detail::spawned_fiber_thread::destroy()
```

AST · строки 248–253

```
250 Объявляет — fiber_type callee = static_cast<fiber_type&&>(callee_);
251 Если (terminal_)
252   Вызывает fiber_type(static_cast<fiber_type&&>(callee)).resume()
```

<a id="sym-2078002"></a>

## asio::detail::spawned_fiber_thread::entry_point::entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 261 · function

```
asio::detail::spawned_fiber_thread::entry_point::entry_point(F && f,spawned_fiber_thread ** spawned_thread_out)
```

AST · строки 261–266

```
263 Инициализирует — : function_(static_cast<F&&>(f)), spawned_thread_out_(spawned_thread_out)
265 Пустое тело функции.
```

<a id="sym-2078003"></a>

## asio::detail::spawned_fiber_thread::entry_point::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 268 · function

```
fiber_type asio::detail::spawned_fiber_thread::entry_point::operator ()(fiber_type && caller)
```

AST с фрагментами · строки 268–297

```
270 Объявляет — Function function(static_cast<Function&&>(function_));
271 Объявляет — spawned_fiber_thread spawned_thread( static_cast<fiber_type&&>(caller));
273 Записывает в *spawned_thread_out_ значение &spawned_thread
274 Записывает в spawned_thread_out_ значение 0
275 Вызывает spawned_thread.suspend()
276 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
277   Фрагмент с неоднозначным синтаксисом — try
280 Вызывает function(&spawned_thread)
281 Записывает в spawned_thread.terminal_ значение true
282 Вызывает spawned_thread.suspend()
284 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
285   Вложенное определение — catch (const boost::context::detail::forced_unwind&)
289   Вложенное определение — catch (...)
296 Возвращает static_cast<fiber_type&&>(spawned_thread.caller_)
```

<a id="sym-2078004"></a>

## asio::detail::spawned_thread_resumer::spawned_thread_resumer

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 324 · function

```
asio::detail::spawned_thread_resumer::spawned_thread_resumer(spawned_thread_base * spawned_thread)
```

AST · строки 324–327

```
325 Инициализирует — : spawned_thread_(spawned_thread)
326 Пустое тело функции.
```

<a id="sym-2078005"></a>

## asio::detail::spawned_thread_resumer::spawned_thread_resumer

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 329 · function

```
asio::detail::spawned_thread_resumer::spawned_thread_resumer(spawned_thread_resumer && other)
```

AST · строки 329–333

```
330 Инициализирует — : spawned_thread_(other.spawned_thread_)
332 Записывает в other.spawned_thread_ значение 0
```

<a id="sym-2078006"></a>

## asio::detail::spawned_thread_resumer::~spawned_thread_resumer

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 335 · function

```
asio::detail::spawned_thread_resumer::~spawned_thread_resumer()
```

AST · строки 335–339

```
337 Если (spawned_thread_)
338   Вызывает spawned_thread_->destroy()
```

<a id="sym-2078007"></a>

## asio::detail::spawned_thread_resumer::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 341 · function

```
void asio::detail::spawned_thread_resumer::operator ()()
```

AST · строки 341–345

```
343 Вызывает spawned_thread_->attach(&spawned_thread_)
344 Вызывает spawned_thread_->resume()
```

<a id="sym-2078008"></a>

## asio::detail::spawned_thread_destroyer::spawned_thread_destroyer

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 355 · function

```
asio::detail::spawned_thread_destroyer::spawned_thread_destroyer(spawned_thread_base * spawned_thread)
```

AST · строки 355–359

```
356 Инициализирует — : spawned_thread_(spawned_thread)
358 Вызывает spawned_thread->detach()
```

<a id="sym-2078009"></a>

## asio::detail::spawned_thread_destroyer::spawned_thread_destroyer

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 361 · function

```
asio::detail::spawned_thread_destroyer::spawned_thread_destroyer(spawned_thread_destroyer && other)
```

AST · строки 361–365

```
362 Инициализирует — : spawned_thread_(other.spawned_thread_)
364 Записывает в other.spawned_thread_ значение 0
```

<a id="sym-2078010"></a>

## asio::detail::spawned_thread_destroyer::~spawned_thread_destroyer

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 367 · function

```
asio::detail::spawned_thread_destroyer::~spawned_thread_destroyer()
```

AST · строки 367–371

```
369 Если (spawned_thread_)
370   Вызывает spawned_thread_->destroy()
```

<a id="sym-2078011"></a>

## asio::detail::spawned_thread_destroyer::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 373 · function

```
void asio::detail::spawned_thread_destroyer::operator ()()
```

AST · строки 373–380

```
375 Если (spawned_thread_)
377   Вызывает spawned_thread_->destroy()
378   Записывает в spawned_thread_ значение 0
```

<a id="sym-2078012"></a>

## asio::detail::spawn_handler_base::spawn_handler_base

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 394 · function

```
asio::detail::spawn_handler_base::spawn_handler_base(const basic_yield_context<Executor> & yield)
```

AST · строки 394–399

```
395 Инициализирует — : yield_(yield), spawned_thread_(yield.spawned_thread_)
398 Вызывает spawned_thread_->detach()
```

<a id="sym-2078013"></a>

## asio::detail::spawn_handler_base::spawn_handler_base

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 401 · function

```
asio::detail::spawn_handler_base::spawn_handler_base(spawn_handler_base && other)
```

AST · строки 401–407

```
402 Инициализирует — : yield_(other.yield_), spawned_thread_(other.spawned_thread_)
406 Записывает в other.spawned_thread_ значение 0
```

<a id="sym-2078014"></a>

## asio::detail::spawn_handler_base::~spawn_handler_base

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 409 · function

```
asio::detail::spawn_handler_base::~spawn_handler_base()
```

AST · строки 409–413

```
411 Если (spawned_thread_)
412   Вызывает (post)(yield_.executor_, spawned_thread_destroyer(spawned_thread_))
```

<a id="sym-2078015"></a>

## asio::detail::spawn_handler_base::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 415 · function

```
executor_type asio::detail::spawn_handler_base::get_executor() const
```

AST · строки 415–418

```
417 Возвращает yield_.executor_
```

<a id="sym-2078016"></a>

## asio::detail::spawn_handler_base::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 420 · function

```
cancellation_slot_type asio::detail::spawn_handler_base::get_cancellation_slot() const
```

Возвращает результат spawned_thread_->get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает spawned_thread_->get_cancellation_slot()
```

<a id="sym-2078017"></a>

## asio::detail::spawn_handler_base::resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 425 · function

```
void asio::detail::spawn_handler_base::resume()
```

AST · строки 425–430

```
427 Объявляет — spawned_thread_resumer resumer(spawned_thread_);
428 Записывает в spawned_thread_ значение 0
429 Вызывает resumer()
```

<a id="sym-2078018"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 450 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type &)
```

AST · строки 450–453

```
451 Инициализирует — : spawn_handler_base<Executor>(yield)
452 Пустое тело функции.
```

<a id="sym-2078019"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 455 · function

```
void asio::detail::spawn_handler::operator ()()
```

Передаёт управление this->resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает this->resume()
```

<a id="sym-2078020"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 460 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type &)
```

AST · строки 460–462

```
461 Пустое тело функции.
```

<a id="sym-2078021"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 473 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 473–477

```
474 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
476 Пустое тело функции.
```

<a id="sym-2078022"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 479 · function

```
void asio::detail::spawn_handler::operator ()(asio::error_code ec)
```

AST · строки 479–489

```
481 Если (this->yield_.ec_)
483   Записывает в *this->yield_.ec_ значение ec
484   Записывает в result_ значение 0
486 Иначе
487   Записывает в result_ значение &ec
488 Вызывает this->resume()
```

<a id="sym-2078023"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 491 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 491–495

```
493 Если (result)
494   Вызывает throw_error(*result)
```

<a id="sym-2078024"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 509 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 509–513

```
510 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
512 Пустое тело функции.
```

<a id="sym-2078025"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 515 · function

```
void asio::detail::spawn_handler::operator ()(exception_ptr ex)
```

AST · строки 515–519

```
517 Записывает в result_ значение &ex
518 Вызывает this->resume()
```

<a id="sym-2078026"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 521 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 521–525

```
523 Если (*result)
524   Вызывает rethrow_exception(*result)
```

<a id="sym-2078027"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 539 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 539–543

```
540 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
542 Пустое тело функции.
```

<a id="sym-2078028"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 545 · function

```
void asio::detail::spawn_handler::operator ()(T value)
```

AST · строки 545–549

```
547 Записывает в result_ значение &value
548 Вызывает this->resume()
```

<a id="sym-2078029"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 551 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 551–554

```
553 Возвращает static_cast<return_type&&>(*result)
```

<a id="sym-2078030"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 573 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 573–577

```
574 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
576 Пустое тело функции.
```

<a id="sym-2078031"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 579 · function

```
void asio::detail::spawn_handler::operator ()(asio::error_code ec,T value)
```

AST · строки 579–590

```
581 Если (this->yield_.ec_)
583   Записывает в *this->yield_.ec_ значение ec
584   Записывает в result_.ec_ значение 0
586 Иначе
587   Записывает в result_.ec_ значение &ec
588 Записывает в result_.value_ значение &value
589 Вызывает this->resume()
```

<a id="sym-2078032"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 592 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 592–597

```
594 Если (result.ec_)
595   Вызывает throw_error(*result.ec_)
596 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-2078033"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 616 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 616–620

```
617 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
619 Пустое тело функции.
```

<a id="sym-2078034"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 622 · function

```
void asio::detail::spawn_handler::operator ()(exception_ptr ex,T value)
```

AST · строки 622–627

```
624 Записывает в result_.ex_ значение &ex
625 Записывает в result_.value_ значение &value
626 Вызывает this->resume()
```

<a id="sym-2078035"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 629 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 629–634

```
631 Если (*result.ex_)
632   Вызывает rethrow_exception(*result.ex_)
633 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-2078036"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 649 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 649–653

```
650 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
652 Пустое тело функции.
```

<a id="sym-2078037"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 656 · function

```
void asio::detail::spawn_handler::operator ()(Args &&...args)
```

AST · строки 656–661

```
658 Объявляет — return_type value(static_cast<Args&&>(args)...);
659 Записывает в result_ значение &value
660 Вызывает this->resume()
```

<a id="sym-2078038"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 663 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 663–666

```
665 Возвращает static_cast<return_type&&>(*result)
```

<a id="sym-2078039"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 685 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 685–689

```
686 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
688 Пустое тело функции.
```

<a id="sym-2078040"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 692 · function

```
void asio::detail::spawn_handler::operator ()(asio::error_code ec,Args &&...args)
```

AST · строки 692–705

```
695 Объявляет — return_type value(static_cast<Args&&>(args)...);
696 Если (this->yield_.ec_)
698   Записывает в *this->yield_.ec_ значение ec
699   Записывает в result_.ec_ значение 0
701 Иначе
702   Записывает в result_.ec_ значение &ec
703 Записывает в result_.value_ значение &value
704 Вызывает this->resume()
```

<a id="sym-2078041"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 707 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 707–712

```
709 Если (result.ec_)
710   Вызывает throw_error(*result.ec_)
711 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-2078042"></a>

## asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 731 · function

```
asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 731–735

```
732 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
734 Пустое тело функции.
```

<a id="sym-2078043"></a>

## asio::detail::spawn_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 738 · function

```
void asio::detail::spawn_handler::operator ()(exception_ptr ex,Args &&...args)
```

AST · строки 738–744

```
740 Объявляет — return_type value(static_cast<Args&&>(args)...);
741 Записывает в result_.ex_ значение &ex
742 Записывает в result_.value_ значение &value
743 Вызывает this->resume()
```

<a id="sym-2078044"></a>

## asio::detail::spawn_handler::on_resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 746 · function

```
return_type asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 746–751

```
748 Если (*result.ex_)
749   Вызывает rethrow_exception(*result.ex_)
750 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-2078045"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 758 · function

```
bool asio::detail::asio_handler_is_continuation(spawn_handler<Executor,Signature> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 758–761

```
760 Возвращает true
```

<a id="sym-2078046"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 775 · function

```
return_type asio::async_result::initiate(Initiation && init,const basic_yield_context<Executor> & yield,InitArgs &&...init_args)
```

AST с фрагментами · строки 775–791

```
779 Объявляет — typename handler_type::result_type result = typename handler_type::result_type();
782 Вызывает yield.spawned_thread_->suspend_with( [&]() { static_cast<Initiation&&>(init)( handler_type(yield, result), static_cast<InitArgs&&>(init_args)...); })
790 Возвращает handler_type::on_resume(result)
```

<a id="sym-2078047"></a>

## asio::async_result::initiate::__anon9d7d85260102

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 784 · function

```
asio::async_result::initiate::__anon9d7d85260102()
```

Лямбда AST · строки 784–788

```
783 Захват лямбды — [&]
785 Вызывает static_cast<Initiation&&>(init)( handler_type(yield, result), static_cast<InitArgs&&>(init_args)...)
```

<a id="sym-2078048"></a>

## asio::async_result::suspend_with_helper::do_invoke

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 804 · function

```
void asio::async_result::suspend_with_helper::do_invoke(detail::index_sequence<I...>)
```

AST · строки 804–809

```
806 Вызывает static_cast<Initiation&&>(init_)( handler_type(yield_, result_), static_cast<InitArgs&&>(std::get<I>(init_args_))...)
```

<a id="sym-2078049"></a>

## asio::async_result::suspend_with_helper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 811 · function

```
void asio::async_result::suspend_with_helper::operator ()()
```

AST · строки 811–814

```
813 Вызывает this->do_invoke(detail::make_index_sequence<sizeof...(InitArgs)>())
```

<a id="sym-2078050"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 818 · function

```
return_type asio::async_result::initiate(Initiation && init,const basic_yield_context<Executor> & yield,InitArgs &&...init_args)
```

AST с фрагментами · строки 818–832

```
822 Объявляет — typename handler_type::result_type result = typename handler_type::result_type();
825 Вызывает yield.spawned_thread_->suspend_with( suspend_with_helper<Initiation, InitArgs...>{ result, static_cast<Initiation&&>(init), yield, std::tuple<InitArgs&&...>( static_cast<InitArgs&&>(init_args)...)})
831 Возвращает handler_type::on_resume(result)
```

<a id="sym-2078051"></a>

## asio::detail::spawn_entry_point::spawn_entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 844 · function

```
asio::detail::spawn_entry_point::spawn_entry_point(const Executor & ex,F && f,H && h)
```

AST · строки 844–851

```
846 Инициализирует — : executor_(ex), function_(static_cast<F&&>(f)), handler_(static_cast<H&&>(h)), work_(handler_, executor_)
850 Пустое тело функции.
```

<a id="sym-2078052"></a>

## asio::detail::spawn_entry_point::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 853 · function

```
void asio::detail::spawn_entry_point::operator ()(spawned_thread_base * spawned_thread)
```

AST · строки 853–858

```
855 Объявляет — const basic_yield_context<Executor> yield(spawned_thread, executor_);
856 Вызывает this->call(yield, void_type<result_of_t<Function(basic_yield_context<Executor>)>>())
```

<a id="sym-2078053"></a>

## asio::detail::spawn_entry_point::call

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 861 · function

```
void asio::detail::spawn_entry_point::call(const basic_yield_context<Executor> & yield,void_type<void>)
```

AST с фрагментами · строки 861–896

```
863 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
864   Фрагмент с неоднозначным синтаксисом — try
867 Вызывает function_(yield)
868 Если (!yield.spawned_thread_->has_context_switched())
869   Вызывает (post)(yield)
870 Объявляет — detail::binder1<Handler, exception_ptr> handler(handler_, exception_ptr());
872 Вызывает work_.complete(handler, handler.handler_)
874 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
875   Ветка препроцессора — # if defined(ASIO_HAS_BOOST_CONTEXT_FIBER)
876     Вложенное определение — catch (const boost::context::detail::forced_unwind&)
881   Ветка препроцессора — # if defined(ASIO_HAS_BOOST_COROUTINE)
882     Вложенное определение — catch (const boost::coroutines::detail::forced_unwind&)
887   Вложенное определение — catch (...)
```

<a id="sym-2078054"></a>

## asio::detail::spawn_entry_point::call

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 899 · function

```
void asio::detail::spawn_entry_point::call(const basic_yield_context<Executor> & yield,void_type<T>)
```

AST с фрагментами · строки 899–934

```
901 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
902   Фрагмент с неоднозначным синтаксисом — try
905 Объявляет — T result(function_(yield));
906 Если (!yield.spawned_thread_->has_context_switched())
907   Вызывает (post)(yield)
908 Объявляет — detail::binder2<Handler, exception_ptr, T> handler(handler_, exception_ptr(), static_cast<T&&>(result));
910 Вызывает work_.complete(handler, handler.handler_)
912 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
913   Ветка препроцессора — # if defined(ASIO_HAS_BOOST_CONTEXT_FIBER)
914     Вложенное определение — catch (const boost::context::detail::forced_unwind&)
919   Ветка препроцессора — # if defined(ASIO_HAS_BOOST_COROUTINE)
920     Вложенное определение — catch (const boost::coroutines::detail::forced_unwind&)
925   Вложенное определение — catch (...)
```

<a id="sym-2078055"></a>

## asio::detail::spawn_cancellation_signal_emitter::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 947 · function

```
void asio::detail::spawn_cancellation_signal_emitter::operator ()()
```

Передаёт управление signal_->emit с аргументами type_. Сам вызов записан как отдельная инструкция.

AST · строки 947–950

```
949 Вызывает signal_->emit(type_)
```

<a id="sym-2078056"></a>

## asio::detail::spawn_cancellation_handler::spawn_cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 957 · function

```
asio::detail::spawn_cancellation_handler::spawn_cancellation_handler(const Handler &,const Executor & ex)
```

AST · строки 957–960

```
958 Инициализирует — : ex_(ex)
959 Пустое тело функции.
```

<a id="sym-2078057"></a>

## asio::detail::spawn_cancellation_handler::slot

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 962 · function

```
cancellation_slot asio::detail::spawn_cancellation_handler::slot()
```

Возвращает результат signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает signal_.slot()
```

<a id="sym-2078058"></a>

## asio::detail::spawn_cancellation_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 967 · function

```
void asio::detail::spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

AST · строки 967–971

```
969 Объявляет — spawn_cancellation_signal_emitter emitter = { &signal_, type };
970 Вызывает (dispatch)(ex_, emitter)
```

<a id="sym-2078059"></a>

## asio::detail::spawn_cancellation_handler::spawn_cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 990 · function

```
asio::detail::spawn_cancellation_handler::spawn_cancellation_handler(const Handler &,const Executor &)
```

AST · строки 990–992

```
991 Пустое тело функции.
```

<a id="sym-2078060"></a>

## asio::detail::spawn_cancellation_handler::slot

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 994 · function

```
cancellation_slot asio::detail::spawn_cancellation_handler::slot()
```

Возвращает результат signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–997

```
996 Возвращает signal_.slot()
```

<a id="sym-2078061"></a>

## asio::detail::spawn_cancellation_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 999 · function

```
void asio::detail::spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

Передаёт управление signal_.emit с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 999–1002

```
1001 Вызывает signal_.emit(type)
```

<a id="sym-2078062"></a>

## asio::detail::initiate_spawn::initiate_spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1014 · function

```
asio::detail::initiate_spawn::initiate_spawn(const executor_type & ex)
```

AST · строки 1014–1017

```
1015 Инициализирует — : executor_(ex)
1016 Пустое тело функции.
```

<a id="sym-2078063"></a>

## asio::detail::initiate_spawn::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1019 · function

```
executor_type asio::detail::initiate_spawn::get_executor() const
```

AST · строки 1019–1022

```
1021 Возвращает executor_
```

<a id="sym-2078064"></a>

## asio::detail::initiate_spawn::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1025 · function

```
void asio::detail::initiate_spawn::operator ()(Handler && handler,F && f) const
```

AST · строки 1025–1054

```
1028 Операция — typedef decay_t<Handler> handler_type;
1029 Операция — typedef decay_t<F> function_type;
1030 Операция — typedef spawn_cancellation_handler< handler_type, Executor> cancel_handler_type;
1033 Объявляет — associated_cancellation_slot_t<handler_type> slot = asio::get_associated_cancellation_slot(handler);
1036 Объявляет — cancel_handler_type* cancel_handler = slot.is_connected() ? &slot.template emplace<cancel_handler_type>(handler, executor_) : 0;
1040 Объявляет — cancellation_slot proxy_slot( cancel_handler ? cancel_handler->slot() : cancellation_slot());
1045 Объявляет — cancellation_state cancel_state(proxy_slot);
1047 Вызывает (dispatch)(executor_, spawned_thread_resumer( default_spawned_thread_type::spawn( spawn_entry_point<Executor, function_type, handler_type>( executor_, static_cast<F&&>(f), static_cast<Handler&&>(handler)), proxy_slot, cancel_state)))
```

<a id="sym-2078065"></a>

## asio::detail::initiate_spawn::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1059 · function

```
void asio::detail::initiate_spawn::operator ()(Handler && handler,allocator_arg_t,StackAllocator && stack_allocator,F && f) const
```

AST · строки 1059–1090

```
1063 Операция — typedef decay_t<Handler> handler_type;
1064 Операция — typedef decay_t<F> function_type;
1065 Операция — typedef spawn_cancellation_handler< handler_type, Executor> cancel_handler_type;
1068 Объявляет — associated_cancellation_slot_t<handler_type> slot = asio::get_associated_cancellation_slot(handler);
1071 Объявляет — cancel_handler_type* cancel_handler = slot.is_connected() ? &slot.template emplace<cancel_handler_type>(handler, executor_) : 0;
1075 Объявляет — cancellation_slot proxy_slot( cancel_handler ? cancel_handler->slot() : cancellation_slot());
1080 Объявляет — cancellation_state cancel_state(proxy_slot);
1082 Вызывает (dispatch)(executor_, spawned_thread_resumer( spawned_fiber_thread::spawn(allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), spawn_entry_point<Executor, function_type, handler_type>( executor_, static_cast<F&&>(f), static_cast<Handler&&>(handler)), proxy_slot, cancel_state)))
```

<a id="sym-2078066"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1103 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) asio::spawn(const Executor & ex,F && function,CompletionToken && token,constraint_t<!is_same<decay_t<CompletionToken>,boost::coroutines::attributes>::value>,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

Границы Ctags · строки 1103–1127

```
1122 Возвращает async_initiate<CompletionToken, typename detail::spawn_signature< result_of_t<F(basic_yield_context<Executor>)>>::type>( detail::initiate_spawn<Executor>(ex), token, static_cast<F&&>(function))
```

<a id="sym-2078067"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1133 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,static_cast<F &&> (function))) asio::spawn(ExecutionContext & ctx,F && function,CompletionToken && token,constraint_t<!is_same<decay_t<CompletionToken>,boost::coroutines::attributes>::value>,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>)
```

Границы Ctags · строки 1133–1156

```
1154 Возвращает (spawn)(ctx.get_executor(), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-2078068"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1162 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) asio::spawn(const basic_yield_context<Executor> & ctx,F && function,CompletionToken && token,constraint_t<!is_same<decay_t<CompletionToken>,boost::coroutines::attributes>::value>,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

Границы Ctags · строки 1162–1184

```
1182 Возвращает (spawn)(ctx.get_executor(), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-2078069"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1192 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) asio::spawn(const Executor & ex,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 1192–1212

```
1206 Возвращает async_initiate<CompletionToken, typename detail::spawn_signature< result_of_t<F(basic_yield_context<Executor>)>>::type>( detail::initiate_spawn<Executor>(ex), token, allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), static_cast<F&&>(function))
```

<a id="sym-2078070"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1218 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) asio::spawn(ExecutionContext & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>)
```

AST · строки 1218–1237

```
1234 Возвращает (spawn)(ctx.get_executor(), allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-2078071"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1242 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) asio::spawn(const basic_yield_context<Executor> & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 1242–1258

```
1255 Возвращает (spawn)(ctx.get_executor(), allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-2078072"></a>

## asio::detail::old_spawn_entry_point::old_spawn_entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1271 · function

```
asio::detail::old_spawn_entry_point::old_spawn_entry_point(const Executor & ex,F && f,H && h)
```

AST · строки 1271–1276

```
1272 Инициализирует — : executor_(ex), function_(static_cast<F&&>(f)), handler_(static_cast<H&&>(h))
1275 Пустое тело функции.
```

<a id="sym-2078073"></a>

## asio::detail::old_spawn_entry_point::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1278 · function

```
void asio::detail::old_spawn_entry_point::operator ()(spawned_thread_base * spawned_thread)
```

AST · строки 1278–1283

```
1280 Объявляет — const basic_yield_context<Executor> yield(spawned_thread, executor_);
1281 Вызывает this->call(yield, void_type<result_of_t<Function(basic_yield_context<Executor>)>>())
```

<a id="sym-2078074"></a>

## asio::detail::old_spawn_entry_point::call

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1286 · function

```
void asio::detail::old_spawn_entry_point::call(const basic_yield_context<Executor> & yield,void_type<void>)
```

AST · строки 1286–1290

```
1288 Вызывает function_(yield)
1289 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-2078075"></a>

## asio::detail::old_spawn_entry_point::call

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1293 · function

```
void asio::detail::old_spawn_entry_point::call(const basic_yield_context<Executor> & yield,void_type<T>)
```

AST · строки 1293–1296

```
1295 Вызывает static_cast<Handler&&>(handler_)(function_(yield))
```

<a id="sym-2078076"></a>

## asio::detail::default_spawn_handler

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1303 · function

```
void asio::detail::default_spawn_handler()
```

AST · строки 1303–1303

```
1303 Пустое тело функции.
```

<a id="sym-2078077"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1308 · function

```
void asio::spawn(Function && function,const boost::coroutines::attributes & attributes)
```

AST · строки 1308–1315

```
1311 Объявляет — associated_executor_t<decay_t<Function>> ex( (get_associated_executor)(function));
1314 Вызывает asio::spawn(ex, static_cast<Function&&>(function), attributes)
```

<a id="sym-2078078"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1318 · function

```
void asio::spawn(Handler && handler,Function && function,const boost::coroutines::attributes & attributes,constraint_t<!is_executor<decay_t<Handler>>::value &&!execution::is_executor<decay_t<Handler>>::value &&!is_convertible<Handler &,execution_context &>::value>)
```

AST · строки 1318–1335

```
1325 Операция — typedef associated_executor_t<decay_t<Handler>> executor_type;
1326 Объявляет — executor_type ex((get_associated_executor)(handler));
1328 Вызывает (dispatch)(ex, detail::spawned_thread_resumer( detail::spawned_coroutine_thread::spawn( detail::old_spawn_entry_point<executor_type, decay_t<Function>, void (*)()>( ex, static_cast<Function&&>(function), &detail::default_spawn_handler), attributes)))
```

<a id="sym-2078079"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1338 · function

```
void asio::spawn(basic_yield_context<Executor> ctx,Function && function,const boost::coroutines::attributes & attributes)
```

AST · строки 1338–1348

```
1341 Вызывает (dispatch)(ctx.get_executor(), detail::spawned_thread_resumer( detail::spawned_coroutine_thread::spawn( detail::old_spawn_entry_point<Executor, decay_t<Function>, void (*)()>( ctx.get_executor(), static_cast<Function&&>(function), &detail::default_spawn_handler), attributes)))
```

<a id="sym-2078080"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1351 · function

```
void asio::spawn(const Executor & ex,Function && function,const boost::coroutines::attributes & attributes,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 1351–1359

```
1357 Вызывает asio::spawn(asio::strand<Executor>(ex), static_cast<Function&&>(function), attributes)
```

<a id="sym-2078081"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1362 · function

```
void asio::spawn(const strand<Executor> & ex,Function && function,const boost::coroutines::attributes & attributes)
```

AST · строки 1362–1368

```
1365 Вызывает asio::spawn(asio::bind_executor( ex, &detail::default_spawn_handler), static_cast<Function&&>(function), attributes)
```

<a id="sym-2078082"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1373 · function

```
void asio::spawn(const asio::io_context::strand & s,Function && function,const boost::coroutines::attributes & attributes)
```

AST · строки 1373–1379

```
1376 Вызывает asio::spawn(asio::bind_executor( s, &detail::default_spawn_handler), static_cast<Function&&>(function), attributes)
```

<a id="sym-2078083"></a>

## asio::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 1384 · function

```
void asio::spawn(ExecutionContext & ctx,Function && function,const boost::coroutines::attributes & attributes,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>)
```

AST · строки 1384–1392

```
1390 Вызывает asio::spawn(ctx.get_executor(), static_cast<Function&&>(function), attributes)
```

<a id="sym-2078084"></a>

## asio::system_context::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.hpp, строка 25 · function

```
system_context::executor_type asio::system_context::get_executor()
```

Возвращает результат system_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает system_executor()
```

<a id="sym-2078085"></a>

## asio::system_context::thread_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 29 · function

```
void asio::system_context::thread_function::operator ()()
```

AST с фрагментами · строки 29–44

```
31 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
32   Защищённый блок — try
34     Операция — #endif// !defined(ASIO_NO_EXCEPTIONS)
35     Объявляет — asio::error_code ec;
36     Вызывает scheduler_->run(ec)
37     Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
39     Обработчик исключения — catch (...)
41       Вызывает std::terminate()
```

<a id="sym-2078086"></a>

## asio::system_context::system_context

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 47 · function

```
asio::system_context::system_context()
```

AST · строки 47–56

```
48 Инициализирует — : scheduler_(add_scheduler(new detail::scheduler(*this, 0, false)))
50 Вызывает scheduler_.work_started()
52 Объявляет — thread_function f = { &scheduler_ };
53 Записывает в num_threads_ значение detail::thread::hardware_concurrency() * 2
54 Записывает в num_threads_ значение num_threads_ ? num_threads_ : 2
55 Вызывает threads_.create_threads(f, num_threads_)
```

<a id="sym-2078087"></a>

## asio::system_context::~system_context

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 58 · function

```
asio::system_context::~system_context()
```

AST · строки 58–63

```
60 Вызывает scheduler_.work_finished()
61 Вызывает scheduler_.stop()
62 Вызывает threads_.join()
```

<a id="sym-2078088"></a>

## asio::system_context::stop

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 65 · function

```
void asio::system_context::stop()
```

Передаёт управление scheduler_.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает scheduler_.stop()
```

<a id="sym-2078089"></a>

## asio::system_context::stopped

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 70 · function

```
bool asio::system_context::stopped() const
```

Возвращает результат scheduler_.stopped без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает scheduler_.stopped()
```

<a id="sym-2078090"></a>

## asio::system_context::join

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 75 · function

```
void asio::system_context::join()
```

AST · строки 75–79

```
77 Вызывает scheduler_.work_finished()
78 Вызывает threads_.join()
```

<a id="sym-2078091"></a>

## asio::system_context::add_scheduler

Source/ThirdParty/asio/1.30.2/asio/impl/system_context.ipp, строка 81 · function

```
detail::scheduler & asio::system_context::add_scheduler(detail::scheduler * s)
```

Границы Ctags · строки 81–86

```
83 Объявляет — detail::scoped_ptr<detail::scheduler> scoped_impl(s);
84 Вызывает asio::add_service<detail::scheduler>(*this, scoped_impl.get())
85 Возвращает *scoped_impl.release()
```

<a id="sym-2078092"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 29 · function

```
system_context & asio::basic_system_executor::query(execution::context_t)
```

AST · строки 29–33

```
32 Возвращает detail::global<system_context>()
```

<a id="sym-2078093"></a>

## asio::basic_system_executor::query

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 37 · function

```
std::size_t asio::basic_system_executor::query(execution::occupancy_t) const
```

AST · строки 37–41

```
40 Возвращает detail::global<system_context>().num_threads_
```

<a id="sym-2078094"></a>

## asio::basic_system_executor::do_execute

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 46 · function

```
void asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::possibly_t) const
```

AST с фрагментами · строки 46–65

```
50 Объявляет — detail::non_const_lvalue<Function> f2(f);
52 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
53   Защищённый блок — try
55     Операция — #endif// !defined(ASIO_NO_EXCEPTIONS)
56     Объявляет — detail::fenced_block b(detail::fenced_block::full);
57     Вызывает static_cast<decay_t<Function>&&>(f2.value)()
58     Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
60     Обработчик исключения — catch (...)
62       Вызывает std::terminate()
```

<a id="sym-2078095"></a>

## asio::basic_system_executor::do_execute

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 70 · function

```
void asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::always_t) const
```

AST с фрагментами · строки 70–89

```
74 Объявляет — detail::non_const_lvalue<Function> f2(f);
76 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
77   Защищённый блок — try
79     Операция — #endif// !defined(ASIO_NO_EXCEPTIONS)
80     Объявляет — detail::fenced_block b(detail::fenced_block::full);
81     Вызывает static_cast<decay_t<Function>&&>(f2.value)()
82     Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
84     Обработчик исключения — catch (...)
86       Вызывает std::terminate()
```

<a id="sym-2078096"></a>

## asio::basic_system_executor::do_execute

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 93 · function

```
void asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::never_t) const
```

AST · строки 93–118

```
96 Объявляет — system_context& ctx = detail::global<system_context>();
99 Операция — typedef detail::executor_op<decay_t<Function>, Allocator> op;
100 Объявляет — typename op::ptr p = { detail::addressof(allocator_), op::ptr::allocate(allocator_), 0 };
102 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), allocator_)
104 Если (is_same<Relationship, execution::relationship_t::continuation_t>::value)
106   Вызывает ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &ctx, 0, "execute(blk=never,rel=cont)"))
109 Иначе
111   Вызывает ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &ctx, 0, "execute(blk=never,rel=fork)"))
115 Вызывает ctx.scheduler_.post_immediate_completion(p.p, is_same<Relationship, execution::relationship_t::continuation_t>::value)
117 Записывает в p.v значение p.p = 0
```

<a id="sym-2078097"></a>

## asio::basic_system_executor::context

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 123 · function

```
system_context & asio::basic_system_executor::context() const
```

Границы Ctags · строки 123–126

```
125 Возвращает detail::global<system_context>()
```

<a id="sym-2078098"></a>

## asio::basic_system_executor::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 130 · function

```
void asio::basic_system_executor::dispatch(Function && f,const OtherAllocator &) const
```

AST · строки 130–134

```
133 Вызывает decay_t<Function>(static_cast<Function&&>(f))()
```

<a id="sym-2078099"></a>

## asio::basic_system_executor::post

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 138 · function

```
void asio::basic_system_executor::post(Function && f,const OtherAllocator & a) const
```

AST · строки 138–153

```
141 Объявляет — system_context& ctx = detail::global<system_context>();
144 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator> op;
145 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
146 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
148 Вызывает ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &this->context(), 0, "post"))
151 Вызывает ctx.scheduler_.post_immediate_completion(p.p, false)
152 Записывает в p.v значение p.p = 0
```

<a id="sym-2078100"></a>

## asio::basic_system_executor::defer

Source/ThirdParty/asio/1.30.2/asio/impl/system_executor.hpp, строка 157 · function

```
void asio::basic_system_executor::defer(Function && f,const OtherAllocator & a) const
```

AST · строки 157–172

```
160 Объявляет — system_context& ctx = detail::global<system_context>();
163 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator> op;
164 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
165 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
167 Вызывает ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &this->context(), 0, "defer"))
170 Вызывает ctx.scheduler_.post_immediate_completion(p.p, true)
171 Записывает в p.v значение p.p = 0
```

<a id="sym-2078101"></a>

## asio::thread_pool::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 30 · function

```
thread_pool::executor_type asio::thread_pool::get_executor()
```

Возвращает результат executor_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает executor_type(*this)
```

<a id="sym-2078102"></a>

## asio::thread_pool::executor

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 36 · function

```
thread_pool::executor_type asio::thread_pool::executor()
```

Возвращает результат executor_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает executor_type(*this)
```

<a id="sym-2078103"></a>

## asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 43 · function

```
thread_pool::basic_executor_type<Allocator,Bits> & asio::thread_pool::basic_executor_type::operator =(const basic_executor_type & other)
```

Границы Ctags · строки 43–61

```
46 Если (this != &other)
48   Объявляет — thread_pool* old_thread_pool = pool_;
49   Записывает в pool_ значение other.pool_
50   Записывает в allocator_ значение other.allocator_
51   Записывает в bits_ значение other.bits_
52   Если (Bits & outstanding_work_tracked)
54     Если (pool_)
55       Вызывает pool_->scheduler_.work_started()
56     Если (old_thread_pool)
57       Вызывает old_thread_pool->scheduler_.work_finished()
60 Возвращает *this
```

<a id="sym-2078104"></a>

## asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 65 · function

```
thread_pool::basic_executor_type<Allocator,Bits> & asio::thread_pool::basic_executor_type::operator =(basic_executor_type && other)
```

Границы Ctags · строки 65–82

```
68 Если (this != &other)
70   Объявляет — thread_pool* old_thread_pool = pool_;
71   Записывает в pool_ значение other.pool_
72   Записывает в allocator_ значение std::move(other.allocator_)
73   Записывает в bits_ значение other.bits_
74   Если (Bits & outstanding_work_tracked)
76     Записывает в other.pool_ значение 0
77     Если (old_thread_pool)
78       Вызывает old_thread_pool->scheduler_.work_finished()
81 Возвращает *this
```

<a id="sym-2078105"></a>

## asio::thread_pool::basic_executor_type::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 86 · function

```
bool asio::thread_pool::basic_executor_type::running_in_this_thread() const
```

Возвращает результат pool_->scheduler_.can_dispatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает pool_->scheduler_.can_dispatch()
```

<a id="sym-2078106"></a>

## asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 94 · function

```
void asio::thread_pool::basic_executor_type::do_execute(Function && f,false_type) const
```

Границы Ctags с фрагментами · строки 94–142

```
96 Операция — typedef decay_t<Function> function_type;
100 Если ((bits_ & blocking_never) == 0 && pool_->scheduler_.can_dispatch())
103   Объявляет — function_type tmp(static_cast<Function&&>(f));
105   Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
106     Защищённый блок — try
108       Операция — #endif // !defined(ASIO_NO_EXCEPTIONS)
109       Объявляет — detail::fenced_block b(detail::fenced_block::full);
110       Вызывает static_cast<function_type&&>(tmp)()
111       Завершает вызов без значения
112       Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
114       Обработчик исключения — catch (...)
116         Вызывает pool_->scheduler_.capture_current_exception()
117         Завершает вызов без значения
123 Операция — typedef detail::executor_op<function_type, Allocator> op;
124 Объявляет — typename op::ptr p = { detail::addressof(allocator_), op::ptr::allocate(allocator_), 0 };
126 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), allocator_)
128 Если ((bits_ & relationship_continuation) != 0)
130   Вызывает ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "execute(blk=never,rel=cont)"))
133 Иначе
135   Вызывает ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "execute(blk=never,rel=fork)"))
139 Вызывает pool_->scheduler_.post_immediate_completion(p.p, (bits_ & relationship_continuation) != 0)
141 Записывает в p.v значение p.p = 0
```

<a id="sym-2078107"></a>

## asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 147 · function

```
void asio::thread_pool::basic_executor_type::do_execute(Function && f,true_type) const
```

Границы Ctags с фрагментами · строки 147–180

```
150 Объявляет — detail::non_const_lvalue<Function> f2(f);
153 Если (pool_->scheduler_.can_dispatch())
155   Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
156     Защищённый блок — try
158       Операция — #endif // !defined(ASIO_NO_EXCEPTIONS)
159       Объявляет — detail::fenced_block b(detail::fenced_block::full);
160       Вызывает static_cast<decay_t<Function>&&>(f2.value)()
161       Завершает вызов без значения
162       Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
164       Обработчик исключения — catch (...)
166         Вызывает std::terminate()
172 Операция — typedef decay_t<Function> function_type;
173 Объявляет — detail::blocking_executor_op<function_type> op(f2.value);
175 Вызывает ASIO_HANDLER_CREATION((*pool_, op, "thread_pool", pool_, 0, "execute(blk=always)"))
178 Вызывает pool_->scheduler_.post_immediate_completion(&op, false)
179 Вызывает op.wait()
```

<a id="sym-2078108"></a>

## asio::thread_pool::basic_executor_type::context

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 185 · function

```
thread_pool & asio::thread_pool::basic_executor_type::context() const
```

AST · строки 185–188

```
187 Возвращает *pool_
```

<a id="sym-2078109"></a>

## asio::thread_pool::basic_executor_type::on_work_started

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 192 · function

```
void asio::thread_pool::basic_executor_type::on_work_started() const
```

Передаёт управление pool_->scheduler_.work_started без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 192–195

```
194 Вызывает pool_->scheduler_.work_started()
```

<a id="sym-2078110"></a>

## asio::thread_pool::basic_executor_type::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 199 · function

```
void asio::thread_pool::basic_executor_type::on_work_finished() const
```

Передаёт управление pool_->scheduler_.work_finished без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 199–202

```
201 Вызывает pool_->scheduler_.work_finished()
```

<a id="sym-2078111"></a>

## asio::thread_pool::basic_executor_type::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 206 · function

```
void asio::thread_pool::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 206–232

```
209 Операция — typedef decay_t<Function> function_type;
212 Если (pool_->scheduler_.can_dispatch())
215   Объявляет — function_type tmp(static_cast<Function&&>(f));
217   Объявляет — detail::fenced_block b(detail::fenced_block::full);
218   Вызывает static_cast<function_type&&>(tmp)()
219   Завершает вызов без значения
223 Операция — typedef detail::executor_op<function_type, OtherAllocator> op;
224 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
225 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
227 Вызывает ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "dispatch"))
230 Вызывает pool_->scheduler_.post_immediate_completion(p.p, false)
231 Записывает в p.v значение p.p = 0
```

<a id="sym-2078112"></a>

## asio::thread_pool::basic_executor_type::post

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 236 · function

```
void asio::thread_pool::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 236–251

```
239 Операция — typedef decay_t<Function> function_type;
242 Операция — typedef detail::executor_op<function_type, OtherAllocator> op;
243 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
244 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
246 Вызывает ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "post"))
249 Вызывает pool_->scheduler_.post_immediate_completion(p.p, false)
250 Записывает в p.v значение p.p = 0
```

<a id="sym-2078113"></a>

## asio::thread_pool::basic_executor_type::defer

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.hpp, строка 255 · function

```
void asio::thread_pool::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 255–270

```
258 Операция — typedef decay_t<Function> function_type;
261 Операция — typedef detail::executor_op<function_type, OtherAllocator> op;
262 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
263 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
265 Вызывает ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "defer"))
268 Вызывает pool_->scheduler_.post_immediate_completion(p.p, true)
269 Записывает в p.v значение p.p = 0
```

<a id="sym-2078114"></a>

## asio::thread_pool::thread_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 31 · function

```
void asio::thread_pool::thread_function::operator ()()
```

AST с фрагментами · строки 31–46

```
33 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
34   Защищённый блок — try
36     Операция — #endif// !defined(ASIO_NO_EXCEPTIONS)
37     Объявляет — asio::error_code ec;
38     Вызывает scheduler_->run(ec)
39     Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
41     Обработчик исключения — catch (...)
43       Вызывает std::terminate()
```

<a id="sym-2078115"></a>

## asio::detail::default_thread_pool_size

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 52 · function

```
long asio::detail::default_thread_pool_size()
```

AST · строки 52–57

```
54 Объявляет — std::size_t num_threads = thread::hardware_concurrency() * 2;
55 Записывает в num_threads значение num_threads == 0 ? 2 : num_threads
56 Возвращает static_cast<long>(num_threads)
```

<a id="sym-2078116"></a>

## asio::thread_pool::thread_pool

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 61 · function

```
asio::thread_pool::thread_pool()
```

AST · строки 61–69

```
62 Инициализирует — : scheduler_(add_scheduler(new detail::scheduler(*this, 0, false))), num_threads_(detail::default_thread_pool_size())
65 Вызывает scheduler_.work_started()
67 Объявляет — thread_function f = { &scheduler_ };
68 Вызывает threads_.create_threads(f, static_cast<std::size_t>(num_threads_))
```

<a id="sym-2078117"></a>

## asio::detail::clamp_thread_pool_size

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 74 · function

```
long asio::detail::clamp_thread_pool_size(std::size_t n)
```

AST · строки 74–82

```
76 Если (n > 0x7FFFFFFF)
78   Объявляет — std::out_of_range ex("thread pool size");
79   Вызывает asio::detail::throw_exception(ex)
81 Возвращает static_cast<long>(n & 0x7FFFFFFF)
```

<a id="sym-2078118"></a>

## asio::thread_pool::thread_pool

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 86 · function

```
asio::thread_pool::thread_pool(std::size_t num_threads)
```

AST · строки 86–95

```
87 Инициализирует — : scheduler_(add_scheduler(new detail::scheduler( *this, num_threads == 1 ? 1 : 0, false))), num_threads_(detail::clamp_thread_pool_size(num_threads))
91 Вызывает scheduler_.work_started()
93 Объявляет — thread_function f = { &scheduler_ };
94 Вызывает threads_.create_threads(f, static_cast<std::size_t>(num_threads_))
```

<a id="sym-2078119"></a>

## asio::thread_pool::~thread_pool

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 97 · function

```
asio::thread_pool::~thread_pool()
```

AST · строки 97–102

```
99 Вызывает stop()
100 Вызывает join()
101 Вызывает shutdown()
```

<a id="sym-2078120"></a>

## asio::thread_pool::stop

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 104 · function

```
void asio::thread_pool::stop()
```

Передаёт управление scheduler_.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает scheduler_.stop()
```

<a id="sym-2078121"></a>

## asio::thread_pool::attach

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 109 · function

```
void asio::thread_pool::attach()
```

AST · строки 109–114

```
111 Операция — ++num_threads_
112 Объявляет — thread_function f = { &scheduler_ };
113 Вызывает f()
```

<a id="sym-2078122"></a>

## asio::thread_pool::join

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 116 · function

```
void asio::thread_pool::join()
```

AST · строки 116–123

```
118 Если (num_threads_)
119   Вызывает scheduler_.work_finished()
121 Если (!threads_.empty())
122   Вызывает threads_.join()
```

<a id="sym-2078123"></a>

## asio::thread_pool::add_scheduler

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 125 · function

```
detail::scheduler & asio::thread_pool::add_scheduler(detail::scheduler * s)
```

Границы Ctags · строки 125–130

```
127 Объявляет — detail::scoped_ptr<detail::scheduler> scoped_impl(s);
128 Вызывает asio::add_service<detail::scheduler>(*this, scoped_impl.get())
129 Возвращает *scoped_impl.release()
```

<a id="sym-2078124"></a>

## asio::thread_pool::wait

Source/ThirdParty/asio/1.30.2/asio/impl/thread_pool.ipp, строка 132 · function

```
void asio::thread_pool::wait()
```

AST · строки 132–136

```
134 Вызывает scheduler_.work_finished()
135 Вызывает threads_.join()
```

<a id="sym-2078125"></a>

## asio::detail::awaitable_handler_base::awaitable_handler_base

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 36 · function

```
asio::detail::awaitable_handler_base::awaitable_handler_base(awaitable<awaitable_thread_entry_point,Executor> a,const Executor & ex,cancellation_slot pcs,cancellation_state cs)
```

AST · строки 36–40

```
38 Инициализирует — : awaitable_thread<Executor>(std::move(a), ex, pcs, cs)
39 Пустое тело функции.
```

<a id="sym-2078126"></a>

## asio::detail::awaitable_handler_base::awaitable_handler_base

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 43 · function

```
asio::detail::awaitable_handler_base::awaitable_handler_base(awaitable_thread<Executor> * h)
```

AST · строки 43–46

```
44 Инициализирует — : awaitable_thread<Executor>(std::move(*h))
45 Пустое тело функции.
```

<a id="sym-2078127"></a>

## asio::detail::awaitable_handler_base::frame

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 49 · function

```
awaitable_frame<T,Executor> * asio::detail::awaitable_handler_base::frame()
```

AST · строки 49–53

```
51 Возвращает static_cast<awaitable_frame<T, Executor>*>( this->entry_point()->top_of_stack_)
```

<a id="sym-2078128"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 66 · function

```
void asio::detail::awaitable_handler::operator ()()
```

AST · строки 66–73

```
68 Вызывает this->frame()->attach_thread(this)
69 Вызывает this->frame()->return_void()
70 Вызывает this->frame()->clear_cancellation_slot()
71 Вызывает this->frame()->pop_frame()
72 Вызывает this->pump()
```

<a id="sym-2078129"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 83 · function

```
void asio::detail::awaitable_handler::operator ()(const asio::error_code & ec)
```

AST · строки 83–93

```
85 Вызывает this->frame()->attach_thread(this)
86 Если (ec)
87   Вызывает this->frame()->set_error(ec)
88 Иначе
89   Вызывает this->frame()->return_void()
90 Вызывает this->frame()->clear_cancellation_slot()
91 Вызывает this->frame()->pop_frame()
92 Вызывает this->pump()
```

<a id="sym-2078130"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 103 · function

```
void asio::detail::awaitable_handler::operator ()(std::exception_ptr ex)
```

AST · строки 103–113

```
105 Вызывает this->frame()->attach_thread(this)
106 Если (ex)
107   Вызывает this->frame()->set_except(ex)
108 Иначе
109   Вызывает this->frame()->return_void()
110 Вызывает this->frame()->clear_cancellation_slot()
111 Вызывает this->frame()->pop_frame()
112 Вызывает this->pump()
```

<a id="sym-2078131"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 124 · function

```
void asio::detail::awaitable_handler::operator ()(Arg && arg)
```

AST · строки 124–131

```
126 Вызывает this->frame()->attach_thread(this)
127 Вызывает this->frame()->return_value(std::forward<Arg>(arg))
128 Вызывает this->frame()->clear_cancellation_slot()
129 Вызывает this->frame()->pop_frame()
130 Вызывает this->pump()
```

<a id="sym-2078132"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 142 · function

```
void asio::detail::awaitable_handler::operator ()(const asio::error_code & ec,Arg && arg)
```

AST · строки 142–152

```
144 Вызывает this->frame()->attach_thread(this)
145 Если (ec)
146   Вызывает this->frame()->set_error(ec)
147 Иначе
148   Вызывает this->frame()->return_value(std::forward<Arg>(arg))
149 Вызывает this->frame()->clear_cancellation_slot()
150 Вызывает this->frame()->pop_frame()
151 Вызывает this->pump()
```

<a id="sym-2078133"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 163 · function

```
void asio::detail::awaitable_handler::operator ()(std::exception_ptr ex,Arg && arg)
```

AST · строки 163–173

```
165 Вызывает this->frame()->attach_thread(this)
166 Если (ex)
167   Вызывает this->frame()->set_except(ex)
168 Иначе
169   Вызывает this->frame()->return_value(std::forward<Arg>(arg))
170 Вызывает this->frame()->clear_cancellation_slot()
171 Вызывает this->frame()->pop_frame()
172 Вызывает this->pump()
```

<a id="sym-2078134"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 185 · function

```
void asio::detail::awaitable_handler::operator ()(Args &&...args)
```

AST · строки 185–192

```
187 Вызывает this->frame()->attach_thread(this)
188 Вызывает this->frame()->return_values(std::forward<Args>(args)...)
189 Вызывает this->frame()->clear_cancellation_slot()
190 Вызывает this->frame()->pop_frame()
191 Вызывает this->pump()
```

<a id="sym-2078135"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 204 · function

```
void asio::detail::awaitable_handler::operator ()(const asio::error_code & ec,Args &&...args)
```

AST · строки 204–214

```
206 Вызывает this->frame()->attach_thread(this)
207 Если (ec)
208   Вызывает this->frame()->set_error(ec)
209 Иначе
210   Вызывает this->frame()->return_values(std::forward<Args>(args)...)
211 Вызывает this->frame()->clear_cancellation_slot()
212 Вызывает this->frame()->pop_frame()
213 Вызывает this->pump()
```

<a id="sym-2078136"></a>

## asio::detail::awaitable_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 226 · function

```
void asio::detail::awaitable_handler::operator ()(std::exception_ptr ex,Args &&...args)
```

AST · строки 226–236

```
228 Вызывает this->frame()->attach_thread(this)
229 Если (ex)
230   Вызывает this->frame()->set_except(ex)
231 Иначе
232   Вызывает this->frame()->return_values(std::forward<Args>(args)...)
233 Вызывает this->frame()->clear_cancellation_slot()
234 Вызывает this->frame()->pop_frame()
235 Вызывает this->pump()
```

<a id="sym-2078137"></a>

## asio::dummy_return

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 245 · function

```
T asio::dummy_return()
```

AST · строки 245–248

```
247 Возвращает std::move(*static_cast<T*>(nullptr))
```

<a id="sym-2078138"></a>

## asio::dummy_return

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 251 · function

```
void asio::dummy_return()
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-2078139"></a>

## asio::async_result::do_init

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 268 · function

```
handler_type * asio::async_result::do_init(detail::awaitable_frame_base<Executor> * frame,Initiation & initiation,use_awaitable_t<Executor> u,InitArgs &...args)
```

AST · строки 268–277

```
272 Операция — (void)u
273 Вызывает ASIO_HANDLER_LOCATION((u.file_name_, u.line_, u.function_name_))
274 Объявляет — handler_type handler(frame->detach_thread());
275 Вызывает std::move(initiation)(std::move(handler), std::move(args)...)
276 Возвращает nullptr
```

<a id="sym-2078140"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 280 · function

```
return_type asio::async_result::initiate(Initiation initiation,use_awaitable_t<Executor> u,InitArgs...args)
```

AST · строки 280–292

```
283 Операция — co_await [&] (auto* frame) { return do_init(frame, initiation, u, args...); }
288 Цикл — for (;;)
289 Ветка препроцессора — #if defined(_MSC_VER)
290   Завершает корутину — co_return dummy_return<typename return_type::value_type>();
```

<a id="sym-2078141"></a>

## asio::async_result::initiate::__anon02b089d30102

Source/ThirdParty/asio/1.30.2/asio/impl/use_awaitable.hpp, строка 284 · function

```
asio::async_result::initiate::__anon02b089d30102(auto* frame)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&]
285 Возвращает do_init(frame, initiation, u, args...)
```

<a id="sym-2078142"></a>

## asio::detail::promise_invoke_and_set

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 35 · function

```
void asio::detail::promise_invoke_and_set(std::promise<T> & p,F & f,Args &&...args)
```

AST с фрагментами · строки 35–50

```
38 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
39   Фрагмент с неоднозначным синтаксисом — try
42 Вызывает p.set_value(f(static_cast<Args&&>(args)...))
44 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
45   Вложенное определение — catch (...)
```

<a id="sym-2078143"></a>

## asio::detail::promise_invoke_and_set

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 53 · function

```
void asio::detail::promise_invoke_and_set(std::promise<void> & p,F & f,Args &&...args)
```

AST с фрагментами · строки 53–69

```
56 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
57   Фрагмент с неоднозначным синтаксисом — try
60 Вызывает f(static_cast<Args&&>(args)...)
61 Вызывает p.set_value()
63 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
64   Вложенное определение — catch (...)
```

<a id="sym-2078144"></a>

## asio::detail::promise_invoker::promise_invoker

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 77 · function

```
asio::detail::promise_invoker::promise_invoker(const shared_ptr<std::promise<T>> & p,F && f)
```

AST · строки 77–81

```
79 Инициализирует — : p_(p), f_(static_cast<F&&>(f))
80 Пустое тело функции.
```

<a id="sym-2078145"></a>

## asio::detail::promise_invoker::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 83 · function

```
void asio::detail::promise_invoker::operator ()()
```

AST с фрагментами · строки 83–97

```
85 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
86   Фрагмент с неоднозначным синтаксисом — try
89 Вызывает f_()
91 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
92   Вложенное определение — catch (...)
```

<a id="sym-2078146"></a>

## asio::detail::promise_executor::promise_executor

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 110 · function

```
asio::detail::promise_executor::promise_executor(const shared_ptr<std::promise<T>> & p)
```

AST · строки 110–113

```
111 Инициализирует — : p_(p)
112 Пустое тело функции.
```

<a id="sym-2078147"></a>

## asio::detail::promise_executor::query

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 115 · function

```
execution_context & asio::detail::promise_executor::query(execution::context_t) const
```

Границы Ctags · строки 115–118

```
117 Возвращает asio::query(system_executor(), execution::context)
```

<a id="sym-2078148"></a>

## asio::detail::promise_executor::query

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 120 · function

```
Blocking asio::detail::promise_executor::query(execution::blocking_t)
```

Возвращает результат Blocking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Blocking()
```

<a id="sym-2078149"></a>

## asio::detail::promise_executor::require

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 126 · function

```
promise_executor<T,execution::blocking_t::possibly_t> asio::detail::promise_executor::require(execution::blocking_t::possibly_t) const
```

AST · строки 126–129

```
128 Возвращает promise_executor<T, execution::blocking_t::possibly_t>(p_)
```

<a id="sym-2078150"></a>

## asio::detail::promise_executor::require

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 132 · function

```
promise_executor<T,execution::blocking_t::never_t> asio::detail::promise_executor::require(execution::blocking_t::never_t) const
```

AST · строки 132–135

```
134 Возвращает promise_executor<T, execution::blocking_t::never_t>(p_)
```

<a id="sym-2078151"></a>

## asio::detail::promise_executor::execute

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 138 · function

```
void asio::detail::promise_executor::execute(F && f) const
```

AST · строки 138–142

```
140 Вызывает asio::require(system_executor(), Blocking()).execute( promise_invoker<T, F>(p_, static_cast<F&&>(f)))
```

<a id="sym-2078152"></a>

## asio::detail::promise_executor::context

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 145 · function

```
execution_context & asio::detail::promise_executor::context() const
```

Границы Ctags · строки 145–148

```
147 Возвращает system_executor().context()
```

<a id="sym-2078153"></a>

## asio::detail::promise_executor::on_work_started

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 150 · function

```
void asio::detail::promise_executor::on_work_started() const
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-2078154"></a>

## asio::detail::promise_executor::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 151 · function

```
void asio::detail::promise_executor::on_work_finished() const
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-2078155"></a>

## asio::detail::promise_executor::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 154 · function

```
void asio::detail::promise_executor::dispatch(F && f,const A &) const
```

AST · строки 154–157

```
156 Вызывает promise_invoker<T, F>(p_, static_cast<F&&>(f))()
```

<a id="sym-2078156"></a>

## asio::detail::promise_executor::post

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 160 · function

```
void asio::detail::promise_executor::post(F && f,const A & a) const
```

AST · строки 160–164

```
162 Вызывает system_executor().post( promise_invoker<T, F>(p_, static_cast<F&&>(f)), a)
```

<a id="sym-2078157"></a>

## asio::detail::promise_executor::defer

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 167 · function

```
void asio::detail::promise_executor::defer(F && f,const A & a) const
```

AST · строки 167–171

```
169 Вызывает system_executor().defer( promise_invoker<T, F>(p_, static_cast<F&&>(f)), a)
```

<a id="sym-2078158"></a>

## asio::detail::operator ==

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 174 · function

```
bool asio::detail::operator ==(const promise_executor & a,const promise_executor & b)
```

Результат определяет оператор == для левого операнда a.p_ и правого операнда b.p_.

AST · строки 174–178

```
177 Возвращает a.p_ == b.p_
```

<a id="sym-2078159"></a>

## asio::detail::operator !=

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 180 · function

```
bool asio::detail::operator !=(const promise_executor & a,const promise_executor & b)
```

Результат определяет оператор != для левого операнда a.p_ и правого операнда b.p_.

AST · строки 180–184

```
183 Возвращает a.p_ != b.p_
```

<a id="sym-2078160"></a>

## asio::detail::promise_creator::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 197 · function

```
executor_type asio::detail::promise_creator::get_executor() const
```

Возвращает результат executor_type с аргументами p_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает executor_type(p_)
```

<a id="sym-2078161"></a>

## asio::detail::promise_creator::get_future

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 204 · function

```
future_type asio::detail::promise_creator::get_future()
```

Возвращает результат p_->get_future без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает p_->get_future()
```

<a id="sym-2078162"></a>

## asio::detail::promise_creator::create_promise

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 211 · function

```
void asio::detail::promise_creator::create_promise(const Allocator & a)
```

AST с фрагментами · строки 211–215

```
213 Фрагмент с неоднозначным синтаксисом — ASIO_REBIND_ALLOC(Allocator, char)
213 Вызывает b(a)
214 Записывает в p_ значение std::allocate_shared<std::promise<T>>(b, std::allocator_arg, b)
```

<a id="sym-2078163"></a>

## asio::detail::promise_handler_0::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 225 · function

```
void asio::detail::promise_handler_0::operator ()()
```

Передаёт управление this->p_->set_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает this->p_->set_value()
```

<a id="sym-2078164"></a>

## asio::detail::promise_handler_ec_0::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 236 · function

```
void asio::detail::promise_handler_ec_0::operator ()(const asio::error_code & ec)
```

AST · строки 236–248

```
238 Если (ec)
240   Вызывает this->p_->set_exception( std::make_exception_ptr( asio::system_error(ec)))
244 Иначе
246   Вызывает this->p_->set_value()
```

<a id="sym-2078165"></a>

## asio::detail::promise_handler_ex_0::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 256 · function

```
void asio::detail::promise_handler_ex_0::operator ()(const std::exception_ptr & ex)
```

AST · строки 256–266

```
258 Если (ex)
260   Вызывает this->p_->set_exception(ex)
262 Иначе
264   Вызывает this->p_->set_value()
```

<a id="sym-2078166"></a>

## asio::detail::promise_handler_1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 276 · function

```
void asio::detail::promise_handler_1::operator ()(Arg && arg)
```

AST · строки 276–279

```
278 Вызывает this->p_->set_value(static_cast<Arg&&>(arg))
```

<a id="sym-2078167"></a>

## asio::detail::promise_handler_ec_1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 289 · function

```
void asio::detail::promise_handler_ec_1::operator ()(const asio::error_code & ec,Arg && arg)
```

AST · строки 289–300

```
292 Если (ec)
294   Вызывает this->p_->set_exception( std::make_exception_ptr( asio::system_error(ec)))
298 Иначе
299   Вызывает this->p_->set_value(static_cast<Arg&&>(arg))
```

<a id="sym-2078168"></a>

## asio::detail::promise_handler_ex_1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 310 · function

```
void asio::detail::promise_handler_ex_1::operator ()(const std::exception_ptr & ex,Arg && arg)
```

AST · строки 310–317

```
313 Если (ex)
314   Вызывает this->p_->set_exception(ex)
315 Иначе
316   Вызывает this->p_->set_value(static_cast<Arg&&>(arg))
```

<a id="sym-2078169"></a>

## asio::detail::promise_handler_n::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 327 · function

```
void asio::detail::promise_handler_n::operator ()(Args &&...args)
```

AST · строки 327–332

```
329 Вызывает this->p_->set_value( std::forward_as_tuple( static_cast<Args&&>(args)...))
```

<a id="sym-2078170"></a>

## asio::detail::promise_handler_ec_n::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 342 · function

```
void asio::detail::promise_handler_ec_n::operator ()(const asio::error_code & ec,Args &&...args)
```

AST · строки 342–356

```
344 Если (ec)
346   Вызывает this->p_->set_exception( std::make_exception_ptr( asio::system_error(ec)))
350 Иначе
352   Вызывает this->p_->set_value( std::forward_as_tuple( static_cast<Args&&>(args)...))
```

<a id="sym-2078171"></a>

## asio::detail::promise_handler_ex_n::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 366 · function

```
void asio::detail::promise_handler_ex_n::operator ()(const std::exception_ptr & ex,Args &&...args)
```

AST · строки 366–377

```
369 Если (ex)
370   Вызывает this->p_->set_exception(ex)
371 Иначе
373   Вызывает this->p_->set_value( std::forward_as_tuple( static_cast<Args&&>(args)...))
```

<a id="sym-2078172"></a>

## asio::detail::promise_handler::promise_handler

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 430 · function

```
asio::detail::promise_handler::promise_handler(use_future_t<Allocator> u)
```

AST · строки 430–434

```
431 Инициализирует — : allocator_(u.get_allocator())
433 Вызывает this->create_promise(allocator_)
```

<a id="sym-2078173"></a>

## asio::detail::promise_handler::get_allocator

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 436 · function

```
allocator_type asio::detail::promise_handler::get_allocator() const
```

AST · строки 436–439

```
438 Возвращает allocator_
```

<a id="sym-2078174"></a>

## asio::detail::promise_function_wrapper::promise_function_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 448 · function

```
asio::detail::promise_function_wrapper::promise_function_wrapper(Function & f)
```

AST · строки 448–451

```
449 Инициализирует — : function_(static_cast<Function&&>(f))
450 Пустое тело функции.
```

<a id="sym-2078175"></a>

## asio::detail::promise_function_wrapper::promise_function_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 453 · function

```
asio::detail::promise_function_wrapper::promise_function_wrapper(const Function & f)
```

AST · строки 453–456

```
454 Инициализирует — : function_(f)
455 Пустое тело функции.
```

<a id="sym-2078176"></a>

## asio::detail::promise_function_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 458 · function

```
void asio::detail::promise_function_wrapper::operator ()()
```

Передаёт управление function_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает function_()
```

<a id="sym-2078177"></a>

## asio::detail::promise_async_result::promise_async_result

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 474 · function

```
asio::detail::promise_async_result::promise_async_result(completion_handler_type & h)
```

AST · строки 474–477

```
475 Инициализирует — : future_(h.get_future())
476 Пустое тело функции.
```

<a id="sym-2078178"></a>

## asio::detail::promise_async_result::get

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 479 · function

```
return_type asio::detail::promise_async_result::get()
```

AST · строки 479–482

```
481 Возвращает static_cast<return_type&&>(future_)
```

<a id="sym-2078179"></a>

## asio::detail::packaged_token::packaged_token

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 493 · function

```
asio::detail::packaged_token::packaged_token(Function f,const Allocator & a)
```

AST · строки 493–497

```
494 Инициализирует — : function_(static_cast<Function&&>(f)), allocator_(a)
496 Пустое тело функции.
```

<a id="sym-2078180"></a>

## asio::detail::packaged_handler::packaged_handler

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 514 · function

```
asio::detail::packaged_handler::packaged_handler(packaged_token<Function,Allocator> t)
```

AST · строки 514–519

```
515 Инициализирует — : function_(static_cast<Function&&>(t.function_)), allocator_(t.allocator_)
518 Вызывает this->create_promise(allocator_)
```

<a id="sym-2078181"></a>

## asio::detail::packaged_handler::get_allocator

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 521 · function

```
allocator_type asio::detail::packaged_handler::get_allocator() const
```

AST · строки 521–524

```
523 Возвращает allocator_
```

<a id="sym-2078182"></a>

## asio::detail::packaged_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 527 · function

```
void asio::detail::packaged_handler::operator ()(Args &&...args)
```

AST · строки 527–531

```
529 Вызывает (promise_invoke_and_set)(*this->p_, function_, static_cast<Args&&>(args)...)
```

<a id="sym-2078183"></a>

## asio::detail::packaged_async_result::packaged_async_result

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 546 · function

```
asio::detail::packaged_async_result::packaged_async_result(completion_handler_type & h)
```

AST · строки 546–549

```
547 Инициализирует — : future_(h.get_future())
548 Пустое тело функции.
```

<a id="sym-2078184"></a>

## asio::detail::packaged_async_result::get

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 551 · function

```
return_type asio::detail::packaged_async_result::get()
```

AST · строки 551–554

```
553 Возвращает static_cast<return_type&&>(future_)
```

<a id="sym-2078185"></a>

## asio::use_future_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 564 · function

```
detail::packaged_token<decay_t<Function>,Allocator> asio::use_future_t::operator ()(Function && f) const
```

AST · строки 564–568

```
566 Возвращает detail::packaged_token<decay_t<Function>, Allocator>( static_cast<Function&&>(f), allocator_)
```

<a id="sym-2078186"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 578 · function

```
asio::async_result::async_result(typename detail::promise_async_result<void (decay_t<Args>...),Allocator>::completion_handler_type & h)
```

AST · строки 578–584

```
581 Инициализирует — : detail::promise_async_result< void(decay_t<Args>...), Allocator>(h)
583 Пустое тело функции.
```

<a id="sym-2078187"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 594 · function

```
asio::async_result::async_result(typename detail::packaged_async_result<Function,Allocator,result_of_t<Function (Args...)>>::completion_handler_type & h)
```

AST · строки 594–600

```
597 Инициализирует — : detail::packaged_async_result<Function, Allocator, result_of_t<Function(Args...)>>(h)
599 Пустое тело функции.
```

<a id="sym-2078188"></a>

## asio::traits::query_static_constexpr_member::value

Source/ThirdParty/asio/1.30.2/asio/impl/use_future.hpp, строка 648 · function

```
result_type asio::traits::query_static_constexpr_member::value()
```

Возвращает результат Blocking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает Blocking()
```

<a id="sym-2078189"></a>

## asio::detail::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 40 · function

```
std::size_t asio::detail::write(SyncWriteStream & s,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 40–56

```
44 Записывает в ec значение asio::error_code()
45 Объявляет — asio::detail::consuming_buffers<const_buffer, ConstBufferSequence, ConstBufferIterator> tmp(buffers);
47 Цикл с условием — while (!tmp.empty())
49   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
51     Вызывает tmp.consume(s.write_some(tmp.prepare(max_size), ec))
52   Иначе
53     Выходит из ближайшего цикла или switch — break;
55 Возвращает tmp.total_consumed()
```

<a id="sym-2078190"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 61 · function

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 61–70

```
67 Возвращает detail::write(s, buffers, asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-2078191"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 73 · function

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 73–82

```
78 Объявляет — asio::error_code ec;
79 Объявляет — std::size_t bytes_transferred = write(s, buffers, transfer_all(), ec);
80 Вызывает asio::detail::throw_error(ec, "write")
81 Возвращает bytes_transferred
```

<a id="sym-2078192"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 85 · function

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,asio::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 85–92

```
91 Возвращает write(s, buffers, transfer_all(), ec)
```

<a id="sym-2078193"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 96 · function

```
std::size_t asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 96–107

```
102 Объявляет — asio::error_code ec;
103 Объявляет — std::size_t bytes_transferred = write(s, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
105 Вызывает asio::detail::throw_error(ec, "write")
106 Возвращает bytes_transferred
```

<a id="sym-2078194"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 113 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 113–130

```
123 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
126 Объявляет — std::size_t bytes_transferred = write(s, b.data(), static_cast<CompletionCondition&&>(completion_condition), ec);
128 Вызывает b.consume(bytes_transferred)
129 Возвращает bytes_transferred
```

<a id="sym-2078195"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 133 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 133–148

```
142 Объявляет — asio::error_code ec;
143 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec);
146 Вызывает asio::detail::throw_error(ec, "write")
147 Возвращает bytes_transferred
```

<a id="sym-2078196"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 151 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 151–163

```
161 Возвращает write(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec)
```

<a id="sym-2078197"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 167 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 167–183

```
177 Объявляет — asio::error_code ec;
178 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
181 Вызывает asio::detail::throw_error(ec, "write")
182 Возвращает bytes_transferred
```

<a id="sym-2078198"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 190 · function

```
std::size_t asio::write(SyncWriteStream & s,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 190–196

```
194 Возвращает write(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-2078199"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 199 · function

```
std::size_t asio::write(SyncWriteStream & s,asio::basic_streambuf<Allocator> & b)
```

AST · строки 199–203

```
202 Возвращает write(s, basic_streambuf_ref<Allocator>(b))
```

<a id="sym-2078200"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 206 · function

```
std::size_t asio::write(SyncWriteStream & s,asio::basic_streambuf<Allocator> & b,asio::error_code & ec)
```

AST · строки 206–211

```
210 Возвращает write(s, basic_streambuf_ref<Allocator>(b), ec)
```

<a id="sym-2078201"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 215 · function

```
std::size_t asio::write(SyncWriteStream & s,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

AST · строки 215–221

```
219 Возвращает write(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078202"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 229 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 229–239

```
235 Объявляет — std::size_t bytes_transferred = write(s, buffers.data(0, buffers.size()), static_cast<CompletionCondition&&>(completion_condition), ec);
237 Вызывает buffers.consume(bytes_transferred)
238 Возвращает bytes_transferred
```

<a id="sym-2078203"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 242 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 242–253

```
247 Объявляет — asio::error_code ec;
248 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec);
251 Вызывает asio::detail::throw_error(ec, "write")
252 Возвращает bytes_transferred
```

<a id="sym-2078204"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 256 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 256–264

```
262 Возвращает write(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec)
```

<a id="sym-2078205"></a>

## asio::write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 268 · function

```
std::size_t asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 268–280

```
274 Объявляет — asio::error_code ec;
275 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
278 Вызывает asio::detail::throw_error(ec, "write")
279 Возвращает bytes_transferred
```

<a id="sym-2078206"></a>

## asio::detail::write_op::write_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 292 · function

```
asio::detail::write_op::write_op(AsyncWriteStream & stream,const ConstBufferSequence & buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 292–302

```
294 Инициализирует — : base_from_cancellation_state<WriteHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(buffers), start_(0), handler_(static_cast<WriteHandler&&>(handler))
301 Пустое тело функции.
```

<a id="sym-2078207"></a>

## asio::detail::write_op::write_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 304 · function

```
asio::detail::write_op::write_op(const write_op & other)
```

AST · строки 304–312

```
305 Инициализирует — : base_from_cancellation_state<WriteHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
311 Пустое тело функции.
```

<a id="sym-2078208"></a>

## asio::detail::write_op::write_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 314 · function

```
asio::detail::write_op::write_op(write_op && other)
```

AST · строки 314–324

```
315 Инициализирует — : base_from_cancellation_state<WriteHandler>( static_cast<base_from_cancellation_state<WriteHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<WriteHandler&&>(other.handler_))
323 Пустое тело функции.
```

<a id="sym-2078209"></a>

## asio::detail::write_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 326 · function

```
void asio::detail::write_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 326–359

```
329 Объявляет — std::size_t max_size;
330 Выбор ветви — switch (start_ = start)
332   Ветка 1
333     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
334     Цикл — for (;;)
337       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_write"))
338       Вызывает stream_.async_write_some(buffers_.prepare(max_size), static_cast<write_op&&>(*this))
341       Завершает вызов без значения
341       Ветка default
342         Вызывает buffers_.consume(bytes_transferred)
343         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
344           Выходит из ближайшего цикла или switch — break;
345         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
346         Если (max_size == 0)
347           Выходит из ближайшего цикла или switch — break;
348         Если (this->cancelled() != cancellation_type::none)
350           Записывает в ec значение error::operation_aborted
351           Выходит из ближайшего цикла или switch — break;
355     Вызывает static_cast<WriteHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-2078210"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 374 · function

```
bool asio::detail::asio_handler_is_continuation(write_op<AsyncWriteStream,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> * this_handler)
```

AST · строки 374–381

```
378 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2078211"></a>

## asio::detail::start_write_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 386 · function

```
void asio::detail::start_write_op(AsyncWriteStream & stream,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 386–394

```
390 Вызывает detail::write_op<AsyncWriteStream, ConstBufferSequence, ConstBufferIterator, CompletionCondition, WriteHandler>( stream, buffers, completion_condition, handler)( asio::error_code(), 0, 1)
```

<a id="sym-2078212"></a>

## asio::detail::initiate_async_write::initiate_async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 402 · function

```
asio::detail::initiate_async_write::initiate_async_write(AsyncWriteStream & stream)
```

AST · строки 402–405

```
403 Инициализирует — : stream_(stream)
404 Пустое тело функции.
```

<a id="sym-2078213"></a>

## asio::detail::initiate_async_write::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 407 · function

```
executor_type asio::detail::initiate_async_write::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает stream_.get_executor()
```

<a id="sym-2078214"></a>

## asio::detail::initiate_async_write::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 414 · function

```
void asio::detail::initiate_async_write::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 414–427

```
420 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
420 Операция — type_check
422 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
423 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
424 Вызывает start_write_op(stream_, buffers, asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-2078215"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 446 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::write_op<AsyncWriteStream,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h)
```

AST · строки 446–451

```
450 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2078216"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 453 · function

```
auto asio::associator::get(const detail::write_op<AsyncWriteStream,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 453–460

```
459 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2078217"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 469 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write<AsyncWriteStream>> (),token,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,WriteToken && token,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 469–486

```
481 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write<AsyncWriteStream>(s), token, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078218"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 491 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write<AsyncWriteStream>> (),token,buffers,transfer_all ())) asio::async_write(AsyncWriteStream & s,const ConstBufferSequence & buffers,WriteToken && token,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 491–506

```
502 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write<AsyncWriteStream>(s), token, buffers, transfer_all())
```

<a id="sym-2078219"></a>

## asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 518 · function

```
asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op(AsyncWriteStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 518–527

```
521 Инициализирует — : stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), completion_condition_( static_cast<CompletionCondition&&>(completion_condition)), handler_(static_cast<WriteHandler&&>(handler))
526 Пустое тело функции.
```

<a id="sym-2078220"></a>

## asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 529 · function

```
asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op(const write_dynbuf_v1_op & other)
```

AST · строки 529–535

```
530 Инициализирует — : stream_(other.stream_), buffers_(other.buffers_), completion_condition_(other.completion_condition_), handler_(other.handler_)
534 Пустое тело функции.
```

<a id="sym-2078221"></a>

## asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 537 · function

```
asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op(write_dynbuf_v1_op && other)
```

AST · строки 537–545

```
538 Инициализирует — : stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), completion_condition_( static_cast<CompletionCondition&&>( other.completion_condition_)), handler_(static_cast<WriteHandler&&>(other.handler_))
544 Пустое тело функции.
```

<a id="sym-2078222"></a>

## asio::detail::write_dynbuf_v1_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 547 · function

```
void asio::detail::write_dynbuf_v1_op::operator ()(const asio::error_code & ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 547–561

```
550 Выбор ветви — switch (start)
552   Ветка 1
553     Вызывает async_write(stream_, buffers_.data(), static_cast<CompletionCondition&&>(completion_condition_), static_cast<write_dynbuf_v1_op&&>(*this))
556     Завершает вызов без значения
556   Ветка default
557     Вызывает buffers_.consume(bytes_transferred)
558     Вызывает static_cast<WriteHandler&&>(handler_)(ec, static_cast<const std::size_t&>(bytes_transferred))
```

<a id="sym-2078223"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 572 · function

```
bool asio::detail::asio_handler_is_continuation(write_dynbuf_v1_op<AsyncWriteStream,DynamicBuffer_v1,CompletionCondition,WriteHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–578

```
576 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2078224"></a>

## asio::detail::initiate_async_write_dynbuf_v1::initiate_async_write_dynbuf_v1

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 586 · function

```
asio::detail::initiate_async_write_dynbuf_v1::initiate_async_write_dynbuf_v1(AsyncWriteStream & stream)
```

AST · строки 586–589

```
587 Инициализирует — : stream_(stream)
588 Пустое тело функции.
```

<a id="sym-2078225"></a>

## asio::detail::initiate_async_write_dynbuf_v1::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 591 · function

```
executor_type asio::detail::initiate_async_write_dynbuf_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает stream_.get_executor()
```

<a id="sym-2078226"></a>

## asio::detail::initiate_async_write_dynbuf_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 598 · function

```
void asio::detail::initiate_async_write_dynbuf_v1::operator ()(WriteHandler && handler,DynamicBuffer_v1 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 598–614

```
604 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
604 Операция — type_check
606 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
607 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
608 Вызывает write_dynbuf_v1_op<AsyncWriteStream, decay_t<DynamicBuffer_v1>, CompletionCondition, decay_t<WriteHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), completion_cond2.value, handler2.value)( asio::error_code(), 0, 1)
```

<a id="sym-2078227"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 633 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::write_dynbuf_v1_op<AsyncWriteStream,DynamicBuffer_v1,CompletionCondition,WriteHandler> & h)
```

AST · строки 633–638

```
637 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2078228"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 640 · function

```
auto asio::associator::get(const detail::write_dynbuf_v1_op<AsyncWriteStream,DynamicBuffer_v1,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 640–647

```
646 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2078229"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 655 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),transfer_all ())) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v1 && buffers,WriteToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 655–675

```
670 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all())
```

<a id="sym-2078230"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 681 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,WriteToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 681–701

```
696 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078231"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 709 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,basic_streambuf_ref<Allocator> (b),transfer_all ())) asio::async_write(AsyncWriteStream & s,asio::basic_streambuf<Allocator> & b,WriteToken && token)
```

AST · строки 709–722

```
718 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, basic_streambuf_ref<Allocator>(b), transfer_all())
```

<a id="sym-2078232"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 728 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,WriteToken && token)
```

AST · строки 728–743

```
738 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078233"></a>

## asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 757 · function

```
asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op(AsyncWriteStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 757–766

```
760 Инициализирует — : stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), completion_condition_( static_cast<CompletionCondition&&>(completion_condition)), handler_(static_cast<WriteHandler&&>(handler))
765 Пустое тело функции.
```

<a id="sym-2078234"></a>

## asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 768 · function

```
asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op(const write_dynbuf_v2_op & other)
```

AST · строки 768–774

```
769 Инициализирует — : stream_(other.stream_), buffers_(other.buffers_), completion_condition_(other.completion_condition_), handler_(other.handler_)
773 Пустое тело функции.
```

<a id="sym-2078235"></a>

## asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 776 · function

```
asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op(write_dynbuf_v2_op && other)
```

AST · строки 776–784

```
777 Инициализирует — : stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), completion_condition_( static_cast<CompletionCondition&&>( other.completion_condition_)), handler_(static_cast<WriteHandler&&>(other.handler_))
783 Пустое тело функции.
```

<a id="sym-2078236"></a>

## asio::detail::write_dynbuf_v2_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 786 · function

```
void asio::detail::write_dynbuf_v2_op::operator ()(const asio::error_code & ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 786–800

```
789 Выбор ветви — switch (start)
791   Ветка 1
792     Вызывает async_write(stream_, buffers_.data(0, buffers_.size()), static_cast<CompletionCondition&&>(completion_condition_), static_cast<write_dynbuf_v2_op&&>(*this))
795     Завершает вызов без значения
795   Ветка default
796     Вызывает buffers_.consume(bytes_transferred)
797     Вызывает static_cast<WriteHandler&&>(handler_)(ec, static_cast<const std::size_t&>(bytes_transferred))
```

<a id="sym-2078237"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 811 · function

```
bool asio::detail::asio_handler_is_continuation(write_dynbuf_v2_op<AsyncWriteStream,DynamicBuffer_v2,CompletionCondition,WriteHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–817

```
815 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2078238"></a>

## asio::detail::initiate_async_write_dynbuf_v2::initiate_async_write_dynbuf_v2

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 825 · function

```
asio::detail::initiate_async_write_dynbuf_v2::initiate_async_write_dynbuf_v2(AsyncWriteStream & stream)
```

AST · строки 825–828

```
826 Инициализирует — : stream_(stream)
827 Пустое тело функции.
```

<a id="sym-2078239"></a>

## asio::detail::initiate_async_write_dynbuf_v2::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 830 · function

```
executor_type asio::detail::initiate_async_write_dynbuf_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает stream_.get_executor()
```

<a id="sym-2078240"></a>

## asio::detail::initiate_async_write_dynbuf_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 837 · function

```
void asio::detail::initiate_async_write_dynbuf_v2::operator ()(WriteHandler && handler,DynamicBuffer_v2 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 837–852

```
843 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
843 Операция — type_check
845 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
846 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
847 Вызывает write_dynbuf_v2_op<AsyncWriteStream, decay_t<DynamicBuffer_v2>, CompletionCondition, decay_t<WriteHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), completion_cond2.value, handler2.value)( asio::error_code(), 0, 1)
```

<a id="sym-2078241"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 871 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::write_dynbuf_v2_op<AsyncWriteStream,DynamicBuffer_v2,CompletionCondition,WriteHandler> & h)
```

AST · строки 871–876

```
875 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2078242"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 878 · function

```
auto asio::associator::get(const detail::write_dynbuf_v2_op<AsyncWriteStream,DynamicBuffer_v2,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 878–885

```
884 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2078243"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 893 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),transfer_all ())) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v2 buffers,WriteToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 893–910

```
905 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all())
```

<a id="sym-2078244"></a>

## asio::async_write

Source/ThirdParty/asio/1.30.2/asio/impl/write.hpp, строка 916 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_write(AsyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,WriteToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 916–933

```
928 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078245"></a>

## asio::detail::write_at_buffer_sequence

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 40 · function

```
std::size_t asio::detail::write_at_buffer_sequence(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 40–60

```
45 Записывает в ec значение asio::error_code()
46 Объявляет — asio::detail::consuming_buffers<const_buffer, ConstBufferSequence, ConstBufferIterator> tmp(buffers);
48 Цикл с условием — while (!tmp.empty())
50   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
53     Вызывает tmp.consume(d.write_some_at(offset + tmp.total_consumed(), tmp.prepare(max_size), ec))
56   Иначе
57     Выходит из ближайшего цикла или switch — break;
59 Возвращает tmp.total_consumed()
```

<a id="sym-2078246"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 65 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 65–72

```
69 Возвращает detail::write_at_buffer_sequence(d, offset, buffers, asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-2078247"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 75 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers)
```

AST · строки 75–83

```
78 Объявляет — asio::error_code ec;
79 Объявляет — std::size_t bytes_transferred = write_at( d, offset, buffers, transfer_all(), ec);
81 Вызывает asio::detail::throw_error(ec, "write_at")
82 Возвращает bytes_transferred
```

<a id="sym-2078248"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 86 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 86–91

```
90 Возвращает write_at(d, offset, buffers, transfer_all(), ec)
```

<a id="sym-2078249"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 95 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition)
```

AST · строки 95–104

```
99 Объявляет — asio::error_code ec;
100 Объявляет — std::size_t bytes_transferred = write_at(d, offset, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
102 Вызывает asio::detail::throw_error(ec, "write_at")
103 Возвращает bytes_transferred
```

<a id="sym-2078250"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 111 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 111–119

```
115 Объявляет — std::size_t bytes_transferred = write_at(d, offset, b.data(), static_cast<CompletionCondition&&>(completion_condition), ec);
117 Вызывает b.consume(bytes_transferred)
118 Возвращает bytes_transferred
```

<a id="sym-2078251"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 122 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b)
```

AST · строки 122–129

```
125 Объявляет — asio::error_code ec;
126 Объявляет — std::size_t bytes_transferred = write_at(d, offset, b, transfer_all(), ec);
127 Вызывает asio::detail::throw_error(ec, "write_at")
128 Возвращает bytes_transferred
```

<a id="sym-2078252"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 132 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,asio::error_code & ec)
```

AST · строки 132–137

```
136 Возвращает write_at(d, offset, b, transfer_all(), ec)
```

<a id="sym-2078253"></a>

## asio::write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 141 · function

```
std::size_t asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

AST · строки 141–150

```
145 Объявляет — asio::error_code ec;
146 Объявляет — std::size_t bytes_transferred = write_at(d, offset, b, static_cast<CompletionCondition&&>(completion_condition), ec);
148 Вызывает asio::detail::throw_error(ec, "write_at")
149 Возвращает bytes_transferred
```

<a id="sym-2078254"></a>

## asio::detail::write_at_op::write_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 165 · function

```
asio::detail::write_at_op::write_at_op(AsyncRandomAccessWriteDevice & device,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 165–177

```
168 Инициализирует — : base_from_cancellation_state<WriteHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), device_(device), offset_(offset), buffers_(buffers), start_(0), handler_(static_cast<WriteHandler&&>(handler))
176 Пустое тело функции.
```

<a id="sym-2078255"></a>

## asio::detail::write_at_op::write_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 179 · function

```
asio::detail::write_at_op::write_at_op(const write_at_op & other)
```

AST · строки 179–188

```
180 Инициализирует — : base_from_cancellation_state<WriteHandler>(other), base_from_completion_cond<CompletionCondition>(other), device_(other.device_), offset_(other.offset_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
187 Пустое тело функции.
```

<a id="sym-2078256"></a>

## asio::detail::write_at_op::write_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 190 · function

```
asio::detail::write_at_op::write_at_op(write_at_op && other)
```

AST · строки 190–201

```
191 Инициализирует — : base_from_cancellation_state<WriteHandler>( static_cast<base_from_cancellation_state<WriteHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), device_(other.device_), offset_(other.offset_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<WriteHandler&&>(other.handler_))
200 Пустое тело функции.
```

<a id="sym-2078257"></a>

## asio::detail::write_at_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 203 · function

```
void asio::detail::write_at_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 203–237

```
206 Объявляет — std::size_t max_size;
207 Выбор ветви — switch (start_ = start)
209   Ветка 1
210     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
211     Цикл — for (;;)
214       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_write_at"))
215       Вызывает device_.async_write_some_at( offset_ + buffers_.total_consumed(), buffers_.prepare(max_size), static_cast<write_at_op&&>(*this))
219       Завершает вызов без значения
219       Ветка default
220         Вызывает buffers_.consume(bytes_transferred)
221         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
222           Выходит из ближайшего цикла или switch — break;
223         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
224         Если (max_size == 0)
225           Выходит из ближайшего цикла или switch — break;
226         Если (this->cancelled() != cancellation_type::none)
228           Записывает в ec значение asio::error::operation_aborted
229           Выходит из ближайшего цикла или switch — break;
233     Вызывает static_cast<WriteHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-2078258"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 253 · function

```
bool asio::detail::asio_handler_is_continuation(write_at_op<AsyncRandomAccessWriteDevice,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> * this_handler)
```

AST · строки 253–260

```
257 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2078259"></a>

## asio::detail::start_write_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 265 · function

```
void asio::detail::start_write_at_op(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 265–274

```
270 Вызывает detail::write_at_op<AsyncRandomAccessWriteDevice, ConstBufferSequence, ConstBufferIterator, CompletionCondition, WriteHandler>( d, offset, buffers, completion_condition, handler)( asio::error_code(), 0, 1)
```

<a id="sym-2078260"></a>

## asio::detail::initiate_async_write_at::initiate_async_write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 282 · function

```
asio::detail::initiate_async_write_at::initiate_async_write_at(AsyncRandomAccessWriteDevice & device)
```

AST · строки 282–285

```
283 Инициализирует — : device_(device)
284 Пустое тело функции.
```

<a id="sym-2078261"></a>

## asio::detail::initiate_async_write_at::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 287 · function

```
executor_type asio::detail::initiate_async_write_at::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает device_.get_executor()
```

<a id="sym-2078262"></a>

## asio::detail::initiate_async_write_at::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 294 · function

```
void asio::detail::initiate_async_write_at::operator ()(WriteHandler && handler,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 294–307

```
300 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
300 Операция — type_check
302 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
303 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
304 Вызывает start_write_at_op(device_, offset, buffers, asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-2078263"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 326 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::write_at_op<AsyncRandomAccessWriteDevice,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h)
```

AST · строки 326–332

```
331 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2078264"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 334 · function

```
auto asio::associator::get(const detail::write_at_op<AsyncRandomAccessWriteDevice,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 334–342

```
341 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2078265"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 351 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>> (),token,offset,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,WriteToken && token)
```

AST · строки 351–367

```
362 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>(d), token, offset, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078266"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 372 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>> (),token,offset,buffers,transfer_all ())) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,WriteToken && token)
```

AST · строки 372–385

```
381 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>(d), token, offset, buffers, transfer_all())
```

<a id="sym-2078267"></a>

## asio::detail::write_at_streambuf_op::write_at_streambuf_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 396 · function

```
asio::detail::write_at_streambuf_op::write_at_streambuf_op(asio::basic_streambuf<Allocator> & streambuf,WriteHandler & handler)
```

AST · строки 396–402

```
399 Инициализирует — : streambuf_(streambuf), handler_(static_cast<WriteHandler&&>(handler))
401 Пустое тело функции.
```

<a id="sym-2078268"></a>

## asio::detail::write_at_streambuf_op::write_at_streambuf_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 404 · function

```
asio::detail::write_at_streambuf_op::write_at_streambuf_op(const write_at_streambuf_op & other)
```

AST · строки 404–408

```
405 Инициализирует — : streambuf_(other.streambuf_), handler_(other.handler_)
407 Пустое тело функции.
```

<a id="sym-2078269"></a>

## asio::detail::write_at_streambuf_op::write_at_streambuf_op

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 410 · function

```
asio::detail::write_at_streambuf_op::write_at_streambuf_op(write_at_streambuf_op && other)
```

AST · строки 410–414

```
411 Инициализирует — : streambuf_(other.streambuf_), handler_(static_cast<WriteHandler&&>(other.handler_))
413 Пустое тело функции.
```

<a id="sym-2078270"></a>

## asio::detail::write_at_streambuf_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 416 · function

```
void asio::detail::write_at_streambuf_op::operator ()(const asio::error_code & ec,const std::size_t bytes_transferred)
```

AST · строки 416–421

```
419 Вызывает streambuf_.consume(bytes_transferred)
420 Вызывает static_cast<WriteHandler&&>(handler_)(ec, bytes_transferred)
```

<a id="sym-2078271"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 429 · function

```
bool asio::detail::asio_handler_is_continuation(write_at_streambuf_op<Allocator,WriteHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–434

```
432 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2078272"></a>

## asio::detail::initiate_async_write_at_streambuf::initiate_async_write_at_streambuf

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 442 · function

```
asio::detail::initiate_async_write_at_streambuf::initiate_async_write_at_streambuf(AsyncRandomAccessWriteDevice & device)
```

AST · строки 442–446

```
444 Инициализирует — : device_(device)
445 Пустое тело функции.
```

<a id="sym-2078273"></a>

## asio::detail::initiate_async_write_at_streambuf::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 448 · function

```
executor_type asio::detail::initiate_async_write_at_streambuf::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает device_.get_executor()
```

<a id="sym-2078274"></a>

## asio::detail::initiate_async_write_at_streambuf::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 455 · function

```
void asio::detail::initiate_async_write_at_streambuf::operator ()(WriteHandler && handler,uint64_t offset,basic_streambuf<Allocator> * b,CompletionCondition && completion_condition) const
```

AST с фрагментами · строки 455–468

```
461 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
461 Операция — type_check
463 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
464 Вызывает async_write_at(device_, offset, b->data(), static_cast<CompletionCondition&&>(completion_condition), write_at_streambuf_op<Allocator, decay_t<WriteHandler>>( *b, handler2.value))
```

<a id="sym-2078275"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 484 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::write_at_streambuf_op<Executor,WriteHandler> & h)
```

AST · строки 484–488

```
487 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2078276"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 490 · function

```
auto asio::associator::get(const detail::write_at_streambuf_op<Executor,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 490–496

```
495 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2078277"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 505 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at_streambuf<AsyncRandomAccessWriteDevice>> (),token,offset,& b,static_cast<CompletionCondition &&> (completion_condition))) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,WriteToken && token)
```

AST · строки 505–522

```
516 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_at_streambuf< AsyncRandomAccessWriteDevice>(d), token, offset, &b, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2078278"></a>

## asio::async_write_at

Source/ThirdParty/asio/1.30.2/asio/impl/write_at.hpp, строка 527 · function

```
decltype(async_initiate<WriteToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_write_at_streambuf<AsyncRandomAccessWriteDevice>> (),token,offset,& b,transfer_all ())) asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,WriteToken && token)
```

AST · строки 527–542

```
537 Возвращает async_initiate<WriteToken, void (asio::error_code, std::size_t)>( detail::initiate_async_write_at_streambuf< AsyncRandomAccessWriteDevice>(d), token, offset, &b, transfer_all())
```

<a id="sym-2078279"></a>

## asio::io_context::io_context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 232 · prototype

```
ASIO_DECL asio::io_context::io_context()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2078280"></a>

## asio::io_context::io_context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 241 · prototype

```
ASIO_DECL asio::io_context::io_context(int concurrency_hint)
```

Комментарий исходника

```
Construct with a hint about the required level of concurrency.

@param concurrency_hint A suggestion to the implementation on how many
threads it should allow to run simultaneously.
```

<a id="sym-2078281"></a>

## asio::io_context::~io_context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 275 · prototype

```
ASIO_DECL asio::io_context::~io_context()
```

Комментарий исходника

```
On destruction, the io_context performs the following sequence of
operations:

@li For each service object @c svc in the io_context set, in reverse order
of the beginning of service object lifetime, performs
@c svc->shutdown().

@li Uninvoked handler objects that were scheduled for deferred invocation
on the io_context, or any associated strand, are destroyed.

@li For each service object @c svc in the io_context set, in reverse order
of the beginning of service object lifetime, performs
<tt>delete static_cast<io_context::service*>(svc)</tt>.

@note The destruction sequence described above permits programs to
simplify their resource management by using @c shared_ptr<>. Where an
object's lifetime is tied to the lifetime of a connection (or some other
sequence of asynchronous operations), a @c shared_ptr to the object would
be bound into the handlers for all asynchronous operations associated with
it. This works as follows:

@li When a single connection ends, all associated asynchronous operations
complete. The corresponding handler objects are destroyed, and all
@c shared_ptr references to the objects are destroyed.

@li To shut down the whole program, the io_context function stop() is
called to terminate any run() calls as soon as possible. The io_context
destructor defined above destroys all handlers, causing all @c shared_ptr
references to all connection objects to be destroyed.
```

<a id="sym-2078282"></a>

## asio::io_context::get_executor

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 278 · prototype

```
executor_type asio::io_context::get_executor()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077689)

Комментарий исходника

```
Obtains the executor associated with the io_context.
```

<a id="sym-2078283"></a>

## asio::io_context::run

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 305 · prototype

```
ASIO_DECL count_type asio::io_context::run()
```

Комментарий исходника

```
The run() function blocks until all work has finished and there are no
more handlers to be dispatched, or until the io_context has been stopped.

Multiple threads may call the run() function to set up a pool of threads
from which the io_context may execute handlers. All threads that are
waiting in the pool are equivalent and the io_context may choose any one
of them to invoke a handler.

A normal exit from the run() function implies that the io_context object
is stopped (the stopped() function returns @c true). Subsequent calls to
run(), run_one(), poll() or poll_one() will return immediately unless there
is a prior call to restart().

@return The number of handlers that were executed.

@note Calling the run() function from a thread that is currently calling
one of run(), run_one(), run_for(), run_until(), poll() or poll_one() on
the same io_context object may introduce the potential for deadlock. It is
the caller's reponsibility to avoid this.

The poll() function may also be used to dispatch ready handlers, but
without blocking.
```

<a id="sym-2078284"></a>

## asio::io_context::run

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 336 · prototype

```
ASIO_DECL count_type asio::io_context::run(asio::error_code & ec)
```

Комментарий исходника

```
The run() function blocks until all work has finished and there are no
more handlers to be dispatched, or until the io_context has been stopped.

Multiple threads may call the run() function to set up a pool of threads
from which the io_context may execute handlers. All threads that are
waiting in the pool are equivalent and the io_context may choose any one
of them to invoke a handler.

A normal exit from the run() function implies that the io_context object
is stopped (the stopped() function returns @c true). Subsequent calls to
run(), run_one(), poll() or poll_one() will return immediately unless there
is a prior call to restart().

@param ec Set to indicate what error occurred, if any.

@return The number of handlers that were executed.

@note Calling the run() function from a thread that is currently calling
one of run(), run_one(), run_for(), run_until(), poll() or poll_one() on
the same io_context object may introduce the potential for deadlock. It is
the caller's reponsibility to avoid this.

The poll() function may also be used to dispatch ready handlers, but
without blocking.
```

<a id="sym-2078285"></a>

## asio::io_context::run_for

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 351 · prototype

```
std::size_t asio::io_context::run_for(const chrono::duration<Rep,Period> & rel_time)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077690)

Комментарий исходника

```
The run_for() function blocks until all work has finished and there are no
more handlers to be dispatched, until the io_context has been stopped, or
until the specified duration has elapsed.

@param rel_time The duration for which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-2078286"></a>

## asio::io_context::run_until

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 364 · prototype

```
std::size_t asio::io_context::run_until(const chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077691)

Комментарий исходника

```
The run_until() function blocks until all work has finished and there are
no more handlers to be dispatched, until the io_context has been stopped,
or until the specified time has been reached.

@param abs_time The time point until which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-2078287"></a>

## asio::io_context::run_one

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 383 · prototype

```
ASIO_DECL count_type asio::io_context::run_one()
```

Комментарий исходника

```
The run_one() function blocks until one handler has been dispatched, or
until the io_context has been stopped.

@return The number of handlers that were executed. A zero return value
implies that the io_context object is stopped (the stopped() function
returns @c true). Subsequent calls to run(), run_one(), poll() or
poll_one() will return immediately unless there is a prior call to
restart().

@note Calling the run_one() function from a thread that is currently
calling one of run(), run_one(), run_for(), run_until(), poll() or
poll_one() on the same io_context object may introduce the potential for
deadlock. It is the caller's reponsibility to avoid this.
```

<a id="sym-2078288"></a>

## asio::io_context::run_one

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 405 · prototype

```
ASIO_DECL count_type asio::io_context::run_one(asio::error_code & ec)
```

Комментарий исходника

```
The run_one() function blocks until one handler has been dispatched, or
until the io_context has been stopped.

@return The number of handlers that were executed. A zero return value
implies that the io_context object is stopped (the stopped() function
returns @c true). Subsequent calls to run(), run_one(), poll() or
poll_one() will return immediately unless there is a prior call to
restart().

@return The number of handlers that were executed.

@note Calling the run_one() function from a thread that is currently
calling one of run(), run_one(), run_for(), run_until(), poll() or
poll_one() on the same io_context object may introduce the potential for
deadlock. It is the caller's reponsibility to avoid this.
```

<a id="sym-2078289"></a>

## asio::io_context::run_one_for

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 420 · prototype

```
std::size_t asio::io_context::run_one_for(const chrono::duration<Rep,Period> & rel_time)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077692)

Комментарий исходника

```
The run_one_for() function blocks until one handler has been dispatched,
until the io_context has been stopped, or until the specified duration has
elapsed.

@param rel_time The duration for which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-2078290"></a>

## asio::io_context::run_one_until

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 434 · prototype

```
std::size_t asio::io_context::run_one_until(const chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077693)

Комментарий исходника

```
The run_one_until() function blocks until one handler has been dispatched,
until the io_context has been stopped, or until the specified time has
been reached.

@param abs_time The time point until which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-2078291"></a>

## asio::io_context::poll

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 445 · prototype

```
ASIO_DECL count_type asio::io_context::poll()
```

Комментарий исходника

```
The poll() function runs handlers that are ready to run, without blocking,
until the io_context has been stopped or there are no more ready handlers.

@return The number of handlers that were executed.
```

<a id="sym-2078292"></a>

## asio::io_context::poll

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 458 · prototype

```
ASIO_DECL count_type asio::io_context::poll(asio::error_code & ec)
```

Комментарий исходника

```
The poll() function runs handlers that are ready to run, without blocking,
until the io_context has been stopped or there are no more ready handlers.

@param ec Set to indicate what error occurred, if any.

@return The number of handlers that were executed.
```

<a id="sym-2078293"></a>

## asio::io_context::poll_one

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 469 · prototype

```
ASIO_DECL count_type asio::io_context::poll_one()
```

Комментарий исходника

```
The poll_one() function runs at most one handler that is ready to run,
without blocking.

@return The number of handlers that were executed.
```

<a id="sym-2078294"></a>

## asio::io_context::poll_one

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 482 · prototype

```
ASIO_DECL count_type asio::io_context::poll_one(asio::error_code & ec)
```

Комментарий исходника

```
The poll_one() function runs at most one handler that is ready to run,
without blocking.

@param ec Set to indicate what error occurred, if any.

@return The number of handlers that were executed.
```

<a id="sym-2078295"></a>

## asio::io_context::stop

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 492 · prototype

```
ASIO_DECL void asio::io_context::stop()
```

Комментарий исходника

```
This function does not block, but instead simply signals the io_context to
stop. All invocations of its run() or run_one() member functions should
return as soon as possible. Subsequent calls to run(), run_one(), poll()
or poll_one() will return immediately until restart() is called.
```

<a id="sym-2078296"></a>

## asio::io_context::stopped

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 504 · prototype

```
ASIO_DECL bool asio::io_context::stopped() const
```

Комментарий исходника

```
This function is used to determine whether an io_context object has been
stopped, either through an explicit call to stop(), or due to running out
of work. When an io_context object is stopped, calls to run(), run_one(),
poll() or poll_one() will return immediately without invoking any
handlers.

@return @c true if the io_context object is stopped, otherwise @c false.
```

<a id="sym-2078297"></a>

## asio::io_context::restart

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 517 · prototype

```
ASIO_DECL void asio::io_context::restart()
```

Комментарий исходника

```
This function must be called prior to any second or later set of
invocations of the run(), run_one(), poll() or poll_one() functions when a
previous invocation of these functions returned due to the io_context
being stopped or running out of work. After a call to restart(), the
io_context object's stopped() function will return @c false.

This function must not be called while there are any unfinished calls to
the run(), run_one(), poll() or poll_one() functions.
```

<a id="sym-2078298"></a>

## asio::io_context::reset

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 532 · prototype

```
void asio::io_context::reset()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077694)

Комментарий исходника

```
This function must be called prior to any second or later set of
invocations of the run(), run_one(), poll() or poll_one() functions when a
previous invocation of these functions returned due to the io_context
being stopped or running out of work. After a call to restart(), the
io_context object's stopped() function will return @c false.

This function must not be called while there are any unfinished calls to
the run(), run_one(), poll() or poll_one() functions.
```

<a id="sym-2078299"></a>

## asio::io_context::dispatch

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 557 · prototype

```
decltype(async_initiate<LegacyCompletionHandler,void ()> (declval<initiate_dispatch> (),handler,this)) asio::io_context::dispatch(LegacyCompletionHandler && handler)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077696)

Комментарий исходника

```
This function is used to ask the io_context to execute the given handler.

The io_context guarantees that the handler will only be called in a thread
in which the run(), run_one(), poll() or poll_one() member functions is
currently being invoked. The handler may be executed inside this function
if the guarantee can be met.

@param handler The handler to be called. The io_context will make
a copy of the handler object as required. The function signature of the
handler must be: @code void handler(); @endcode

@note This function throws an exception only if:

@li the handler's associated allocator; or

@li the handler's copy constructor

throws an exception.
```

<a id="sym-2078300"></a>

## asio::io_context::post

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 586 · prototype

```
decltype(async_initiate<LegacyCompletionHandler,void ()> (declval<initiate_post> (),handler,this)) asio::io_context::post(LegacyCompletionHandler && handler)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077698)

Комментарий исходника

```
This function is used to ask the io_context to execute the given handler,
but without allowing the io_context to call the handler from inside this
function.

The io_context guarantees that the handler will only be called in a thread
in which the run(), run_one(), poll() or poll_one() member functions is
currently being invoked.

@param handler The handler to be called. The io_context will make
a copy of the handler object as required. The function signature of the
handler must be: @code void handler(); @endcode

@note This function throws an exception only if:

@li the handler's associated allocator; or

@li the handler's copy constructor

throws an exception.
```

<a id="sym-2078301"></a>

## asio::io_context::wrap

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 619 · prototype

```
unspecified asio::io_context::wrap(Handler handler)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077699)

<a id="sym-2078302"></a>

## asio::io_context::io_context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 623 · prototype

```
asio::io_context::io_context(const io_context &)
```

Явное объявление · строки 623–623

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2078303"></a>

## asio::io_context::operator =

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 624 · prototype

```
io_context & asio::io_context::operator =(const io_context &)
```

Явное объявление · строки 624–624

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2078304"></a>

## asio::io_context::add_impl

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 627 · prototype

```
ASIO_DECL impl_type & asio::io_context::add_impl(impl_type * impl)
```

Комментарий исходника

```
Helper function to add the implementation.
```

<a id="sym-2078305"></a>

## asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 652 · function

```
asio::io_context::basic_executor_type::basic_executor_type(const basic_executor_type & other)
```

AST · строки 652–659

```
653 Инициализирует — : Allocator(static_cast<const Allocator&>(other)), target_(other.target_)
656 Если (Bits & outstanding_work_tracked)
657   Если (context_ptr())
658     Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-2078306"></a>

## asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 662 · function

```
asio::io_context::basic_executor_type::basic_executor_type(basic_executor_type && other)
```

AST · строки 662–668

```
663 Инициализирует — : Allocator(static_cast<Allocator&&>(other)), target_(other.target_)
666 Если (Bits & outstanding_work_tracked)
667   Записывает в other.target_ значение 0
```

<a id="sym-2078307"></a>

## asio::io_context::basic_executor_type::~basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 671 · function

```
asio::io_context::basic_executor_type::~basic_executor_type()
```

AST · строки 671–676

```
673 Если (Bits & outstanding_work_tracked)
674   Если (context_ptr())
675     Вызывает context_ptr()->impl_.work_finished()
```

<a id="sym-2078308"></a>

## asio::io_context::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 679 · prototype

```
basic_executor_type & asio::io_context::basic_executor_type::operator =(const basic_executor_type & other)
```

Комментарий исходника

```
Assignment operator.
```

<a id="sym-2078309"></a>

## asio::io_context::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 682 · prototype

```
basic_executor_type & asio::io_context::basic_executor_type::operator =(basic_executor_type && other)
```

Комментарий исходника

```
Move assignment operator.
```

<a id="sym-2078310"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 700 · function

```
basic_executor_type asio::io_context::basic_executor_type::require(execution::blocking_t::possibly_t) const
```

AST · строки 700–704

```
702 Возвращает basic_executor_type(context_ptr(), *this, bits() & ~blocking_never)
```

<a id="sym-2078311"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 716 · function

```
basic_executor_type asio::io_context::basic_executor_type::require(execution::blocking_t::never_t) const
```

AST · строки 716–720

```
718 Возвращает basic_executor_type(context_ptr(), *this, bits() | blocking_never)
```

<a id="sym-2078312"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 732 · function

```
basic_executor_type asio::io_context::basic_executor_type::require(execution::relationship_t::fork_t) const
```

AST · строки 732–736

```
734 Возвращает basic_executor_type(context_ptr(), *this, bits() & ~relationship_continuation)
```

<a id="sym-2078313"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 748 · function

```
basic_executor_type asio::io_context::basic_executor_type::require(execution::relationship_t::continuation_t) const
```

AST · строки 748–753

```
751 Возвращает basic_executor_type(context_ptr(), *this, bits() | relationship_continuation)
```

<a id="sym-2078314"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 767 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED (Bits|outstanding_work_tracked)> asio::io_context::basic_executor_type::require(execution::outstanding_work_t::tracked_t) const
```

AST · строки 767–771

```
769 Возвращает basic_executor_type<Allocator, Bits | outstanding_work_tracked>( context_ptr(), *this, bits())
```

<a id="sym-2078315"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 785 · function

```
basic_executor_type<Allocator,ASIO_UNSPECIFIED (Bits & ~outstanding_work_tracked)> asio::io_context::basic_executor_type::require(execution::outstanding_work_t::untracked_t) const
```

AST · строки 785–789

```
787 Возвращает basic_executor_type<Allocator, Bits & ~outstanding_work_tracked>( context_ptr(), *this, bits())
```

<a id="sym-2078316"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 803 · function

```
basic_executor_type<OtherAllocator,Bits> asio::io_context::basic_executor_type::require(execution::allocator_t<OtherAllocator> a) const
```

AST · строки 803–807

```
805 Возвращает basic_executor_type<OtherAllocator, Bits>( context_ptr(), a.value(), bits())
```

<a id="sym-2078317"></a>

## asio::io_context::basic_executor_type::require

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 820 · function

```
basic_executor_type<std::allocator<void>,Bits> asio::io_context::basic_executor_type::require(execution::allocator_t<void>) const
```

AST · строки 820–824

```
822 Возвращает basic_executor_type<std::allocator<void>, Bits>( context_ptr(), std::allocator<void>(), bits())
```

<a id="sym-2078318"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 844 · function

```
execution::mapping_t asio::io_context::basic_executor_type::query(execution::mapping_t)
```

AST · строки 844–847

```
846 Возвращает execution::mapping.thread
```

<a id="sym-2078319"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 859 · function

```
io_context & asio::io_context::basic_executor_type::query(execution::context_t) const
```

Границы Ctags · строки 859–862

```
861 Возвращает *context_ptr()
```

<a id="sym-2078320"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 875 · function

```
execution::blocking_t asio::io_context::basic_executor_type::query(execution::blocking_t) const
```

AST · строки 875–880

```
877 Возвращает (bits() & blocking_never) ? execution::blocking_t(execution::blocking.never) : execution::blocking_t(execution::blocking.possibly)
```

<a id="sym-2078321"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 893 · function

```
execution::relationship_t asio::io_context::basic_executor_type::query(execution::relationship_t) const
```

AST · строки 893–899

```
896 Возвращает (bits() & relationship_continuation) ? execution::relationship_t(execution::relationship.continuation) : execution::relationship_t(execution::relationship.fork)
```

<a id="sym-2078322"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 912 · function

```
execution::outstanding_work_t asio::io_context::basic_executor_type::query(execution::outstanding_work_t)
```

AST · строки 912–918

```
915 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-2078323"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 931 · function

```
Allocator asio::io_context::basic_executor_type::query(execution::allocator_t<OtherAllocator>) const
```

AST · строки 931–935

```
934 Возвращает static_cast<const Allocator&>(*this)
```

<a id="sym-2078324"></a>

## asio::io_context::basic_executor_type::query

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 947 · function

```
Allocator asio::io_context::basic_executor_type::query(execution::allocator_t<void>) const
```

AST · строки 947–950

```
949 Возвращает static_cast<const Allocator&>(*this)
```

<a id="sym-2078325"></a>

## asio::io_context::basic_executor_type::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 958 · prototype

```
bool asio::io_context::basic_executor_type::running_in_this_thread() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077702)

Комментарий исходника

```
@return @c true if the current thread is running the io_context. Otherwise
returns @c false.
```

<a id="sym-2078326"></a>

## asio::io_context::operator ==

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 964 · function

```
bool asio::io_context::operator ==(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 964–969

```
967 Возвращает a.target_ == b.target_ && static_cast<const Allocator&>(a) == static_cast<const Allocator&>(b)
```

<a id="sym-2078327"></a>

## asio::io_context::operator !=

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 975 · function

```
bool asio::io_context::operator !=(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 975–980

```
978 Возвращает a.target_ != b.target_ || static_cast<const Allocator&>(a) != static_cast<const Allocator&>(b)
```

<a id="sym-2078328"></a>

## asio::io_context::basic_executor_type::execute

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 984 · prototype

```
void asio::io_context::basic_executor_type::execute(Function && f) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077703)

Комментарий исходника

```
Execution function.
```

<a id="sym-2078329"></a>

## asio::io_context::basic_executor_type::context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 989 · prototype

```
io_context & asio::io_context::basic_executor_type::context() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077704)

Комментарий исходника

```
Obtain the underlying execution context.
```

<a id="sym-2078330"></a>

## asio::io_context::basic_executor_type::on_work_started

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 997 · prototype

```
void asio::io_context::basic_executor_type::on_work_started() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077705)

Комментарий исходника

```
This function is used to inform the io_context that some work has begun.
This ensures that the io_context's run() and run_one() functions do not
exit while the work is underway.
```

<a id="sym-2078331"></a>

## asio::io_context::basic_executor_type::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1005 · prototype

```
void asio::io_context::basic_executor_type::on_work_finished() const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077706)

Комментарий исходника

```
This function is used to inform the io_context that some work has
finished. Once the count of unfinished work reaches zero, the io_context
is stopped and the run() and run_one() functions may exit.
```

<a id="sym-2078332"></a>

## asio::io_context::basic_executor_type::dispatch

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1022 · prototype

```
void asio::io_context::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077707)

Комментарий исходника

```
This function is used to ask the io_context to execute the given function
object. If the current thread is running the io_context, @c dispatch()
executes the function before returning. Otherwise, the function will be
scheduled to run on the io_context.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2078333"></a>

## asio::io_context::basic_executor_type::post

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1038 · prototype

```
void asio::io_context::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077708)

Комментарий исходника

```
This function is used to ask the io_context to execute the given function
object. The function object will never be executed inside @c post().
Instead, it will be scheduled to run on the io_context.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2078334"></a>

## asio::io_context::basic_executor_type::defer

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1058 · prototype

```
void asio::io_context::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-2078.md#sym-2077709)

Комментарий исходника

```
This function is used to ask the io_context to execute the given function
object. The function object will never be executed inside @c defer().
Instead, it will be scheduled to run on the io_context.

If the current thread belongs to the io_context, @c defer() will delay
scheduling the function object until the current thread returns control to
the pool.

@param f The function object to be called. The executor will make a copy
of the handler object as required. The function signature of the function
object must be: @code void function(); @endcode

@param a An allocator that may be used by the executor to allocate the
internal storage needed for function invocation.
```

<a id="sym-2078335"></a>

## asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1066 · function

```
asio::io_context::basic_executor_type::basic_executor_type(io_context & i)
```

AST · строки 1066–1072

```
1067 Инициализирует — : Allocator(), target_(reinterpret_cast<uintptr_t>(&i))
1070 Если (Bits & outstanding_work_tracked)
1071   Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-2078336"></a>

## asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1075 · function

```
asio::io_context::basic_executor_type::basic_executor_type(io_context * i,const Allocator & a,uintptr_t bits)
```

AST · строки 1075–1083

```
1077 Инициализирует — : Allocator(a), target_(reinterpret_cast<uintptr_t>(i) | bits)
1080 Если (Bits & outstanding_work_tracked)
1081   Если (context_ptr())
1082     Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-2078337"></a>

## asio::io_context::basic_executor_type::context_ptr

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1085 · function

```
io_context * asio::io_context::basic_executor_type::context_ptr() const
```

AST · строки 1085–1088

```
1087 Возвращает reinterpret_cast<io_context*>(target_ & ~runtime_bits)
```

<a id="sym-2078338"></a>

## asio::io_context::basic_executor_type::bits

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1090 · function

```
uintptr_t asio::io_context::basic_executor_type::bits() const
```

AST · строки 1090–1093

```
1092 Возвращает target_ & runtime_bits
```

<a id="sym-2078339"></a>

## asio::io_context::work::work

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1120 · prototype

```
asio::io_context::work::work(asio::io_context & io_context)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077710)

Комментарий исходника

```
The constructor is used to inform the io_context that some work has begun.
This ensures that the io_context object's run() function will not exit
while the work is underway.
```

<a id="sym-2078340"></a>

## asio::io_context::work::work

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1128 · prototype

```
asio::io_context::work::work(const work & other)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077711)

Комментарий исходника

```
The constructor is used to inform the io_context that some work has begun.
This ensures that the io_context object's run() function will not exit
while the work is underway.
```

<a id="sym-2078341"></a>

## asio::io_context::work::~work

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1136 · prototype

```
asio::io_context::work::~work()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077712)

Комментарий исходника

```
The destructor is used to inform the io_context that some work has
finished. Once the count of unfinished work reaches zero, the io_context
object's run() function is permitted to exit.
```

<a id="sym-2078342"></a>

## asio::io_context::work::get_io_context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1139 · prototype

```
asio::io_context & asio::io_context::work::get_io_context()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077713)

Комментарий исходника

```
Get the io_context associated with the work.
```

<a id="sym-2078343"></a>

## asio::io_context::work::operator =

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1143 · prototype

```
void asio::io_context::work::operator =(const work & other)
```

Комментарий исходника

```
Prevent assignment.
```

<a id="sym-2078344"></a>

## asio::io_context::service::get_io_context

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1156 · prototype

```
asio::io_context & asio::io_context::service::get_io_context()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077714)

Комментарий исходника

```
Get the io_context object that owns the service.
```

<a id="sym-2078345"></a>

## asio::io_context::service::shutdown

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1160 · prototype

```
ASIO_DECL void asio::io_context::service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2078346"></a>

## asio::io_context::service::shutdown_service

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1165 · prototype

```
ASIO_DECL void asio::io_context::service::shutdown_service()
```

Комментарий исходника

```
(Deprecated: Use shutdown().) Destroy all user-defined handler objects
owned by the service.
```

<a id="sym-2078347"></a>

## asio::io_context::service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1174 · prototype

```
ASIO_DECL void asio::io_context::service::notify_fork(execution_context::fork_event event)
```

Комментарий исходника

```
This function is not a pure virtual so that services only have to
implement it if necessary. The default implementation does nothing.
```

<a id="sym-2078348"></a>

## asio::io_context::service::fork_service

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1184 · prototype

```
ASIO_DECL void asio::io_context::service::fork_service(execution_context::fork_event event)
```

Комментарий исходника

```
This function is not a pure virtual so that services only have to
implement it if necessary. The default implementation does nothing.
```

<a id="sym-2078349"></a>

## asio::io_context::service::service

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1193 · prototype

```
ASIO_DECL asio::io_context::service::service(asio::io_context & owner)
```

Комментарий исходника

```
@param owner The io_context object that owns the service.
```

<a id="sym-2078350"></a>

## asio::io_context::service::~service

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1196 · prototype

```
ASIO_DECL asio::io_context::service::~service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2078351"></a>

## asio::detail::service_base::service_base

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1210 · function

```
asio::detail::service_base::service_base(asio::io_context & io_context)
```

AST · строки 1210–1213

```
1211 Инициализирует — : asio::io_context::service(io_context)
1212 Пустое тело функции.
```

<a id="sym-2078352"></a>

## asio::traits::query_static_constexpr_member::value

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1372 · function

```
result_type asio::traits::query_static_constexpr_member::value()
```

AST · строки 1372–1377

```
1374 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-2078353"></a>

## asio::traits::query_static_constexpr_member::value

Source/ThirdParty/asio/1.30.2/asio/io_context.hpp, строка 1396 · function

```
result_type asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает result_type()
```

<a id="sym-2078354"></a>

## asio::io_context::strand::strand

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 104 · function

```
asio::io_context::strand::strand(asio::io_context & io_context)
```

AST · строки 104–109

```
105 Инициализирует — : service_(asio::use_service< asio::detail::strand_service>(io_context))
108 Вызывает service_.construct(impl_)
```

<a id="sym-2078355"></a>

## asio::io_context::strand::strand

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 116 · function

```
asio::io_context::strand::strand(const strand & other)
```

AST · строки 116–120

```
117 Инициализирует — : service_(other.service_), impl_(other.impl_)
119 Пустое тело функции.
```

<a id="sym-2078356"></a>

## asio::io_context::strand::~strand

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 129 · function

```
asio::io_context::strand::~strand()
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-2078357"></a>

## asio::io_context::strand::context

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 134 · function

```
asio::io_context & asio::io_context::strand::context() const
```

Возвращает результат service_.get_io_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–137

```
136 Возвращает service_.get_io_context()
```

<a id="sym-2078358"></a>

## asio::io_context::strand::on_work_started

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 143 · function

```
void asio::io_context::strand::on_work_started() const
```

AST · строки 143–146

```
145 Вызывает context().get_executor().on_work_started()
```

<a id="sym-2078359"></a>

## asio::io_context::strand::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 152 · function

```
void asio::io_context::strand::on_work_finished() const
```

AST · строки 152–155

```
154 Вызывает context().get_executor().on_work_finished()
```

<a id="sym-2078360"></a>

## asio::io_context::strand::dispatch

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 173 · function

```
void asio::io_context::strand::dispatch(Function && f,const Allocator & a) const
```

AST · строки 173–178

```
175 Объявляет — decay_t<Function> tmp(static_cast<Function&&>(f));
176 Вызывает service_.dispatch(impl_, tmp)
177 Операция — (void)a
```

<a id="sym-2078361"></a>

## asio::io_context::strand::dispatch

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 202 · function

```
decltype(async_initiate<LegacyCompletionHandler,void ()> (declval<initiate_dispatch> (),handler,this)) asio::io_context::strand::dispatch(LegacyCompletionHandler && handler)
```

AST · строки 202–209

```
207 Возвращает async_initiate<LegacyCompletionHandler, void ()>( initiate_dispatch(), handler, this)
```

<a id="sym-2078362"></a>

## asio::io_context::strand::post

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 226 · function

```
void asio::io_context::strand::post(Function && f,const Allocator & a) const
```

AST · строки 226–231

```
228 Объявляет — decay_t<Function> tmp(static_cast<Function&&>(f));
229 Вызывает service_.post(impl_, tmp)
230 Операция — (void)a
```

<a id="sym-2078363"></a>

## asio::io_context::strand::post

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 251 · function

```
decltype(async_initiate<LegacyCompletionHandler,void ()> (declval<initiate_post> (),handler,this)) asio::io_context::strand::post(LegacyCompletionHandler && handler)
```

AST · строки 251–258

```
256 Возвращает async_initiate<LegacyCompletionHandler, void ()>( initiate_post(), handler, this)
```

<a id="sym-2078364"></a>

## asio::io_context::strand::defer

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 275 · function

```
void asio::io_context::strand::defer(Function && f,const Allocator & a) const
```

AST · строки 275–280

```
277 Объявляет — decay_t<Function> tmp(static_cast<Function&&>(f));
278 Вызывает service_.post(impl_, tmp)
279 Операция — (void)a
```

<a id="sym-2078365"></a>

## asio::io_context::strand::wrap

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 310 · function

```
unspecified asio::io_context::strand::wrap(Handler handler)
```

AST · строки 310–314

```
312 Возвращает detail::wrapped_handler<io_context::strand, Handler, detail::is_continuation_if_running>(*this, handler)
```

<a id="sym-2078366"></a>

## asio::io_context::strand::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 323 · function

```
bool asio::io_context::strand::running_in_this_thread() const
```

Возвращает результат service_.running_in_this_thread с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает service_.running_in_this_thread(impl_)
```

<a id="sym-2078367"></a>

## asio::io_context::operator ==

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 333 · function

```
bool asio::io_context::operator ==(const strand & a,const strand & b)
```

Результат определяет оператор == для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 333–336

```
335 Возвращает a.impl_ == b.impl_
```

<a id="sym-2078368"></a>

## asio::io_context::operator !=

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 343 · function

```
bool asio::io_context::operator !=(const strand & a,const strand & b)
```

Результат определяет оператор != для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 343–346

```
345 Возвращает a.impl_ != b.impl_
```

<a id="sym-2078369"></a>

## asio::io_context::strand::initiate_dispatch::operator ()

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 353 · function

```
void asio::io_context::strand::initiate_dispatch::operator ()(LegacyCompletionHandler && handler,strand * self) const
```

AST с фрагментами · строки 353–364

```
359 Вызывает ASIO_LEGACY_COMPLETION_HANDLER_CHECK( LegacyCompletionHandler, handler)
360 Операция — type_check
362 Объявляет — detail::non_const_lvalue<LegacyCompletionHandler> handler2(handler);
363 Вызывает self->service_.dispatch(self->impl_, handler2.value)
```

<a id="sym-2078370"></a>

## asio::io_context::strand::initiate_post::operator ()

Source/ThirdParty/asio/1.30.2/asio/io_context_strand.hpp, строка 370 · function

```
void asio::io_context::strand::initiate_post::operator ()(LegacyCompletionHandler && handler,strand * self) const
```

AST с фрагментами · строки 370–381

```
376 Вызывает ASIO_LEGACY_COMPLETION_HANDLER_CHECK( LegacyCompletionHandler, handler)
377 Операция — type_check
379 Объявляет — detail::non_const_lvalue<LegacyCompletionHandler> handler2(handler);
380 Вызывает self->service_.post(self->impl_, handler2.value)
```

<a id="sym-2078371"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 51 · prototype

```
ASIO_DECL asio::ip::address::address()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2078372"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 54 · prototype

```
ASIO_DECL asio::ip::address::address(const asio::ip::address_v4 & ipv4_address)
```

Комментарий исходника

```
Construct an address from an IPv4 address.
```

<a id="sym-2078373"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 58 · prototype

```
ASIO_DECL asio::ip::address::address(const asio::ip::address_v6 & ipv6_address)
```

Комментарий исходника

```
Construct an address from an IPv6 address.
```

<a id="sym-2078374"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 62 · prototype

```
ASIO_DECL asio::ip::address::address(const address & other)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-2078375"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 65 · prototype

```
ASIO_DECL asio::ip::address::address(address && other)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-2078376"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 68 · prototype

```
ASIO_DECL address & asio::ip::address::operator =(const address & other)
```

Комментарий исходника

```
Assign from another address.
```

<a id="sym-2078377"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 71 · prototype

```
ASIO_DECL address & asio::ip::address::operator =(address && other)
```

Комментарий исходника

```
Move-assign from another address.
```

<a id="sym-2078378"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 74 · prototype

```
ASIO_DECL address & asio::ip::address::operator =(const asio::ip::address_v4 & ipv4_address)
```

Комментарий исходника

```
Assign from an IPv4 address.
```

<a id="sym-2078379"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 78 · prototype

```
ASIO_DECL address & asio::ip::address::operator =(const asio::ip::address_v6 & ipv6_address)
```

Комментарий исходника

```
Assign from an IPv6 address.
```

<a id="sym-2078380"></a>

## asio::ip::address::is_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 82 · function

```
bool asio::ip::address::is_v4() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда ipv4.

AST · строки 82–85

```
84 Возвращает type_ == ipv4
```

<a id="sym-2078381"></a>

## asio::ip::address::is_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 88 · function

```
bool asio::ip::address::is_v6() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда ipv6.

AST · строки 88–91

```
90 Возвращает type_ == ipv6
```

<a id="sym-2078382"></a>

## asio::ip::address::to_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 94 · prototype

```
ASIO_DECL asio::ip::address_v4 asio::ip::address::to_v4() const
```

Комментарий исходника

```
Get the address as an IP version 4 address.
```

<a id="sym-2078383"></a>

## asio::ip::address::to_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 97 · prototype

```
ASIO_DECL asio::ip::address_v6 asio::ip::address::to_v6() const
```

Комментарий исходника

```
Get the address as an IP version 6 address.
```

<a id="sym-2078384"></a>

## asio::ip::address::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 100 · prototype

```
ASIO_DECL std::string asio::ip::address::to_string() const
```

Комментарий исходника

```
Get the address as a string.
```

<a id="sym-2078385"></a>

## asio::ip::address::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 104 · prototype

```
ASIO_DECL std::string asio::ip::address::to_string(asio::error_code & ec) const
```

Комментарий исходника

```
(Deprecated: Use other overload.) Get the address as a string.
```

<a id="sym-2078386"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 109 · prototype

```
address asio::ip::address::from_string(const char * str)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078738)

Комментарий исходника

```
(Deprecated: Use make_address().) Create an address from an IPv4 address
string in dotted decimal form, or from an IPv6 address in hexadecimal
notation.
```

<a id="sym-2078387"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 114 · prototype

```
address asio::ip::address::from_string(const char * str,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078739)

Комментарий исходника

```
(Deprecated: Use make_address().) Create an address from an IPv4 address
string in dotted decimal form, or from an IPv6 address in hexadecimal
notation.
```

<a id="sym-2078388"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 119 · prototype

```
address asio::ip::address::from_string(const std::string & str)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078740)

Комментарий исходника

```
(Deprecated: Use make_address().) Create an address from an IPv4 address
string in dotted decimal form, or from an IPv6 address in hexadecimal
notation.
```

<a id="sym-2078389"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 124 · prototype

```
address asio::ip::address::from_string(const std::string & str,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078741)

Комментарий исходника

```
(Deprecated: Use make_address().) Create an address from an IPv4 address
string in dotted decimal form, or from an IPv6 address in hexadecimal
notation.
```

<a id="sym-2078390"></a>

## asio::ip::address::is_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 129 · prototype

```
ASIO_DECL bool asio::ip::address::is_loopback() const
```

Комментарий исходника

```
Determine whether the address is a loopback address.
```

<a id="sym-2078391"></a>

## asio::ip::address::is_unspecified

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 132 · prototype

```
ASIO_DECL bool asio::ip::address::is_unspecified() const
```

Комментарий исходника

```
Determine whether the address is unspecified.
```

<a id="sym-2078392"></a>

## asio::ip::address::is_multicast

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 135 · prototype

```
ASIO_DECL bool asio::ip::address::is_multicast() const
```

Комментарий исходника

```
Determine whether the address is a multicast address.
```

<a id="sym-2078393"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 142 · function

```
bool asio::ip::operator !=(const address & a1,const address & a2)
```

AST · строки 142–146

```
145 Возвращает !(a1 == a2)
```

<a id="sym-2078394"></a>

## asio::ip::operator >

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 153 · function

```
bool asio::ip::operator >(const address & a1,const address & a2)
```

Результат определяет оператор < для левого операнда a2 и правого операнда a1.

AST · строки 153–157

```
156 Возвращает a2 < a1
```

<a id="sym-2078395"></a>

## asio::ip::operator <=

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 160 · function

```
bool asio::ip::operator <=(const address & a1,const address & a2)
```

AST · строки 160–164

```
163 Возвращает !(a2 < a1)
```

<a id="sym-2078396"></a>

## asio::ip::operator >=

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 167 · function

```
bool asio::ip::operator >=(const address & a1,const address & a2)
```

AST · строки 167–171

```
170 Возвращает !(a1 < a2)
```

<a id="sym-2078397"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 189 · prototype

```
ASIO_DECL address asio::ip::make_address(const char * str)
```

Комментарий исходника

```
@relates address
```

<a id="sym-2078398"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 196 · prototype

```
ASIO_DECL address asio::ip::make_address(const char * str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address
```

<a id="sym-2078399"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 204 · prototype

```
ASIO_DECL address asio::ip::make_address(const std::string & str)
```

Комментарий исходника

```
@relates address
```

<a id="sym-2078400"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 211 · prototype

```
ASIO_DECL address asio::ip::make_address(const std::string & str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address
```

<a id="sym-2078401"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 222 · prototype

```
ASIO_DECL address asio::ip::make_address(string_view str)
```

Комментарий исходника

```
@relates address
```

<a id="sym-2078402"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 229 · prototype

```
ASIO_DECL address asio::ip::make_address(string_view str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address
```

<a id="sym-2078403"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 250 · prototype

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address & addr)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078742)

Комментарий исходника

```
Used to output a human-readable string for a specified address.

@param os The output stream to which the string will be written.

@param addr The address to be written.

@return The output stream.

@relates asio::ip::address
```

<a id="sym-2078404"></a>

## std::hash::operator ()

Source/ThirdParty/asio/1.30.2/asio/ip/address.hpp, строка 263 · function

```
std::size_t std::hash::operator ()(const asio::ip::address & addr) const
```

AST · строки 263–269

```
266 Возвращает addr.is_v4() ? std::hash<asio::ip::address_v4>()(addr.to_v4()) : std::hash<asio::ip::address_v6>()(addr.to_v6())
```

<a id="sym-2078405"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 69 · function

```
asio::ip::address_v4::address_v4()
```

Выполняет присваивание addr_.s_addr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в addr_.s_addr значение 0
```

<a id="sym-2078406"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 83 · prototype

```
ASIO_DECL asio::ip::address_v4::address_v4(const bytes_type & bytes)
```

Комментарий исходника

```
Initialises the @c address_v4 object such that <tt>to_bytes() ==
bytes</tt>.

@throws out_of_range Thrown if any element in @c bytes is not in the range
<tt>0 - 0xFF</tt>. Note that no range checking is required for platforms
where <tt>std::numeric_limits<unsigned char>::max()</tt> is <tt>0xFF</tt>.
```

<a id="sym-2078407"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 89 · prototype

```
ASIO_DECL asio::ip::address_v4::address_v4(uint_type addr)
```

Комментарий исходника

```
Initialises the @c address_v4 object such that <tt>to_uint() == addr</tt>.
```

<a id="sym-2078408"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 92 · function

```
asio::ip::address_v4::address_v4(const address_v4 & other)
```

AST · строки 92–95

```
93 Инициализирует — : addr_(other.addr_)
94 Пустое тело функции.
```

<a id="sym-2078409"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 98 · function

```
asio::ip::address_v4::address_v4(address_v4 && other)
```

AST · строки 98–101

```
99 Инициализирует — : addr_(other.addr_)
100 Пустое тело функции.
```

<a id="sym-2078410"></a>

## asio::ip::address_v4::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 104 · function

```
address_v4 & asio::ip::address_v4::operator =(const address_v4 & other)
```

Границы Ctags · строки 104–108

```
106 Записывает в addr_ значение other.addr_
107 Возвращает *this
```

<a id="sym-2078411"></a>

## asio::ip::address_v4::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 111 · function

```
address_v4 & asio::ip::address_v4::operator =(address_v4 && other)
```

Границы Ctags · строки 111–115

```
113 Записывает в addr_ значение other.addr_
114 Возвращает *this
```

<a id="sym-2078412"></a>

## asio::ip::address_v4::to_bytes

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 118 · prototype

```
ASIO_DECL bytes_type asio::ip::address_v4::to_bytes() const
```

Комментарий исходника

```
Get the address in bytes, in network byte order.
```

<a id="sym-2078413"></a>

## asio::ip::address_v4::to_uint

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 121 · prototype

```
ASIO_DECL uint_type asio::ip::address_v4::to_uint() const
```

Комментарий исходника

```
Get the address as an unsigned integer in host byte order.
```

<a id="sym-2078414"></a>

## asio::ip::address_v4::to_ulong

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 126 · prototype

```
ASIO_DECL unsigned long asio::ip::address_v4::to_ulong() const
```

Комментарий исходника

```
(Deprecated: Use to_uint().) Get the address as an unsigned long in host
byte order.
```

<a id="sym-2078415"></a>

## asio::ip::address_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 130 · prototype

```
ASIO_DECL std::string asio::ip::address_v4::to_string() const
```

Комментарий исходника

```
Get the address as a string in dotted decimal format.
```

<a id="sym-2078416"></a>

## asio::ip::address_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 135 · prototype

```
ASIO_DECL std::string asio::ip::address_v4::to_string(asio::error_code & ec) const
```

Комментарий исходника

```
(Deprecated: Use other overload.) Get the address as a string in dotted
decimal format.
```

<a id="sym-2078417"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 139 · prototype

```
address_v4 asio::ip::address_v4::from_string(const char * str)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078767)

Комментарий исходника

```
(Deprecated: Use make_address_v4().) Create an address from an IP address
string in dotted decimal form.
```

<a id="sym-2078418"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 143 · prototype

```
address_v4 asio::ip::address_v4::from_string(const char * str,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078768)

Комментарий исходника

```
(Deprecated: Use make_address_v4().) Create an address from an IP address
string in dotted decimal form.
```

<a id="sym-2078419"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 148 · prototype

```
address_v4 asio::ip::address_v4::from_string(const std::string & str)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078769)

Комментарий исходника

```
(Deprecated: Use make_address_v4().) Create an address from an IP address
string in dotted decimal form.
```

<a id="sym-2078420"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 152 · prototype

```
address_v4 asio::ip::address_v4::from_string(const std::string & str,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078770)

Комментарий исходника

```
(Deprecated: Use make_address_v4().) Create an address from an IP address
string in dotted decimal form.
```

<a id="sym-2078421"></a>

## asio::ip::address_v4::is_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 164 · prototype

```
ASIO_DECL bool asio::ip::address_v4::is_loopback() const
```

Комментарий исходника

```
This function tests whether the address is in the address block
<tt>127.0.0.0/8</tt>, which corresponds to the address range
<tt>127.0.0.0 - 127.255.255.255</tt>.

@returns <tt>(to_uint() & 0xFF000000) == 0x7F000000</tt>.
```

<a id="sym-2078422"></a>

## asio::ip::address_v4::is_unspecified

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 173 · prototype

```
ASIO_DECL bool asio::ip::address_v4::is_unspecified() const
```

Комментарий исходника

```
This function tests whether the address is the unspecified address
<tt>0.0.0.0</tt>.

@returns <tt>to_uint() == 0</tt>.
```

<a id="sym-2078423"></a>

## asio::ip::address_v4::is_class_a

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 178 · prototype

```
ASIO_DECL bool asio::ip::address_v4::is_class_a() const
```

Комментарий исходника

```
(Deprecated: Use network_v4 class.) Determine whether the address is a
class A address.
```

<a id="sym-2078424"></a>

## asio::ip::address_v4::is_class_b

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 182 · prototype

```
ASIO_DECL bool asio::ip::address_v4::is_class_b() const
```

Комментарий исходника

```
(Deprecated: Use network_v4 class.) Determine whether the address is a
class B address.
```

<a id="sym-2078425"></a>

## asio::ip::address_v4::is_class_c

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 186 · prototype

```
ASIO_DECL bool asio::ip::address_v4::is_class_c() const
```

Комментарий исходника

```
(Deprecated: Use network_v4 class.) Determine whether the address is a
class C address.
```

<a id="sym-2078426"></a>

## asio::ip::address_v4::is_multicast

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 197 · prototype

```
ASIO_DECL bool asio::ip::address_v4::is_multicast() const
```

Комментарий исходника

```
This function tests whether the address is in the multicast address block
<tt>224.0.0.0/4</tt>, which corresponds to the address range
<tt>224.0.0.0 - 239.255.255.255</tt>.

@returns <tt>(to_uint() & 0xF0000000) == 0xE0000000</tt>.
```

<a id="sym-2078427"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 200 · function

```
bool asio::ip::operator ==(const address_v4 & a1,const address_v4 & a2)
```

Результат определяет оператор == для левого операнда a1.addr_.s_addr и правого операнда a2.addr_.s_addr.

AST · строки 200–204

```
203 Возвращает a1.addr_.s_addr == a2.addr_.s_addr
```

<a id="sym-2078428"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 207 · function

```
bool asio::ip::operator !=(const address_v4 & a1,const address_v4 & a2)
```

Результат определяет оператор != для левого операнда a1.addr_.s_addr и правого операнда a2.addr_.s_addr.

AST · строки 207–211

```
210 Возвращает a1.addr_.s_addr != a2.addr_.s_addr
```

<a id="sym-2078429"></a>

## asio::ip::operator <

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 219 · function

```
bool asio::ip::operator <(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 219–223

```
222 Возвращает a1.to_uint() < a2.to_uint()
```

<a id="sym-2078430"></a>

## asio::ip::operator >

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 231 · function

```
bool asio::ip::operator >(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 231–235

```
234 Возвращает a1.to_uint() > a2.to_uint()
```

<a id="sym-2078431"></a>

## asio::ip::operator <=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 243 · function

```
bool asio::ip::operator <=(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 243–247

```
246 Возвращает a1.to_uint() <= a2.to_uint()
```

<a id="sym-2078432"></a>

## asio::ip::operator >=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 255 · function

```
bool asio::ip::operator >=(const address_v4 & a1,const address_v4 & a2)
```

AST · строки 255–259

```
258 Возвращает a1.to_uint() >= a2.to_uint()
```

<a id="sym-2078433"></a>

## asio::ip::address_v4::any

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 268 · function

```
address_v4 asio::ip::address_v4::any()
```

Возвращает результат address_v4 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает address_v4()
```

<a id="sym-2078434"></a>

## asio::ip::address_v4::loopback

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 280 · function

```
address_v4 asio::ip::address_v4::loopback()
```

Возвращает результат address_v4 с аргументами 0x7F000001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает address_v4(0x7F000001)
```

<a id="sym-2078435"></a>

## asio::ip::address_v4::broadcast

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 292 · function

```
address_v4 asio::ip::address_v4::broadcast()
```

Возвращает результат address_v4 с аргументами 0xFFFFFFFF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает address_v4(0xFFFFFFFF)
```

<a id="sym-2078436"></a>

## asio::ip::address_v4::broadcast

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 301 · prototype

```
ASIO_DECL address_v4 asio::ip::address_v4::broadcast(const address_v4 & addr,const address_v4 & mask)
```

Комментарий исходника

```
(Deprecated: Use network_v4 class.) Obtain an address object that
represents the broadcast address that corresponds to the specified
address and netmask.
```

<a id="sym-2078437"></a>

## asio::ip::address_v4::netmask

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 306 · prototype

```
ASIO_DECL address_v4 asio::ip::address_v4::netmask(const address_v4 & addr)
```

Комментарий исходника

```
(Deprecated: Use network_v4 class.) Obtain the netmask that corresponds
to the address, based on its address class.
```

<a id="sym-2078438"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 318 · function

```
address_v4 asio::ip::make_address_v4(const address_v4::bytes_type & bytes)
```

Возвращает результат address_v4 с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает address_v4(bytes)
```

<a id="sym-2078439"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 327 · function

```
address_v4 asio::ip::make_address_v4(address_v4::uint_type addr)
```

Возвращает результат address_v4 с аргументами addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает address_v4(addr)
```

<a id="sym-2078440"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 336 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(const char * str)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078441"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 342 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(const char * str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078442"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 349 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(const std::string & str)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078443"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 355 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(const std::string & str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078444"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 365 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(string_view str)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078445"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 371 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(string_view str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078446"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 392 · prototype

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v4 & addr)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078771)

Комментарий исходника

```
Used to output a human-readable string for a specified address.

@param os The output stream to which the string will be written.

@param addr The address to be written.

@return The output stream.

@relates asio::ip::address_v4
```

<a id="sym-2078447"></a>

## std::hash::operator ()

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4.hpp, строка 405 · function

```
std::size_t std::hash::operator ()(const asio::ip::address_v4 & addr) const
```

AST · строки 405–409

```
408 Возвращает std::hash<unsigned int>()(addr.to_uint())
```

<a id="sym-2078448"></a>

## asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 56 · function

```
asio::ip::basic_address_iterator::basic_address_iterator(const address_v4 & addr)
```

AST · строки 56–59

```
57 Инициализирует — : address_(addr)
58 Пустое тело функции.
```

<a id="sym-2078449"></a>

## asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 62 · function

```
asio::ip::basic_address_iterator::basic_address_iterator(const basic_address_iterator & other)
```

AST · строки 62–65

```
63 Инициализирует — : address_(other.address_)
64 Пустое тело функции.
```

<a id="sym-2078450"></a>

## asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 68 · function

```
asio::ip::basic_address_iterator::basic_address_iterator(basic_address_iterator && other)
```

AST · строки 68–71

```
69 Инициализирует — : address_(static_cast<address_v4&&>(other.address_))
70 Пустое тело функции.
```

<a id="sym-2078451"></a>

## asio::ip::basic_address_iterator::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 74 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator =(const basic_address_iterator & other)
```

Границы Ctags · строки 74–79

```
77 Записывает в address_ значение other.address_
78 Возвращает *this
```

<a id="sym-2078452"></a>

## asio::ip::basic_address_iterator::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 82 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator =(basic_address_iterator && other)
```

Границы Ctags · строки 82–86

```
84 Записывает в address_ значение static_cast<address_v4&&>(other.address_)
85 Возвращает *this
```

<a id="sym-2078453"></a>

## asio::ip::basic_address_iterator::operator *

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 89 · function

```
const address_v4 & asio::ip::basic_address_iterator::operator *() const
```

Границы Ctags · строки 89–92

```
91 Возвращает address_
```

<a id="sym-2078454"></a>

## asio::ip::basic_address_iterator::operator ->

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 95 · function

```
const address_v4 * asio::ip::basic_address_iterator::operator ->() const
```

Применяет унарный оператор & к address_ и возвращает результат.

AST · строки 95–98

```
97 Возвращает &address_
```

<a id="sym-2078455"></a>

## asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 101 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator ++()
```

Границы Ctags · строки 101–105

```
103 Записывает в address_ значение address_v4((address_.to_uint() + 1) & 0xFFFFFFFF)
104 Возвращает *this
```

<a id="sym-2078456"></a>

## asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 108 · function

```
basic_address_iterator asio::ip::basic_address_iterator::operator ++(int)
```

AST · строки 108–113

```
110 Объявляет — basic_address_iterator tmp(*this);
111 Операция — ++*this
112 Возвращает tmp
```

<a id="sym-2078457"></a>

## asio::ip::basic_address_iterator::operator --

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 116 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator --()
```

Границы Ctags · строки 116–120

```
118 Записывает в address_ значение address_v4((address_.to_uint() - 1) & 0xFFFFFFFF)
119 Возвращает *this
```

<a id="sym-2078458"></a>

## asio::ip::basic_address_iterator::operator --

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 123 · function

```
basic_address_iterator asio::ip::basic_address_iterator::operator --(int)
```

AST · строки 123–128

```
125 Объявляет — basic_address_iterator tmp(*this);
126 Операция — --*this
127 Возвращает tmp
```

<a id="sym-2078459"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 131 · function

```
bool asio::ip::operator ==(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор == для левого операнда a.address_ и правого операнда b.address_.

AST · строки 131–135

```
134 Возвращает a.address_ == b.address_
```

<a id="sym-2078460"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_iterator.hpp, строка 138 · function

```
bool asio::ip::operator !=(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор != для левого операнда a.address_ и правого операнда b.address_.

AST · строки 138–142

```
141 Возвращает a.address_ != b.address_
```

<a id="sym-2078461"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 41 · function

```
asio::ip::basic_address_range::basic_address_range()
```

AST · строки 41–45

```
42 Инициализирует — : begin_(address_v4()), end_(address_v4())
44 Пустое тело функции.
```

<a id="sym-2078462"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 48 · function

```
asio::ip::basic_address_range::basic_address_range(const iterator & first,const iterator & last)
```

AST · строки 48–53

```
50 Инициализирует — : begin_(first), end_(last)
52 Пустое тело функции.
```

<a id="sym-2078463"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 56 · function

```
asio::ip::basic_address_range::basic_address_range(const basic_address_range & other)
```

AST · строки 56–60

```
57 Инициализирует — : begin_(other.begin_), end_(other.end_)
59 Пустое тело функции.
```

<a id="sym-2078464"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 63 · function

```
asio::ip::basic_address_range::basic_address_range(basic_address_range && other)
```

AST · строки 63–67

```
64 Инициализирует — : begin_(static_cast<iterator&&>(other.begin_)), end_(static_cast<iterator&&>(other.end_))
66 Пустое тело функции.
```

<a id="sym-2078465"></a>

## asio::ip::basic_address_range::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 70 · function

```
basic_address_range & asio::ip::basic_address_range::operator =(const basic_address_range & other)
```

Границы Ctags · строки 70–75

```
72 Записывает в begin_ значение other.begin_
73 Записывает в end_ значение other.end_
74 Возвращает *this
```

<a id="sym-2078466"></a>

## asio::ip::basic_address_range::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 78 · function

```
basic_address_range & asio::ip::basic_address_range::operator =(basic_address_range && other)
```

Границы Ctags · строки 78–83

```
80 Записывает в begin_ значение static_cast<iterator&&>(other.begin_)
81 Записывает в end_ значение static_cast<iterator&&>(other.end_)
82 Возвращает *this
```

<a id="sym-2078467"></a>

## asio::ip::basic_address_range::begin

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 86 · function

```
iterator asio::ip::basic_address_range::begin() const
```

AST · строки 86–89

```
88 Возвращает begin_
```

<a id="sym-2078468"></a>

## asio::ip::basic_address_range::end

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 92 · function

```
iterator asio::ip::basic_address_range::end() const
```

AST · строки 92–95

```
94 Возвращает end_
```

<a id="sym-2078469"></a>

## asio::ip::basic_address_range::empty

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 98 · function

```
bool asio::ip::basic_address_range::empty() const
```

AST · строки 98–101

```
100 Возвращает size() == 0
```

<a id="sym-2078470"></a>

## asio::ip::basic_address_range::size

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 104 · function

```
std::size_t asio::ip::basic_address_range::size() const
```

AST · строки 104–107

```
106 Возвращает end_->to_uint() - begin_->to_uint()
```

<a id="sym-2078471"></a>

## asio::ip::basic_address_range::find

Source/ThirdParty/asio/1.30.2/asio/ip/address_v4_range.hpp, строка 110 · function

```
iterator asio::ip::basic_address_range::find(const address_v4 & addr) const
```

AST · строки 110–113

```
112 Возвращает addr >= *begin_ && addr < *end_ ? iterator(addr) : end_
```

<a id="sym-2078472"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 72 · prototype

```
ASIO_DECL asio::ip::address_v6::address_v6()
```

Комментарий исходника

```
Initialises the @c address_v6 object such that:
@li <tt>to_bytes()</tt> yields <tt>{0, 0, ..., 0}</tt>; and
@li <tt>scope_id() == 0</tt>.
```

<a id="sym-2078473"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 84 · prototype

```
ASIO_DECL asio::ip::address_v6::address_v6(const bytes_type & bytes,scope_id_type scope_id=0)
```

Комментарий исходника

```
Initialises the @c address_v6 object such that:
@li <tt>to_bytes() == bytes</tt>; and
@li <tt>this->scope_id() == scope_id</tt>.

@throws out_of_range Thrown if any element in @c bytes is not in the range
<tt>0 - 0xFF</tt>. Note that no range checking is required for platforms
where <tt>std::numeric_limits<unsigned char>::max()</tt> is <tt>0xFF</tt>.
```

<a id="sym-2078474"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 88 · prototype

```
ASIO_DECL asio::ip::address_v6::address_v6(const address_v6 & other)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-2078475"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 91 · prototype

```
ASIO_DECL asio::ip::address_v6::address_v6(address_v6 && other)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-2078476"></a>

## asio::ip::address_v6::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 94 · prototype

```
ASIO_DECL address_v6 & asio::ip::address_v6::operator =(const address_v6 & other)
```

Комментарий исходника

```
Assign from another address.
```

<a id="sym-2078477"></a>

## asio::ip::address_v6::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 98 · prototype

```
ASIO_DECL address_v6 & asio::ip::address_v6::operator =(address_v6 && other)
```

Комментарий исходника

```
Move-assign from another address.
```

<a id="sym-2078478"></a>

## asio::ip::address_v6::scope_id

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 104 · function

```
scope_id_type asio::ip::address_v6::scope_id() const
```

AST · строки 104–107

```
106 Возвращает scope_id_
```

<a id="sym-2078479"></a>

## asio::ip::address_v6::scope_id

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 115 · function

```
void asio::ip::address_v6::scope_id(scope_id_type id)
```

Выполняет присваивание scope_id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в scope_id_ значение id
```

<a id="sym-2078480"></a>

## asio::ip::address_v6::to_bytes

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 121 · prototype

```
ASIO_DECL bytes_type asio::ip::address_v6::to_bytes() const
```

Комментарий исходника

```
Get the address in bytes, in network byte order.
```

<a id="sym-2078481"></a>

## asio::ip::address_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 124 · prototype

```
ASIO_DECL std::string asio::ip::address_v6::to_string() const
```

Комментарий исходника

```
Get the address as a string.
```

<a id="sym-2078482"></a>

## asio::ip::address_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 128 · prototype

```
ASIO_DECL std::string asio::ip::address_v6::to_string(asio::error_code & ec) const
```

Комментарий исходника

```
(Deprecated: Use other overload.) Get the address as a string.
```

<a id="sym-2078483"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 132 · prototype

```
address_v6 asio::ip::address_v6::from_string(const char * str)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078793)

Комментарий исходника

```
(Deprecated: Use make_address_v6().) Create an IPv6 address from an IP
address string.
```

<a id="sym-2078484"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 136 · prototype

```
address_v6 asio::ip::address_v6::from_string(const char * str,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078794)

Комментарий исходника

```
(Deprecated: Use make_address_v6().) Create an IPv6 address from an IP
address string.
```

<a id="sym-2078485"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 141 · prototype

```
address_v6 asio::ip::address_v6::from_string(const std::string & str)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078795)

Комментарий исходника

```
(Deprecated: Use make_address_v6().) Create an IPv6 address from an IP
address string.
```

<a id="sym-2078486"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 145 · prototype

```
address_v6 asio::ip::address_v6::from_string(const std::string & str,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078796)

Комментарий исходника

```
(Deprecated: Use make_address_v6().) Create an IPv6 address from an IP
address string.
```

<a id="sym-2078487"></a>

## asio::ip::address_v6::to_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 150 · prototype

```
ASIO_DECL address_v4 asio::ip::address_v6::to_v4() const
```

Комментарий исходника

```
(Deprecated: Use make_address_v4().) Converts an IPv4-mapped or
IPv4-compatible address to an IPv4 address.
```

<a id="sym-2078488"></a>

## asio::ip::address_v6::is_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 158 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_loopback() const
```

Комментарий исходника

```
This function tests whether the address is the loopback address
<tt>::1</tt>.
```

<a id="sym-2078489"></a>

## asio::ip::address_v6::is_unspecified

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 165 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_unspecified() const
```

Комментарий исходника

```
This function tests whether the address is the loopback address
<tt>::</tt>.
```

<a id="sym-2078490"></a>

## asio::ip::address_v6::is_link_local

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 168 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_link_local() const
```

Комментарий исходника

```
Determine whether the address is link local.
```

<a id="sym-2078491"></a>

## asio::ip::address_v6::is_site_local

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 171 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_site_local() const
```

Комментарий исходника

```
Determine whether the address is site local.
```

<a id="sym-2078492"></a>

## asio::ip::address_v6::is_v4_mapped

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 174 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_v4_mapped() const
```

Комментарий исходника

```
Determine whether the address is a mapped IPv4 address.
```

<a id="sym-2078493"></a>

## asio::ip::address_v6::is_v4_compatible

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 179 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_v4_compatible() const
```

Комментарий исходника

```
(Deprecated: No replacement.) Determine whether the address is an
IPv4-compatible address.
```

<a id="sym-2078494"></a>

## asio::ip::address_v6::is_multicast

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 183 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_multicast() const
```

Комментарий исходника

```
Determine whether the address is a multicast address.
```

<a id="sym-2078495"></a>

## asio::ip::address_v6::is_multicast_global

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 186 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_multicast_global() const
```

Комментарий исходника

```
Determine whether the address is a global multicast address.
```

<a id="sym-2078496"></a>

## asio::ip::address_v6::is_multicast_link_local

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 189 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_multicast_link_local() const
```

Комментарий исходника

```
Determine whether the address is a link-local multicast address.
```

<a id="sym-2078497"></a>

## asio::ip::address_v6::is_multicast_node_local

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 192 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_multicast_node_local() const
```

Комментарий исходника

```
Determine whether the address is a node-local multicast address.
```

<a id="sym-2078498"></a>

## asio::ip::address_v6::is_multicast_org_local

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 195 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_multicast_org_local() const
```

Комментарий исходника

```
Determine whether the address is a org-local multicast address.
```

<a id="sym-2078499"></a>

## asio::ip::address_v6::is_multicast_site_local

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 198 · prototype

```
ASIO_DECL bool asio::ip::address_v6::is_multicast_site_local() const
```

Комментарий исходника

```
Determine whether the address is a site-local multicast address.
```

<a id="sym-2078500"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 205 · function

```
bool asio::ip::operator !=(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 205–209

```
208 Возвращает !(a1 == a2)
```

<a id="sym-2078501"></a>

## asio::ip::operator >

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 216 · function

```
bool asio::ip::operator >(const address_v6 & a1,const address_v6 & a2)
```

Результат определяет оператор < для левого операнда a2 и правого операнда a1.

AST · строки 216–220

```
219 Возвращает a2 < a1
```

<a id="sym-2078502"></a>

## asio::ip::operator <=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 223 · function

```
bool asio::ip::operator <=(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 223–227

```
226 Возвращает !(a2 < a1)
```

<a id="sym-2078503"></a>

## asio::ip::operator >=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 230 · function

```
bool asio::ip::operator >=(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 230–234

```
233 Возвращает !(a1 < a2)
```

<a id="sym-2078504"></a>

## asio::ip::address_v6::any

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 243 · function

```
address_v6 asio::ip::address_v6::any()
```

Возвращает результат address_v6 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает address_v6()
```

<a id="sym-2078505"></a>

## asio::ip::address_v6::loopback

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 253 · prototype

```
ASIO_DECL address_v6 asio::ip::address_v6::loopback()
```

Комментарий исходника

```
This function returns an address that represents the well-known loopback
address <tt>::1</tt>.
```

<a id="sym-2078506"></a>

## asio::ip::address_v6::v4_mapped

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 257 · prototype

```
ASIO_DECL address_v6 asio::ip::address_v6::v4_mapped(const address_v4 & addr)
```

Комментарий исходника

```
(Deprecated: Use make_address_v6().) Create an IPv4-mapped IPv6 address.
```

<a id="sym-2078507"></a>

## asio::ip::address_v6::v4_compatible

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 260 · prototype

```
ASIO_DECL address_v6 asio::ip::address_v6::v4_compatible(const address_v4 & addr)
```

Комментарий исходника

```
(Deprecated: No replacement.) Create an IPv4-compatible IPv6 address.
```

<a id="sym-2078508"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 277 · function

```
address_v6 asio::ip::make_address_v6(const address_v6::bytes_type & bytes,scope_id_type scope_id=0)
```

Возвращает результат address_v6 с аргументами bytes, scope_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–281

```
280 Возвращает address_v6(bytes, scope_id)
```

<a id="sym-2078509"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 287 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(const char * str)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078510"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 293 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(const char * str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078511"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 300 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(const std::string & str)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078512"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 306 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(const std::string & str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078513"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 316 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(string_view str)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078514"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 322 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(string_view str,asio::error_code & ec)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078515"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 336 · prototype

```
ASIO_DECL address_v4 asio::ip::make_address_v4(v4_mapped_t,const address_v6 & v6_addr)
```

Комментарий исходника

```
@relates address_v4
```

<a id="sym-2078516"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 343 · prototype

```
ASIO_DECL address_v6 asio::ip::make_address_v6(v4_mapped_t,const address_v4 & v4_addr)
```

Комментарий исходника

```
@relates address_v6
```

<a id="sym-2078517"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 361 · prototype

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v6 & addr)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078797)

Комментарий исходника

```
Used to output a human-readable string for a specified address.

@param os The output stream to which the string will be written.

@param addr The address to be written.

@return The output stream.

@relates asio::ip::address_v6
```

<a id="sym-2078518"></a>

## std::hash::operator ()

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 374 · function

```
std::size_t std::hash::operator ()(const asio::ip::address_v6 & addr) const
```

AST · строки 374–384

```
377 Объявляет — const asio::ip::address_v6::bytes_type bytes = addr.to_bytes();
378 Объявляет — std::size_t result = static_cast<std::size_t>(addr.scope_id());
379 Вызывает combine_4_bytes(result, &bytes[0])
380 Вызывает combine_4_bytes(result, &bytes[4])
381 Вызывает combine_4_bytes(result, &bytes[8])
382 Вызывает combine_4_bytes(result, &bytes[12])
383 Возвращает result
```

<a id="sym-2078519"></a>

## std::hash::combine_4_bytes

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6.hpp, строка 387 · function

```
void std::hash::combine_4_bytes(std::size_t & seed,const unsigned char * bytes)
```

AST · строки 387–395

```
389 Объявляет — const std::size_t bytes_hash = (static_cast<std::size_t>(bytes[0]) << 24) | (static_cast<std::size_t>(bytes[1]) << 16) | (static_cast<std::size_t>(bytes[2]) << 8) | (static_cast<std::size_t>(bytes[3]));
394 Обновляет seed операцией ^= с bytes_hash + 0x9e3779b9 + (seed << 6) + (seed >> 2)
```

<a id="sym-2078520"></a>

## asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 57 · function

```
asio::ip::basic_address_iterator::basic_address_iterator(const address_v6 & addr)
```

AST · строки 57–60

```
58 Инициализирует — : address_(addr)
59 Пустое тело функции.
```

<a id="sym-2078521"></a>

## asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 63 · function

```
asio::ip::basic_address_iterator::basic_address_iterator(const basic_address_iterator & other)
```

AST · строки 63–67

```
65 Инициализирует — : address_(other.address_)
66 Пустое тело функции.
```

<a id="sym-2078522"></a>

## asio::ip::basic_address_iterator::basic_address_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 70 · function

```
asio::ip::basic_address_iterator::basic_address_iterator(basic_address_iterator && other)
```

AST · строки 70–73

```
71 Инициализирует — : address_(static_cast<address_v6&&>(other.address_))
72 Пустое тело функции.
```

<a id="sym-2078523"></a>

## asio::ip::basic_address_iterator::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 76 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator =(const basic_address_iterator & other)
```

Границы Ctags · строки 76–81

```
79 Записывает в address_ значение other.address_
80 Возвращает *this
```

<a id="sym-2078524"></a>

## asio::ip::basic_address_iterator::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 84 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator =(basic_address_iterator && other)
```

Границы Ctags · строки 84–88

```
86 Записывает в address_ значение static_cast<address_v6&&>(other.address_)
87 Возвращает *this
```

<a id="sym-2078525"></a>

## asio::ip::basic_address_iterator::operator *

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 91 · function

```
const address_v6 & asio::ip::basic_address_iterator::operator *() const
```

Границы Ctags · строки 91–94

```
93 Возвращает address_
```

<a id="sym-2078526"></a>

## asio::ip::basic_address_iterator::operator ->

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 97 · function

```
const address_v6 * asio::ip::basic_address_iterator::operator ->() const
```

Применяет унарный оператор & к address_ и возвращает результат.

AST · строки 97–100

```
99 Возвращает &address_
```

<a id="sym-2078527"></a>

## asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 103 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator ++()
```

Границы Ctags · строки 103–117

```
105 Цикл — for (int i = 15; i >= 0; --i)
107   Если (address_.addr_.s6_addr[i] < 0xFF)
109     Операция — ++address_.addr_.s6_addr[i]
110     Выходит из ближайшего цикла или switch — break;
113   Записывает в address_.addr_.s6_addr[i] значение 0
116 Возвращает *this
```

<a id="sym-2078528"></a>

## asio::ip::basic_address_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 120 · function

```
basic_address_iterator asio::ip::basic_address_iterator::operator ++(int)
```

AST · строки 120–125

```
122 Объявляет — basic_address_iterator tmp(*this);
123 Операция — ++*this
124 Возвращает tmp
```

<a id="sym-2078529"></a>

## asio::ip::basic_address_iterator::operator --

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 128 · function

```
basic_address_iterator & asio::ip::basic_address_iterator::operator --()
```

Границы Ctags · строки 128–142

```
130 Цикл — for (int i = 15; i >= 0; --i)
132   Если (address_.addr_.s6_addr[i] > 0)
134     Операция — --address_.addr_.s6_addr[i]
135     Выходит из ближайшего цикла или switch — break;
138   Записывает в address_.addr_.s6_addr[i] значение 0xFF
141 Возвращает *this
```

<a id="sym-2078530"></a>

## asio::ip::basic_address_iterator::operator --

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 145 · function

```
basic_address_iterator asio::ip::basic_address_iterator::operator --(int)
```

AST · строки 145–150

```
147 Объявляет — basic_address_iterator tmp(*this);
148 Операция — --*this
149 Возвращает tmp
```

<a id="sym-2078531"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 153 · function

```
bool asio::ip::operator ==(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор == для левого операнда a.address_ и правого операнда b.address_.

AST · строки 153–157

```
156 Возвращает a.address_ == b.address_
```

<a id="sym-2078532"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_iterator.hpp, строка 160 · function

```
bool asio::ip::operator !=(const basic_address_iterator & a,const basic_address_iterator & b)
```

Результат определяет оператор != для левого операнда a.address_ и правого операнда b.address_.

AST · строки 160–164

```
163 Возвращает a.address_ != b.address_
```

<a id="sym-2078533"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 42 · function

```
asio::ip::basic_address_range::basic_address_range()
```

AST · строки 42–46

```
43 Инициализирует — : begin_(address_v6()), end_(address_v6())
45 Пустое тело функции.
```

<a id="sym-2078534"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 49 · function

```
asio::ip::basic_address_range::basic_address_range(const iterator & first,const iterator & last)
```

AST · строки 49–54

```
51 Инициализирует — : begin_(first), end_(last)
53 Пустое тело функции.
```

<a id="sym-2078535"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 57 · function

```
asio::ip::basic_address_range::basic_address_range(const basic_address_range & other)
```

AST · строки 57–61

```
58 Инициализирует — : begin_(other.begin_), end_(other.end_)
60 Пустое тело функции.
```

<a id="sym-2078536"></a>

## asio::ip::basic_address_range::basic_address_range

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 64 · function

```
asio::ip::basic_address_range::basic_address_range(basic_address_range && other)
```

AST · строки 64–68

```
65 Инициализирует — : begin_(static_cast<iterator&&>(other.begin_)), end_(static_cast<iterator&&>(other.end_))
67 Пустое тело функции.
```

<a id="sym-2078537"></a>

## asio::ip::basic_address_range::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 71 · function

```
basic_address_range & asio::ip::basic_address_range::operator =(const basic_address_range & other)
```

Границы Ctags · строки 71–77

```
74 Записывает в begin_ значение other.begin_
75 Записывает в end_ значение other.end_
76 Возвращает *this
```

<a id="sym-2078538"></a>

## asio::ip::basic_address_range::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 80 · function

```
basic_address_range & asio::ip::basic_address_range::operator =(basic_address_range && other)
```

Границы Ctags · строки 80–85

```
82 Записывает в begin_ значение static_cast<iterator&&>(other.begin_)
83 Записывает в end_ значение static_cast<iterator&&>(other.end_)
84 Возвращает *this
```

<a id="sym-2078539"></a>

## asio::ip::basic_address_range::begin

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 88 · function

```
iterator asio::ip::basic_address_range::begin() const
```

AST · строки 88–91

```
90 Возвращает begin_
```

<a id="sym-2078540"></a>

## asio::ip::basic_address_range::end

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 94 · function

```
iterator asio::ip::basic_address_range::end() const
```

AST · строки 94–97

```
96 Возвращает end_
```

<a id="sym-2078541"></a>

## asio::ip::basic_address_range::empty

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 100 · function

```
bool asio::ip::basic_address_range::empty() const
```

Результат определяет оператор == для левого операнда begin_ и правого операнда end_.

AST · строки 100–103

```
102 Возвращает begin_ == end_
```

<a id="sym-2078542"></a>

## asio::ip::basic_address_range::find

Source/ThirdParty/asio/1.30.2/asio/ip/address_v6_range.hpp, строка 106 · function

```
iterator asio::ip::basic_address_range::find(const address_v6 & addr) const
```

AST · строки 106–109

```
108 Возвращает addr >= *begin_ && addr < *end_ ? iterator(addr) : end_
```

<a id="sym-2078543"></a>

## asio::ip::bad_address_cast::bad_address_cast

Source/ThirdParty/asio/1.30.2/asio/ip/bad_address_cast.hpp, строка 36 · function

```
asio::ip::bad_address_cast::bad_address_cast()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2078544"></a>

## asio::ip::bad_address_cast::bad_address_cast

Source/ThirdParty/asio/1.30.2/asio/ip/bad_address_cast.hpp, строка 39 · function

```
asio::ip::bad_address_cast::bad_address_cast(const bad_address_cast & other)
```

Границы Ctags · строки 39–46

```
45 Пустое тело функции.
```

<a id="sym-2078545"></a>

## asio::ip::bad_address_cast::~bad_address_cast

Source/ThirdParty/asio/1.30.2/asio/ip/bad_address_cast.hpp, строка 49 · function

```
asio::ip::bad_address_cast::~bad_address_cast()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-2078546"></a>

## asio::ip::bad_address_cast::what

Source/ThirdParty/asio/1.30.2/asio/ip/bad_address_cast.hpp, строка 52 · function

```
const char * asio::ip::bad_address_cast::what() const
```

AST · строки 52–55

```
54 Возвращает "bad address cast"
```

<a id="sym-2078547"></a>

## asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 64 · function

```
asio::ip::basic_endpoint::basic_endpoint()
```

AST · строки 64–67

```
65 Инициализирует — : impl_()
66 Пустое тело функции.
```

<a id="sym-2078548"></a>

## asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 85 · function

```
asio::ip::basic_endpoint::basic_endpoint(const InternetProtocol & internet_protocol,port_type port_num)
```

AST · строки 85–89

```
87 Инициализирует — : impl_(internet_protocol.family(), port_num)
88 Пустое тело функции.
```

<a id="sym-2078549"></a>

## asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 94 · function

```
asio::ip::basic_endpoint::basic_endpoint(const asio::ip::address & addr,port_type port_num)
```

AST · строки 94–98

```
96 Инициализирует — : impl_(addr, port_num)
97 Пустое тело функции.
```

<a id="sym-2078550"></a>

## asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 101 · function

```
asio::ip::basic_endpoint::basic_endpoint(const basic_endpoint & other)
```

AST · строки 101–104

```
102 Инициализирует — : impl_(other.impl_)
103 Пустое тело функции.
```

<a id="sym-2078551"></a>

## asio::ip::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 107 · function

```
asio::ip::basic_endpoint::basic_endpoint(basic_endpoint && other)
```

AST · строки 107–110

```
108 Инициализирует — : impl_(other.impl_)
109 Пустое тело функции.
```

<a id="sym-2078552"></a>

## asio::ip::basic_endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 113 · function

```
basic_endpoint & asio::ip::basic_endpoint::operator =(const basic_endpoint & other)
```

Границы Ctags · строки 113–117

```
115 Записывает в impl_ значение other.impl_
116 Возвращает *this
```

<a id="sym-2078553"></a>

## asio::ip::basic_endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 120 · function

```
basic_endpoint & asio::ip::basic_endpoint::operator =(basic_endpoint && other)
```

Границы Ctags · строки 120–124

```
122 Записывает в impl_ значение other.impl_
123 Возвращает *this
```

<a id="sym-2078554"></a>

## asio::ip::basic_endpoint::protocol

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 127 · function

```
protocol_type asio::ip::basic_endpoint::protocol() const
```

AST · строки 127–132

```
129 Если (impl_.is_v4())
130   Возвращает InternetProtocol::v4()
131 Возвращает InternetProtocol::v6()
```

<a id="sym-2078555"></a>

## asio::ip::basic_endpoint::data

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 135 · function

```
data_type * asio::ip::basic_endpoint::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает impl_.data()
```

<a id="sym-2078556"></a>

## asio::ip::basic_endpoint::data

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 141 · function

```
const data_type * asio::ip::basic_endpoint::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает impl_.data()
```

<a id="sym-2078557"></a>

## asio::ip::basic_endpoint::size

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 147 · function

```
std::size_t asio::ip::basic_endpoint::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает impl_.size()
```

<a id="sym-2078558"></a>

## asio::ip::basic_endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 153 · function

```
void asio::ip::basic_endpoint::resize(std::size_t new_size)
```

Передаёт управление impl_.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает impl_.resize(new_size)
```

<a id="sym-2078559"></a>

## asio::ip::basic_endpoint::capacity

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 159 · function

```
std::size_t asio::ip::basic_endpoint::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает impl_.capacity()
```

<a id="sym-2078560"></a>

## asio::ip::basic_endpoint::port

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 166 · function

```
port_type asio::ip::basic_endpoint::port() const
```

Возвращает результат impl_.port без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает impl_.port()
```

<a id="sym-2078561"></a>

## asio::ip::basic_endpoint::port

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 173 · function

```
void asio::ip::basic_endpoint::port(port_type port_num)
```

Передаёт управление impl_.port с аргументами port_num. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает impl_.port(port_num)
```

<a id="sym-2078562"></a>

## asio::ip::basic_endpoint::address

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 179 · function

```
asio::ip::address asio::ip::basic_endpoint::address() const
```

Возвращает результат impl_.address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает impl_.address()
```

<a id="sym-2078563"></a>

## asio::ip::basic_endpoint::address

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 185 · function

```
void asio::ip::basic_endpoint::address(const asio::ip::address & addr)
```

Передаёт управление impl_.address с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает impl_.address(addr)
```

<a id="sym-2078564"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 191 · function

```
bool asio::ip::operator ==(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

Результат определяет оператор == для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 191–195

```
194 Возвращает e1.impl_ == e2.impl_
```

<a id="sym-2078565"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 198 · function

```
bool asio::ip::operator !=(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

AST · строки 198–202

```
201 Возвращает !(e1 == e2)
```

<a id="sym-2078566"></a>

## asio::ip::operator <

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 205 · function

```
bool asio::ip::operator <(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

Результат определяет оператор < для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 205–209

```
208 Возвращает e1.impl_ < e2.impl_
```

<a id="sym-2078567"></a>

## asio::ip::operator >

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 212 · function

```
bool asio::ip::operator >(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

Результат определяет оператор < для левого операнда e2.impl_ и правого операнда e1.impl_.

AST · строки 212–216

```
215 Возвращает e2.impl_ < e1.impl_
```

<a id="sym-2078568"></a>

## asio::ip::operator <=

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 219 · function

```
bool asio::ip::operator <=(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

AST · строки 219–223

```
222 Возвращает !(e2 < e1)
```

<a id="sym-2078569"></a>

## asio::ip::operator >=

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 226 · function

```
bool asio::ip::operator >=(const basic_endpoint<InternetProtocol> & e1,const basic_endpoint<InternetProtocol> & e2)
```

AST · строки 226–230

```
229 Возвращает !(e1 < e2)
```

<a id="sym-2078570"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 252 · prototype

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const basic_endpoint<InternetProtocol> & endpoint)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078833)

Комментарий исходника

```
Used to output a human-readable string for a specified endpoint.

@param os The output stream to which the string will be written.

@param endpoint The endpoint to be written.

@return The output stream.

@relates asio::ip::basic_endpoint
```

<a id="sym-2078571"></a>

## std::hash::operator ()

Source/ThirdParty/asio/1.30.2/asio/ip/basic_endpoint.hpp, строка 266 · function

```
std::size_t std::hash::operator ()(const asio::ip::basic_endpoint<InternetProtocol> & ep) const
```

AST · строки 266–273

```
270 Объявляет — std::size_t hash1 = std::hash<asio::ip::address>()(ep.address());
271 Объявляет — std::size_t hash2 = std::hash<unsigned short>()(ep.port());
272 Возвращает hash1 ^ (hash2 + 0x9e3779b9 + (hash1 << 6) + (hash1 >> 2))
```

<a id="sym-2078572"></a>

## asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 107 · function

```
asio::ip::basic_resolver::basic_resolver(const executor_type & ex)
```

AST · строки 107–110

```
108 Инициализирует — : impl_(0, ex)
109 Пустое тело функции.
```

<a id="sym-2078573"></a>

## asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 121 · function

```
asio::ip::basic_resolver::basic_resolver(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 121–127

```
125 Инициализирует — : impl_(0, 0, context)
126 Пустое тело функции.
```

<a id="sym-2078574"></a>

## asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 139 · function

```
asio::ip::basic_resolver::basic_resolver(basic_resolver && other)
```

AST · строки 139–142

```
140 Инициализирует — : impl_(std::move(other.impl_))
141 Пустое тело функции.
```

<a id="sym-2078575"></a>

## asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 159 · function

```
asio::ip::basic_resolver::basic_resolver(basic_resolver<InternetProtocol,Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 159–165

```
163 Инициализирует — : impl_(std::move(other.impl_))
164 Пустое тело функции.
```

<a id="sym-2078576"></a>

## asio::ip::basic_resolver::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 179 · function

```
basic_resolver & asio::ip::basic_resolver::operator =(basic_resolver && other)
```

Границы Ctags · строки 179–183

```
181 Записывает в impl_ значение std::move(other.impl_)
182 Возвращает *this
```

<a id="sym-2078577"></a>

## asio::ip::basic_resolver::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 201 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_resolver &> asio::ip::basic_resolver::operator =(basic_resolver<InternetProtocol,Executor1> && other)
```

AST · строки 201–206

```
203 Объявляет — basic_resolver tmp(std::move(other));
204 Записывает в impl_ значение std::move(tmp.impl_)
205 Возвращает *this
```

<a id="sym-2078578"></a>

## asio::ip::basic_resolver::~basic_resolver

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 214 · function

```
asio::ip::basic_resolver::~basic_resolver()
```

AST · строки 214–216

```
215 Пустое тело функции.
```

<a id="sym-2078579"></a>

## asio::ip::basic_resolver::get_executor

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 219 · function

```
executor_type asio::ip::basic_resolver::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает impl_.get_executor()
```

<a id="sym-2078580"></a>

## asio::ip::basic_resolver::cancel

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 230 · function

```
void asio::ip::basic_resolver::cancel()
```

AST · строки 230–233

```
232 Возвращает impl_.get_service().cancel(impl_.get_implementation())
```

<a id="sym-2078581"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 249 · function

```
results_type asio::ip::basic_resolver::resolve(const query & q)
```

AST · строки 249–256

```
251 Объявляет — asio::error_code ec;
252 Объявляет — results_type r = impl_.get_service().resolve( impl_.get_implementation(), q, ec);
254 Вызывает asio::detail::throw_error(ec, "resolve")
255 Возвращает r
```

<a id="sym-2078582"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 271 · function

```
results_type asio::ip::basic_resolver::resolve(const query & q,asio::error_code & ec)
```

AST · строки 271–274

```
273 Возвращает impl_.get_service().resolve(impl_.get_implementation(), q, ec)
```

<a id="sym-2078583"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 310 · function

```
results_type asio::ip::basic_resolver::resolve(ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service)
```

AST · строки 310–314

```
313 Возвращает resolve(host, service, resolver_base::flags())
```

<a id="sym-2078584"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 349 · function

```
results_type asio::ip::basic_resolver::resolve(ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,asio::error_code & ec)
```

AST · строки 349–353

```
352 Возвращает resolve(host, service, resolver_base::flags(), ec)
```

<a id="sym-2078585"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 393 · function

```
results_type asio::ip::basic_resolver::resolve(ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags)
```

AST · строки 393–403

```
396 Объявляет — asio::error_code ec;
397 Объявляет — basic_resolver_query<protocol_type> q(static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
399 Объявляет — results_type r = impl_.get_service().resolve( impl_.get_implementation(), q, ec);
401 Вызывает asio::detail::throw_error(ec, "resolve")
402 Возвращает r
```

<a id="sym-2078586"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 443 · function

```
results_type asio::ip::basic_resolver::resolve(ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,asio::error_code & ec)
```

AST · строки 443–450

```
447 Объявляет — basic_resolver_query<protocol_type> q(static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
449 Возвращает impl_.get_service().resolve(impl_.get_implementation(), q, ec)
```

<a id="sym-2078587"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 488 · function

```
results_type asio::ip::basic_resolver::resolve(const protocol_type & protocol,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service)
```

AST · строки 488–492

```
491 Возвращает resolve(protocol, host, service, resolver_base::flags())
```

<a id="sym-2078588"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 530 · function

```
results_type asio::ip::basic_resolver::resolve(const protocol_type & protocol,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,asio::error_code & ec)
```

AST · строки 530–535

```
534 Возвращает resolve(protocol, host, service, resolver_base::flags(), ec)
```

<a id="sym-2078589"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 578 · function

```
results_type asio::ip::basic_resolver::resolve(const protocol_type & protocol,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags)
```

AST · строки 578–590

```
582 Объявляет — asio::error_code ec;
583 Объявляет — basic_resolver_query<protocol_type> q( protocol, static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
586 Объявляет — results_type r = impl_.get_service().resolve( impl_.get_implementation(), q, ec);
588 Вызывает asio::detail::throw_error(ec, "resolve")
589 Возвращает r
```

<a id="sym-2078590"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 633 · function

```
results_type asio::ip::basic_resolver::resolve(const protocol_type & protocol,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,asio::error_code & ec)
```

AST · строки 633–641

```
637 Объявляет — basic_resolver_query<protocol_type> q( protocol, static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
640 Возвращает impl_.get_service().resolve(impl_.get_implementation(), q, ec)
```

<a id="sym-2078591"></a>

## asio::ip::basic_resolver::async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 676 · function

```
decltype(asio::async_initiate<ResolveToken,void (asio::error_code,results_type)> (declval<initiate_async_resolve> (),token,q)) asio::ip::basic_resolver::async_resolve(const query & q,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 676–686

```
683 Возвращает asio::async_initiate<ResolveToken, void (asio::error_code, results_type)>( initiate_async_resolve(this), token, q)
```

<a id="sym-2078592"></a>

## asio::ip::basic_resolver::async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 739 · function

```
decltype(asio::async_initiate<ResolveToken,void (asio::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) asio::ip::basic_resolver::async_resolve(ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 739–750

```
748 Возвращает async_resolve(host, service, resolver_base::flags(), static_cast<ResolveToken&&>(token))
```

<a id="sym-2078593"></a>

## asio::ip::basic_resolver::async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 808 · function

```
decltype(asio::async_initiate<ResolveToken,void (asio::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) asio::ip::basic_resolver::async_resolve(ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 808–823

```
817 Объявляет — basic_resolver_query<protocol_type> q(static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
820 Возвращает asio::async_initiate<ResolveToken, void (asio::error_code, results_type)>( initiate_async_resolve(this), token, q)
```

<a id="sym-2078594"></a>

## asio::ip::basic_resolver::async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 879 · function

```
decltype(asio::async_initiate<ResolveToken,void (asio::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) asio::ip::basic_resolver::async_resolve(const protocol_type & protocol,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 879–890

```
888 Возвращает async_resolve(protocol, host, service, resolver_base::flags(), static_cast<ResolveToken&&>(token))
```

<a id="sym-2078595"></a>

## asio::ip::basic_resolver::async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 951 · function

```
decltype(asio::async_initiate<ResolveToken,void (asio::error_code,results_type)> (declval<initiate_async_resolve> (),token,declval<basic_resolver_query<protocol_type> &> ())) asio::ip::basic_resolver::async_resolve(const protocol_type & protocol,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service,resolver_base::flags resolve_flags,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 951–968

```
961 Объявляет — basic_resolver_query<protocol_type> q( protocol, static_cast<std::string>(host), static_cast<std::string>(service), resolve_flags);
965 Возвращает asio::async_initiate<ResolveToken, void (asio::error_code, results_type)>( initiate_async_resolve(this), token, q)
```

<a id="sym-2078596"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 984 · function

```
results_type asio::ip::basic_resolver::resolve(const endpoint_type & e)
```

AST · строки 984–991

```
986 Объявляет — asio::error_code ec;
987 Объявляет — results_type i = impl_.get_service().resolve( impl_.get_implementation(), e, ec);
989 Вызывает asio::detail::throw_error(ec, "resolve")
990 Возвращает i
```

<a id="sym-2078597"></a>

## asio::ip::basic_resolver::resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1007 · function

```
results_type asio::ip::basic_resolver::resolve(const endpoint_type & e,asio::error_code & ec)
```

AST · строки 1007–1010

```
1009 Возвращает impl_.get_service().resolve(impl_.get_implementation(), e, ec)
```

<a id="sym-2078598"></a>

## asio::ip::basic_resolver::async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1045 · function

```
decltype(asio::async_initiate<ResolveToken,void (asio::error_code,results_type)> (declval<initiate_async_resolve> (),token,e)) asio::ip::basic_resolver::async_resolve(const endpoint_type & e,ResolveToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 1045–1055

```
1052 Возвращает asio::async_initiate<ResolveToken, void (asio::error_code, results_type)>( initiate_async_resolve(this), token, e)
```

<a id="sym-2078599"></a>

## asio::ip::basic_resolver::basic_resolver

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1059 · prototype

```
asio::ip::basic_resolver::basic_resolver(const basic_resolver &)
```

Явное объявление · строки 1059–1059

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2078600"></a>

## asio::ip::basic_resolver::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1060 · prototype

```
basic_resolver & asio::ip::basic_resolver::operator =(const basic_resolver &)
```

Явное объявление · строки 1060–1060

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2078601"></a>

## asio::ip::basic_resolver::initiate_async_resolve::initiate_async_resolve

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1067 · function

```
asio::ip::basic_resolver::initiate_async_resolve::initiate_async_resolve(basic_resolver * self)
```

AST · строки 1067–1070

```
1068 Инициализирует — : self_(self)
1069 Пустое тело функции.
```

<a id="sym-2078602"></a>

## asio::ip::basic_resolver::initiate_async_resolve::get_executor

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1072 · function

```
executor_type asio::ip::basic_resolver::initiate_async_resolve::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1075

```
1074 Возвращает self_->get_executor()
```

<a id="sym-2078603"></a>

## asio::ip::basic_resolver::initiate_async_resolve::operator ()

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver.hpp, строка 1078 · function

```
void asio::ip::basic_resolver::initiate_async_resolve::operator ()(ResolveHandler && handler,const Query & q) const
```

AST с фрагментами · строки 1078–1090

```
1083 Вызывает ASIO_RESOLVE_HANDLER_CHECK( ResolveHandler, handler, results_type)
1084 Операция — type_check
1086 Объявляет — asio::detail::non_const_lvalue<ResolveHandler> handler2(handler);
1087 Вызывает self_->impl_.get_service().async_resolve( self_->impl_.get_implementation(), q, handler2.value, self_->impl_.get_executor())
```

<a id="sym-2078604"></a>

## asio::ip::basic_resolver_entry::basic_resolver_entry

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 47 · function

```
asio::ip::basic_resolver_entry::basic_resolver_entry()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-2078605"></a>

## asio::ip::basic_resolver_entry::basic_resolver_entry

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 52 · function

```
asio::ip::basic_resolver_entry::basic_resolver_entry(const endpoint_type & ep,ASIO_STRING_VIEW_PARAM host,ASIO_STRING_VIEW_PARAM service)
```

AST · строки 52–58

```
54 Инициализирует — : endpoint_(ep), host_name_(static_cast<std::string>(host)), service_name_(static_cast<std::string>(service))
57 Пустое тело функции.
```

<a id="sym-2078606"></a>

## asio::ip::basic_resolver_entry::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 61 · function

```
endpoint_type asio::ip::basic_resolver_entry::endpoint() const
```

AST · строки 61–64

```
63 Возвращает endpoint_
```

<a id="sym-2078607"></a>

## asio::ip::basic_resolver_entry::operator endpoint_type

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 67 · function

```
asio::ip::basic_resolver_entry::operator endpoint_type() const
```

Границы Ctags · строки 67–70

```
69 Возвращает endpoint_
```

<a id="sym-2078608"></a>

## asio::ip::basic_resolver_entry::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 73 · function

```
std::string asio::ip::basic_resolver_entry::host_name() const
```

AST · строки 73–76

```
75 Возвращает host_name_
```

<a id="sym-2078609"></a>

## asio::ip::basic_resolver_entry::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 80 · function

```
std::basic_string<char,std::char_traits<char>,Allocator> asio::ip::basic_resolver_entry::host_name(const Allocator & alloc=Allocator ()) const
```

AST · строки 80–85

```
83 Возвращает std::basic_string<char, std::char_traits<char>, Allocator>( host_name_.c_str(), alloc)
```

<a id="sym-2078610"></a>

## asio::ip::basic_resolver_entry::service_name

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 88 · function

```
std::string asio::ip::basic_resolver_entry::service_name() const
```

AST · строки 88–91

```
90 Возвращает service_name_
```

<a id="sym-2078611"></a>

## asio::ip::basic_resolver_entry::service_name

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_entry.hpp, строка 95 · function

```
std::basic_string<char,std::char_traits<char>,Allocator> asio::ip::basic_resolver_entry::service_name(const Allocator & alloc=Allocator ()) const
```

AST · строки 95–100

```
98 Возвращает std::basic_string<char, std::char_traits<char>, Allocator>( service_name_.c_str(), alloc)
```

<a id="sym-2078612"></a>

## asio::ip::basic_resolver_iterator::basic_resolver_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 70 · function

```
asio::ip::basic_resolver_iterator::basic_resolver_iterator()
```

AST · строки 70–73

```
71 Инициализирует — : index_(0)
72 Пустое тело функции.
```

<a id="sym-2078613"></a>

## asio::ip::basic_resolver_iterator::basic_resolver_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 76 · function

```
asio::ip::basic_resolver_iterator::basic_resolver_iterator(const basic_resolver_iterator & other)
```

AST · строки 76–80

```
77 Инициализирует — : values_(other.values_), index_(other.index_)
79 Пустое тело функции.
```

<a id="sym-2078614"></a>

## asio::ip::basic_resolver_iterator::basic_resolver_iterator

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 83 · function

```
asio::ip::basic_resolver_iterator::basic_resolver_iterator(basic_resolver_iterator && other)
```

AST · строки 83–88

```
84 Инициализирует — : values_(static_cast<values_ptr_type&&>(other.values_)), index_(other.index_)
87 Записывает в other.index_ значение 0
```

<a id="sym-2078615"></a>

## asio::ip::basic_resolver_iterator::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 91 · function

```
basic_resolver_iterator & asio::ip::basic_resolver_iterator::operator =(const basic_resolver_iterator & other)
```

Границы Ctags · строки 91–96

```
93 Записывает в values_ значение other.values_
94 Записывает в index_ значение other.index_
95 Возвращает *this
```

<a id="sym-2078616"></a>

## asio::ip::basic_resolver_iterator::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 99 · function

```
basic_resolver_iterator & asio::ip::basic_resolver_iterator::operator =(basic_resolver_iterator && other)
```

Границы Ctags · строки 99–109

```
101 Если (this != &other)
103   Записывает в values_ значение static_cast<values_ptr_type&&>(other.values_)
104   Записывает в index_ значение other.index_
105   Записывает в other.index_ значение 0
108 Возвращает *this
```

<a id="sym-2078617"></a>

## asio::ip::basic_resolver_iterator::operator *

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 112 · function

```
const basic_resolver_entry<InternetProtocol> & asio::ip::basic_resolver_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–115

```
114 Возвращает dereference()
```

<a id="sym-2078618"></a>

## asio::ip::basic_resolver_iterator::operator ->

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 118 · function

```
const basic_resolver_entry<InternetProtocol> * asio::ip::basic_resolver_iterator::operator ->() const
```

AST · строки 118–121

```
120 Возвращает &dereference()
```

<a id="sym-2078619"></a>

## asio::ip::basic_resolver_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 124 · function

```
basic_resolver_iterator & asio::ip::basic_resolver_iterator::operator ++()
```

Границы Ctags · строки 124–128

```
126 Вызывает increment()
127 Возвращает *this
```

<a id="sym-2078620"></a>

## asio::ip::basic_resolver_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 131 · function

```
basic_resolver_iterator asio::ip::basic_resolver_iterator::operator ++(int)
```

AST · строки 131–136

```
133 Объявляет — basic_resolver_iterator tmp(*this);
134 Операция — ++*this
135 Возвращает tmp
```

<a id="sym-2078621"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 139 · function

```
bool asio::ip::operator ==(const basic_resolver_iterator & a,const basic_resolver_iterator & b)
```

Возвращает результат a.equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–143

```
142 Возвращает a.equal(b)
```

<a id="sym-2078622"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 146 · function

```
bool asio::ip::operator !=(const basic_resolver_iterator & a,const basic_resolver_iterator & b)
```

AST · строки 146–150

```
149 Возвращает !a.equal(b)
```

<a id="sym-2078623"></a>

## asio::ip::basic_resolver_iterator::increment

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 153 · function

```
void asio::ip::basic_resolver_iterator::increment()
```

AST · строки 153–161

```
155 Если (++index_ == values_->size())
158   Вызывает values_.reset()
159   Записывает в index_ значение 0
```

<a id="sym-2078624"></a>

## asio::ip::basic_resolver_iterator::equal

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 163 · function

```
bool asio::ip::basic_resolver_iterator::equal(const basic_resolver_iterator & other) const
```

AST · строки 163–170

```
165 Если (!values_ && !other.values_)
166   Возвращает true
167 Если (values_ != other.values_)
168   Возвращает false
169 Возвращает index_ == other.index_
```

<a id="sym-2078625"></a>

## asio::ip::basic_resolver_iterator::dereference

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_iterator.hpp, строка 172 · function

```
const basic_resolver_entry<InternetProtocol> & asio::ip::basic_resolver_iterator::dereference() const
```

Границы Ctags · строки 172–175

```
174 Возвращает (*values_)[index_]
```

<a id="sym-2078626"></a>

## asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 62 · function

```
asio::ip::basic_resolver_query::basic_resolver_query(const std::string & service,resolver_query_base::flags resolve_flags=passive|address_configured)
```

AST · строки 62–77

```
64 Инициализирует — : hints_(), host_name_(), service_name_(service)
68 Объявляет — typename InternetProtocol::endpoint endpoint;
69 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
70 Записывает в hints_.ai_family значение PF_UNSPEC
71 Записывает в hints_.ai_socktype значение endpoint.protocol().type()
72 Записывает в hints_.ai_protocol значение endpoint.protocol().protocol()
73 Записывает в hints_.ai_addrlen значение 0
74 Записывает в hints_.ai_canonname значение 0
75 Записывает в hints_.ai_addr значение 0
76 Записывает в hints_.ai_next значение 0
```

<a id="sym-2078627"></a>

## asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 99 · function

```
asio::ip::basic_resolver_query::basic_resolver_query(const protocol_type & protocol,const std::string & service,resolver_query_base::flags resolve_flags=passive|address_configured)
```

AST · строки 99–114

```
102 Инициализирует — : hints_(), host_name_(), service_name_(service)
106 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
107 Записывает в hints_.ai_family значение protocol.family()
108 Записывает в hints_.ai_socktype значение protocol.type()
109 Записывает в hints_.ai_protocol значение protocol.protocol()
110 Записывает в hints_.ai_addrlen значение 0
111 Записывает в hints_.ai_canonname значение 0
112 Записывает в hints_.ai_addr значение 0
113 Записывает в hints_.ai_next значение 0
```

<a id="sym-2078628"></a>

## asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 147 · function

```
asio::ip::basic_resolver_query::basic_resolver_query(const std::string & host,const std::string & service,resolver_query_base::flags resolve_flags=address_configured)
```

AST · строки 147–162

```
149 Инициализирует — : hints_(), host_name_(host), service_name_(service)
153 Объявляет — typename InternetProtocol::endpoint endpoint;
154 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
155 Записывает в hints_.ai_family значение ASIO_OS_DEF(AF_UNSPEC)
156 Записывает в hints_.ai_socktype значение endpoint.protocol().type()
157 Записывает в hints_.ai_protocol значение endpoint.protocol().protocol()
158 Записывает в hints_.ai_addrlen значение 0
159 Записывает в hints_.ai_canonname значение 0
160 Записывает в hints_.ai_addr значение 0
161 Записывает в hints_.ai_next значение 0
```

<a id="sym-2078629"></a>

## asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 198 · function

```
asio::ip::basic_resolver_query::basic_resolver_query(const protocol_type & protocol,const std::string & host,const std::string & service,resolver_query_base::flags resolve_flags=address_configured)
```

AST · строки 198–213

```
201 Инициализирует — : hints_(), host_name_(host), service_name_(service)
205 Записывает в hints_.ai_flags значение static_cast<int>(resolve_flags)
206 Записывает в hints_.ai_family значение protocol.family()
207 Записывает в hints_.ai_socktype значение protocol.type()
208 Записывает в hints_.ai_protocol значение protocol.protocol()
209 Записывает в hints_.ai_addrlen значение 0
210 Записывает в hints_.ai_canonname значение 0
211 Записывает в hints_.ai_addr значение 0
212 Записывает в hints_.ai_next значение 0
```

<a id="sym-2078630"></a>

## asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 216 · function

```
asio::ip::basic_resolver_query::basic_resolver_query(const basic_resolver_query & other)
```

AST · строки 216–221

```
217 Инициализирует — : hints_(other.hints_), host_name_(other.host_name_), service_name_(other.service_name_)
220 Пустое тело функции.
```

<a id="sym-2078631"></a>

## asio::ip::basic_resolver_query::basic_resolver_query

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 224 · function

```
asio::ip::basic_resolver_query::basic_resolver_query(basic_resolver_query && other)
```

AST · строки 224–229

```
225 Инициализирует — : hints_(other.hints_), host_name_(static_cast<std::string&&>(other.host_name_)), service_name_(static_cast<std::string&&>(other.service_name_))
228 Пустое тело функции.
```

<a id="sym-2078632"></a>

## asio::ip::basic_resolver_query::hints

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 232 · function

```
const asio::detail::addrinfo_type & asio::ip::basic_resolver_query::hints() const
```

Границы Ctags · строки 232–235

```
234 Возвращает hints_
```

<a id="sym-2078633"></a>

## asio::ip::basic_resolver_query::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 238 · function

```
std::string asio::ip::basic_resolver_query::host_name() const
```

AST · строки 238–241

```
240 Возвращает host_name_
```

<a id="sym-2078634"></a>

## asio::ip::basic_resolver_query::service_name

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_query.hpp, строка 244 · function

```
std::string asio::ip::basic_resolver_query::service_name() const
```

AST · строки 244–247

```
246 Возвращает service_name_
```

<a id="sym-2078635"></a>

## asio::ip::basic_resolver_results::basic_resolver_results

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 86 · function

```
asio::ip::basic_resolver_results::basic_resolver_results()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-2078636"></a>

## asio::ip::basic_resolver_results::basic_resolver_results

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 91 · function

```
asio::ip::basic_resolver_results::basic_resolver_results(const basic_resolver_results & other)
```

AST · строки 91–94

```
92 Инициализирует — : basic_resolver_iterator<InternetProtocol>(other)
93 Пустое тело функции.
```

<a id="sym-2078637"></a>

## asio::ip::basic_resolver_results::basic_resolver_results

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 97 · function

```
asio::ip::basic_resolver_results::basic_resolver_results(basic_resolver_results && other)
```

AST · строки 97–101

```
98 Инициализирует — : basic_resolver_iterator<InternetProtocol>( static_cast<basic_resolver_results&&>(other))
100 Пустое тело функции.
```

<a id="sym-2078638"></a>

## asio::ip::basic_resolver_results::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 104 · function

```
basic_resolver_results & asio::ip::basic_resolver_results::operator =(const basic_resolver_results & other)
```

Границы Ctags · строки 104–108

```
106 Вызывает basic_resolver_iterator<InternetProtocol>::operator=(other)
107 Возвращает *this
```

<a id="sym-2078639"></a>

## asio::ip::basic_resolver_results::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 111 · function

```
basic_resolver_results & asio::ip::basic_resolver_results::operator =(basic_resolver_results && other)
```

Границы Ctags · строки 111–116

```
113 Вызывает basic_resolver_iterator<InternetProtocol>::operator=( static_cast<basic_resolver_results&&>(other))
115 Возвращает *this
```

<a id="sym-2078640"></a>

## asio::ip::basic_resolver_results::create

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 120 · function

```
basic_resolver_results asio::ip::basic_resolver_results::create(asio::detail::addrinfo_type * address_info,const std::string & host_name,const std::string & service_name)
```

AST · строки 120–152

```
124 Объявляет — basic_resolver_results results;
125 Если (!address_info)
126   Возвращает results
128 Объявляет — std::string actual_host_name = host_name;
129 Если (address_info->ai_canonname)
130   Записывает в actual_host_name значение address_info->ai_canonname
132 Вызывает results.values_.reset(new values_type)
134 Цикл с условием — while (address_info)
136   Если (address_info->ai_family == ASIO_OS_DEF(AF_INET) || address_info->ai_family == ASIO_OS_DEF(AF_INET6))
139     Объявляет — using namespace std;
140     Объявляет — typename InternetProtocol::endpoint endpoint;
141     Вызывает endpoint.resize(static_cast<std::size_t>(address_info->ai_addrlen))
142     Вызывает memcpy(endpoint.data(), address_info->ai_addr, address_info->ai_addrlen)
144     Вызывает results.values_->push_back( basic_resolver_entry<InternetProtocol>(endpoint, actual_host_name, service_name))
148   Записывает в address_info значение address_info->ai_next
151 Возвращает results
```

<a id="sym-2078641"></a>

## asio::ip::basic_resolver_results::create

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 155 · function

```
basic_resolver_results asio::ip::basic_resolver_results::create(const endpoint_type & endpoint,const std::string & host_name,const std::string & service_name)
```

AST · строки 155–164

```
158 Объявляет — basic_resolver_results results;
159 Вызывает results.values_.reset(new values_type)
160 Вызывает results.values_->push_back( basic_resolver_entry<InternetProtocol>( endpoint, host_name, service_name))
163 Возвращает results
```

<a id="sym-2078642"></a>

## asio::ip::basic_resolver_results::create

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 168 · function

```
basic_resolver_results asio::ip::basic_resolver_results::create(EndpointIterator begin,EndpointIterator end,const std::string & host_name,const std::string & service_name)
```

AST · строки 168–184

```
172 Объявляет — basic_resolver_results results;
173 Если (begin != end)
175   Вызывает results.values_.reset(new values_type)
176   Цикл — for (EndpointIterator ep_iter = begin; ep_iter != end; ++ep_iter)
178     Вызывает results.values_->push_back( basic_resolver_entry<InternetProtocol>( *ep_iter, host_name, service_name))
183 Возвращает results
```

<a id="sym-2078643"></a>

## asio::ip::basic_resolver_results::reset

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 197 · prototype

```
results.values_. asio::ip::basic_resolver_results::reset(new values_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078644"></a>

## asio::ip::basic_resolver_results::size

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 229 · function

```
size_type asio::ip::basic_resolver_results::size() const
```

AST · строки 229–232

```
231 Возвращает this->values_ ? this->values_->size() : 0
```

<a id="sym-2078645"></a>

## asio::ip::basic_resolver_results::max_size

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 235 · function

```
size_type asio::ip::basic_resolver_results::max_size() const
```

AST · строки 235–238

```
237 Возвращает this->values_ ? this->values_->max_size() : values_type().max_size()
```

<a id="sym-2078646"></a>

## asio::ip::basic_resolver_results::empty

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 241 · function

```
bool asio::ip::basic_resolver_results::empty() const
```

AST · строки 241–244

```
243 Возвращает this->values_ ? this->values_->empty() : true
```

<a id="sym-2078647"></a>

## asio::ip::basic_resolver_results::begin

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 247 · function

```
const_iterator asio::ip::basic_resolver_results::begin() const
```

AST · строки 247–252

```
249 Объявляет — basic_resolver_results tmp(*this);
250 Записывает в tmp.index_ значение 0
251 Возвращает static_cast<basic_resolver_results&&>(tmp)
```

<a id="sym-2078648"></a>

## asio::ip::basic_resolver_results::end

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 255 · function

```
const_iterator asio::ip::basic_resolver_results::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает const_iterator()
```

<a id="sym-2078649"></a>

## asio::ip::basic_resolver_results::cbegin

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 261 · function

```
const_iterator asio::ip::basic_resolver_results::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает begin()
```

<a id="sym-2078650"></a>

## asio::ip::basic_resolver_results::cend

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 267 · function

```
const_iterator asio::ip::basic_resolver_results::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает end()
```

<a id="sym-2078651"></a>

## asio::ip::basic_resolver_results::swap

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 273 · function

```
void asio::ip::basic_resolver_results::swap(basic_resolver_results & that)
```

AST · строки 273–282

```
275 Если (this != &that)
277   Вызывает this->values_.swap(that.values_)
278   Объявляет — std::size_t index = this->index_;
279   Записывает в this->index_ значение that.index_
280   Записывает в that.index_ значение index
```

<a id="sym-2078652"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 285 · function

```
bool asio::ip::operator ==(const basic_resolver_results & a,const basic_resolver_results & b)
```

Возвращает результат a.equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–289

```
288 Возвращает a.equal(b)
```

<a id="sym-2078653"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/basic_resolver_results.hpp, строка 292 · function

```
bool asio::ip::operator !=(const basic_resolver_results & a,const basic_resolver_results & b)
```

AST · строки 292–296

```
295 Возвращает !a.equal(b)
```

<a id="sym-2078654"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 36 · prototype

```
ASIO_DECL asio::ip::detail::endpoint::endpoint()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2078655"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 39 · prototype

```
ASIO_DECL asio::ip::detail::endpoint::endpoint(int family,unsigned short port_num)
```

Комментарий исходника

```
Construct an endpoint using a family and port number.
```

<a id="sym-2078656"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 43 · prototype

```
ASIO_DECL asio::ip::detail::endpoint::endpoint(const asio::ip::address & addr,unsigned short port_num)
```

Комментарий исходника

```
Construct an endpoint using an address and port number.
```

<a id="sym-2078657"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 47 · function

```
asio::ip::detail::endpoint::endpoint(const endpoint & other)
```

AST · строки 47–50

```
48 Инициализирует — : data_(other.data_)
49 Пустое тело функции.
```

<a id="sym-2078658"></a>

## asio::ip::detail::endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 53 · function

```
endpoint & asio::ip::detail::endpoint::operator =(const endpoint & other)
```

Границы Ctags · строки 53–57

```
55 Записывает в data_ значение other.data_
56 Возвращает *this
```

<a id="sym-2078659"></a>

## asio::ip::detail::endpoint::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 60 · function

```
asio::detail::socket_addr_type * asio::ip::detail::endpoint::data()
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 60–63

```
62 Возвращает &data_.base
```

<a id="sym-2078660"></a>

## asio::ip::detail::endpoint::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 66 · function

```
const asio::detail::socket_addr_type * asio::ip::detail::endpoint::data() const
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 66–69

```
68 Возвращает &data_.base
```

<a id="sym-2078661"></a>

## asio::ip::detail::endpoint::size

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 72 · function

```
std::size_t asio::ip::detail::endpoint::size() const
```

AST · строки 72–78

```
74 Если (is_v4())
75   Возвращает sizeof(asio::detail::sockaddr_in4_type)
76 Иначе
77   Возвращает sizeof(asio::detail::sockaddr_in6_type)
```

<a id="sym-2078662"></a>

## asio::ip::detail::endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 81 · prototype

```
ASIO_DECL void asio::ip::detail::endpoint::resize(std::size_t new_size)
```

Комментарий исходника

```
Set the underlying size of the endpoint in the native type.
```

<a id="sym-2078663"></a>

## asio::ip::detail::endpoint::capacity

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 84 · function

```
std::size_t asio::ip::detail::endpoint::capacity() const
```

Возвращает результат sizeof с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает sizeof(data_)
```

<a id="sym-2078664"></a>

## asio::ip::detail::endpoint::port

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 90 · prototype

```
ASIO_DECL unsigned short asio::ip::detail::endpoint::port() const
```

Комментарий исходника

```
Get the port associated with the endpoint.
```

<a id="sym-2078665"></a>

## asio::ip::detail::endpoint::port

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 93 · prototype

```
ASIO_DECL void asio::ip::detail::endpoint::port(unsigned short port_num)
```

Комментарий исходника

```
Set the port associated with the endpoint.
```

<a id="sym-2078666"></a>

## asio::ip::detail::endpoint::address

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 96 · prototype

```
ASIO_DECL asio::ip::address asio::ip::detail::endpoint::address() const
```

Комментарий исходника

```
Get the IP address associated with the endpoint.
```

<a id="sym-2078667"></a>

## asio::ip::detail::endpoint::address

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 99 · prototype

```
ASIO_DECL void asio::ip::detail::endpoint::address(const asio::ip::address & addr)
```

Комментарий исходника

```
Set the IP address associated with the endpoint.
```

<a id="sym-2078668"></a>

## asio::ip::detail::endpoint::is_v4

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 111 · function

```
bool asio::ip::detail::endpoint::is_v4() const
```

AST · строки 111–114

```
113 Возвращает data_.base.sa_family == ASIO_OS_DEF(AF_INET)
```

<a id="sym-2078669"></a>

## asio::ip::detail::endpoint::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/detail/endpoint.hpp, строка 118 · prototype

```
ASIO_DECL std::string asio::ip::detail::endpoint::to_string() const
```

Комментарий исходника

```
Convert to a string.
```

<a id="sym-2078670"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 34 · function

```
asio::ip::detail::endpoint::endpoint()
```

AST · строки 34–40

```
35 Инициализирует — : data_()
37 Записывает в data_.v4.sin_family значение ASIO_OS_DEF(AF_INET)
38 Записывает в data_.v4.sin_port значение 0
39 Записывает в data_.v4.sin_addr.s_addr значение ASIO_OS_DEF(INADDR_ANY)
```

<a id="sym-2078671"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 42 · function

```
asio::ip::detail::endpoint::endpoint(int family,unsigned short port_num)
```

AST · строки 42–69

```
43 Инициализирует — : data_()
45 Объявляет — using namespace std;
46 Если (family == ASIO_OS_DEF(AF_INET))
48   Записывает в data_.v4.sin_family значение ASIO_OS_DEF(AF_INET)
49   Записывает в data_.v4.sin_port значение asio::detail::socket_ops::host_to_network_short(port_num)
51   Записывает в data_.v4.sin_addr.s_addr значение ASIO_OS_DEF(INADDR_ANY)
53 Иначе
55   Записывает в data_.v6.sin6_family значение ASIO_OS_DEF(AF_INET6)
56   Записывает в data_.v6.sin6_port значение asio::detail::socket_ops::host_to_network_short(port_num)
58   Записывает в data_.v6.sin6_flowinfo значение 0
59   Записывает в data_.v6.sin6_addr.s6_addr[0] значение 0
59   Записывает в data_.v6.sin6_addr.s6_addr[1] значение 0
60   Записывает в data_.v6.sin6_addr.s6_addr[2] значение 0
60   Записывает в data_.v6.sin6_addr.s6_addr[3] значение 0
61   Записывает в data_.v6.sin6_addr.s6_addr[4] значение 0
61   Записывает в data_.v6.sin6_addr.s6_addr[5] значение 0
62   Записывает в data_.v6.sin6_addr.s6_addr[6] значение 0
62   Записывает в data_.v6.sin6_addr.s6_addr[7] значение 0
63   Записывает в data_.v6.sin6_addr.s6_addr[8] значение 0
63   Записывает в data_.v6.sin6_addr.s6_addr[9] значение 0
64   Записывает в data_.v6.sin6_addr.s6_addr[10] значение 0
64   Записывает в data_.v6.sin6_addr.s6_addr[11] значение 0
65   Записывает в data_.v6.sin6_addr.s6_addr[12] значение 0
65   Записывает в data_.v6.sin6_addr.s6_addr[13] значение 0
66   Записывает в data_.v6.sin6_addr.s6_addr[14] значение 0
66   Записывает в data_.v6.sin6_addr.s6_addr[15] значение 0
67   Записывает в data_.v6.sin6_scope_id значение 0
```

<a id="sym-2078672"></a>

## asio::ip::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 71 · function

```
asio::ip::detail::endpoint::endpoint(const asio::ip::address & addr,unsigned short port_num)
```

AST · строки 71–98

```
73 Инициализирует — : data_()
75 Объявляет — using namespace std;
76 Если (addr.is_v4())
78   Записывает в data_.v4.sin_family значение ASIO_OS_DEF(AF_INET)
79   Записывает в data_.v4.sin_port значение asio::detail::socket_ops::host_to_network_short(port_num)
81   Записывает в data_.v4.sin_addr.s_addr значение asio::detail::socket_ops::host_to_network_long( addr.to_v4().to_uint())
85 Иначе
87   Записывает в data_.v6.sin6_family значение ASIO_OS_DEF(AF_INET6)
88   Записывает в data_.v6.sin6_port значение asio::detail::socket_ops::host_to_network_short(port_num)
90   Записывает в data_.v6.sin6_flowinfo значение 0
91   Объявляет — asio::ip::address_v6 v6_addr = addr.to_v6();
92   Объявляет — asio::ip::address_v6::bytes_type bytes = v6_addr.to_bytes();
93   Вызывает memcpy(data_.v6.sin6_addr.s6_addr, bytes.data(), 16)
94   Записывает в data_.v6.sin6_scope_id значение static_cast<asio::detail::u_long_type>( v6_addr.scope_id())
```

<a id="sym-2078673"></a>

## asio::ip::detail::endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 100 · function

```
void asio::ip::detail::endpoint::resize(std::size_t new_size)
```

AST · строки 100–107

```
102 Если (new_size > sizeof(asio::detail::sockaddr_storage_type))
104   Объявляет — asio::error_code ec(asio::error::invalid_argument);
105   Вызывает asio::detail::throw_error(ec)
```

<a id="sym-2078674"></a>

## asio::ip::detail::endpoint::port

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 109 · function

```
unsigned short asio::ip::detail::endpoint::port() const
```

AST · строки 109–121

```
111 Если (is_v4())
113   Возвращает asio::detail::socket_ops::network_to_host_short( data_.v4.sin_port)
116 Иначе
118   Возвращает asio::detail::socket_ops::network_to_host_short( data_.v6.sin6_port)
```

<a id="sym-2078675"></a>

## asio::ip::detail::endpoint::port

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 123 · function

```
void asio::ip::detail::endpoint::port(unsigned short port_num)
```

AST · строки 123–135

```
125 Если (is_v4())
127   Записывает в data_.v4.sin_port значение asio::detail::socket_ops::host_to_network_short(port_num)
130 Иначе
132   Записывает в data_.v6.sin6_port значение asio::detail::socket_ops::host_to_network_short(port_num)
```

<a id="sym-2078676"></a>

## asio::ip::detail::endpoint::address

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 137 · function

```
asio::ip::address asio::ip::detail::endpoint::address() const
```

AST · строки 137–152

```
139 Объявляет — using namespace std;
140 Если (is_v4())
142   Возвращает asio::ip::address_v4( asio::detail::socket_ops::network_to_host_long( data_.v4.sin_addr.s_addr))
146 Иначе
148   Объявляет — asio::ip::address_v6::bytes_type bytes;
149   Вызывает memcpy(bytes.data(), data_.v6.sin6_addr.s6_addr, 16)
150   Возвращает asio::ip::address_v6(bytes, data_.v6.sin6_scope_id)
```

<a id="sym-2078677"></a>

## asio::ip::detail::endpoint::address

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 154 · function

```
void asio::ip::detail::endpoint::address(const asio::ip::address & addr)
```

AST · строки 154–158

```
156 Объявляет — endpoint tmp_endpoint(addr, port());
157 Записывает в data_ значение tmp_endpoint.data_
```

<a id="sym-2078678"></a>

## asio::ip::detail::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 160 · function

```
bool asio::ip::detail::operator ==(const endpoint & e1,const endpoint & e2)
```

AST · строки 160–163

```
162 Возвращает e1.address() == e2.address() && e1.port() == e2.port()
```

<a id="sym-2078679"></a>

## asio::ip::detail::operator <

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 165 · function

```
bool asio::ip::detail::operator <(const endpoint & e1,const endpoint & e2)
```

AST · строки 165–172

```
167 Если (e1.address() < e2.address())
168   Возвращает true
169 Если (e1.address() != e2.address())
170   Возвращает false
171 Возвращает e1.port() < e2.port()
```

<a id="sym-2078680"></a>

## asio::ip::detail::endpoint::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/detail/impl/endpoint.ipp, строка 175 · function

```
std::string asio::ip::detail::endpoint::to_string() const
```

AST · строки 175–186

```
177 Объявляет — std::ostringstream tmp_os;
178 Вызывает tmp_os.imbue(std::locale::classic())
179 Если (is_v4())
180   Операция — tmp_os << address()
181 Иначе
182   Операция — tmp_os << '[' << address() << ']'
183 Операция — tmp_os << ':' << port()
185 Возвращает tmp_os.str()
```

<a id="sym-2078681"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 51 · function

```
asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback()
```

AST · строки 51–55

```
52 Инициализирует — : ipv4_value_(0), ipv6_value_(0)
54 Пустое тело функции.
```

<a id="sym-2078682"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 58 · function

```
asio::ip::detail::socket_option::multicast_enable_loopback::multicast_enable_loopback(bool v)
```

AST · строки 58–62

```
59 Инициализирует — : ipv4_value_(v ? 1 : 0), ipv6_value_(v ? 1 : 0)
61 Пустое тело функции.
```

<a id="sym-2078683"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 65 · function

```
multicast_enable_loopback & asio::ip::detail::socket_option::multicast_enable_loopback::operator =(bool v)
```

Границы Ctags · строки 65–70

```
67 Записывает в ipv4_value_ значение v ? 1 : 0
68 Записывает в ipv6_value_ значение v ? 1 : 0
69 Возвращает *this
```

<a id="sym-2078684"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::value

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 73 · function

```
bool asio::ip::detail::socket_option::multicast_enable_loopback::value() const
```

AST · строки 73–76

```
75 Возвращает !!ipv4_value_
```

<a id="sym-2078685"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::operator bool

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 79 · function

```
asio::ip::detail::socket_option::multicast_enable_loopback::operator bool() const
```

Границы Ctags · строки 79–82

```
81 Возвращает !!ipv4_value_
```

<a id="sym-2078686"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::operator !

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 85 · function

```
bool asio::ip::detail::socket_option::multicast_enable_loopback::operator !() const
```

Возвращает результат применения оператора ! к ipv4_value_.

AST · строки 85–88

```
87 Возвращает !ipv4_value_
```

<a id="sym-2078687"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::level

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 92 · function

```
int asio::ip::detail::socket_option::multicast_enable_loopback::level(const Protocol & protocol) const
```

AST · строки 92–97

```
94 Если (protocol.family() == PF_INET6)
95   Возвращает IPv6_Level
96 Возвращает IPv4_Level
```

<a id="sym-2078688"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::name

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 101 · function

```
int asio::ip::detail::socket_option::multicast_enable_loopback::name(const Protocol & protocol) const
```

AST · строки 101–106

```
103 Если (protocol.family() == PF_INET6)
104   Возвращает IPv6_Name
105 Возвращает IPv4_Name
```

<a id="sym-2078689"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 110 · function

```
void * asio::ip::detail::socket_option::multicast_enable_loopback::data(const Protocol & protocol)
```

AST · строки 110–115

```
112 Если (protocol.family() == PF_INET6)
113   Возвращает &ipv6_value_
114 Возвращает &ipv4_value_
```

<a id="sym-2078690"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 119 · function

```
const void * asio::ip::detail::socket_option::multicast_enable_loopback::data(const Protocol & protocol) const
```

AST · строки 119–124

```
121 Если (protocol.family() == PF_INET6)
122   Возвращает &ipv6_value_
123 Возвращает &ipv4_value_
```

<a id="sym-2078691"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::size

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 128 · function

```
std::size_t asio::ip::detail::socket_option::multicast_enable_loopback::size(const Protocol & protocol) const
```

AST · строки 128–133

```
130 Если (protocol.family() == PF_INET6)
131   Возвращает sizeof(ipv6_value_)
132 Возвращает sizeof(ipv4_value_)
```

<a id="sym-2078692"></a>

## asio::ip::detail::socket_option::multicast_enable_loopback::resize

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 137 · function

```
void asio::ip::detail::socket_option::multicast_enable_loopback::resize(const Protocol & protocol,std::size_t s)
```

AST · строки 137–157

```
139 Если (protocol.family() == PF_INET6)
141   Если (s != sizeof(ipv6_value_))
143     Объявляет — std::length_error ex("multicast_enable_loopback socket option resize");
144     Вызывает asio::detail::throw_exception(ex)
146   Записывает в ipv4_value_ значение ipv6_value_ ? 1 : 0
148 Иначе
150   Если (s != sizeof(ipv4_value_))
152     Объявляет — std::length_error ex("multicast_enable_loopback socket option resize");
153     Вызывает asio::detail::throw_exception(ex)
155   Записывает в ipv6_value_ значение ipv4_value_ ? 1 : 0
```

<a id="sym-2078693"></a>

## asio::ip::detail::socket_option::unicast_hops::unicast_hops

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 170 · function

```
asio::ip::detail::socket_option::unicast_hops::unicast_hops()
```

AST · строки 170–173

```
171 Инициализирует — : value_(0)
172 Пустое тело функции.
```

<a id="sym-2078694"></a>

## asio::ip::detail::socket_option::unicast_hops::unicast_hops

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 176 · function

```
asio::ip::detail::socket_option::unicast_hops::unicast_hops(int v)
```

AST · строки 176–179

```
177 Инициализирует — : value_(v)
178 Пустое тело функции.
```

<a id="sym-2078695"></a>

## asio::ip::detail::socket_option::unicast_hops::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 182 · function

```
unicast_hops & asio::ip::detail::socket_option::unicast_hops::operator =(int v)
```

Границы Ctags · строки 182–186

```
184 Записывает в value_ значение v
185 Возвращает *this
```

<a id="sym-2078696"></a>

## asio::ip::detail::socket_option::unicast_hops::value

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 189 · function

```
int asio::ip::detail::socket_option::unicast_hops::value() const
```

AST · строки 189–192

```
191 Возвращает value_
```

<a id="sym-2078697"></a>

## asio::ip::detail::socket_option::unicast_hops::level

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 196 · function

```
int asio::ip::detail::socket_option::unicast_hops::level(const Protocol & protocol) const
```

AST · строки 196–201

```
198 Если (protocol.family() == PF_INET6)
199   Возвращает IPv6_Level
200 Возвращает IPv4_Level
```

<a id="sym-2078698"></a>

## asio::ip::detail::socket_option::unicast_hops::name

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 205 · function

```
int asio::ip::detail::socket_option::unicast_hops::name(const Protocol & protocol) const
```

AST · строки 205–210

```
207 Если (protocol.family() == PF_INET6)
208   Возвращает IPv6_Name
209 Возвращает IPv4_Name
```

<a id="sym-2078699"></a>

## asio::ip::detail::socket_option::unicast_hops::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 214 · function

```
int * asio::ip::detail::socket_option::unicast_hops::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 214–217

```
216 Возвращает &value_
```

<a id="sym-2078700"></a>

## asio::ip::detail::socket_option::unicast_hops::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 221 · function

```
const int * asio::ip::detail::socket_option::unicast_hops::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 221–224

```
223 Возвращает &value_
```

<a id="sym-2078701"></a>

## asio::ip::detail::socket_option::unicast_hops::size

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 228 · function

```
std::size_t asio::ip::detail::socket_option::unicast_hops::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает sizeof(value_)
```

<a id="sym-2078702"></a>

## asio::ip::detail::socket_option::unicast_hops::resize

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 235 · function

```
void asio::ip::detail::socket_option::unicast_hops::resize(const Protocol &,std::size_t s)
```

AST · строки 235–246

```
237 Если (s != sizeof(value_))
239   Объявляет — std::length_error ex("unicast hops socket option resize");
240   Вызывает asio::detail::throw_exception(ex)
242 Ветка препроцессора — #if defined(__hpux)
243   Если (value_ < 0)
244     Записывает в value_ значение value_ & 0xFF
```

<a id="sym-2078703"></a>

## asio::ip::detail::socket_option::multicast_hops::multicast_hops

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 265 · function

```
asio::ip::detail::socket_option::multicast_hops::multicast_hops()
```

AST · строки 265–269

```
266 Инициализирует — : ipv4_value_(0), ipv6_value_(0)
268 Пустое тело функции.
```

<a id="sym-2078704"></a>

## asio::ip::detail::socket_option::multicast_hops::multicast_hops

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 272 · function

```
asio::ip::detail::socket_option::multicast_hops::multicast_hops(int v)
```

AST · строки 272–281

```
274 Если (v < 0 || v > 255)
276   Объявляет — std::out_of_range ex("multicast hops value out of range");
277   Вызывает asio::detail::throw_exception(ex)
279 Записывает в ipv4_value_ значение (ipv4_value_type)v
280 Записывает в ipv6_value_ значение v
```

<a id="sym-2078705"></a>

## asio::ip::detail::socket_option::multicast_hops::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 284 · function

```
multicast_hops & asio::ip::detail::socket_option::multicast_hops::operator =(int v)
```

Границы Ctags · строки 284–294

```
286 Если (v < 0 || v > 255)
288   Объявляет — std::out_of_range ex("multicast hops value out of range");
289   Вызывает asio::detail::throw_exception(ex)
291 Записывает в ipv4_value_ значение (ipv4_value_type)v
292 Записывает в ipv6_value_ значение v
293 Возвращает *this
```

<a id="sym-2078706"></a>

## asio::ip::detail::socket_option::multicast_hops::value

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 297 · function

```
int asio::ip::detail::socket_option::multicast_hops::value() const
```

AST · строки 297–300

```
299 Возвращает ipv6_value_
```

<a id="sym-2078707"></a>

## asio::ip::detail::socket_option::multicast_hops::level

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 304 · function

```
int asio::ip::detail::socket_option::multicast_hops::level(const Protocol & protocol) const
```

AST · строки 304–309

```
306 Если (protocol.family() == PF_INET6)
307   Возвращает IPv6_Level
308 Возвращает IPv4_Level
```

<a id="sym-2078708"></a>

## asio::ip::detail::socket_option::multicast_hops::name

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 313 · function

```
int asio::ip::detail::socket_option::multicast_hops::name(const Protocol & protocol) const
```

AST · строки 313–318

```
315 Если (protocol.family() == PF_INET6)
316   Возвращает IPv6_Name
317 Возвращает IPv4_Name
```

<a id="sym-2078709"></a>

## asio::ip::detail::socket_option::multicast_hops::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 322 · function

```
void * asio::ip::detail::socket_option::multicast_hops::data(const Protocol & protocol)
```

AST · строки 322–327

```
324 Если (protocol.family() == PF_INET6)
325   Возвращает &ipv6_value_
326 Возвращает &ipv4_value_
```

<a id="sym-2078710"></a>

## asio::ip::detail::socket_option::multicast_hops::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 331 · function

```
const void * asio::ip::detail::socket_option::multicast_hops::data(const Protocol & protocol) const
```

AST · строки 331–336

```
333 Если (protocol.family() == PF_INET6)
334   Возвращает &ipv6_value_
335 Возвращает &ipv4_value_
```

<a id="sym-2078711"></a>

## asio::ip::detail::socket_option::multicast_hops::size

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 340 · function

```
std::size_t asio::ip::detail::socket_option::multicast_hops::size(const Protocol & protocol) const
```

AST · строки 340–345

```
342 Если (protocol.family() == PF_INET6)
343   Возвращает sizeof(ipv6_value_)
344 Возвращает sizeof(ipv4_value_)
```

<a id="sym-2078712"></a>

## asio::ip::detail::socket_option::multicast_hops::resize

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 349 · function

```
void asio::ip::detail::socket_option::multicast_hops::resize(const Protocol & protocol,std::size_t s)
```

AST · строки 349–374

```
351 Если (protocol.family() == PF_INET6)
353   Если (s != sizeof(ipv6_value_))
355     Объявляет — std::length_error ex("multicast hops socket option resize");
356     Вызывает asio::detail::throw_exception(ex)
358   Если (ipv6_value_ < 0)
359     Записывает в ipv4_value_ значение 0
360   Иначе
360     Если (ipv6_value_ > 255)
361       Записывает в ipv4_value_ значение 255
362     Иначе
363       Записывает в ipv4_value_ значение (ipv4_value_type)ipv6_value_
365 Иначе
367   Если (s != sizeof(ipv4_value_))
369     Объявляет — std::length_error ex("multicast hops socket option resize");
370     Вызывает asio::detail::throw_exception(ex)
372   Записывает в ipv6_value_ значение ipv4_value_
```

<a id="sym-2078713"></a>

## asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 387 · function

```
asio::ip::detail::socket_option::multicast_request::multicast_request()
```

AST · строки 387–391

```
388 Инициализирует — : ipv4_value_(), // Zero-initialisation gives the "any" address. ipv6_value_()
390 Пустое тело функции.
```

<a id="sym-2078714"></a>

## asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 394 · function

```
asio::ip::detail::socket_option::multicast_request::multicast_request(const address & multicast_address)
```

AST · строки 394–415

```
395 Инициализирует — : ipv4_value_(), // Zero-initialisation gives the "any" address. ipv6_value_()
398 Если (multicast_address.is_v6())
400   Объявляет — using namespace std;
401   Объявляет — address_v6 ipv6_address = multicast_address.to_v6();
402   Объявляет — address_v6::bytes_type bytes = ipv6_address.to_bytes();
403   Вызывает memcpy(ipv6_value_.ipv6mr_multiaddr.s6_addr, bytes.data(), 16)
404   Записывает в ipv6_value_.ipv6mr_interface значение ipv6_address.scope_id()
406 Иначе
408   Записывает в ipv4_value_.imr_multiaddr.s_addr значение asio::detail::socket_ops::host_to_network_long( multicast_address.to_v4().to_uint())
411   Записывает в ipv4_value_.imr_interface.s_addr значение asio::detail::socket_ops::host_to_network_long( address_v4::any().to_uint())
```

<a id="sym-2078715"></a>

## asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 418 · function

```
asio::ip::detail::socket_option::multicast_request::multicast_request(const address_v4 & multicast_address,const address_v4 & network_interface=address_v4::any ())
```

AST · строки 418–428

```
420 Инициализирует — : ipv6_value_()
422 Записывает в ipv4_value_.imr_multiaddr.s_addr значение asio::detail::socket_ops::host_to_network_long( multicast_address.to_uint())
425 Записывает в ipv4_value_.imr_interface.s_addr значение asio::detail::socket_ops::host_to_network_long( network_interface.to_uint())
```

<a id="sym-2078716"></a>

## asio::ip::detail::socket_option::multicast_request::multicast_request

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 431 · function

```
asio::ip::detail::socket_option::multicast_request::multicast_request(const address_v6 & multicast_address,unsigned long network_interface=0)
```

AST · строки 431–443

```
434 Инициализирует — : ipv4_value_()
436 Объявляет — using namespace std;
437 Объявляет — address_v6::bytes_type bytes = multicast_address.to_bytes();
438 Вызывает memcpy(ipv6_value_.ipv6mr_multiaddr.s6_addr, bytes.data(), 16)
439 Если (network_interface)
440   Записывает в ipv6_value_.ipv6mr_interface значение network_interface
441 Иначе
442   Записывает в ipv6_value_.ipv6mr_interface значение multicast_address.scope_id()
```

<a id="sym-2078717"></a>

## asio::ip::detail::socket_option::multicast_request::level

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 447 · function

```
int asio::ip::detail::socket_option::multicast_request::level(const Protocol & protocol) const
```

AST · строки 447–452

```
449 Если (protocol.family() == PF_INET6)
450   Возвращает IPv6_Level
451 Возвращает IPv4_Level
```

<a id="sym-2078718"></a>

## asio::ip::detail::socket_option::multicast_request::name

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 456 · function

```
int asio::ip::detail::socket_option::multicast_request::name(const Protocol & protocol) const
```

AST · строки 456–461

```
458 Если (protocol.family() == PF_INET6)
459   Возвращает IPv6_Name
460 Возвращает IPv4_Name
```

<a id="sym-2078719"></a>

## asio::ip::detail::socket_option::multicast_request::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 465 · function

```
const void * asio::ip::detail::socket_option::multicast_request::data(const Protocol & protocol) const
```

AST · строки 465–470

```
467 Если (protocol.family() == PF_INET6)
468   Возвращает &ipv6_value_
469 Возвращает &ipv4_value_
```

<a id="sym-2078720"></a>

## asio::ip::detail::socket_option::multicast_request::size

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 474 · function

```
std::size_t asio::ip::detail::socket_option::multicast_request::size(const Protocol & protocol) const
```

AST · строки 474–479

```
476 Если (protocol.family() == PF_INET6)
477   Возвращает sizeof(ipv6_value_)
478 Возвращает sizeof(ipv4_value_)
```

<a id="sym-2078721"></a>

## asio::ip::detail::socket_option::network_interface::network_interface

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 492 · function

```
asio::ip::detail::socket_option::network_interface::network_interface()
```

AST · строки 492–498

```
494 Записывает в ipv4_value_.s_addr значение asio::detail::socket_ops::host_to_network_long( address_v4::any().to_uint())
497 Записывает в ipv6_value_ значение 0
```

<a id="sym-2078722"></a>

## asio::ip::detail::socket_option::network_interface::network_interface

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 501 · function

```
asio::ip::detail::socket_option::network_interface::network_interface(const address_v4 & ipv4_interface)
```

AST · строки 501–507

```
503 Записывает в ipv4_value_.s_addr значение asio::detail::socket_ops::host_to_network_long( ipv4_interface.to_uint())
506 Записывает в ipv6_value_ значение 0
```

<a id="sym-2078723"></a>

## asio::ip::detail::socket_option::network_interface::network_interface

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 510 · function

```
asio::ip::detail::socket_option::network_interface::network_interface(unsigned int ipv6_interface)
```

AST · строки 510–516

```
512 Записывает в ipv4_value_.s_addr значение asio::detail::socket_ops::host_to_network_long( address_v4::any().to_uint())
515 Записывает в ipv6_value_ значение ipv6_interface
```

<a id="sym-2078724"></a>

## asio::ip::detail::socket_option::network_interface::level

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 520 · function

```
int asio::ip::detail::socket_option::network_interface::level(const Protocol & protocol) const
```

AST · строки 520–525

```
522 Если (protocol.family() == PF_INET6)
523   Возвращает IPv6_Level
524 Возвращает IPv4_Level
```

<a id="sym-2078725"></a>

## asio::ip::detail::socket_option::network_interface::name

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 529 · function

```
int asio::ip::detail::socket_option::network_interface::name(const Protocol & protocol) const
```

AST · строки 529–534

```
531 Если (protocol.family() == PF_INET6)
532   Возвращает IPv6_Name
533 Возвращает IPv4_Name
```

<a id="sym-2078726"></a>

## asio::ip::detail::socket_option::network_interface::data

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 538 · function

```
const void * asio::ip::detail::socket_option::network_interface::data(const Protocol & protocol) const
```

AST · строки 538–543

```
540 Если (protocol.family() == PF_INET6)
541   Возвращает &ipv6_value_
542 Возвращает &ipv4_value_
```

<a id="sym-2078727"></a>

## asio::ip::detail::socket_option::network_interface::size

Source/ThirdParty/asio/1.30.2/asio/ip/detail/socket_option.hpp, строка 547 · function

```
std::size_t asio::ip::detail::socket_option::network_interface::size(const Protocol & protocol) const
```

AST · строки 547–552

```
549 Если (protocol.family() == PF_INET6)
550   Возвращает sizeof(ipv6_value_)
551 Возвращает sizeof(ipv4_value_)
```

<a id="sym-2078728"></a>

## asio::ip::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/host_name.hpp, строка 28 · prototype

```
ASIO_DECL std::string asio::ip::host_name()
```

Комментарий исходника

```
Get the current host name.
```

<a id="sym-2078729"></a>

## asio::ip::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/host_name.hpp, строка 31 · prototype

```
ASIO_DECL std::string asio::ip::host_name(asio::error_code & ec)
```

Комментарий исходника

```
Get the current host name.
```

<a id="sym-2078730"></a>

## asio::ip::icmp::v4

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 49 · function

```
icmp asio::ip::icmp::v4()
```

AST · строки 49–53

```
51 Возвращает icmp(ASIO_OS_DEF(IPPROTO_ICMP), ASIO_OS_DEF(AF_INET))
```

<a id="sym-2078731"></a>

## asio::ip::icmp::v6

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 56 · function

```
icmp asio::ip::icmp::v6()
```

AST · строки 56–60

```
58 Возвращает icmp(ASIO_OS_DEF(IPPROTO_ICMPV6), ASIO_OS_DEF(AF_INET6))
```

<a id="sym-2078732"></a>

## asio::ip::icmp::type

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 63 · function

```
int asio::ip::icmp::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_RAW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ASIO_OS_DEF(SOCK_RAW)
```

<a id="sym-2078733"></a>

## asio::ip::icmp::protocol

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 69 · function

```
int asio::ip::icmp::protocol() const
```

AST · строки 69–72

```
71 Возвращает protocol_
```

<a id="sym-2078734"></a>

## asio::ip::icmp::family

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 75 · function

```
int asio::ip::icmp::family() const
```

AST · строки 75–78

```
77 Возвращает family_
```

<a id="sym-2078735"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 87 · function

```
bool asio::ip::operator ==(const icmp & p1,const icmp & p2)
```

AST · строки 87–90

```
89 Возвращает p1.protocol_ == p2.protocol_ && p1.family_ == p2.family_
```

<a id="sym-2078736"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 93 · function

```
bool asio::ip::operator !=(const icmp & p1,const icmp & p2)
```

AST · строки 93–96

```
95 Возвращает p1.protocol_ != p2.protocol_ || p1.family_ != p2.family_
```

<a id="sym-2078737"></a>

## asio::ip::icmp::icmp

Source/ThirdParty/asio/1.30.2/asio/ip/icmp.hpp, строка 100 · function

```
asio::ip::icmp::icmp(int protocol_id,int protocol_family)
```

AST · строки 100–104

```
101 Инициализирует — : protocol_(protocol_id), family_(protocol_family)
103 Пустое тело функции.
```

<a id="sym-2078738"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.hpp, строка 29 · function

```
address asio::ip::address::from_string(const char * str)
```

Возвращает результат asio::ip::make_address с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает asio::ip::make_address(str)
```

<a id="sym-2078739"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.hpp, строка 34 · function

```
address asio::ip::address::from_string(const char * str,asio::error_code & ec)
```

Возвращает результат asio::ip::make_address с аргументами str, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–38

```
37 Возвращает asio::ip::make_address(str, ec)
```

<a id="sym-2078740"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.hpp, строка 40 · function

```
address asio::ip::address::from_string(const std::string & str)
```

Возвращает результат asio::ip::make_address с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает asio::ip::make_address(str)
```

<a id="sym-2078741"></a>

## asio::ip::address::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.hpp, строка 45 · function

```
address asio::ip::address::from_string(const std::string & str,asio::error_code & ec)
```

Возвращает результат asio::ip::make_address с аргументами str, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает asio::ip::make_address(str, ec)
```

<a id="sym-2078742"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.hpp, строка 54 · function

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address & addr)
```

Границы Ctags · строки 54–58

```
57 Возвращает os << addr.to_string().c_str()
```

<a id="sym-2078743"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 32 · function

```
asio::ip::address::address()
```

AST · строки 32–37

```
33 Инициализирует — : type_(ipv4), ipv4_address_(), ipv6_address_()
36 Пустое тело функции.
```

<a id="sym-2078744"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 39 · function

```
asio::ip::address::address(const asio::ip::address_v4 & ipv4_address)
```

AST · строки 39–45

```
41 Инициализирует — : type_(ipv4), ipv4_address_(ipv4_address), ipv6_address_()
44 Пустое тело функции.
```

<a id="sym-2078745"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 47 · function

```
asio::ip::address::address(const asio::ip::address_v6 & ipv6_address)
```

AST · строки 47–53

```
49 Инициализирует — : type_(ipv6), ipv4_address_(), ipv6_address_(ipv6_address)
52 Пустое тело функции.
```

<a id="sym-2078746"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 55 · function

```
asio::ip::address::address(const address & other)
```

AST · строки 55–60

```
56 Инициализирует — : type_(other.type_), ipv4_address_(other.ipv4_address_), ipv6_address_(other.ipv6_address_)
59 Пустое тело функции.
```

<a id="sym-2078747"></a>

## asio::ip::address::address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 62 · function

```
asio::ip::address::address(address && other)
```

AST · строки 62–67

```
63 Инициализирует — : type_(other.type_), ipv4_address_(other.ipv4_address_), ipv6_address_(other.ipv6_address_)
66 Пустое тело функции.
```

<a id="sym-2078748"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 69 · function

```
address & asio::ip::address::operator =(const address & other)
```

Границы Ctags · строки 69–75

```
71 Записывает в type_ значение other.type_
72 Записывает в ipv4_address_ значение other.ipv4_address_
73 Записывает в ipv6_address_ значение other.ipv6_address_
74 Возвращает *this
```

<a id="sym-2078749"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 77 · function

```
address & asio::ip::address::operator =(address && other)
```

Границы Ctags · строки 77–83

```
79 Записывает в type_ значение other.type_
80 Записывает в ipv4_address_ значение other.ipv4_address_
81 Записывает в ipv6_address_ значение other.ipv6_address_
82 Возвращает *this
```

<a id="sym-2078750"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 85 · function

```
address & asio::ip::address::operator =(const asio::ip::address_v4 & ipv4_address)
```

Границы Ctags · строки 85–92

```
88 Записывает в type_ значение ipv4
89 Записывает в ipv4_address_ значение ipv4_address
90 Записывает в ipv6_address_ значение asio::ip::address_v6()
91 Возвращает *this
```

<a id="sym-2078751"></a>

## asio::ip::address::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 94 · function

```
address & asio::ip::address::operator =(const asio::ip::address_v6 & ipv6_address)
```

Границы Ctags · строки 94–101

```
97 Записывает в type_ значение ipv6
98 Записывает в ipv4_address_ значение asio::ip::address_v4()
99 Записывает в ipv6_address_ значение ipv6_address
100 Возвращает *this
```

<a id="sym-2078752"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 103 · function

```
address asio::ip::make_address(const char * str)
```

AST · строки 103–109

```
105 Объявляет — asio::error_code ec;
106 Объявляет — address addr = make_address(str, ec);
107 Вызывает asio::detail::throw_error(ec)
108 Возвращает addr
```

<a id="sym-2078753"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 111 · function

```
address asio::ip::make_address(const char * str,asio::error_code & ec)
```

AST · строки 111–125

```
114 Объявляет — asio::ip::address_v6 ipv6_address = asio::ip::make_address_v6(str, ec);
116 Если (!ec)
117   Возвращает address(ipv6_address)
119 Объявляет — asio::ip::address_v4 ipv4_address = asio::ip::make_address_v4(str, ec);
121 Если (!ec)
122   Возвращает address(ipv4_address)
124 Возвращает address()
```

<a id="sym-2078754"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 127 · function

```
address asio::ip::make_address(const std::string & str)
```

AST · строки 127–130

```
129 Возвращает make_address(str.c_str())
```

<a id="sym-2078755"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 132 · function

```
address asio::ip::make_address(const std::string & str,asio::error_code & ec)
```

AST · строки 132–136

```
135 Возвращает make_address(str.c_str(), ec)
```

<a id="sym-2078756"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 140 · function

```
address asio::ip::make_address(string_view str)
```

AST · строки 140–143

```
142 Возвращает make_address(static_cast<std::string>(str))
```

<a id="sym-2078757"></a>

## asio::ip::make_address

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 145 · function

```
address asio::ip::make_address(string_view str,asio::error_code & ec)
```

AST · строки 145–149

```
148 Возвращает make_address(static_cast<std::string>(str), ec)
```

<a id="sym-2078758"></a>

## asio::ip::address::to_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 153 · function

```
asio::ip::address_v4 asio::ip::address::to_v4() const
```

AST · строки 153–161

```
155 Если (type_ != ipv4)
157   Объявляет — bad_address_cast ex;
158   Вызывает asio::detail::throw_exception(ex)
160 Возвращает ipv4_address_
```

<a id="sym-2078759"></a>

## asio::ip::address::to_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 163 · function

```
asio::ip::address_v6 asio::ip::address::to_v6() const
```

AST · строки 163–171

```
165 Если (type_ != ipv6)
167   Объявляет — bad_address_cast ex;
168   Вызывает asio::detail::throw_exception(ex)
170 Возвращает ipv6_address_
```

<a id="sym-2078760"></a>

## asio::ip::address::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 173 · function

```
std::string asio::ip::address::to_string() const
```

AST · строки 173–178

```
175 Если (type_ == ipv6)
176   Возвращает ipv6_address_.to_string()
177 Возвращает ipv4_address_.to_string()
```

<a id="sym-2078761"></a>

## asio::ip::address::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 181 · function

```
std::string asio::ip::address::to_string(asio::error_code & ec) const
```

AST · строки 181–186

```
183 Если (type_ == ipv6)
184   Возвращает ipv6_address_.to_string(ec)
185 Возвращает ipv4_address_.to_string(ec)
```

<a id="sym-2078762"></a>

## asio::ip::address::is_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 189 · function

```
bool asio::ip::address::is_loopback() const
```

AST · строки 189–194

```
191 Возвращает (type_ == ipv4) ? ipv4_address_.is_loopback() : ipv6_address_.is_loopback()
```

<a id="sym-2078763"></a>

## asio::ip::address::is_unspecified

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 196 · function

```
bool asio::ip::address::is_unspecified() const
```

AST · строки 196–201

```
198 Возвращает (type_ == ipv4) ? ipv4_address_.is_unspecified() : ipv6_address_.is_unspecified()
```

<a id="sym-2078764"></a>

## asio::ip::address::is_multicast

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 203 · function

```
bool asio::ip::address::is_multicast() const
```

AST · строки 203–208

```
205 Возвращает (type_ == ipv4) ? ipv4_address_.is_multicast() : ipv6_address_.is_multicast()
```

<a id="sym-2078765"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 210 · function

```
bool asio::ip::operator ==(const address & a1,const address & a2)
```

AST · строки 210–217

```
212 Если (a1.type_ != a2.type_)
213   Возвращает false
214 Если (a1.type_ == address::ipv6)
215   Возвращает a1.ipv6_address_ == a2.ipv6_address_
216 Возвращает a1.ipv4_address_ == a2.ipv4_address_
```

<a id="sym-2078766"></a>

## asio::ip::operator <

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address.ipp, строка 219 · function

```
bool asio::ip::operator <(const address & a1,const address & a2)
```

AST · строки 219–228

```
221 Если (a1.type_ < a2.type_)
222   Возвращает true
223 Если (a1.type_ > a2.type_)
224   Возвращает false
225 Если (a1.type_ == address::ipv6)
226   Возвращает a1.ipv6_address_ < a2.ipv6_address_
227 Возвращает a1.ipv4_address_ < a2.ipv4_address_
```

<a id="sym-2078767"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.hpp, строка 29 · function

```
address_v4 asio::ip::address_v4::from_string(const char * str)
```

Возвращает результат asio::ip::make_address_v4 с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает asio::ip::make_address_v4(str)
```

<a id="sym-2078768"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.hpp, строка 34 · function

```
address_v4 asio::ip::address_v4::from_string(const char * str,asio::error_code & ec)
```

Возвращает результат asio::ip::make_address_v4 с аргументами str, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–38

```
37 Возвращает asio::ip::make_address_v4(str, ec)
```

<a id="sym-2078769"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.hpp, строка 40 · function

```
address_v4 asio::ip::address_v4::from_string(const std::string & str)
```

Возвращает результат asio::ip::make_address_v4 с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает asio::ip::make_address_v4(str)
```

<a id="sym-2078770"></a>

## asio::ip::address_v4::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.hpp, строка 45 · function

```
address_v4 asio::ip::address_v4::from_string(const std::string & str,asio::error_code & ec)
```

Возвращает результат asio::ip::make_address_v4 с аргументами str, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает asio::ip::make_address_v4(str, ec)
```

<a id="sym-2078771"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.hpp, строка 54 · function

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v4 & addr)
```

Границы Ctags · строки 54–58

```
57 Возвращает os << addr.to_string().c_str()
```

<a id="sym-2078772"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 33 · function

```
asio::ip::address_v4::address_v4(const address_v4::bytes_type & bytes)
```

AST · строки 33–46

```
35 Ветка препроцессора — #if UCHAR_MAX > 0xFF
36   Если (bytes[0] > 0xFF || bytes[1] > 0xFF || bytes[2] > 0xFF || bytes[3] > 0xFF)
39     Объявляет — std::out_of_range ex("address_v4 from bytes_type");
40     Вызывает asio::detail::throw_exception(ex)
44 Объявляет — using namespace std;
45 Вызывает memcpy(&addr_.s_addr, bytes.data(), 4)
```

<a id="sym-2078773"></a>

## asio::ip::address_v4::address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 48 · function

```
asio::ip::address_v4::address_v4(address_v4::uint_type addr)
```

AST · строки 48–58

```
50 Если ((std::numeric_limits<uint_type>::max)() > 0xFFFFFFFF)
52   Объявляет — std::out_of_range ex("address_v4 from unsigned integer");
53   Вызывает asio::detail::throw_exception(ex)
56 Записывает в addr_.s_addr значение asio::detail::socket_ops::host_to_network_long( static_cast<asio::detail::u_long_type>(addr))
```

<a id="sym-2078774"></a>

## asio::ip::address_v4::to_bytes

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 60 · function

```
address_v4::bytes_type asio::ip::address_v4::to_bytes() const
```

AST · строки 60–66

```
62 Объявляет — using namespace std;
63 Объявляет — bytes_type bytes;
64 Вызывает memcpy(bytes.data(), &addr_.s_addr, 4)
65 Возвращает bytes
```

<a id="sym-2078775"></a>

## asio::ip::address_v4::to_uint

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 68 · function

```
address_v4::uint_type asio::ip::address_v4::to_uint() const
```

Возвращает результат asio::detail::socket_ops::network_to_host_long с аргументами addr_.s_addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает asio::detail::socket_ops::network_to_host_long(addr_.s_addr)
```

<a id="sym-2078776"></a>

## asio::ip::address_v4::to_ulong

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 74 · function

```
unsigned long asio::ip::address_v4::to_ulong() const
```

Возвращает результат asio::detail::socket_ops::network_to_host_long с аргументами addr_.s_addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает asio::detail::socket_ops::network_to_host_long(addr_.s_addr)
```

<a id="sym-2078777"></a>

## asio::ip::address_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 80 · function

```
std::string asio::ip::address_v4::to_string() const
```

AST · строки 80–91

```
82 Объявляет — asio::error_code ec;
83 Объявляет — char addr_str[asio::detail::max_addr_v4_str_len];
84 Объявляет — const char* addr = asio::detail::socket_ops::inet_ntop( ASIO_OS_DEF(AF_INET), &addr_, addr_str, asio::detail::max_addr_v4_str_len, 0, ec);
88 Если (addr == 0)
89   Вызывает asio::detail::throw_error(ec)
90 Возвращает addr
```

<a id="sym-2078778"></a>

## asio::ip::address_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 94 · function

```
std::string asio::ip::address_v4::to_string(asio::error_code & ec) const
```

AST · строки 94–104

```
96 Объявляет — char addr_str[asio::detail::max_addr_v4_str_len];
97 Объявляет — const char* addr = asio::detail::socket_ops::inet_ntop( ASIO_OS_DEF(AF_INET), &addr_, addr_str, asio::detail::max_addr_v4_str_len, 0, ec);
101 Если (addr == 0)
102   Возвращает std::string()
103 Возвращает addr
```

<a id="sym-2078779"></a>

## asio::ip::address_v4::is_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 107 · function

```
bool asio::ip::address_v4::is_loopback() const
```

AST · строки 107–110

```
109 Возвращает (to_uint() & 0xFF000000) == 0x7F000000
```

<a id="sym-2078780"></a>

## asio::ip::address_v4::is_unspecified

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 112 · function

```
bool asio::ip::address_v4::is_unspecified() const
```

AST · строки 112–115

```
114 Возвращает to_uint() == 0
```

<a id="sym-2078781"></a>

## asio::ip::address_v4::is_class_a

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 118 · function

```
bool asio::ip::address_v4::is_class_a() const
```

AST · строки 118–121

```
120 Возвращает (to_uint() & 0x80000000) == 0
```

<a id="sym-2078782"></a>

## asio::ip::address_v4::is_class_b

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 123 · function

```
bool asio::ip::address_v4::is_class_b() const
```

AST · строки 123–126

```
125 Возвращает (to_uint() & 0xC0000000) == 0x80000000
```

<a id="sym-2078783"></a>

## asio::ip::address_v4::is_class_c

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 128 · function

```
bool asio::ip::address_v4::is_class_c() const
```

AST · строки 128–131

```
130 Возвращает (to_uint() & 0xE0000000) == 0xC0000000
```

<a id="sym-2078784"></a>

## asio::ip::address_v4::is_multicast

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 134 · function

```
bool asio::ip::address_v4::is_multicast() const
```

AST · строки 134–137

```
136 Возвращает (to_uint() & 0xF0000000) == 0xE0000000
```

<a id="sym-2078785"></a>

## asio::ip::address_v4::broadcast

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 140 · function

```
address_v4 asio::ip::address_v4::broadcast(const address_v4 & addr,const address_v4 & mask)
```

AST · строки 140–143

```
142 Возвращает address_v4(addr.to_uint() | (mask.to_uint() ^ 0xFFFFFFFF))
```

<a id="sym-2078786"></a>

## asio::ip::address_v4::netmask

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 145 · function

```
address_v4 asio::ip::address_v4::netmask(const address_v4 & addr)
```

AST · строки 145–154

```
147 Если (addr.is_class_a())
148   Возвращает address_v4(0xFF000000)
149 Если (addr.is_class_b())
150   Возвращает address_v4(0xFFFF0000)
151 Если (addr.is_class_c())
152   Возвращает address_v4(0xFFFFFF00)
153 Возвращает address_v4(0xFFFFFFFF)
```

<a id="sym-2078787"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 157 · function

```
address_v4 asio::ip::make_address_v4(const char * str)
```

AST · строки 157–163

```
159 Объявляет — asio::error_code ec;
160 Объявляет — address_v4 addr = make_address_v4(str, ec);
161 Вызывает asio::detail::throw_error(ec)
162 Возвращает addr
```

<a id="sym-2078788"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 165 · function

```
address_v4 asio::ip::make_address_v4(const char * str,asio::error_code & ec)
```

AST · строки 165–173

```
168 Объявляет — address_v4::bytes_type bytes;
169 Если (asio::detail::socket_ops::inet_pton( ASIO_OS_DEF(AF_INET), str, &bytes, 0, ec) <= 0)
171   Возвращает address_v4()
172 Возвращает address_v4(bytes)
```

<a id="sym-2078789"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 175 · function

```
address_v4 asio::ip::make_address_v4(const std::string & str)
```

AST · строки 175–178

```
177 Возвращает make_address_v4(str.c_str())
```

<a id="sym-2078790"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 180 · function

```
address_v4 asio::ip::make_address_v4(const std::string & str,asio::error_code & ec)
```

AST · строки 180–184

```
183 Возвращает make_address_v4(str.c_str(), ec)
```

<a id="sym-2078791"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 188 · function

```
address_v4 asio::ip::make_address_v4(string_view str)
```

AST · строки 188–191

```
190 Возвращает make_address_v4(static_cast<std::string>(str))
```

<a id="sym-2078792"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v4.ipp, строка 193 · function

```
address_v4 asio::ip::make_address_v4(string_view str,asio::error_code & ec)
```

AST · строки 193–197

```
196 Возвращает make_address_v4(static_cast<std::string>(str), ec)
```

<a id="sym-2078793"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.hpp, строка 29 · function

```
address_v6 asio::ip::address_v6::from_string(const char * str)
```

Возвращает результат asio::ip::make_address_v6 с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает asio::ip::make_address_v6(str)
```

<a id="sym-2078794"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.hpp, строка 34 · function

```
address_v6 asio::ip::address_v6::from_string(const char * str,asio::error_code & ec)
```

Возвращает результат asio::ip::make_address_v6 с аргументами str, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–38

```
37 Возвращает asio::ip::make_address_v6(str, ec)
```

<a id="sym-2078795"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.hpp, строка 40 · function

```
address_v6 asio::ip::address_v6::from_string(const std::string & str)
```

Возвращает результат asio::ip::make_address_v6 с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает asio::ip::make_address_v6(str)
```

<a id="sym-2078796"></a>

## asio::ip::address_v6::from_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.hpp, строка 45 · function

```
address_v6 asio::ip::address_v6::from_string(const std::string & str,asio::error_code & ec)
```

Возвращает результат asio::ip::make_address_v6 с аргументами str, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает asio::ip::make_address_v6(str, ec)
```

<a id="sym-2078797"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.hpp, строка 54 · function

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const address_v6 & addr)
```

Границы Ctags · строки 54–58

```
57 Возвращает os << addr.to_string().c_str()
```

<a id="sym-2078798"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 34 · function

```
asio::ip::address_v6::address_v6()
```

AST · строки 34–38

```
35 Инициализирует — : addr_(), scope_id_(0)
37 Пустое тело функции.
```

<a id="sym-2078799"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 40 · function

```
asio::ip::address_v6::address_v6(const address_v6::bytes_type & bytes,scope_id_type scope)
```

AST · строки 40–57

```
42 Инициализирует — : scope_id_(scope)
44 Ветка препроцессора — #if UCHAR_MAX > 0xFF
45   Цикл — for (std::size_t i = 0; i < bytes.size(); ++i)
47     Если (bytes[i] > 0xFF)
49       Объявляет — std::out_of_range ex("address_v6 from bytes_type");
50       Вызывает asio::detail::throw_exception(ex)
55 Объявляет — using namespace std;
56 Вызывает memcpy(addr_.s6_addr, bytes.data(), 16)
```

<a id="sym-2078800"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 59 · function

```
asio::ip::address_v6::address_v6(const address_v6 & other)
```

AST · строки 59–63

```
60 Инициализирует — : addr_(other.addr_), scope_id_(other.scope_id_)
62 Пустое тело функции.
```

<a id="sym-2078801"></a>

## asio::ip::address_v6::address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 65 · function

```
asio::ip::address_v6::address_v6(address_v6 && other)
```

AST · строки 65–69

```
66 Инициализирует — : addr_(other.addr_), scope_id_(other.scope_id_)
68 Пустое тело функции.
```

<a id="sym-2078802"></a>

## asio::ip::address_v6::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 71 · function

```
address_v6 & asio::ip::address_v6::operator =(const address_v6 & other)
```

Границы Ctags · строки 71–76

```
73 Записывает в addr_ значение other.addr_
74 Записывает в scope_id_ значение other.scope_id_
75 Возвращает *this
```

<a id="sym-2078803"></a>

## asio::ip::address_v6::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 78 · function

```
address_v6 & asio::ip::address_v6::operator =(address_v6 && other)
```

Границы Ctags · строки 78–83

```
80 Записывает в addr_ значение other.addr_
81 Записывает в scope_id_ значение other.scope_id_
82 Возвращает *this
```

<a id="sym-2078804"></a>

## asio::ip::address_v6::to_bytes

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 85 · function

```
address_v6::bytes_type asio::ip::address_v6::to_bytes() const
```

AST · строки 85–91

```
87 Объявляет — using namespace std;
88 Объявляет — bytes_type bytes;
89 Вызывает memcpy(bytes.data(), addr_.s6_addr, 16)
90 Возвращает bytes
```

<a id="sym-2078805"></a>

## asio::ip::address_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 93 · function

```
std::string asio::ip::address_v6::to_string() const
```

AST · строки 93–104

```
95 Объявляет — asio::error_code ec;
96 Объявляет — char addr_str[asio::detail::max_addr_v6_str_len];
97 Объявляет — const char* addr = asio::detail::socket_ops::inet_ntop( ASIO_OS_DEF(AF_INET6), &addr_, addr_str, asio::detail::max_addr_v6_str_len, scope_id_, ec);
101 Если (addr == 0)
102   Вызывает asio::detail::throw_error(ec)
103 Возвращает addr
```

<a id="sym-2078806"></a>

## asio::ip::address_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 107 · function

```
std::string asio::ip::address_v6::to_string(asio::error_code & ec) const
```

AST · строки 107–117

```
109 Объявляет — char addr_str[asio::detail::max_addr_v6_str_len];
110 Объявляет — const char* addr = asio::detail::socket_ops::inet_ntop( ASIO_OS_DEF(AF_INET6), &addr_, addr_str, asio::detail::max_addr_v6_str_len, scope_id_, ec);
114 Если (addr == 0)
115   Возвращает std::string()
116 Возвращает addr
```

<a id="sym-2078807"></a>

## asio::ip::address_v6::to_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 119 · function

```
address_v4 asio::ip::address_v6::to_v4() const
```

AST · строки 119–130

```
121 Если (!is_v4_mapped() && !is_v4_compatible())
123   Объявляет — bad_address_cast ex;
124   Вызывает asio::detail::throw_exception(ex)
127 Объявляет — address_v4::bytes_type v4_bytes = { { addr_.s6_addr[12], addr_.s6_addr[13], addr_.s6_addr[14], addr_.s6_addr[15] } };
129 Возвращает address_v4(v4_bytes)
```

<a id="sym-2078808"></a>

## asio::ip::address_v6::is_loopback

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 133 · function

```
bool asio::ip::address_v6::is_loopback() const
```

AST · строки 133–143

```
135 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0) && (addr_.s6_addr[11] == 0) && (addr_.s6_addr[12] == 0) && (addr_.s6_addr[13] == 0) && (addr_.s6_addr[14] == 0) && (addr_.s6_addr[15] == 1))
```

<a id="sym-2078809"></a>

## asio::ip::address_v6::is_unspecified

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 145 · function

```
bool asio::ip::address_v6::is_unspecified() const
```

AST · строки 145–155

```
147 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0) && (addr_.s6_addr[11] == 0) && (addr_.s6_addr[12] == 0) && (addr_.s6_addr[13] == 0) && (addr_.s6_addr[14] == 0) && (addr_.s6_addr[15] == 0))
```

<a id="sym-2078810"></a>

## asio::ip::address_v6::is_link_local

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 157 · function

```
bool asio::ip::address_v6::is_link_local() const
```

AST · строки 157–160

```
159 Возвращает ((addr_.s6_addr[0] == 0xfe) && ((addr_.s6_addr[1] & 0xc0) == 0x80))
```

<a id="sym-2078811"></a>

## asio::ip::address_v6::is_site_local

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 162 · function

```
bool asio::ip::address_v6::is_site_local() const
```

AST · строки 162–165

```
164 Возвращает ((addr_.s6_addr[0] == 0xfe) && ((addr_.s6_addr[1] & 0xc0) == 0xc0))
```

<a id="sym-2078812"></a>

## asio::ip::address_v6::is_v4_mapped

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 167 · function

```
bool asio::ip::address_v6::is_v4_mapped() const
```

AST · строки 167–175

```
169 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0xff) && (addr_.s6_addr[11] == 0xff))
```

<a id="sym-2078813"></a>

## asio::ip::address_v6::is_v4_compatible

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 178 · function

```
bool asio::ip::address_v6::is_v4_compatible() const
```

AST · строки 178–190

```
180 Возвращает ((addr_.s6_addr[0] == 0) && (addr_.s6_addr[1] == 0) && (addr_.s6_addr[2] == 0) && (addr_.s6_addr[3] == 0) && (addr_.s6_addr[4] == 0) && (addr_.s6_addr[5] == 0) && (addr_.s6_addr[6] == 0) && (addr_.s6_addr[7] == 0) && (addr_.s6_addr[8] == 0) && (addr_.s6_addr[9] == 0) && (addr_.s6_addr[10] == 0) && (addr_.s6_addr[11] == 0) && !((addr_.s6_addr[12] == 0) && (addr_.s6_addr[13] == 0) && (addr_.s6_addr[14] == 0) && ((addr_.s6_addr[15] == 0) || (addr_.s6_addr[15] == 1))))
```

<a id="sym-2078814"></a>

## asio::ip::address_v6::is_multicast

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 193 · function

```
bool asio::ip::address_v6::is_multicast() const
```

AST · строки 193–196

```
195 Возвращает (addr_.s6_addr[0] == 0xff)
```

<a id="sym-2078815"></a>

## asio::ip::address_v6::is_multicast_global

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 198 · function

```
bool asio::ip::address_v6::is_multicast_global() const
```

AST · строки 198–201

```
200 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x0e))
```

<a id="sym-2078816"></a>

## asio::ip::address_v6::is_multicast_link_local

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 203 · function

```
bool asio::ip::address_v6::is_multicast_link_local() const
```

AST · строки 203–206

```
205 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x02))
```

<a id="sym-2078817"></a>

## asio::ip::address_v6::is_multicast_node_local

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 208 · function

```
bool asio::ip::address_v6::is_multicast_node_local() const
```

AST · строки 208–211

```
210 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x01))
```

<a id="sym-2078818"></a>

## asio::ip::address_v6::is_multicast_org_local

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 213 · function

```
bool asio::ip::address_v6::is_multicast_org_local() const
```

AST · строки 213–216

```
215 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x08))
```

<a id="sym-2078819"></a>

## asio::ip::address_v6::is_multicast_site_local

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 218 · function

```
bool asio::ip::address_v6::is_multicast_site_local() const
```

AST · строки 218–221

```
220 Возвращает ((addr_.s6_addr[0] == 0xff) && ((addr_.s6_addr[1] & 0x0f) == 0x05))
```

<a id="sym-2078820"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 223 · function

```
bool asio::ip::operator ==(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 223–229

```
225 Объявляет — using namespace std;
226 Возвращает memcmp(&a1.addr_, &a2.addr_, sizeof(asio::detail::in6_addr_type)) == 0 && a1.scope_id_ == a2.scope_id_
```

<a id="sym-2078821"></a>

## asio::ip::operator <

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 231 · function

```
bool asio::ip::operator <(const address_v6 & a1,const address_v6 & a2)
```

AST · строки 231–241

```
233 Объявляет — using namespace std;
234 Объявляет — int memcmp_result = memcmp(&a1.addr_, &a2.addr_, sizeof(asio::detail::in6_addr_type));
236 Если (memcmp_result < 0)
237   Возвращает true
238 Если (memcmp_result > 0)
239   Возвращает false
240 Возвращает a1.scope_id_ < a2.scope_id_
```

<a id="sym-2078822"></a>

## asio::ip::address_v6::loopback

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 243 · function

```
address_v6 asio::ip::address_v6::loopback()
```

AST · строки 243–248

```
245 Объявляет — address_v6 tmp;
246 Записывает в tmp.addr_.s6_addr[15] значение 1
247 Возвращает tmp
```

<a id="sym-2078823"></a>

## asio::ip::address_v6::v4_mapped

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 251 · function

```
address_v6 asio::ip::address_v6::v4_mapped(const address_v4 & addr)
```

AST · строки 251–257

```
253 Объявляет — address_v4::bytes_type v4_bytes = addr.to_bytes();
254 Объявляет — bytes_type v6_bytes = { { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, v4_bytes[0], v4_bytes[1], v4_bytes[2], v4_bytes[3] } };
256 Возвращает address_v6(v6_bytes)
```

<a id="sym-2078824"></a>

## asio::ip::address_v6::v4_compatible

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 259 · function

```
address_v6 asio::ip::address_v6::v4_compatible(const address_v4 & addr)
```

AST · строки 259–265

```
261 Объявляет — address_v4::bytes_type v4_bytes = addr.to_bytes();
262 Объявляет — bytes_type v6_bytes = { { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, v4_bytes[0], v4_bytes[1], v4_bytes[2], v4_bytes[3] } };
264 Возвращает address_v6(v6_bytes)
```

<a id="sym-2078825"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 268 · function

```
address_v6 asio::ip::make_address_v6(const char * str)
```

AST · строки 268–274

```
270 Объявляет — asio::error_code ec;
271 Объявляет — address_v6 addr = make_address_v6(str, ec);
272 Вызывает asio::detail::throw_error(ec)
273 Возвращает addr
```

<a id="sym-2078826"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 276 · function

```
address_v6 asio::ip::make_address_v6(const char * str,asio::error_code & ec)
```

AST · строки 276–285

```
279 Объявляет — address_v6::bytes_type bytes;
280 Объявляет — unsigned long scope_id = 0;
281 Если (asio::detail::socket_ops::inet_pton( ASIO_OS_DEF(AF_INET6), str, &bytes[0], &scope_id, ec) <= 0)
283   Возвращает address_v6()
284 Возвращает address_v6(bytes, scope_id)
```

<a id="sym-2078827"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 287 · function

```
address_v6 asio::ip::make_address_v6(const std::string & str)
```

AST · строки 287–290

```
289 Возвращает make_address_v6(str.c_str())
```

<a id="sym-2078828"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 292 · function

```
address_v6 asio::ip::make_address_v6(const std::string & str,asio::error_code & ec)
```

AST · строки 292–296

```
295 Возвращает make_address_v6(str.c_str(), ec)
```

<a id="sym-2078829"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 300 · function

```
address_v6 asio::ip::make_address_v6(string_view str)
```

AST · строки 300–303

```
302 Возвращает make_address_v6(static_cast<std::string>(str))
```

<a id="sym-2078830"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 305 · function

```
address_v6 asio::ip::make_address_v6(string_view str,asio::error_code & ec)
```

AST · строки 305–309

```
308 Возвращает make_address_v6(static_cast<std::string>(str), ec)
```

<a id="sym-2078831"></a>

## asio::ip::make_address_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 313 · function

```
address_v4 asio::ip::make_address_v4(v4_mapped_t,const address_v6 & v6_addr)
```

AST · строки 313–326

```
316 Если (!v6_addr.is_v4_mapped())
318   Объявляет — bad_address_cast ex;
319   Вызывает asio::detail::throw_exception(ex)
322 Объявляет — address_v6::bytes_type v6_bytes = v6_addr.to_bytes();
323 Объявляет — address_v4::bytes_type v4_bytes = { { v6_bytes[12], v6_bytes[13], v6_bytes[14], v6_bytes[15] } };
325 Возвращает address_v4(v4_bytes)
```

<a id="sym-2078832"></a>

## asio::ip::make_address_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/address_v6.ipp, строка 328 · function

```
address_v6 asio::ip::make_address_v6(v4_mapped_t,const address_v4 & v4_addr)
```

AST · строки 328–335

```
331 Объявляет — address_v4::bytes_type v4_bytes = v4_addr.to_bytes();
332 Объявляет — address_v6::bytes_type v6_bytes = { { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, v4_bytes[0], v4_bytes[1], v4_bytes[2], v4_bytes[3] } };
334 Возвращает address_v6(v6_bytes)
```

<a id="sym-2078833"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/impl/basic_endpoint.hpp, строка 28 · function

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const basic_endpoint<InternetProtocol> & endpoint)
```

Границы Ctags · строки 28–34

```
32 Объявляет — asio::ip::detail::endpoint tmp_ep(endpoint.address(), endpoint.port());
33 Возвращает os << tmp_ep.to_string().c_str()
```

<a id="sym-2078834"></a>

## asio::ip::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/impl/host_name.ipp, строка 29 · function

```
std::string asio::ip::host_name()
```

AST · строки 29–39

```
31 Объявляет — char name[1024];
32 Объявляет — asio::error_code ec;
33 Если (asio::detail::socket_ops::gethostname(name, sizeof(name), ec) != 0)
35   Вызывает asio::detail::throw_error(ec)
36   Возвращает std::string()
38 Возвращает std::string(name)
```

<a id="sym-2078835"></a>

## asio::ip::host_name

Source/ThirdParty/asio/1.30.2/asio/ip/impl/host_name.ipp, строка 41 · function

```
std::string asio::ip::host_name(asio::error_code & ec)
```

AST · строки 41–47

```
43 Объявляет — char name[1024];
44 Если (asio::detail::socket_ops::gethostname(name, sizeof(name), ec) != 0)
45   Возвращает std::string()
46 Возвращает std::string(name)
```

<a id="sym-2078836"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.hpp, строка 29 · function

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v4 & addr)
```

Границы Ctags · строки 29–45

```
32 Объявляет — asio::error_code ec;
33 Объявляет — std::string s = addr.to_string(ec);
34 Если (ec)
36   Если (os.exceptions() & std::basic_ostream<Elem, Traits>::failbit)
37     Вызывает asio::detail::throw_error(ec)
38   Иначе
39     Вызывает os.setstate(std::basic_ostream<Elem, Traits>::failbit)
41 Иначе
42   Цикл — for (std::string::iterator i = s.begin(); i != s.end(); ++i)
43     Операция — os << os.widen(*i)
44 Возвращает os
```

<a id="sym-2078837"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 34 · function

```
asio::ip::network_v4::network_v4(const address_v4 & addr,unsigned short prefix_len)
```

AST · строки 34–43

```
35 Инициализирует — : address_(addr), prefix_length_(prefix_len)
38 Если (prefix_len > 32)
40   Объявляет — std::out_of_range ex("prefix length too large");
41   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2078838"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 45 · function

```
asio::ip::network_v4::network_v4(const address_v4 & addr,const address_v4 & mask)
```

AST · строки 45–92

```
46 Инициализирует — : address_(addr), prefix_length_(0)
49 Объявляет — address_v4::bytes_type mask_bytes = mask.to_bytes();
50 Объявляет — bool finished = false;
51 Цикл — for (std::size_t i = 0; i < mask_bytes.size(); ++i)
53   Если (finished)
55     Если (mask_bytes[i])
57       Объявляет — std::invalid_argument ex("non-contiguous netmask");
58       Вызывает asio::detail::throw_exception(ex)
60     Переходит к следующей итерации — continue;
62   Иначе
64     Выбор ветви — switch (mask_bytes[i])
66       Ветка 255
67         Обновляет prefix_length_ операцией += с 8
68         Выходит из ближайшего цикла или switch — break;
69       Ветка 254
70         Обновляет prefix_length_ операцией += с 1
71       Ветка 252
72         Обновляет prefix_length_ операцией += с 1
73       Ветка 248
74         Обновляет prefix_length_ операцией += с 1
75       Ветка 240
76         Обновляет prefix_length_ операцией += с 1
77       Ветка 224
78         Обновляет prefix_length_ операцией += с 1
79       Ветка 192
80         Обновляет prefix_length_ операцией += с 1
81       Ветка 128
82         Обновляет prefix_length_ операцией += с 1
83       Ветка 0
84         Записывает в finished значение true
85         Выходит из ближайшего цикла или switch — break;
86       Ветка default
87         Объявляет — std::out_of_range ex("non-contiguous netmask");
88         Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2078839"></a>

## asio::ip::network_v4::netmask

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 94 · function

```
address_v4 asio::ip::network_v4::netmask() const
```

AST · строки 94–102

```
96 Объявляет — uint32_t nmbits = 0xffffffff;
97 Если (prefix_length_ == 0)
98   Записывает в nmbits значение 0
99 Иначе
100   Записывает в nmbits значение nmbits << (32 - prefix_length_)
101 Возвращает address_v4(nmbits)
```

<a id="sym-2078840"></a>

## asio::ip::network_v4::hosts

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 104 · function

```
address_v4_range asio::ip::network_v4::hosts() const
```

AST · строки 104–109

```
106 Возвращает is_host() ? address_v4_range(address_, address_v4(address_.to_uint() + 1)) : address_v4_range(address_v4(network().to_uint() + 1), broadcast())
```

<a id="sym-2078841"></a>

## asio::ip::network_v4::is_subnet_of

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 111 · function

```
bool asio::ip::network_v4::is_subnet_of(const network_v4 & other) const
```

AST · строки 111–117

```
113 Если (other.prefix_length_ >= prefix_length_)
114   Возвращает false
115 Объявляет — const network_v4 me(address_, other.prefix_length_);
116 Возвращает other.canonical() == me.canonical()
```

<a id="sym-2078842"></a>

## asio::ip::network_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 119 · function

```
std::string asio::ip::network_v4::to_string() const
```

AST · строки 119–125

```
121 Объявляет — asio::error_code ec;
122 Объявляет — std::string addr = to_string(ec);
123 Вызывает asio::detail::throw_error(ec)
124 Возвращает addr
```

<a id="sym-2078843"></a>

## asio::ip::network_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 127 · function

```
std::string asio::ip::network_v4::to_string(asio::error_code & ec) const
```

AST · строки 127–140

```
129 Объявляет — using namespace std;
130 Записывает в ec значение asio::error_code()
131 Объявляет — char prefix_len[16];
132 Ветка препроцессора — #if defined(ASIO_HAS_SNPRINTF)
133   Вызывает snprintf(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
134   Ветка препроцессора — #elif defined(ASIO_HAS_SECURE_RTL)
135     Вызывает sprintf_s(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
136     Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
137       Вызывает sprintf(prefix_len, "/%u", prefix_length_)
139 Возвращает address_.to_string() + prefix_len
```

<a id="sym-2078844"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 142 · function

```
network_v4 asio::ip::make_network_v4(const char * str)
```

AST · строки 142–145

```
144 Возвращает make_network_v4(std::string(str))
```

<a id="sym-2078845"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 147 · function

```
network_v4 asio::ip::make_network_v4(const char * str,asio::error_code & ec)
```

AST · строки 147–150

```
149 Возвращает make_network_v4(std::string(str), ec)
```

<a id="sym-2078846"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 152 · function

```
network_v4 asio::ip::make_network_v4(const std::string & str)
```

AST · строки 152–158

```
154 Объявляет — asio::error_code ec;
155 Объявляет — network_v4 net = make_network_v4(str, ec);
156 Вызывает asio::detail::throw_error(ec)
157 Возвращает net
```

<a id="sym-2078847"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 160 · function

```
network_v4 asio::ip::make_network_v4(const std::string & str,asio::error_code & ec)
```

AST · строки 160–196

```
163 Объявляет — std::string::size_type pos = str.find_first_of("/");
165 Если (pos == std::string::npos)
167   Записывает в ec значение asio::error::invalid_argument
168   Возвращает network_v4()
171 Если (pos == str.size() - 1)
173   Записывает в ec значение asio::error::invalid_argument
174   Возвращает network_v4()
177 Объявляет — std::string::size_type end = str.find_first_not_of("0123456789", pos + 1);
178 Если (end != std::string::npos)
180   Записывает в ec значение asio::error::invalid_argument
181   Возвращает network_v4()
184 Объявляет — const address_v4 addr = make_address_v4(str.substr(0, pos), ec);
185 Если (ec)
186   Возвращает network_v4()
188 Объявляет — const int prefix_len = std::atoi(str.substr(pos + 1).c_str());
189 Если (prefix_len < 0 || prefix_len > 32)
191   Записывает в ec значение asio::error::invalid_argument
192   Возвращает network_v4()
195 Возвращает network_v4(addr, static_cast<unsigned short>(prefix_len))
```

<a id="sym-2078848"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 200 · function

```
network_v4 asio::ip::make_network_v4(string_view str)
```

AST · строки 200–203

```
202 Возвращает make_network_v4(static_cast<std::string>(str))
```

<a id="sym-2078849"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v4.ipp, строка 205 · function

```
network_v4 asio::ip::make_network_v4(string_view str,asio::error_code & ec)
```

AST · строки 205–209

```
208 Возвращает make_network_v4(static_cast<std::string>(str), ec)
```

<a id="sym-2078850"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.hpp, строка 28 · function

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v6 & addr)
```

Границы Ctags · строки 28–44

```
31 Объявляет — asio::error_code ec;
32 Объявляет — std::string s = addr.to_string(ec);
33 Если (ec)
35   Если (os.exceptions() & std::basic_ostream<Elem, Traits>::failbit)
36     Вызывает asio::detail::throw_error(ec)
37   Иначе
38     Вызывает os.setstate(std::basic_ostream<Elem, Traits>::failbit)
40 Иначе
41   Цикл — for (std::string::iterator i = s.begin(); i != s.end(); ++i)
42     Операция — os << os.widen(*i)
43 Возвращает os
```

<a id="sym-2078851"></a>

## asio::ip::network_v6::network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 34 · function

```
asio::ip::network_v6::network_v6(const address_v6 & addr,unsigned short prefix_len)
```

AST · строки 34–43

```
35 Инициализирует — : address_(addr), prefix_length_(prefix_len)
38 Если (prefix_len > 128)
40   Объявляет — std::out_of_range ex("prefix length too large");
41   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2078852"></a>

## asio::ip::network_v6::network

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 45 · function

```
ASIO_DECL address_v6 asio::ip::network_v6::network() const
```

AST · строки 45–56

```
47 Объявляет — address_v6::bytes_type bytes(address_.to_bytes());
48 Цикл — for (std::size_t i = 0; i < 16; ++i)
50   Если (prefix_length_ <= i * 8)
51     Записывает в bytes[i] значение 0
52   Иначе
52     Если (prefix_length_ < (i + 1) * 8)
53       Обновляет bytes[i] операцией &= с 0xFF00 >> (prefix_length_ % 8)
55 Возвращает address_v6(bytes, address_.scope_id())
```

<a id="sym-2078853"></a>

## asio::ip::network_v6::hosts

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 58 · function

```
address_v6_range asio::ip::network_v6::hosts() const
```

AST · строки 58–78

```
60 Объявляет — address_v6::bytes_type begin_bytes(address_.to_bytes());
61 Объявляет — address_v6::bytes_type end_bytes(address_.to_bytes());
62 Цикл — for (std::size_t i = 0; i < 16; ++i)
64   Если (prefix_length_ <= i * 8)
66     Записывает в begin_bytes[i] значение 0
67     Записывает в end_bytes[i] значение 0xFF
69   Иначе
69     Если (prefix_length_ < (i + 1) * 8)
71       Обновляет begin_bytes[i] операцией &= с 0xFF00 >> (prefix_length_ % 8)
72       Обновляет end_bytes[i] операцией |= с 0xFF >> (prefix_length_ % 8)
75 Возвращает address_v6_range( address_v6_iterator(address_v6(begin_bytes, address_.scope_id())), ++address_v6_iterator(address_v6(end_bytes, address_.scope_id())))
```

<a id="sym-2078854"></a>

## asio::ip::network_v6::is_subnet_of

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 80 · function

```
bool asio::ip::network_v6::is_subnet_of(const network_v6 & other) const
```

AST · строки 80–86

```
82 Если (other.prefix_length_ >= prefix_length_)
83   Возвращает false
84 Объявляет — const network_v6 me(address_, other.prefix_length_);
85 Возвращает other.canonical() == me.canonical()
```

<a id="sym-2078855"></a>

## asio::ip::network_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 88 · function

```
std::string asio::ip::network_v6::to_string() const
```

AST · строки 88–94

```
90 Объявляет — asio::error_code ec;
91 Объявляет — std::string addr = to_string(ec);
92 Вызывает asio::detail::throw_error(ec)
93 Возвращает addr
```

<a id="sym-2078856"></a>

## asio::ip::network_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 96 · function

```
std::string asio::ip::network_v6::to_string(asio::error_code & ec) const
```

AST · строки 96–109

```
98 Объявляет — using namespace std;
99 Записывает в ec значение asio::error_code()
100 Объявляет — char prefix_len[16];
101 Ветка препроцессора — #if defined(ASIO_HAS_SNPRINTF)
102   Вызывает snprintf(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
103   Ветка препроцессора — #elif defined(ASIO_HAS_SECURE_RTL)
104     Вызывает sprintf_s(prefix_len, sizeof(prefix_len), "/%u", prefix_length_)
105     Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
106       Вызывает sprintf(prefix_len, "/%u", prefix_length_)
108 Возвращает address_.to_string() + prefix_len
```

<a id="sym-2078857"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 111 · function

```
network_v6 asio::ip::make_network_v6(const char * str)
```

AST · строки 111–114

```
113 Возвращает make_network_v6(std::string(str))
```

<a id="sym-2078858"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 116 · function

```
network_v6 asio::ip::make_network_v6(const char * str,asio::error_code & ec)
```

AST · строки 116–119

```
118 Возвращает make_network_v6(std::string(str), ec)
```

<a id="sym-2078859"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 121 · function

```
network_v6 asio::ip::make_network_v6(const std::string & str)
```

AST · строки 121–127

```
123 Объявляет — asio::error_code ec;
124 Объявляет — network_v6 net = make_network_v6(str, ec);
125 Вызывает asio::detail::throw_error(ec)
126 Возвращает net
```

<a id="sym-2078860"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 129 · function

```
network_v6 asio::ip::make_network_v6(const std::string & str,asio::error_code & ec)
```

AST · строки 129–165

```
132 Объявляет — std::string::size_type pos = str.find_first_of("/");
134 Если (pos == std::string::npos)
136   Записывает в ec значение asio::error::invalid_argument
137   Возвращает network_v6()
140 Если (pos == str.size() - 1)
142   Записывает в ec значение asio::error::invalid_argument
143   Возвращает network_v6()
146 Объявляет — std::string::size_type end = str.find_first_not_of("0123456789", pos + 1);
147 Если (end != std::string::npos)
149   Записывает в ec значение asio::error::invalid_argument
150   Возвращает network_v6()
153 Объявляет — const address_v6 addr = make_address_v6(str.substr(0, pos), ec);
154 Если (ec)
155   Возвращает network_v6()
157 Объявляет — const int prefix_len = std::atoi(str.substr(pos + 1).c_str());
158 Если (prefix_len < 0 || prefix_len > 128)
160   Записывает в ec значение asio::error::invalid_argument
161   Возвращает network_v6()
164 Возвращает network_v6(addr, static_cast<unsigned short>(prefix_len))
```

<a id="sym-2078861"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 169 · function

```
network_v6 asio::ip::make_network_v6(string_view str)
```

AST · строки 169–172

```
171 Возвращает make_network_v6(static_cast<std::string>(str))
```

<a id="sym-2078862"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/impl/network_v6.ipp, строка 174 · function

```
network_v6 asio::ip::make_network_v6(string_view str,asio::error_code & ec)
```

AST · строки 174–178

```
177 Возвращает make_network_v6(static_cast<std::string>(str), ec)
```

<a id="sym-2078863"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 43 · function

```
asio::ip::network_v4::network_v4()
```

AST · строки 43–47

```
44 Инициализирует — : address_(), prefix_length_(0)
46 Пустое тело функции.
```

<a id="sym-2078864"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 50 · prototype

```
ASIO_DECL asio::ip::network_v4::network_v4(const address_v4 & addr,unsigned short prefix_len)
```

Комментарий исходника

```
Construct a network based on the specified address and prefix length.
```

<a id="sym-2078865"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 54 · prototype

```
ASIO_DECL asio::ip::network_v4::network_v4(const address_v4 & addr,const address_v4 & mask)
```

Комментарий исходника

```
Construct network based on the specified address and netmask.
```

<a id="sym-2078866"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 58 · function

```
asio::ip::network_v4::network_v4(const network_v4 & other)
```

AST · строки 58–62

```
59 Инициализирует — : address_(other.address_), prefix_length_(other.prefix_length_)
61 Пустое тело функции.
```

<a id="sym-2078867"></a>

## asio::ip::network_v4::network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 65 · function

```
asio::ip::network_v4::network_v4(network_v4 && other)
```

AST · строки 65–69

```
66 Инициализирует — : address_(static_cast<address_v4&&>(other.address_)), prefix_length_(other.prefix_length_)
68 Пустое тело функции.
```

<a id="sym-2078868"></a>

## asio::ip::network_v4::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 72 · function

```
network_v4 & asio::ip::network_v4::operator =(const network_v4 & other)
```

Границы Ctags · строки 72–77

```
74 Записывает в address_ значение other.address_
75 Записывает в prefix_length_ значение other.prefix_length_
76 Возвращает *this
```

<a id="sym-2078869"></a>

## asio::ip::network_v4::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 80 · function

```
network_v4 & asio::ip::network_v4::operator =(network_v4 && other)
```

Границы Ctags · строки 80–85

```
82 Записывает в address_ значение static_cast<address_v4&&>(other.address_)
83 Записывает в prefix_length_ значение other.prefix_length_
84 Возвращает *this
```

<a id="sym-2078870"></a>

## asio::ip::network_v4::address

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 88 · function

```
address_v4 asio::ip::network_v4::address() const
```

AST · строки 88–91

```
90 Возвращает address_
```

<a id="sym-2078871"></a>

## asio::ip::network_v4::prefix_length

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 95 · function

```
unsigned short asio::ip::network_v4::prefix_length() const
```

AST · строки 95–98

```
97 Возвращает prefix_length_
```

<a id="sym-2078872"></a>

## asio::ip::network_v4::netmask

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 101 · prototype

```
ASIO_DECL address_v4 asio::ip::network_v4::netmask() const
```

Комментарий исходника

```
Obtain the netmask that was specified when the network object was created.
```

<a id="sym-2078873"></a>

## asio::ip::network_v4::network

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 104 · function

```
address_v4 asio::ip::network_v4::network() const
```

AST · строки 104–107

```
106 Возвращает address_v4(address_.to_uint() & netmask().to_uint())
```

<a id="sym-2078874"></a>

## asio::ip::network_v4::broadcast

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 110 · function

```
address_v4 asio::ip::network_v4::broadcast() const
```

AST · строки 110–113

```
112 Возвращает address_v4(network().to_uint() | (netmask().to_uint() ^ 0xFFFFFFFF))
```

<a id="sym-2078875"></a>

## asio::ip::network_v4::hosts

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 116 · prototype

```
ASIO_DECL address_v4_range asio::ip::network_v4::hosts() const
```

Комментарий исходника

```
Obtain an address range corresponding to the hosts in the network.
```

<a id="sym-2078876"></a>

## asio::ip::network_v4::canonical

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 119 · function

```
network_v4 asio::ip::network_v4::canonical() const
```

AST · строки 119–122

```
121 Возвращает network_v4(network(), prefix_length())
```

<a id="sym-2078877"></a>

## asio::ip::network_v4::is_host

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 125 · function

```
bool asio::ip::network_v4::is_host() const
```

Результат определяет оператор == для левого операнда prefix_length_ и правого операнда 32.

AST · строки 125–128

```
127 Возвращает prefix_length_ == 32
```

<a id="sym-2078878"></a>

## asio::ip::network_v4::is_subnet_of

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 131 · prototype

```
ASIO_DECL bool asio::ip::network_v4::is_subnet_of(const network_v4 & other) const
```

Комментарий исходника

```
Test if a network is a real subnet of another network.
```

<a id="sym-2078879"></a>

## asio::ip::network_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 134 · prototype

```
ASIO_DECL std::string asio::ip::network_v4::to_string() const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-2078880"></a>

## asio::ip::network_v4::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 137 · prototype

```
ASIO_DECL std::string asio::ip::network_v4::to_string(asio::error_code & ec) const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-2078881"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 140 · function

```
bool asio::ip::operator ==(const network_v4 & a,const network_v4 & b)
```

AST · строки 140–143

```
142 Возвращает a.address_ == b.address_ && a.prefix_length_ == b.prefix_length_
```

<a id="sym-2078882"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 146 · function

```
bool asio::ip::operator !=(const network_v4 & a,const network_v4 & b)
```

AST · строки 146–149

```
148 Возвращает !(a == b)
```

<a id="sym-2078883"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 160 · function

```
network_v4 asio::ip::make_network_v4(const address_v4 & addr,unsigned short prefix_len)
```

Возвращает результат network_v4 с аргументами addr, prefix_len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–164

```
163 Возвращает network_v4(addr, prefix_len)
```

<a id="sym-2078884"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 170 · function

```
network_v4 asio::ip::make_network_v4(const address_v4 & addr,const address_v4 & mask)
```

Возвращает результат network_v4 с аргументами addr, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–174

```
173 Возвращает network_v4(addr, mask)
```

<a id="sym-2078885"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 181 · prototype

```
ASIO_DECL network_v4 asio::ip::make_network_v4(const char * str)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-2078886"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 188 · prototype

```
ASIO_DECL network_v4 asio::ip::make_network_v4(const char * str,asio::error_code & ec)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-2078887"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 196 · prototype

```
ASIO_DECL network_v4 asio::ip::make_network_v4(const std::string & str)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-2078888"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 203 · prototype

```
ASIO_DECL network_v4 asio::ip::make_network_v4(const std::string & str,asio::error_code & ec)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-2078889"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 214 · prototype

```
ASIO_DECL network_v4 asio::ip::make_network_v4(string_view str)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-2078890"></a>

## asio::ip::make_network_v4

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 221 · prototype

```
ASIO_DECL network_v4 asio::ip::make_network_v4(string_view str,asio::error_code & ec)
```

Комментарий исходника

```
@relates network_v4
```

<a id="sym-2078891"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/network_v4.hpp, строка 242 · prototype

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v4 & net)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078836)

Комментарий исходника

```
Used to output a human-readable string for a specified network.

@param os The output stream to which the string will be written.

@param net The network to be written.

@return The output stream.

@relates asio::ip::address_v4
```

<a id="sym-2078892"></a>

## asio::ip::network_v6::network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 43 · function

```
asio::ip::network_v6::network_v6()
```

AST · строки 43–47

```
44 Инициализирует — : address_(), prefix_length_(0)
46 Пустое тело функции.
```

<a id="sym-2078893"></a>

## asio::ip::network_v6::network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 50 · prototype

```
ASIO_DECL asio::ip::network_v6::network_v6(const address_v6 & addr,unsigned short prefix_len)
```

Комментарий исходника

```
Construct a network based on the specified address and prefix length.
```

<a id="sym-2078894"></a>

## asio::ip::network_v6::network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 54 · function

```
asio::ip::network_v6::network_v6(const network_v6 & other)
```

AST · строки 54–58

```
55 Инициализирует — : address_(other.address_), prefix_length_(other.prefix_length_)
57 Пустое тело функции.
```

<a id="sym-2078895"></a>

## asio::ip::network_v6::network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 61 · function

```
asio::ip::network_v6::network_v6(network_v6 && other)
```

AST · строки 61–65

```
62 Инициализирует — : address_(static_cast<address_v6&&>(other.address_)), prefix_length_(other.prefix_length_)
64 Пустое тело функции.
```

<a id="sym-2078896"></a>

## asio::ip::network_v6::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 68 · function

```
network_v6 & asio::ip::network_v6::operator =(const network_v6 & other)
```

Границы Ctags · строки 68–73

```
70 Записывает в address_ значение other.address_
71 Записывает в prefix_length_ значение other.prefix_length_
72 Возвращает *this
```

<a id="sym-2078897"></a>

## asio::ip::network_v6::operator =

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 76 · function

```
network_v6 & asio::ip::network_v6::operator =(network_v6 && other)
```

Границы Ctags · строки 76–81

```
78 Записывает в address_ значение static_cast<address_v6&&>(other.address_)
79 Записывает в prefix_length_ значение other.prefix_length_
80 Возвращает *this
```

<a id="sym-2078898"></a>

## asio::ip::network_v6::address

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 84 · function

```
address_v6 asio::ip::network_v6::address() const
```

AST · строки 84–87

```
86 Возвращает address_
```

<a id="sym-2078899"></a>

## asio::ip::network_v6::prefix_length

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 91 · function

```
unsigned short asio::ip::network_v6::prefix_length() const
```

AST · строки 91–94

```
93 Возвращает prefix_length_
```

<a id="sym-2078900"></a>

## asio::ip::network_v6::network

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 97 · prototype

```
ASIO_DECL address_v6 asio::ip::network_v6::network() const
```

[Разбор связанной реализации](symbols-2079.md#sym-2078852)

Комментарий исходника

```
Obtain an address object that represents the network address.
```

<a id="sym-2078901"></a>

## asio::ip::network_v6::hosts

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 100 · prototype

```
ASIO_DECL address_v6_range asio::ip::network_v6::hosts() const
```

Комментарий исходника

```
Obtain an address range corresponding to the hosts in the network.
```

<a id="sym-2078902"></a>

## asio::ip::network_v6::canonical

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 103 · function

```
network_v6 asio::ip::network_v6::canonical() const
```

AST · строки 103–106

```
105 Возвращает network_v6(network(), prefix_length())
```

<a id="sym-2078903"></a>

## asio::ip::network_v6::is_host

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 109 · function

```
bool asio::ip::network_v6::is_host() const
```

Результат определяет оператор == для левого операнда prefix_length_ и правого операнда 128.

AST · строки 109–112

```
111 Возвращает prefix_length_ == 128
```

<a id="sym-2078904"></a>

## asio::ip::network_v6::is_subnet_of

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 115 · prototype

```
ASIO_DECL bool asio::ip::network_v6::is_subnet_of(const network_v6 & other) const
```

Комментарий исходника

```
Test if a network is a real subnet of another network.
```

<a id="sym-2078905"></a>

## asio::ip::network_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 118 · prototype

```
ASIO_DECL std::string asio::ip::network_v6::to_string() const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-2078906"></a>

## asio::ip::network_v6::to_string

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 121 · prototype

```
ASIO_DECL std::string asio::ip::network_v6::to_string(asio::error_code & ec) const
```

Комментарий исходника

```
Get the network as an address in dotted decimal format.
```

<a id="sym-2078907"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 124 · function

```
bool asio::ip::operator ==(const network_v6 & a,const network_v6 & b)
```

AST · строки 124–127

```
126 Возвращает a.address_ == b.address_ && a.prefix_length_ == b.prefix_length_
```

<a id="sym-2078908"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 130 · function

```
bool asio::ip::operator !=(const network_v6 & a,const network_v6 & b)
```

AST · строки 130–133

```
132 Возвращает !(a == b)
```

<a id="sym-2078909"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 144 · function

```
network_v6 asio::ip::make_network_v6(const address_v6 & addr,unsigned short prefix_len)
```

Возвращает результат network_v6 с аргументами addr, prefix_len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–148

```
147 Возвращает network_v6(addr, prefix_len)
```

<a id="sym-2078910"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 155 · prototype

```
ASIO_DECL network_v6 asio::ip::make_network_v6(const char * str)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-2078911"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 162 · prototype

```
ASIO_DECL network_v6 asio::ip::make_network_v6(const char * str,asio::error_code & ec)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-2078912"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 170 · prototype

```
ASIO_DECL network_v6 asio::ip::make_network_v6(const std::string & str)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-2078913"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 177 · prototype

```
ASIO_DECL network_v6 asio::ip::make_network_v6(const std::string & str,asio::error_code & ec)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-2078914"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 188 · prototype

```
ASIO_DECL network_v6 asio::ip::make_network_v6(string_view str)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-2078915"></a>

## asio::ip::make_network_v6

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 195 · prototype

```
ASIO_DECL network_v6 asio::ip::make_network_v6(string_view str,asio::error_code & ec)
```

Комментарий исходника

```
@relates network_v6
```

<a id="sym-2078916"></a>

## asio::ip::operator <<

Source/ThirdParty/asio/1.30.2/asio/ip/network_v6.hpp, строка 216 · prototype

```
std::basic_ostream<Elem,Traits> & asio::ip::operator <<(std::basic_ostream<Elem,Traits> & os,const network_v6 & net)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078850)

Комментарий исходника

```
Used to output a human-readable string for a specified network.

@param os The output stream to which the string will be written.

@param net The network to be written.

@return The output stream.

@relates asio::ip::address_v6
```

<a id="sym-2078917"></a>

## asio::ip::resolver_base::~resolver_base

Source/ThirdParty/asio/1.30.2/asio/ip/resolver_base.hpp, строка 119 · function

```
asio::ip::resolver_base::~resolver_base()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-2078918"></a>

## asio::ip::resolver_query_base::~resolver_query_base

Source/ThirdParty/asio/1.30.2/asio/ip/resolver_query_base.hpp, строка 33 · function

```
asio::ip::resolver_query_base::~resolver_query_base()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-2078919"></a>

## asio::ip::tcp::v4

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 52 · function

```
tcp asio::ip::tcp::v4()
```

AST · строки 52–55

```
54 Возвращает tcp(ASIO_OS_DEF(AF_INET))
```

<a id="sym-2078920"></a>

## asio::ip::tcp::v6

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 58 · function

```
tcp asio::ip::tcp::v6()
```

AST · строки 58–61

```
60 Возвращает tcp(ASIO_OS_DEF(AF_INET6))
```

<a id="sym-2078921"></a>

## asio::ip::tcp::type

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 64 · function

```
int asio::ip::tcp::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_STREAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ASIO_OS_DEF(SOCK_STREAM)
```

<a id="sym-2078922"></a>

## asio::ip::tcp::protocol

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 70 · function

```
int asio::ip::tcp::protocol() const
```

Возвращает результат ASIO_OS_DEF с аргументами IPPROTO_TCP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает ASIO_OS_DEF(IPPROTO_TCP)
```

<a id="sym-2078923"></a>

## asio::ip::tcp::family

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 76 · function

```
int asio::ip::tcp::family() const
```

AST · строки 76–79

```
78 Возвращает family_
```

<a id="sym-2078924"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 129 · function

```
bool asio::ip::operator ==(const tcp & p1,const tcp & p2)
```

Результат определяет оператор == для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 129–132

```
131 Возвращает p1.family_ == p2.family_
```

<a id="sym-2078925"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 135 · function

```
bool asio::ip::operator !=(const tcp & p1,const tcp & p2)
```

Результат определяет оператор != для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 135–138

```
137 Возвращает p1.family_ != p2.family_
```

<a id="sym-2078926"></a>

## asio::ip::tcp::tcp

Source/ThirdParty/asio/1.30.2/asio/ip/tcp.hpp, строка 142 · function

```
asio::ip::tcp::tcp(int protocol_family)
```

AST · строки 142–145

```
143 Инициализирует — : family_(protocol_family)
144 Пустое тело функции.
```

<a id="sym-2078927"></a>

## asio::ip::udp::v4

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 49 · function

```
udp asio::ip::udp::v4()
```

AST · строки 49–52

```
51 Возвращает udp(ASIO_OS_DEF(AF_INET))
```

<a id="sym-2078928"></a>

## asio::ip::udp::v6

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 55 · function

```
udp asio::ip::udp::v6()
```

AST · строки 55–58

```
57 Возвращает udp(ASIO_OS_DEF(AF_INET6))
```

<a id="sym-2078929"></a>

## asio::ip::udp::type

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 61 · function

```
int asio::ip::udp::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_DGRAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ASIO_OS_DEF(SOCK_DGRAM)
```

<a id="sym-2078930"></a>

## asio::ip::udp::protocol

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 67 · function

```
int asio::ip::udp::protocol() const
```

Возвращает результат ASIO_OS_DEF с аргументами IPPROTO_UDP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает ASIO_OS_DEF(IPPROTO_UDP)
```

<a id="sym-2078931"></a>

## asio::ip::udp::family

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 73 · function

```
int asio::ip::udp::family() const
```

AST · строки 73–76

```
75 Возвращает family_
```

<a id="sym-2078932"></a>

## asio::ip::operator ==

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 85 · function

```
bool asio::ip::operator ==(const udp & p1,const udp & p2)
```

Результат определяет оператор == для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 85–88

```
87 Возвращает p1.family_ == p2.family_
```

<a id="sym-2078933"></a>

## asio::ip::operator !=

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 91 · function

```
bool asio::ip::operator !=(const udp & p1,const udp & p2)
```

Результат определяет оператор != для левого операнда p1.family_ и правого операнда p2.family_.

AST · строки 91–94

```
93 Возвращает p1.family_ != p2.family_
```

<a id="sym-2078934"></a>

## asio::ip::udp::udp

Source/ThirdParty/asio/1.30.2/asio/ip/udp.hpp, строка 98 · function

```
asio::ip::udp::udp(int protocol_family)
```

AST · строки 98–101

```
99 Инициализирует — : family_(protocol_family)
100 Пустое тело функции.
```

<a id="sym-2078935"></a>

## asio::detail::is_read_buffered_helper

Source/ThirdParty/asio/1.30.2/asio/is_read_buffered.hpp, строка 29 · prototype

```
char asio::detail::is_read_buffered_helper(buffered_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078936"></a>

## asio::detail::is_read_buffered_helper

Source/ThirdParty/asio/1.30.2/asio/is_read_buffered.hpp, строка 32 · prototype

```
char asio::detail::is_read_buffered_helper(buffered_read_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078937"></a>

## asio::detail::is_read_buffered_helper

Source/ThirdParty/asio/1.30.2/asio/is_read_buffered.hpp, строка 35 · prototype

```
is_read_buffered_big_type asio::detail::is_read_buffered_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078938"></a>

## asio::detail::is_write_buffered_helper

Source/ThirdParty/asio/1.30.2/asio/is_write_buffered.hpp, строка 29 · prototype

```
char asio::detail::is_write_buffered_helper(buffered_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078939"></a>

## asio::detail::is_write_buffered_helper

Source/ThirdParty/asio/1.30.2/asio/is_write_buffered.hpp, строка 32 · prototype

```
char asio::detail::is_write_buffered_helper(buffered_write_stream<Stream> * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078940"></a>

## asio::detail::is_write_buffered_helper

Source/ThirdParty/asio/1.30.2/asio/is_write_buffered.hpp, строка 35 · prototype

```
is_write_buffered_big_type asio::detail::is_write_buffered_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2078941"></a>

## asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 63 · function

```
asio::local::basic_endpoint::basic_endpoint()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-2078942"></a>

## asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 68 · function

```
asio::local::basic_endpoint::basic_endpoint(const char * path_name)
```

AST · строки 68–71

```
69 Инициализирует — : impl_(path_name)
70 Пустое тело функции.
```

<a id="sym-2078943"></a>

## asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 74 · function

```
asio::local::basic_endpoint::basic_endpoint(const std::string & path_name)
```

AST · строки 74–77

```
75 Инициализирует — : impl_(path_name)
76 Пустое тело функции.
```

<a id="sym-2078944"></a>

## asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 81 · function

```
asio::local::basic_endpoint::basic_endpoint(string_view path_name)
```

AST · строки 81–84

```
82 Инициализирует — : impl_(path_name)
83 Пустое тело функции.
```

<a id="sym-2078945"></a>

## asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 88 · function

```
asio::local::basic_endpoint::basic_endpoint(const basic_endpoint & other)
```

AST · строки 88–91

```
89 Инициализирует — : impl_(other.impl_)
90 Пустое тело функции.
```

<a id="sym-2078946"></a>

## asio::local::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 94 · function

```
asio::local::basic_endpoint::basic_endpoint(basic_endpoint && other)
```

AST · строки 94–97

```
95 Инициализирует — : impl_(other.impl_)
96 Пустое тело функции.
```

<a id="sym-2078947"></a>

## asio::local::basic_endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 100 · function

```
basic_endpoint & asio::local::basic_endpoint::operator =(const basic_endpoint & other)
```

Границы Ctags · строки 100–104

```
102 Записывает в impl_ значение other.impl_
103 Возвращает *this
```

<a id="sym-2078948"></a>

## asio::local::basic_endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 107 · function

```
basic_endpoint & asio::local::basic_endpoint::operator =(basic_endpoint && other)
```

Границы Ctags · строки 107–111

```
109 Записывает в impl_ значение other.impl_
110 Возвращает *this
```

<a id="sym-2078949"></a>

## asio::local::basic_endpoint::protocol

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 114 · function

```
protocol_type asio::local::basic_endpoint::protocol() const
```

Возвращает результат protocol_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает protocol_type()
```

<a id="sym-2078950"></a>

## asio::local::basic_endpoint::data

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 120 · function

```
data_type * asio::local::basic_endpoint::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает impl_.data()
```

<a id="sym-2078951"></a>

## asio::local::basic_endpoint::data

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 126 · function

```
const data_type * asio::local::basic_endpoint::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает impl_.data()
```

<a id="sym-2078952"></a>

## asio::local::basic_endpoint::size

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 132 · function

```
std::size_t asio::local::basic_endpoint::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает impl_.size()
```

<a id="sym-2078953"></a>

## asio::local::basic_endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 138 · function

```
void asio::local::basic_endpoint::resize(std::size_t new_size)
```

Передаёт управление impl_.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает impl_.resize(new_size)
```

<a id="sym-2078954"></a>

## asio::local::basic_endpoint::capacity

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 144 · function

```
std::size_t asio::local::basic_endpoint::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает impl_.capacity()
```

<a id="sym-2078955"></a>

## asio::local::basic_endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 150 · function

```
std::string asio::local::basic_endpoint::path() const
```

Возвращает результат impl_.path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает impl_.path()
```

<a id="sym-2078956"></a>

## asio::local::basic_endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 156 · function

```
void asio::local::basic_endpoint::path(const char * p)
```

Передаёт управление impl_.path с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает impl_.path(p)
```

<a id="sym-2078957"></a>

## asio::local::basic_endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 162 · function

```
void asio::local::basic_endpoint::path(const std::string & p)
```

Передаёт управление impl_.path с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает impl_.path(p)
```

<a id="sym-2078958"></a>

## asio::local::operator ==

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 168 · function

```
bool asio::local::operator ==(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор == для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 168–172

```
171 Возвращает e1.impl_ == e2.impl_
```

<a id="sym-2078959"></a>

## asio::local::operator !=

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 175 · function

```
bool asio::local::operator !=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 175–179

```
178 Возвращает !(e1.impl_ == e2.impl_)
```

<a id="sym-2078960"></a>

## asio::local::operator <

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 182 · function

```
bool asio::local::operator <(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 182–186

```
185 Возвращает e1.impl_ < e2.impl_
```

<a id="sym-2078961"></a>

## asio::local::operator >

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 189 · function

```
bool asio::local::operator >(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e2.impl_ и правого операнда e1.impl_.

AST · строки 189–193

```
192 Возвращает e2.impl_ < e1.impl_
```

<a id="sym-2078962"></a>

## asio::local::operator <=

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 196 · function

```
bool asio::local::operator <=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 196–200

```
199 Возвращает !(e2 < e1)
```

<a id="sym-2078963"></a>

## asio::local::operator >=

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 203 · function

```
bool asio::local::operator >=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 203–207

```
206 Возвращает !(e1 < e2)
```

<a id="sym-2078964"></a>

## asio::local::operator <<

Source/ThirdParty/asio/1.30.2/asio/local/basic_endpoint.hpp, строка 227 · function

```
std::basic_ostream<Elem,Traits> & asio::local::operator <<(std::basic_ostream<Elem,Traits> & os,const basic_endpoint<Protocol> & endpoint)
```

Границы Ctags · строки 227–233

```
231 Операция — os << endpoint.path()
232 Возвращает os
```

<a id="sym-2078965"></a>

## asio::local::connect_pair

Source/ThirdParty/asio/1.30.2/asio/local/connect_pair.hpp, строка 36 · prototype

```
void asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078967)

Комментарий исходника

```
Create a pair of connected sockets.
```

<a id="sym-2078966"></a>

## asio::local::connect_pair

Source/ThirdParty/asio/1.30.2/asio/local/connect_pair.hpp, строка 41 · prototype

```
ASIO_SYNC_OP_VOID asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2079.md#sym-2078968)

Комментарий исходника

```
Create a pair of connected sockets.
```

<a id="sym-2078967"></a>

## asio::local::connect_pair

Source/ThirdParty/asio/1.30.2/asio/local/connect_pair.hpp, строка 45 · function

```
void asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2)
```

AST · строки 45–51

```
48 Объявляет — asio::error_code ec;
49 Вызывает connect_pair(socket1, socket2, ec)
50 Вызывает asio::detail::throw_error(ec, "connect_pair")
```

<a id="sym-2078968"></a>

## asio::local::connect_pair

Source/ThirdParty/asio/1.30.2/asio/local/connect_pair.hpp, строка 54 · function

```
ASIO_SYNC_OP_VOID asio::local::connect_pair(basic_socket<Protocol,Executor1> & socket1,basic_socket<Protocol,Executor2> & socket2,asio::error_code & ec)
```

AST · строки 54–91

```
59 Объявляет — asio::local::basic_endpoint<Protocol>* tmp = static_cast<typename Protocol::endpoint*>(0);
61 Операция — (void)tmp
63 Объявляет — Protocol protocol;
64 Объявляет — asio::detail::socket_type sv[2];
65 Если (asio::detail::socket_ops::socketpair(protocol.family(), protocol.type(), protocol.protocol(), sv, ec) == asio::detail::socket_error_retval)
68   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
70 Вызывает socket1.assign(protocol, sv[0], ec)
71 Если (ec)
73   Объявляет — asio::error_code temp_ec;
74   Объявляет — asio::detail::socket_ops::state_type state[2] = { 0, 0 };
75   Вызывает asio::detail::socket_ops::close(sv[0], state[0], true, temp_ec)
76   Вызывает asio::detail::socket_ops::close(sv[1], state[1], true, temp_ec)
77   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
80 Вызывает socket2.assign(protocol, sv[1], ec)
81 Если (ec)
83   Объявляет — asio::error_code temp_ec;
84   Вызывает socket1.close(temp_ec)
85   Объявляет — asio::detail::socket_ops::state_type state = 0;
86   Вызывает asio::detail::socket_ops::close(sv[1], state, true, temp_ec)
87   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
90 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2078969"></a>

## asio::local::datagram_protocol::type

Source/ThirdParty/asio/1.30.2/asio/local/datagram_protocol.hpp, строка 48 · function

```
int asio::local::datagram_protocol::type() const
```

AST · строки 48–51

```
50 Возвращает SOCK_DGRAM
```

<a id="sym-2078970"></a>

## asio::local::datagram_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/local/datagram_protocol.hpp, строка 54 · function

```
int asio::local::datagram_protocol::protocol() const
```

AST · строки 54–57

```
56 Возвращает 0
```

<a id="sym-2078971"></a>

## asio::local::datagram_protocol::family

Source/ThirdParty/asio/1.30.2/asio/local/datagram_protocol.hpp, строка 60 · function

```
int asio::local::datagram_protocol::family() const
```

AST · строки 60–63

```
62 Возвращает AF_UNIX
```

<a id="sym-2078972"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 39 · prototype

```
ASIO_DECL asio::local::detail::endpoint::endpoint()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2078973"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 42 · prototype

```
ASIO_DECL asio::local::detail::endpoint::endpoint(const char * path_name)
```

Комментарий исходника

```
Construct an endpoint using the specified path name.
```

<a id="sym-2078974"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 45 · prototype

```
ASIO_DECL asio::local::detail::endpoint::endpoint(const std::string & path_name)
```

Комментарий исходника

```
Construct an endpoint using the specified path name.
```

<a id="sym-2078975"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 49 · prototype

```
ASIO_DECL asio::local::detail::endpoint::endpoint(string_view path_name)
```

Комментарий исходника

```
Construct an endpoint using the specified path name.
```

<a id="sym-2078976"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 53 · function

```
asio::local::detail::endpoint::endpoint(const endpoint & other)
```

AST · строки 53–57

```
54 Инициализирует — : data_(other.data_), path_length_(other.path_length_)
56 Пустое тело функции.
```

<a id="sym-2078977"></a>

## asio::local::detail::endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 60 · function

```
endpoint & asio::local::detail::endpoint::operator =(const endpoint & other)
```

Границы Ctags · строки 60–65

```
62 Записывает в data_ значение other.data_
63 Записывает в path_length_ значение other.path_length_
64 Возвращает *this
```

<a id="sym-2078978"></a>

## asio::local::detail::endpoint::data

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 68 · function

```
asio::detail::socket_addr_type * asio::local::detail::endpoint::data()
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 68–71

```
70 Возвращает &data_.base
```

<a id="sym-2078979"></a>

## asio::local::detail::endpoint::data

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 74 · function

```
const asio::detail::socket_addr_type * asio::local::detail::endpoint::data() const
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 74–77

```
76 Возвращает &data_.base
```

<a id="sym-2078980"></a>

## asio::local::detail::endpoint::size

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 80 · function

```
std::size_t asio::local::detail::endpoint::size() const
```

AST · строки 80–84

```
82 Возвращает path_length_ + offsetof(asio::detail::sockaddr_un_type, sun_path)
```

<a id="sym-2078981"></a>

## asio::local::detail::endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 87 · prototype

```
ASIO_DECL void asio::local::detail::endpoint::resize(std::size_t size)
```

Комментарий исходника

```
Set the underlying size of the endpoint in the native type.
```

<a id="sym-2078982"></a>

## asio::local::detail::endpoint::capacity

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 90 · function

```
std::size_t asio::local::detail::endpoint::capacity() const
```

Возвращает результат sizeof с аргументами asio::detail::sockaddr_un_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает sizeof(asio::detail::sockaddr_un_type)
```

<a id="sym-2078983"></a>

## asio::local::detail::endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 96 · prototype

```
ASIO_DECL std::string asio::local::detail::endpoint::path() const
```

Комментарий исходника

```
Get the path associated with the endpoint.
```

<a id="sym-2078984"></a>

## asio::local::detail::endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 99 · prototype

```
ASIO_DECL void asio::local::detail::endpoint::path(const char * p)
```

Комментарий исходника

```
Set the path associated with the endpoint.
```

<a id="sym-2078985"></a>

## asio::local::detail::endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 102 · prototype

```
ASIO_DECL void asio::local::detail::endpoint::path(const std::string & p)
```

Комментарий исходника

```
Set the path associated with the endpoint.
```

<a id="sym-2078986"></a>

## asio::local::detail::endpoint::init

Source/ThirdParty/asio/1.30.2/asio/local/detail/endpoint.hpp, строка 124 · prototype

```
ASIO_DECL void asio::local::detail::endpoint::init(const char * path,std::size_t path_length)
```

Комментарий исходника

```
Initialise with a specified path.
```

<a id="sym-2078987"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 35 · function

```
asio::local::detail::endpoint::endpoint()
```

Передаёт управление init с аргументами "", 0. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает init("", 0)
```

<a id="sym-2078988"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 40 · function

```
asio::local::detail::endpoint::endpoint(const char * path_name)
```

AST · строки 40–44

```
42 Объявляет — using namespace std;
43 Вызывает init(path_name, strlen(path_name))
```

<a id="sym-2078989"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 46 · function

```
asio::local::detail::endpoint::endpoint(const std::string & path_name)
```

AST · строки 46–49

```
48 Вызывает init(path_name.data(), path_name.length())
```

<a id="sym-2078990"></a>

## asio::local::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 52 · function

```
asio::local::detail::endpoint::endpoint(string_view path_name)
```

AST · строки 52–55

```
54 Вызывает init(path_name.data(), path_name.length())
```

<a id="sym-2078991"></a>

## asio::local::detail::endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 58 · function

```
void asio::local::detail::endpoint::resize(std::size_t new_size)
```

AST · строки 58–78

```
60 Если (new_size > sizeof(asio::detail::sockaddr_un_type))
62   Объявляет — asio::error_code ec(asio::error::invalid_argument);
63   Вызывает asio::detail::throw_error(ec)
65 Иначе
65   Если (new_size == 0)
67     Записывает в path_length_ значение 0
69   Иначе
71     Записывает в path_length_ значение new_size - offsetof(asio::detail::sockaddr_un_type, sun_path)
75     Если (path_length_ > 0 && data_.local.sun_path[path_length_ - 1] == 0)
76       Операция — --path_length_
```

<a id="sym-2078992"></a>

## asio::local::detail::endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 80 · function

```
std::string asio::local::detail::endpoint::path() const
```

Возвращает результат std::string с аргументами data_.local.sun_path, path_length_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает std::string(data_.local.sun_path, path_length_)
```

<a id="sym-2078993"></a>

## asio::local::detail::endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 85 · function

```
void asio::local::detail::endpoint::path(const char * p)
```

AST · строки 85–89

```
87 Объявляет — using namespace std;
88 Вызывает init(p, strlen(p))
```

<a id="sym-2078994"></a>

## asio::local::detail::endpoint::path

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 91 · function

```
void asio::local::detail::endpoint::path(const std::string & p)
```

AST · строки 91–94

```
93 Вызывает init(p.data(), p.length())
```

<a id="sym-2078995"></a>

## asio::local::detail::operator ==

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 96 · function

```
bool asio::local::detail::operator ==(const endpoint & e1,const endpoint & e2)
```

AST · строки 96–99

```
98 Возвращает e1.path() == e2.path()
```

<a id="sym-2078996"></a>

## asio::local::detail::operator <

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 101 · function

```
bool asio::local::detail::operator <(const endpoint & e1,const endpoint & e2)
```

AST · строки 101–104

```
103 Возвращает e1.path() < e2.path()
```

<a id="sym-2078997"></a>

## asio::local::detail::endpoint::init

Source/ThirdParty/asio/1.30.2/asio/local/detail/impl/endpoint.ipp, строка 106 · function

```
void asio::local::detail::endpoint::init(const char * path_name,std::size_t path_length)
```

AST · строки 106–121

```
108 Если (path_length > sizeof(data_.local.sun_path) - 1)
111   Объявляет — asio::error_code ec(asio::error::name_too_long);
112   Вызывает asio::detail::throw_error(ec)
115 Объявляет — using namespace std;
116 Вызывает memset(&data_.local, 0, sizeof(asio::detail::sockaddr_un_type))
117 Записывает в data_.local.sun_family значение AF_UNIX
118 Если (path_length > 0)
119   Вызывает memcpy(data_.local.sun_path, path_name, path_length)
120 Записывает в path_length_ значение path_length
```

<a id="sym-2078998"></a>

## asio::local::seq_packet_protocol::type

Source/ThirdParty/asio/1.30.2/asio/local/seq_packet_protocol.hpp, строка 49 · function

```
int asio::local::seq_packet_protocol::type() const
```

AST · строки 49–52

```
51 Возвращает SOCK_SEQPACKET
```

<a id="sym-2078999"></a>

## asio::local::seq_packet_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/local/seq_packet_protocol.hpp, строка 55 · function

```
int asio::local::seq_packet_protocol::protocol() const
```

AST · строки 55–58

```
57 Возвращает 0
```

<a id="sym-2079000"></a>

## asio::local::seq_packet_protocol::family

Source/ThirdParty/asio/1.30.2/asio/local/seq_packet_protocol.hpp, строка 61 · function

```
int asio::local::seq_packet_protocol::family() const
```

AST · строки 61–64

```
63 Возвращает AF_UNIX
```

