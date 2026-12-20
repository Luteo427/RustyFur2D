# Записи 2077001–2078000

[По модулям](README.md) · [Предыдущий том](symbols-2077.md) · [Следующий том](symbols-2079.md)

<a id="sym-2077001"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 509 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 509–514

```
511 Записывает в result_ значение y
512 Возвращает yield_input<Input>{input_, std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2077002"></a>

## asio::experimental::detail::coro_promise_exchange::return_void

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 516 · function

```
void asio::experimental::detail::coro_promise_exchange::return_void()
```

Передаёт управление result_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает result_.reset()
```

<a id="sym-2077003"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 529 · prototype

```
void asio::experimental::detail::coro_promise_exchange::yield_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2077004"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 531 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(const Return & r)
```

Выполняет присваивание result_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в result_ значение r
```

<a id="sym-2077005"></a>

## asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 536 · function

```
void asio::experimental::detail::coro_promise_exchange::return_value(Return && r)
```

AST · строки 536–539

```
538 Записывает в result_ значение std::move(r)
```

<a id="sym-2077006"></a>

## asio::experimental::detail::coro_promise_exchange::return_void

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 545 · function

```
void asio::experimental::detail::coro_promise_exchange::return_void()
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-2077007"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 547 · prototype

```
void asio::experimental::detail::coro_promise_exchange::yield_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2077008"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 557 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 557–561

```
559 Записывает в result_ значение y
560 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2077009"></a>

## asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 563 · function

```
auto asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 563–567

```
565 Записывает в result_ значение std::move(y)
566 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-2077010"></a>

## asio::experimental::detail::coro_promise_exchange::return_void

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 569 · function

```
void asio::experimental::detail::coro_promise_exchange::return_void()
```

Передаёт управление result_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает result_.reset()
```

<a id="sym-2077011"></a>

## asio::experimental::detail::coro_promise::handle

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 587 · function

```
auto asio::experimental::detail::coro_promise::handle()
```

AST · строки 587–590

```
589 Возвращает coroutine_handle<coro_promise>::from_promise(this)
```

<a id="sym-2077012"></a>

## asio::experimental::detail::coro_promise::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 601 · function

```
cancellation_slot_type asio::experimental::detail::coro_promise::get_cancellation_slot() const
```

AST · строки 601–604

```
603 Возвращает cancel ? cancel->slot : cancellation_slot_type{}
```

<a id="sym-2077013"></a>

## asio::experimental::detail::coro_promise::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 618 · function

```
Executor asio::experimental::detail::coro_promise::get_executor() const
```

AST · строки 618–621

```
620 Возвращает executor_
```

<a id="sym-2077014"></a>

## asio::experimental::detail::coro_promise::get_handle

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 623 · function

```
auto asio::experimental::detail::coro_promise::get_handle()
```

AST · строки 623–626

```
625 Возвращает coroutine_handle<coro_promise>::from_promise(*this)
```

<a id="sym-2077015"></a>

## asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 629 · function

```
asio::experimental::detail::coro_promise::coro_promise(Executor executor,Args &&...args)
```

AST · строки 629–634

```
630 Инициализирует — : coro_promise_allocator<Allocator>( executor, std::forward<Args>(args)...), executor_(std::move(executor))
633 Пустое тело функции.
```

<a id="sym-2077016"></a>

## asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 637 · function

```
asio::experimental::detail::coro_promise::coro_promise(First && f,Executor executor,Args &&...args)
```

AST · строки 637–642

```
638 Инициализирует — : coro_promise_allocator<Allocator>( f, executor, std::forward<Args>(args)...), executor_(std::move(executor))
641 Пустое тело функции.
```

<a id="sym-2077017"></a>

## asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 645 · function

```
asio::experimental::detail::coro_promise::coro_promise(First && f,Context && ctx,Args &&...args)
```

AST · строки 645–650

```
646 Инициализирует — : coro_promise_allocator<Allocator>( f, ctx, std::forward<Args>(args)...), executor_(ctx.get_executor())
649 Пустое тело функции.
```

<a id="sym-2077018"></a>

## asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 653 · function

```
asio::experimental::detail::coro_promise::coro_promise(Context && ctx,Args &&...args)
```

AST · строки 653–658

```
654 Инициализирует — : coro_promise_allocator<Allocator>( ctx, std::forward<Args>(args)...), executor_(ctx.get_executor())
657 Пустое тело функции.
```

<a id="sym-2077019"></a>

## asio::experimental::detail::coro_promise::get_return_object

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 660 · function

```
auto asio::experimental::detail::coro_promise::get_return_object()
```

AST · строки 660–663

```
662 Возвращает coro<Yield, Return, Executor, Allocator>{this}
```

<a id="sym-2077020"></a>

## asio::experimental::detail::coro_promise::initial_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 665 · function

```
auto asio::experimental::detail::coro_promise::initial_suspend()
```

AST · строки 665–668

```
667 Возвращает suspend_always{}
```

<a id="sym-2077021"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 675 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::executor_t) const
```

AST · строки 675–697

```
677 Операция — struct exec_helper { const executor_type& value; constexpr static bool await_ready() noexcept { return true; } constexpr static void await_suspend(coroutine_handle<>) noexcept { } executor_type await_resume() const noexcept { return value; } }
696 Возвращает exec_helper{executor_}
```

<a id="sym-2077022"></a>

## asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 681 · function

```
bool asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 681–684

```
683 Возвращает true
```

<a id="sym-2077023"></a>

## asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 686 · function

```
void asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend(coroutine_handle<>)
```

AST · строки 686–688

```
687 Пустое тело функции.
```

<a id="sym-2077024"></a>

## asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 690 · function

```
executor_type asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume() const
```

AST · строки 690–693

```
692 Возвращает value
```

<a id="sym-2077025"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 699 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::cancellation_state_t) const
```

AST · строки 699–721

```
701 Операция — struct exec_helper { const asio::cancellation_state& value; constexpr static bool await_ready() noexcept { return true; } constexpr static void await_suspend(coroutine_handle<>) noexcept { } asio::cancellation_state await_resume() const noexcept { return value; } }
719 Вызывает assert(cancel)
720 Возвращает exec_helper{cancel->state}
```

<a id="sym-2077026"></a>

## asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 705 · function

```
bool asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 705–708

```
707 Возвращает true
```

<a id="sym-2077027"></a>

## asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 710 · function

```
void asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend(coroutine_handle<>)
```

AST · строки 710–712

```
711 Пустое тело функции.
```

<a id="sym-2077028"></a>

## asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 714 · function

```
asio::cancellation_state asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume() const
```

AST · строки 714–717

```
716 Возвращает value
```

<a id="sym-2077029"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 724 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::reset_cancellation_state_0_t)
```

AST · строки 724–746

```
726 Операция — struct result { detail::coro_cancellation_source * src_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const { return src_->reset_cancellation_state(); } }
745 Возвращает result{cancel}
```

<a id="sym-2077030"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 730 · function

```
bool asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 730–733

```
732 Возвращает true
```

<a id="sym-2077031"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 735 · function

```
void asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 735–737

```
736 Пустое тело функции.
```

<a id="sym-2077032"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 739 · function

```
auto asio::experimental::detail::coro_promise::await_transform::result::await_resume() const
```

Возвращает результат src_->reset_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает src_->reset_cancellation_state()
```

<a id="sym-2077033"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 750 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::reset_cancellation_state_1_t<Filter> reset)
```

AST · строки 750–775

```
753 Операция — struct result { detail::coro_cancellation_source* src_; Filter filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return src_->reset_cancellation_state( static_cast<Filter&&>(filter_)); } }
774 Возвращает result{cancel, static_cast<Filter&&>(reset.filter)}
```

<a id="sym-2077034"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 758 · function

```
bool asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 758–761

```
760 Возвращает true
```

<a id="sym-2077035"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 763 · function

```
void asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 763–765

```
764 Пустое тело функции.
```

<a id="sym-2077036"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 767 · function

```
auto asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

AST · строки 767–771

```
769 Возвращает src_->reset_cancellation_state( static_cast<Filter&&>(filter_))
```

<a id="sym-2077037"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 779 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::reset_cancellation_state_2_t<InFilter,OutFilter> reset)
```

AST · строки 779–809

```
783 Операция — struct result { detail::coro_cancellation_source* src_; InFilter in_filter_; OutFilter out_filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return src_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_)); } }
806 Возвращает result{cancel, static_cast<InFilter&&>(reset.in_filter), static_cast<OutFilter&&>(reset.out_filter)}
```

<a id="sym-2077038"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 789 · function

```
bool asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 789–792

```
791 Возвращает true
```

<a id="sym-2077039"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 794 · function

```
void asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 794–796

```
795 Пустое тело функции.
```

<a id="sym-2077040"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 798 · function

```
auto asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

AST · строки 798–803

```
800 Возвращает src_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_))
```

<a id="sym-2077041"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 813 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::throw_if_cancelled_0_t)
```

AST · строки 813–836

```
816 Операция — struct result { detail::coro_cancellation_source* src_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return src_->throw_if_cancelled(); } }
835 Возвращает result{cancel}
```

<a id="sym-2077042"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 820 · function

```
bool asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 820–823

```
822 Возвращает true
```

<a id="sym-2077043"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 825 · function

```
void asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 825–827

```
826 Пустое тело функции.
```

<a id="sym-2077044"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 829 · function

```
auto asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

Возвращает результат src_->throw_if_cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает src_->throw_if_cancelled()
```

<a id="sym-2077045"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 840 · function

```
auto asio::experimental::detail::coro_promise::await_transform(this_coro::throw_if_cancelled_1_t throw_if_cancelled)
```

AST · строки 840–865

```
844 Операция — struct result { detail::coro_cancellation_source* src_; bool value_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { src_->throw_if_cancelled(value_); } }
864 Возвращает result{cancel, throw_if_cancelled.value}
```

<a id="sym-2077046"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 849 · function

```
bool asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 849–852

```
851 Возвращает true
```

<a id="sym-2077047"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 854 · function

```
void asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 854–856

```
855 Пустое тело функции.
```

<a id="sym-2077048"></a>

## asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 858 · function

```
auto asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

Передаёт управление src_->throw_if_cancelled с аргументами value_. Сам вызов записан как отдельная инструкция.

AST · строки 858–861

```
860 Вызывает src_->throw_if_cancelled(value_)
```

<a id="sym-2077049"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 869 · function

```
decltype(auto) asio::experimental::detail::coro_promise::await_transform(coro<Yield_,Return_,Executor_,Allocator_> & kr)
```

AST · строки 869–873

```
872 Возвращает kr
```

<a id="sym-2077050"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 877 · function

```
auto asio::experimental::detail::coro_promise::await_transform(coro<Yield_,Return_,Executor_,Allocator_> && kr)
```

Возвращает результат std::move с аргументами kr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает std::move(kr)
```

<a id="sym-2077051"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 883 · function

```
decltype(auto) asio::experimental::detail::coro_promise::await_transform(coro_with_arg<T_,Coroutine> && kr)
```

Возвращает результат std::move с аргументами kr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает std::move(kr)
```

<a id="sym-2077052"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 890 · function

```
decltype(auto) asio::experimental::detail::coro_promise::await_transform(T_ & t)
```

AST · строки 890–893

```
892 Возвращает await_transform(t.async_wait(deferred))
```

<a id="sym-2077053"></a>

## asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 896 · function

```
auto asio::experimental::detail::coro_promise::await_transform(Op && op,constraint_t<is_async_operation<Op>::value>=0)
```

AST · строки 896–943

```
899 Если ((cancel->state.cancelled() != cancellation_type::none) && cancel->throw_if_cancelled_)
902   Вызывает asio::detail::throw_error( asio::error::operation_aborted, "coro-cancelled")
905 Операция — using signature = completion_signature_of_t<Op>;
906 Операция — using result_type = detail::coro_completion_handler_type_t<signature>;
907 Операция — using handler_type = typename detail::coro_completion_handler_type<signature>::template completion_handler<coro_promise>;
911 Операция — struct aw_t { Op op; std::optional<result_type> result; constexpr static bool await_ready() { return false; } void await_suspend(coroutine_handle<coro_promise> h) { std::move(op)(handler_type{h, result}); } auto await_resume() { if constexpr (is_noexcept) { if constexpr (std::tuple_size_v<result_type> == 0u) return; else if constexpr (std::tuple_size_v<result_type> == 1u) return std::get<0>(std::move(result).value()); else return std::move(result).value(); } else return detail::coro_interpret_result(std::move(result).value()); } }
942 Возвращает aw_t{std::move(op), {}}
```

<a id="sym-2077054"></a>

## asio::experimental::detail::coro_promise::await_transform::aw_t::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 916 · function

```
bool asio::experimental::detail::coro_promise::await_transform::aw_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 916–919

```
918 Возвращает false
```

<a id="sym-2077055"></a>

## asio::experimental::detail::coro_promise::await_transform::aw_t::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 921 · function

```
void asio::experimental::detail::coro_promise::await_transform::aw_t::await_suspend(coroutine_handle<coro_promise> h)
```

AST · строки 921–924

```
923 Вызывает std::move(op)(handler_type{h, result})
```

<a id="sym-2077056"></a>

## asio::experimental::detail::coro_promise::await_transform::aw_t::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 926 · function

```
auto asio::experimental::detail::coro_promise::await_transform::aw_t::await_resume()
```

AST · строки 926–939

```
928 Если (is_noexcept)
930   Если (std::tuple_size_v<result_type> == 0u)
931     Завершает вызов без значения
932   Иначе
932     Если (std::tuple_size_v<result_type> == 1u)
933       Возвращает std::get<0>(std::move(result).value())
934     Иначе
935       Возвращает std::move(result).value()
937 Иначе
938   Возвращает detail::coro_interpret_result(std::move(result).value())
```

<a id="sym-2077057"></a>

## asio::experimental::coro::awaitable_t::await_ready

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 954 · function

```
bool asio::experimental::coro::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 954–954

```
954 Возвращает false
```

<a id="sym-2077058"></a>

## asio::experimental::coro::awaitable_t::await_suspend

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 957 · function

```
detail::coroutine_handle<> asio::experimental::coro::awaitable_t::await_suspend(detail::coroutine_handle<detail::coro_promise<Y,R,E,A>> h)
```

AST · строки 957–1033

```
961 Объявляет — auto& hp = h.promise();
963 Если (!detail::coro_promise<Y, R, E, A>::is_noexcept)
965   Если ((hp.cancel->state.cancelled() != cancellation_type::none) && hp.cancel->throw_if_cancelled_)
968     Вызывает asio::detail::throw_error( asio::error::operation_aborted, "coro-cancelled")
973 Если (hp.get_executor() == coro_.get_executor())
975   Записывает в coro_.coro_->awaited_from значение h
976   Записывает в coro_.coro_->cancel значение hp.cancel
977   Вызывает coro_.coro_->reset_error()
979   Возвращает coro_.coro_->get_handle()
981 Иначе
983   Записывает в coro_.coro_->awaited_from значение detail::dispatch_coroutine( asio::prefer(hp.get_executor(), execution::outstanding_work.tracked), [h]() mutable { h.resume(); }).handle
991   Вызывает coro_.coro_->reset_error()
993   Операция — struct cancel_handler { std::shared_ptr<std::pair<cancellation_signal, detail::coro_cancellation_source>> st = std::make_shared< std::pair<cancellation_signal, detail::coro_cancellation_source>>(); cancel_handler(E e, coro& coro) : e(e), coro_(coro.coro_) { st->second.state = cancellation_state( st->second.slot = st->first.slot()); } E e; typename coro::promise_type* coro_; void operator()(cancellation_type ct) { asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); }); } }
1019   Если (hp.cancel->state.slot().is_connected())
1021     Вызывает hp.cancel->state.slot().template emplace<cancel_handler>( coro_.get_executor(), coro_)
1025   Объявляет — auto hh = detail::coroutine_handle< detail::coro_promise<Yield, Return, Executor, Allocator>>::from_promise( *coro_.coro_);
1029   Возвращает detail::dispatch_coroutine( coro_.coro_->get_executor(), [hh]() mutable { hh.resume(); }).handle
```

<a id="sym-2077059"></a>

## asio::experimental::coro::awaitable_t::await_suspend::__anon3e0d8c8d0402

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 987 · function

```
asio::experimental::coro::awaitable_t::await_suspend::__anon3e0d8c8d0402()
```

Лямбда AST · строки 987–989

```
986 Захват лямбды — [h]
988 Вызывает h.resume()
```

<a id="sym-2077060"></a>

## asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::cancel_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 999 · function

```
asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::cancel_handler(E e,coro & coro)
```

AST · строки 999–1003

```
999 Инициализирует — : e(e), coro_(coro.coro_)
1001 Записывает в st->second.state значение cancellation_state( st->second.slot = st->first.slot())
```

<a id="sym-2077061"></a>

## asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1008 · function

```
void asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()(cancellation_type ct)
```

AST · строки 1008–1016

```
1010 Вызывает asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); })
```

<a id="sym-2077062"></a>

## asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()::__anon3e0d8c8d0502

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1012 · function

```
asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()::__anon3e0d8c8d0502()
```

Лямбда AST · строки 1012–1015

```
1011 Захват лямбды — [ct, st = st]
1013 Объявляет — auto & [sig, state] = *st;
1014 Вызывает sig.emit(ct)
```

<a id="sym-2077063"></a>

## asio::experimental::coro::awaitable_t::await_suspend::__anon3e0d8c8d0602

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1031 · function

```
asio::experimental::coro::awaitable_t::await_suspend::__anon3e0d8c8d0602()
```

Лямбда AST · строки 1031–1031

```
1031 Захват лямбды — [hh]
1031 Вызывает hh.resume()
```

<a id="sym-2077064"></a>

## asio::experimental::coro::awaitable_t::await_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1035 · function

```
result_type asio::experimental::coro::awaitable_t::await_resume()
```

AST · строки 1035–1041

```
1037 Записывает в coro_.coro_->cancel значение nullptr
1038 Вызывает coro_.coro_->rethrow_if()
1039 Если (!std::is_void_v<result_type>)
1040   Возвращает std::move(coro_.coro_->result_)
```

<a id="sym-2077065"></a>

## asio::experimental::coro::initiate_async_resume::initiate_async_resume

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1052 · function

```
asio::experimental::coro::initiate_async_resume::initiate_async_resume(coro * self)
```

AST · строки 1052–1055

```
1053 Инициализирует — : coro_(self->coro_)
1054 Пустое тело функции.
```

<a id="sym-2077066"></a>

## asio::experimental::coro::initiate_async_resume::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1057 · function

```
executor_type asio::experimental::coro::initiate_async_resume::get_executor() const
```

Возвращает результат coro_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1060

```
1059 Возвращает coro_->get_executor()
```

<a id="sym-2077067"></a>

## asio::experimental::coro::initiate_async_resume::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1062 · function

```
allocator_type asio::experimental::coro::initiate_async_resume::get_allocator() const
```

Возвращает результат coro_->get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1065

```
1064 Возвращает coro_->get_allocator()
```

<a id="sym-2077068"></a>

## asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1068 · function

```
auto asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::true_type,std::true_type)
```

AST · строки 1068–1085

```
1072 Возвращает [this, the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { assert(the_coro); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); assert(ch && !ch.done()); the_coro->awaited_from = post_coroutine(std::move(exec), std::move(h)); the_coro->reset_error(); ch.resume(); }
```

<a id="sym-2077069"></a>

## asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0702

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1075 · function

```
asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0702()
```

Лямбда AST · строки 1075–1084

```
1072 Захват лямбды — [this, the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1076 Вызывает assert(the_coro)
1078 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1079 Вызывает assert(ch && !ch.done())
1081 Записывает в the_coro->awaited_from значение post_coroutine(std::move(exec), std::move(h))
1082 Вызывает the_coro->reset_error()
1083 Вызывает ch.resume()
```

<a id="sym-2077070"></a>

## asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1089 · function

```
requires (!std::is_void_v<result_type>)auto asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::true_type,std::false_type)
```

AST · строки 1089–1107

```
1093 Возвращает [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { assert(the_coro); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); assert(ch && !ch.done()); the_coro->awaited_from = detail::post_coroutine( exec, std::move(h), the_coro->result_).handle; the_coro->reset_error(); ch.resume(); }
```

<a id="sym-2077071"></a>

## asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0802

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1096 · function

```
asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0802()
```

Лямбда AST · строки 1096–1106

```
1093 Захват лямбды — [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1097 Вызывает assert(the_coro)
1099 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1100 Вызывает assert(ch && !ch.done())
1102 Записывает в the_coro->awaited_from значение detail::post_coroutine( exec, std::move(h), the_coro->result_).handle
1104 Вызывает the_coro->reset_error()
1105 Вызывает ch.resume()
```

<a id="sym-2077072"></a>

## asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1110 · function

```
auto asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::false_type,std::true_type)
```

AST · строки 1110–1140

```
1114 Возвращает [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { if (!the_coro) return asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid())); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); if (!ch) return asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid())); else if (ch.done()) return asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::done())); else { the_coro->awaited_from = detail::post_coroutine( exec, std::move(h), the_coro->error_).handle; the_coro->reset_error(); ch.resume(); } }
```

<a id="sym-2077073"></a>

## asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0902

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1117 · function

```
asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0902()
```

Лямбда AST · строки 1117–1139

```
1114 Захват лямбды — [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1118 Если (!the_coro)
1119   Возвращает asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid()))
1123 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1124 Если (!ch)
1125   Возвращает asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid()))
1128 Иначе
1128   Если (ch.done())
1129     Возвращает asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::done()))
1132   Иначе
1134     Записывает в the_coro->awaited_from значение detail::post_coroutine( exec, std::move(h), the_coro->error_).handle
1136     Вызывает the_coro->reset_error()
1137     Вызывает ch.resume()
```

<a id="sym-2077074"></a>

## asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1143 · function

```
auto asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::false_type,std::false_type)
```

AST · строки 1143–1174

```
1147 Возвращает [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { if (!the_coro) return asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{})); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); if (!ch) return asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{})); else if (ch.done()) return asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::done(), result_type{})); else { the_coro->awaited_from = detail::post_coroutine( exec, std::move(h), the_coro->error_, the_coro->result_).handle; the_coro->reset_error(); ch.resume(); } }
```

<a id="sym-2077075"></a>

## asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0a02

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1150 · function

```
asio::experimental::coro::initiate_async_resume::handle::__anon3e0d8c8d0a02()
```

Лямбда AST · строки 1150–1173

```
1147 Захват лямбды — [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1151 Если (!the_coro)
1152   Возвращает asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{}))
1156 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1158 Если (!ch)
1159   Возвращает asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{}))
1162 Иначе
1162   Если (ch.done())
1163     Возвращает asio::post(exec, asio::append(std::move(h), detail::coro_error<error_type>::done(), result_type{}))
1166   Иначе
1168     Записывает в the_coro->awaited_from значение detail::post_coroutine( exec, std::move(h), the_coro->error_, the_coro->result_).handle
1170     Вызывает the_coro->reset_error()
1171     Вызывает ch.resume()
```

<a id="sym-2077076"></a>

## asio::experimental::coro::initiate_async_resume::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1177 · function

```
void asio::experimental::coro::initiate_async_resume::operator ()(WaitHandler && handler)
```

AST · строки 1177–1190

```
1179 Объявляет — const auto exec = asio::prefer( get_associated_executor(handler, get_executor()), execution::outstanding_work.tracked);
1183 Записывает в coro_->cancel значение &coro_->cancel_source.emplace()
1184 Записывает в coro_->cancel->state значение cancellation_state( coro_->cancel->slot = get_associated_cancellation_slot(handler))
1186 Вызывает asio::dispatch(get_executor(), handle(exec, std::forward<WaitHandler>(handler), std::integral_constant<bool, is_noexcept>{}, std::is_void<result_type>{}))
```

<a id="sym-2077077"></a>

## asio::experimental::coro::initiate_async_resume::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1193 · function

```
void asio::experimental::coro::initiate_async_resume::operator ()(WaitHandler && handler,Input && input)
```

AST · строки 1193–1211

```
1195 Объявляет — const auto exec = asio::prefer( get_associated_executor(handler, get_executor()), execution::outstanding_work.tracked);
1199 Записывает в coro_->cancel значение &coro_->cancel_source.emplace()
1200 Записывает в coro_->cancel->state значение cancellation_state( coro_->cancel->slot = get_associated_cancellation_slot(handler))
1202 Вызывает asio::dispatch(get_executor(), [h = handle(exec, std::forward<WaitHandler>(handler), std::integral_constant<bool, is_noexcept>{}, std::is_void<result_type>{}), in = std::forward<Input>(input), the_coro = coro_]() mutable { the_coro->input_ = std::move(in); std::move(h)(); })
```

<a id="sym-2077078"></a>

## asio::experimental::coro::initiate_async_resume::operator ()::__anon3e0d8c8d0b02

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/coro.hpp, строка 1207 · function

```
asio::experimental::coro::initiate_async_resume::operator ()::__anon3e0d8c8d0b02()
```

Лямбда AST · строки 1207–1210

```
1203 Захват лямбды — [h = handle(exec, std::forward<WaitHandler>(handler), std::integral_constant<bool, is_noexcept>{}, std::is_void<result_type>{}), in = std::forward<Input>(input), the_coro = coro_]
1208 Записывает в the_coro->input_ значение std::move(in)
1209 Вызывает std::move(h)()
```

<a id="sym-2077079"></a>

## asio::experimental::detail::parallel_group_op_result::parallel_group_op_result

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 40 · function

```
asio::experimental::detail::parallel_group_op_result::parallel_group_op_result()
```

AST · строки 40–43

```
41 Инициализирует — : has_value_(false)
42 Пустое тело функции.
```

<a id="sym-2077080"></a>

## asio::experimental::detail::parallel_group_op_result::parallel_group_op_result

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 45 · function

```
asio::experimental::detail::parallel_group_op_result::parallel_group_op_result(parallel_group_op_result && other)
```

AST · строки 45–50

```
46 Инициализирует — : has_value_(other.has_value_)
48 Если (has_value_)
49   Операция — new (&u_.value_) T(std::move(other.get()))
```

<a id="sym-2077081"></a>

## asio::experimental::detail::parallel_group_op_result::~parallel_group_op_result

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 52 · function

```
asio::experimental::detail::parallel_group_op_result::~parallel_group_op_result()
```

AST · строки 52–56

```
54 Если (has_value_)
55   Вызывает u_.value_.~T()
```

<a id="sym-2077082"></a>

## asio::experimental::detail::parallel_group_op_result::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 58 · function

```
T & asio::experimental::detail::parallel_group_op_result::get()
```

Границы Ctags · строки 58–61

```
60 Возвращает u_.value_
```

<a id="sym-2077083"></a>

## asio::experimental::detail::parallel_group_op_result::emplace

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 64 · function

```
void asio::experimental::detail::parallel_group_op_result::emplace(Args &&...args)
```

AST · строки 64–68

```
66 Операция — new (&u_.value_) T(std::forward<Args>(args)...)
67 Записывает в has_value_ значение true
```

<a id="sym-2077084"></a>

## asio::experimental::detail::parallel_group_op_result::u::u

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 73 · function

```
asio::experimental::detail::parallel_group_op_result::u::u()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2077085"></a>

## asio::experimental::detail::parallel_group_op_result::u::~u

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 74 · function

```
asio::experimental::detail::parallel_group_op_result::u::~u()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-2077086"></a>

## asio::experimental::detail::parallel_group_completion_handler::parallel_group_completion_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 94 · function

```
asio::experimental::detail::parallel_group_completion_handler::parallel_group_completion_handler(Handler && h)
```

AST · строки 94–101

```
95 Инициализирует — : handler_(std::move(h)), executor_( asio::prefer( asio::get_associated_executor(handler_), execution::outstanding_work.tracked))
100 Пустое тело функции.
```

<a id="sym-2077087"></a>

## asio::experimental::detail::parallel_group_completion_handler::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 103 · function

```
executor_type asio::experimental::detail::parallel_group_completion_handler::get_executor() const
```

AST · строки 103–106

```
105 Возвращает executor_
```

<a id="sym-2077088"></a>

## asio::experimental::detail::parallel_group_completion_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 108 · function

```
void asio::experimental::detail::parallel_group_completion_handler::operator ()()
```

AST · строки 108–111

```
110 Вызывает this->invoke(asio::detail::make_index_sequence<sizeof...(Ops)>())
```

<a id="sym-2077089"></a>

## asio::experimental::detail::parallel_group_completion_handler::invoke

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 114 · function

```
void asio::experimental::detail::parallel_group_completion_handler::invoke(asio::detail::index_sequence<I...>)
```

AST · строки 114–117

```
116 Вызывает this->invoke(std::tuple_cat(std::move(std::get<I>(args_).get())...))
```

<a id="sym-2077090"></a>

## asio::experimental::detail::parallel_group_completion_handler::invoke

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 120 · function

```
void asio::experimental::detail::parallel_group_completion_handler::invoke(std::tuple<Args...> && args)
```

AST · строки 120–124

```
122 Вызывает this->invoke(std::move(args), asio::detail::index_sequence_for<Args...>())
```

<a id="sym-2077091"></a>

## asio::experimental::detail::parallel_group_completion_handler::invoke

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 127 · function

```
void asio::experimental::detail::parallel_group_completion_handler::invoke(std::tuple<Args...> && args,asio::detail::index_sequence<I...>)
```

AST · строки 127–131

```
130 Вызывает std::move(handler_)(completion_order_, std::move(std::get<I>(args))...)
```

<a id="sym-2077092"></a>

## asio::experimental::detail::parallel_group_state::parallel_group_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 149 · function

```
asio::experimental::detail::parallel_group_state::parallel_group_state(Condition && c,Handler && h)
```

AST · строки 149–153

```
150 Инициализирует — : cancellation_condition_(std::move(c)), handler_(std::move(h))
152 Пустое тело функции.
```

<a id="sym-2077093"></a>

## asio::experimental::detail::parallel_group_op_handler::parallel_group_op_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 191 · function

```
asio::experimental::detail::parallel_group_op_handler::parallel_group_op_handler(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state)
```

AST · строки 191–195

```
193 Инициализирует — : state_(std::move(state))
194 Пустое тело функции.
```

<a id="sym-2077094"></a>

## asio::experimental::detail::parallel_group_op_handler::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 197 · function

```
cancellation_slot_type asio::experimental::detail::parallel_group_op_handler::get_cancellation_slot() const
```

AST · строки 197–200

```
199 Возвращает state_->cancellation_signals_[I].slot()
```

<a id="sym-2077095"></a>

## asio::experimental::detail::parallel_group_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 203 · function

```
void asio::experimental::detail::parallel_group_op_handler::operator ()(Args...args)
```

AST · строки 203–231

```
206 Записывает в state_->handler_.completion_order_[state_->completed_++] значение I
210 Объявляет — cancellation_type_t cancel_type = state_->cancellation_condition_(args...);
213 Вызывает std::get<I>(state_->handler_.args_).emplace(std::move(args)...)
215 Если (cancel_type != cancellation_type::none)
218   Записывает в state_->cancel_type_ значение cancel_type
222   Если (state_->cancellations_requested_++ == 0)
223     Цикл — for (std::size_t i = 0; i < sizeof...(Ops); ++i)
224       Если (i != I)
225         Вызывает state_->cancellation_signals_[i].emit(cancel_type)
229 Если (--state_->outstanding_ == 0)
230   Вызывает asio::dispatch(std::move(state_->handler_))
```

<a id="sym-2077096"></a>

## asio::experimental::detail::parallel_group_op_handler_with_executor::parallel_group_op_handler_with_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 247 · function

```
asio::experimental::detail::parallel_group_op_handler_with_executor::parallel_group_op_handler_with_executor(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state,executor_type ex)
```

AST · строки 247–255

```
250 Инициализирует — : parallel_group_op_handler<I, Condition, Handler, Ops...>(std::move(state))
252 Записывает в cancel_proxy_ значение &this->state_->cancellation_signals_[I].slot().template emplace<cancel_proxy>(this->state_, std::move(ex))
```

<a id="sym-2077097"></a>

## asio::experimental::detail::parallel_group_op_handler_with_executor::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 257 · function

```
cancellation_slot_type asio::experimental::detail::parallel_group_op_handler_with_executor::get_cancellation_slot() const
```

Возвращает результат cancel_proxy_->signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает cancel_proxy_->signal_.slot()
```

<a id="sym-2077098"></a>

## asio::experimental::detail::parallel_group_op_handler_with_executor::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 262 · function

```
executor_type asio::experimental::detail::parallel_group_op_handler_with_executor::get_executor() const
```

AST · строки 262–265

```
264 Возвращает cancel_proxy_->executor_
```

<a id="sym-2077099"></a>

## asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 270 · function

```
asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state,executor_type ex)
```

AST · строки 270–277

```
274 Инициализирует — : state_(std::move(state)), executor_(std::move(ex))
276 Пустое тело функции.
```

<a id="sym-2077100"></a>

## asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 279 · function

```
void asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()(cancellation_type_t type)
```

AST · строки 279–287

```
281 Если (auto state = state_.lock())
283   Объявляет — asio::cancellation_signal* sig = &signal_;
284   Вызывает asio::dispatch(executor_, [state, sig, type]{ sig->emit(type); })
```

<a id="sym-2077101"></a>

## asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anonaeabc5f30102

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 285 · function

```
asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anonaeabc5f30102
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [state, sig, type]
285 Вызывает sig->emit(type)
```

<a id="sym-2077102"></a>

## asio::experimental::detail::parallel_group_op_launcher::launch

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 302 · function

```
void asio::experimental::detail::parallel_group_op_launcher::launch(Op & op,const std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> & state)
```

AST · строки 302–311

```
306 Операция — typedef associated_executor_t<Op> ex_type;
307 Объявляет — ex_type ex = asio::get_associated_executor(op);
308 Вызывает std::move(op)( parallel_group_op_handler_with_executor<ex_type, I, Condition, Handler, Ops...>(state, std::move(ex)))
```

<a id="sym-2077103"></a>

## asio::experimental::detail::parallel_group_op_launcher::launch

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 326 · function

```
void asio::experimental::detail::parallel_group_op_launcher::launch(Op & op,const std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> & state)
```

AST · строки 326–332

```
330 Вызывает std::move(op)( parallel_group_op_handler<I, Condition, Handler, Ops...>(state))
```

<a id="sym-2077104"></a>

## asio::experimental::detail::parallel_group_cancellation_handler::parallel_group_cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 338 · function

```
asio::experimental::detail::parallel_group_cancellation_handler::parallel_group_cancellation_handler(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state)
```

AST · строки 338–342

```
340 Инициализирует — : state_(std::move(state))
341 Пустое тело функции.
```

<a id="sym-2077105"></a>

## asio::experimental::detail::parallel_group_cancellation_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 344 · function

```
void asio::experimental::detail::parallel_group_cancellation_handler::operator ()(cancellation_type_t cancel_type)
```

AST · строки 344–354

```
349 Если (cancel_type != cancellation_type::none)
350   Если (auto state = state_.lock())
351     Если (state->cancellations_requested_++ == 0)
352       Цикл — for (std::size_t i = 0; i < sizeof...(Ops); ++i)
353         Вызывает state->cancellation_signals_[i].emit(cancel_type)
```

<a id="sym-2077106"></a>

## asio::experimental::detail::parallel_group_launch

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 361 · function

```
void asio::experimental::detail::parallel_group_launch(Condition cancellation_condition,Handler handler,std::tuple<Ops...> & ops,asio::detail::index_sequence<I...>)
```

AST · строки 361–394

```
366 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
370 Операция — typedef parallel_group_state<Condition, Handler, Ops...> state_type;
371 Объявляет — std::shared_ptr<state_type> state = std::allocate_shared<state_type>( asio::detail::recycling_allocator<state_type, asio::detail::thread_info_base::parallel_group_tag>(), std::move(cancellation_condition), std::move(handler));
377 Объявляет — int fold[] = { 0, ( parallel_group_op_launcher<I, Ops>::launch(std::get<I>(ops), state), 0 )... };
381 Операция — (void)fold
385 Если ((state->cancellations_requested_ -= sizeof...(Ops)) > 0)
386   Перебор — for (auto& signal : state->cancellation_signals_)
387     Вызывает signal.emit(state->cancel_type_)
390 Если (slot.is_connected())
391   Вызывает slot.template emplace< parallel_group_cancellation_handler< Condition, Handler, Ops...>>(state)
```

<a id="sym-2077107"></a>

## asio::experimental::detail::ranged_parallel_group_completion_handler::ranged_parallel_group_completion_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 415 · function

```
asio::experimental::detail::ranged_parallel_group_completion_handler::ranged_parallel_group_completion_handler(Handler && h,std::size_t size,const Allocator & allocator)
```

AST · строки 415–429

```
417 Инициализирует — : handler_(std::move(h)), executor_( asio::prefer( asio::get_associated_executor(handler_), execution::outstanding_work.tracked)), allocator_(allocator), completion_order_(size, 0, ASIO_REBIND_ALLOC(Allocator, std::size_t)(allocator)), args_(ASIO_REBIND_ALLOC(Allocator, op_result_type)(allocator))
427 Цикл — for (std::size_t i = 0; i < size; ++i)
428   Вызывает args_.emplace_back()
```

<a id="sym-2077108"></a>

## asio::experimental::detail::ranged_parallel_group_completion_handler::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 431 · function

```
executor_type asio::experimental::detail::ranged_parallel_group_completion_handler::get_executor() const
```

AST · строки 431–434

```
433 Возвращает executor_
```

<a id="sym-2077109"></a>

## asio::experimental::detail::ranged_parallel_group_completion_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 436 · function

```
void asio::experimental::detail::ranged_parallel_group_completion_handler::operator ()()
```

AST · строки 436–441

```
438 Вызывает this->invoke( asio::detail::make_index_sequence< std::tuple_size<op_tuple_type>::value>())
```

<a id="sym-2077110"></a>

## asio::experimental::detail::ranged_parallel_group_completion_handler::invoke

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 444 · function

```
void asio::experimental::detail::ranged_parallel_group_completion_handler::invoke(asio::detail::index_sequence<I...>)
```

AST с фрагментами · строки 444–478

```
446 Операция — typedef typename parallel_op_signature_as_tuple< typename ranged_parallel_group_signature< completion_signature_of_t<Op>, Allocator >::raw_type >::type vectors_type;
454 Вложенное определение — vectors_type vectors{
```

<a id="sym-2077111"></a>

## asio::experimental::detail::ranged_parallel_group_state::ranged_parallel_group_state

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 493 · function

```
asio::experimental::detail::ranged_parallel_group_state::ranged_parallel_group_state(Condition && c,Handler && h,std::size_t size,const Allocator & allocator)
```

AST · строки 493–505

```
495 Инициализирует — : cancellations_requested_(size), outstanding_(size), cancellation_signals_( ASIO_REBIND_ALLOC(Allocator, asio::cancellation_signal)(allocator)), cancellation_condition_(std::move(c)), handler_(std::move(h), size, allocator)
503 Цикл — for (std::size_t i = 0; i < size; ++i)
504   Вызывает cancellation_signals_.emplace_back()
```

<a id="sym-2077112"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler::ranged_parallel_group_op_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 545 · function

```
asio::experimental::detail::ranged_parallel_group_op_handler::ranged_parallel_group_op_handler(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state,std::size_t idx)
```

AST · строки 545–552

```
549 Инициализирует — : state_(std::move(state)), idx_(idx)
551 Пустое тело функции.
```

<a id="sym-2077113"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 554 · function

```
cancellation_slot_type asio::experimental::detail::ranged_parallel_group_op_handler::get_cancellation_slot() const
```

AST · строки 554–557

```
556 Возвращает state_->cancellation_signals_[idx_].slot()
```

<a id="sym-2077114"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 560 · function

```
void asio::experimental::detail::ranged_parallel_group_op_handler::operator ()(Args...args)
```

AST · строки 560–588

```
563 Записывает в state_->handler_.completion_order_[state_->completed_++] значение idx_
567 Объявляет — cancellation_type_t cancel_type = state_->cancellation_condition_(args...);
570 Вызывает state_->handler_.args_[idx_].emplace(std::move(args)...)
572 Если (cancel_type != cancellation_type::none)
575   Записывает в state_->cancel_type_ значение cancel_type
579   Если (state_->cancellations_requested_++ == 0)
580     Цикл — for (std::size_t i = 0; i < state_->cancellation_signals_.size(); ++i)
581       Если (i != idx_)
582         Вызывает state_->cancellation_signals_[i].emit(cancel_type)
586 Если (--state_->outstanding_ == 0)
587   Вызывает asio::dispatch(std::move(state_->handler_))
```

<a id="sym-2077115"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::ranged_parallel_group_op_handler_with_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 607 · function

```
asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::ranged_parallel_group_op_handler_with_executor(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state,executor_type ex,std::size_t idx)
```

AST · строки 607–617

```
611 Инициализирует — : ranged_parallel_group_op_handler<Condition, Handler, Op, Allocator>( std::move(state), idx)
614 Записывает в cancel_proxy_ значение &this->state_->cancellation_signals_[idx].slot().template emplace<cancel_proxy>(this->state_, std::move(ex))
```

<a id="sym-2077116"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 619 · function

```
cancellation_slot_type asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_cancellation_slot() const
```

Возвращает результат cancel_proxy_->signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает cancel_proxy_->signal_.slot()
```

<a id="sym-2077117"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 624 · function

```
executor_type asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_executor() const
```

AST · строки 624–627

```
626 Возвращает cancel_proxy_->executor_
```

<a id="sym-2077118"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 632 · function

```
asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state,executor_type ex)
```

AST · строки 632–639

```
636 Инициализирует — : state_(std::move(state)), executor_(std::move(ex))
638 Пустое тело функции.
```

<a id="sym-2077119"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 641 · function

```
void asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()(cancellation_type_t type)
```

AST · строки 641–649

```
643 Если (auto state = state_.lock())
645   Объявляет — asio::cancellation_signal* sig = &signal_;
646   Вызывает asio::dispatch(executor_, [state, sig, type]{ sig->emit(type); })
```

<a id="sym-2077120"></a>

## asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anonaeabc5f30202

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 647 · function

```
asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anonaeabc5f30202
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [state, sig, type]
647 Вызывает sig->emit(type)
```

<a id="sym-2077121"></a>

## asio::experimental::detail::ranged_parallel_group_cancellation_handler::ranged_parallel_group_cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 663 · function

```
asio::experimental::detail::ranged_parallel_group_cancellation_handler::ranged_parallel_group_cancellation_handler(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state)
```

AST · строки 663–668

```
666 Инициализирует — : state_(std::move(state))
667 Пустое тело функции.
```

<a id="sym-2077122"></a>

## asio::experimental::detail::ranged_parallel_group_cancellation_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 670 · function

```
void asio::experimental::detail::ranged_parallel_group_cancellation_handler::operator ()(cancellation_type_t cancel_type)
```

AST · строки 670–680

```
675 Если (cancel_type != cancellation_type::none)
676   Если (auto state = state_.lock())
677     Если (state->cancellations_requested_++ == 0)
678       Цикл — for (std::size_t i = 0; i < state->cancellation_signals_.size(); ++i)
679         Вызывает state->cancellation_signals_[i].emit(cancel_type)
```

<a id="sym-2077123"></a>

## asio::experimental::detail::ranged_parallel_group_launch

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 688 · function

```
void asio::experimental::detail::ranged_parallel_group_launch(Condition cancellation_condition,Handler handler,Range && range,const Allocator & allocator)
```

AST · строки 688–730

```
693 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
697 Операция — typedef decay_t<decltype(*declval<typename Range::iterator>())> op_type;
700 Операция — typedef ranged_parallel_group_state<Condition, Handler, op_type, Allocator> state_type;
702 Объявляет — std::shared_ptr<state_type> state = std::allocate_shared<state_type>( asio::detail::recycling_allocator<state_type, asio::detail::thread_info_base::parallel_group_tag>(), std::move(cancellation_condition), std::move(handler), range.size(), allocator);
708 Объявляет — std::size_t idx = 0;
709 Перебор — for (auto&& op : std::forward<Range>(range))
711   Операция — typedef associated_executor_t<op_type> ex_type;
712   Объявляет — ex_type ex = asio::get_associated_executor(op);
713   Вызывает std::move(op)( ranged_parallel_group_op_handler_with_executor< ex_type, Condition, Handler, op_type, Allocator>( state, std::move(ex), idx++))
721 Если ((state->cancellations_requested_ -= range.size()) > 0)
722   Перебор — for (auto& signal : state->cancellation_signals_)
723     Вызывает signal.emit(state->cancel_type_)
726 Если (slot.is_connected())
727   Вызывает slot.template emplace< ranged_parallel_group_cancellation_handler< Condition, Handler, op_type, Allocator>>(state)
```

<a id="sym-2077124"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 742 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const experimental::detail::parallel_group_completion_handler<Handler,Ops...> & h)
```

AST · строки 742–747

```
746 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077125"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 749 · function

```
auto asio::associator::get(const experimental::detail::parallel_group_completion_handler<Handler,Ops...> & h,const DefaultCandidate & c)
```

AST · строки 749–756

```
755 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077126"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 767 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const experimental::detail::ranged_parallel_group_completion_handler<Handler,Op,Allocator> & h)
```

AST · строки 767–772

```
771 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077127"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/parallel_group.hpp, строка 774 · function

```
auto asio::associator::get(const experimental::detail::ranged_parallel_group_completion_handler<Handler,Op,Allocator> & h,const DefaultCandidate & c)
```

AST · строки 774–781

```
780 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077128"></a>

## asio::experimental::detail::promise_impl::promise_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 45 · function

```
asio::experimental::detail::promise_impl::promise_impl(Allocator allocator,Executor executor)
```

AST · строки 45–48

```
46 Инициализирует — : allocator(std::move(allocator)), executor(std::move(executor))
47 Пустое тело функции.
```

<a id="sym-2077129"></a>

## asio::experimental::detail::promise_impl::promise_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 50 · prototype

```
asio::experimental::detail::promise_impl::promise_impl(const promise_impl &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2077130"></a>

## asio::experimental::detail::promise_impl::~promise_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 52 · function

```
asio::experimental::detail::promise_impl::~promise_impl()
```

AST · строки 52–59

```
54 Если (completion)
55   Вызывает this->cancel_()
57 Если (done)
58   Вызывает reinterpret_cast<result_type*>(&result)->~result_type()
```

<a id="sym-2077131"></a>

## asio::experimental::detail::promise_impl::apply_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 68 · function

```
void asio::experimental::detail::promise_impl::apply_impl(Func f,asio::detail::index_sequence<Idx...>)
```

AST · строки 68–72

```
70 Объявляет — auto& result_type = *reinterpret_cast<promise_impl::result_type*>(&result);
71 Вызывает f(std::get<Idx>(std::move(result_type))...)
```

<a id="sym-2077132"></a>

## asio::experimental::detail::promise_impl::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 75 · function

```
allocator_type asio::experimental::detail::promise_impl::get_allocator()
```

AST · строки 75–75

```
75 Возвращает allocator
```

<a id="sym-2077133"></a>

## asio::experimental::detail::promise_impl::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 78 · function

```
executor_type asio::experimental::detail::promise_impl::get_executor()
```

AST · строки 78–78

```
78 Возвращает executor
```

<a id="sym-2077134"></a>

## asio::experimental::detail::promise_impl::apply

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 81 · function

```
void asio::experimental::detail::promise_impl::apply(Func f)
```

AST · строки 81–85

```
83 Вызывает apply_impl(std::forward<Func>(f), asio::detail::make_index_sequence<sizeof...(Ts)>{})
```

<a id="sym-2077135"></a>

## asio::experimental::detail::promise_impl::completion_base::invoke

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 89 · prototype

```
void asio::experimental::detail::promise_impl::completion_base::invoke(Ts &&...ts)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2077136"></a>

## asio::experimental::detail::promise_impl::completion_impl::invoke

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 97 · function

```
void asio::experimental::detail::promise_impl::completion_impl::invoke(Ts &&...ts)
```

AST · строки 97–109

```
99 Объявляет — auto h = std::move(handler);
101 Операция — using alloc_t = typename std::allocator_traits< typename asio::decay<Alloc>::type>::template rebind_alloc<completion_impl>;
105 Объявляет — alloc_t alloc_{allocator};
106 Вызывает this->~completion_impl()
107 Вызывает std::allocator_traits<alloc_t>::deallocate(alloc_, this, 1u)
108 Вызывает std::move(h)(std::forward<Ts>(ts)...)
```

<a id="sym-2077137"></a>

## asio::experimental::detail::promise_impl::completion_impl::completion_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 112 · function

```
asio::experimental::detail::promise_impl::completion_impl::completion_impl(Alloc_ && alloc,Handler_ && wh)
```

AST · строки 112–116

```
113 Инициализирует — : handler(std::forward<Handler_>(wh)), allocator(std::forward<Alloc_>(alloc))
115 Пустое тело функции.
```

<a id="sym-2077138"></a>

## asio::experimental::detail::promise_impl::set_completion

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 124 · function

```
void asio::experimental::detail::promise_impl::set_completion(Alloc && alloc,Handler && handler)
```

AST · строки 124–138

```
126 Если (completion)
127   Вызывает cancel_()
129 Операция — using impl_t = completion_impl< typename asio::decay<Alloc>::type, Handler>;
131 Операция — using alloc_t = typename std::allocator_traits< typename asio::decay<Alloc>::type>::template rebind_alloc<impl_t>;
134 Объявляет — alloc_t alloc_{alloc};
135 Объявляет — auto p = std::allocator_traits<alloc_t>::allocate(alloc_, 1u);
136 Записывает в completion значение new (p) impl_t(std::forward<Alloc>(alloc), std::forward<Handler>(handler))
```

<a id="sym-2077139"></a>

## asio::experimental::detail::promise_impl::complete

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 141 · function

```
void asio::experimental::detail::promise_impl::complete(T_ &&...ts)
```

AST · строки 141–145

```
143 Вызывает assert(completion)
144 Вызывает std::exchange(completion, nullptr)->invoke(std::forward<T_>(ts)...)
```

<a id="sym-2077140"></a>

## asio::experimental::detail::promise_impl::complete_with_result_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 148 · function

```
void asio::experimental::detail::promise_impl::complete_with_result_impl(asio::detail::index_sequence<Idx...>)
```

AST · строки 148–152

```
150 Объявляет — auto& result_type = *reinterpret_cast<promise_impl::result_type*>(&result);
151 Вызывает this->complete(std::get<Idx>(std::move(result_type))...)
```

<a id="sym-2077141"></a>

## asio::experimental::detail::promise_impl::complete_with_result

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 154 · function

```
void asio::experimental::detail::promise_impl::complete_with_result()
```

AST · строки 154–158

```
156 Вызывает complete_with_result_impl( asio::detail::make_index_sequence<sizeof...(Ts)>{})
```

<a id="sym-2077142"></a>

## asio::experimental::detail::promise_impl::cancel_impl_

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 161 · function

```
void asio::experimental::detail::promise_impl::cancel_impl_(std::exception_ptr *,T_ * ...)
```

AST · строки 161–168

```
163 Вызывает complete( std::make_exception_ptr( asio::system_error( asio::error::operation_aborted)), T_{}...)
```

<a id="sym-2077143"></a>

## asio::experimental::detail::promise_impl::cancel_impl_

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 171 · function

```
void asio::experimental::detail::promise_impl::cancel_impl_(asio::error_code *,T_ * ...)
```

Передаёт управление complete с аргументами asio::error::operation_aborted, T_{}.... Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает complete(asio::error::operation_aborted, T_{}...)
```

<a id="sym-2077144"></a>

## asio::experimental::detail::promise_impl::cancel_impl_

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 177 · function

```
void asio::experimental::detail::promise_impl::cancel_impl_(T_ * ...)
```

Передаёт управление complete с аргументами T_{}.... Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает complete(T_{}...)
```

<a id="sym-2077145"></a>

## asio::experimental::detail::promise_impl::cancel_

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 182 · function

```
void asio::experimental::detail::promise_impl::cancel_()
```

AST · строки 182–185

```
184 Вызывает cancel_impl_(static_cast<Ts*>(nullptr)...)
```

<a id="sym-2077146"></a>

## asio::experimental::detail::promise_handler::promise_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 198 · function

```
asio::experimental::detail::promise_handler::promise_handler(Allocator allocator,Executor executor)
```

AST · строки 198–204

```
200 Инициализирует — : impl_( std::allocate_shared<promise_impl<void(Ts...), Executor, Allocator>>( allocator, allocator, executor))
203 Пустое тело функции.
```

<a id="sym-2077147"></a>

## asio::experimental::detail::promise_handler::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 210 · function

```
cancellation_slot_type asio::experimental::detail::promise_handler::get_cancellation_slot() const
```

Возвращает результат impl_->cancel.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает impl_->cancel.slot()
```

<a id="sym-2077148"></a>

## asio::experimental::detail::promise_handler::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 217 · function

```
allocator_type asio::experimental::detail::promise_handler::get_allocator() const
```

Возвращает результат impl_->get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает impl_->get_allocator()
```

<a id="sym-2077149"></a>

## asio::experimental::detail::promise_handler::get_executor

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 224 · function

```
Executor asio::experimental::detail::promise_handler::get_executor() const
```

Возвращает результат impl_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает impl_->get_executor()
```

<a id="sym-2077150"></a>

## asio::experimental::detail::promise_handler::make_promise

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 229 · function

```
promise<void (Ts...),executor_type,allocator_type> asio::experimental::detail::promise_handler::make_promise()
```

AST · строки 229–232

```
231 Возвращает promise<void(Ts...), executor_type, allocator_type>{impl_}
```

<a id="sym-2077151"></a>

## asio::experimental::detail::promise_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/promise.hpp, строка 234 · function

```
void asio::experimental::detail::promise_handler::operator ()(std::remove_reference_t<Ts>...ts)
```

AST · строки 234–246

```
236 Вызывает assert(impl_)
238 Операция — using result_type = typename promise_impl< void(Ts...), allocator_type, executor_type>::result_type ;
241 Операция — new (&impl_->result) result_type(std::move(ts)...)
242 Записывает в impl_->done значение true
244 Если (impl_->completion)
245   Вызывает impl_->complete_with_result()
```

<a id="sym-2077152"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 32 · function

```
experimental::coro<void ()noexcept,void,asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 32–39

```
37 Операция — co_await deferred_async_operation<R(), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...)
```

<a id="sym-2077153"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 42 · prototype

```
experimental::coro<void (),void,asio::any_io_executor,Allocator> asio::async_result::initiate_impl(asio::detail::initiation_archetype<R ()>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-2078.md#sym-2077154) · [строка 82](symbols-2078.md#sym-2077157) · [строка 113](symbols-2078.md#sym-2077160) · [строка 142](symbols-2078.md#sym-2077163)

<a id="sym-2077154"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 48 · function

```
auto asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 48–53

```
51 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-2077155"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 61 · function

```
experimental::coro<void ()noexcept,void,asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 61–69

```
66 Операция — co_await deferred_async_operation< R(asio::error_code), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...)
```

<a id="sym-2077156"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 72 · prototype

```
experimental::coro<void (),void,asio::any_io_executor,Allocator> asio::async_result::initiate_impl(asio::detail::initiation_archetype<R (asio::error_code)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-2078.md#sym-2077154) · [строка 82](symbols-2078.md#sym-2077157) · [строка 113](symbols-2078.md#sym-2077160) · [строка 142](symbols-2078.md#sym-2077163)

<a id="sym-2077157"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 79 · function

```
auto asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 79–84

```
82 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-2077158"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 92 · function

```
experimental::coro<void (),void,asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 92–100

```
97 Операция — co_await deferred_async_operation< R(std::exception_ptr), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...)
```

<a id="sym-2077159"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 103 · prototype

```
experimental::coro<void (),void,asio::any_io_executor,Allocator> asio::async_result::initiate_impl(asio::detail::initiation_archetype<R (std::exception_ptr)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-2078.md#sym-2077154) · [строка 82](symbols-2078.md#sym-2077157) · [строка 113](symbols-2078.md#sym-2077160) · [строка 142](symbols-2078.md#sym-2077163)

<a id="sym-2077160"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 110 · function

```
auto asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 110–115

```
113 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-2077161"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 123 · function

```
experimental::coro<void ()noexcept,T,asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 123–130

```
128 Завершает корутину — co_return co_await deferred_async_operation<R(T), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...);
```

<a id="sym-2077162"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 133 · prototype

```
experimental::coro<void ()noexcept,T,asio::any_io_executor,Allocator> asio::async_result::initiate_impl(asio::detail::initiation_archetype<R (T)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-2078.md#sym-2077154) · [строка 82](symbols-2078.md#sym-2077157) · [строка 113](symbols-2078.md#sym-2077160) · [строка 142](symbols-2078.md#sym-2077163)

<a id="sym-2077163"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 139 · function

```
auto asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 139–144

```
142 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-2077164"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 152 · function

```
experimental::coro<void (),T,asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 152–160

```
157 Завершает корутину — co_return co_await deferred_async_operation< R(asio::error_code, T), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...);
```

<a id="sym-2077165"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 163 · prototype

```
experimental::coro<void (),T,asio::any_io_executor,Allocator> asio::async_result::initiate_impl(asio::detail::initiation_archetype<R (asio::error_code,T)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-2078.md#sym-2077154) · [строка 82](symbols-2078.md#sym-2077157) · [строка 113](symbols-2078.md#sym-2077160) · [строка 142](symbols-2078.md#sym-2077163)

<a id="sym-2077166"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 170 · function

```
auto asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 170–175

```
173 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-2077167"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 183 · function

```
experimental::coro<void (),T,asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 183–191

```
188 Завершает корутину — co_return co_await deferred_async_operation< R(std::exception_ptr, T), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...);
```

<a id="sym-2077168"></a>

## asio::async_result::initiate_impl

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 194 · prototype

```
experimental::coro<void (),T,asio::any_io_executor,Allocator> asio::async_result::initiate_impl(asio::detail::initiation_archetype<R (std::exception_ptr,T)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-2078.md#sym-2077154) · [строка 82](symbols-2078.md#sym-2077157) · [строка 113](symbols-2078.md#sym-2077160) · [строка 142](symbols-2078.md#sym-2077163)

<a id="sym-2077169"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_coro.hpp, строка 200 · function

```
auto asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 200–205

```
203 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-2077170"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/experimental/impl/use_promise.hpp, строка 45 · function

```
experimental::promise<void (decay_t<Args>...),asio::associated_executor_t<Initiation>,Allocator> asio::async_result::initiate(Initiation initiation,experimental::use_promise_t<Allocator> up,InitArgs...args)
```

AST · строки 45–57

```
50 Операция — using handler_type = experimental::detail::promise_handler< void(decay_t<Args>...), asio::associated_executor_t<Initiation>, Allocator>;
54 Объявляет — handler_type ht{up.get_allocator(), get_associated_executor(initiation)};
55 Вызывает std::move(initiation)(ht, std::move(args)...)
56 Возвращает ht.make_promise()
```

<a id="sym-2077171"></a>

## asio::experimental::detail::parallel_group_launch

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 82 · prototype

```
void asio::experimental::detail::parallel_group_launch(Condition cancellation_condition,Handler handler,std::tuple<Ops...> & ops,asio::detail::index_sequence<I...>)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077106)

<a id="sym-2077172"></a>

## asio::experimental::detail::ranged_parallel_group_launch

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 103 · prototype

```
void asio::experimental::detail::ranged_parallel_group_launch(Condition cancellation_condition,Handler handler,Range && range,const Allocator & allocator)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077123)

<a id="sym-2077173"></a>

## asio::experimental::detail::parallel_group_has_iterator_helper

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 106 · prototype

```
char (&)[2] asio::experimental::detail::parallel_group_has_iterator_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2077174"></a>

## asio::experimental::detail::parallel_group_has_iterator_helper

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 109 · prototype

```
char asio::experimental::detail::parallel_group_has_iterator_helper(T *,typename T::iterator * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2077175"></a>

## asio::experimental::parallel_group::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 148 · function

```
void asio::experimental::parallel_group::initiate_async_wait::operator ()(Handler && h,Condition && c,std::tuple<Ops...> && ops) const
```

AST · строки 148–153

```
150 Вызывает detail::parallel_group_launch( std::forward<Condition>(c), std::forward<Handler>(h), ops, asio::detail::index_sequence_for<Ops...>())
```

<a id="sym-2077176"></a>

## asio::experimental::parallel_group::parallel_group

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 160 · function

```
asio::experimental::parallel_group::parallel_group(Ops...ops)
```

AST · строки 160–163

```
161 Инициализирует — : ops_(std::move(ops)...)
162 Пустое тело функции.
```

<a id="sym-2077177"></a>

## asio::experimental::parallel_group::async_wait

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 193 · function

```
decltype(asio::async_initiate<CompletionToken,signature> (declval<initiate_async_wait> (),token,std::move (cancellation_condition),std::move (ops_))) asio::experimental::parallel_group::async_wait(CancellationCondition cancellation_condition,CompletionToken && token)
```

AST · строки 193–203

```
200 Возвращает asio::async_initiate<CompletionToken, signature>( initiate_async_wait(), token, std::move(cancellation_condition), std::move(ops_))
```

<a id="sym-2077178"></a>

## asio::experimental::make_parallel_group

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 245 · function

```
ASIO_NODISCARD parallel_group<Ops...> asio::experimental::make_parallel_group(Ops...ops)
```

AST · строки 245–248

```
247 Возвращает parallel_group<Ops...>(std::move(ops)...)
```

<a id="sym-2077179"></a>

## asio::experimental::ranged_parallel_group::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 263 · function

```
void asio::experimental::ranged_parallel_group::initiate_async_wait::operator ()(Handler && h,Condition && c,Range && range,const Allocator & allocator) const
```

AST · строки 263–268

```
266 Вызывает detail::ranged_parallel_group_launch(std::move(c), std::move(h), std::forward<Range>(range), allocator)
```

<a id="sym-2077180"></a>

## asio::experimental::ranged_parallel_group::ranged_parallel_group

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 276 · function

```
asio::experimental::ranged_parallel_group::ranged_parallel_group(Range range,const Allocator & allocator=Allocator ())
```

AST · строки 276–281

```
278 Инициализирует — : range_(std::move(range)), allocator_(allocator)
280 Пустое тело функции.
```

<a id="sym-2077181"></a>

## asio::experimental::ranged_parallel_group::async_wait

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 314 · function

```
decltype(asio::async_initiate<CompletionToken,signature> (declval<initiate_async_wait> (),token,std::move (cancellation_condition),std::move (range_),allocator_)) asio::experimental::ranged_parallel_group::async_wait(CancellationCondition cancellation_condition,CompletionToken && token)
```

AST · строки 314–326

```
322 Возвращает asio::async_initiate<CompletionToken, signature>( initiate_async_wait(), token, std::move(cancellation_condition), std::move(range_), allocator_)
```

<a id="sym-2077182"></a>

## asio::experimental::make_parallel_group

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 378 · function

```
ASIO_NODISCARD ranged_parallel_group<decay_t<Range>> asio::experimental::make_parallel_group(Range && range,constraint_t<is_async_operation_range<decay_t<Range>>::value>=0)
```

AST · строки 378–384

```
383 Возвращает ranged_parallel_group<decay_t<Range>>(std::forward<Range>(range))
```

<a id="sym-2077183"></a>

## asio::experimental::make_parallel_group

Source/ThirdParty/asio/1.30.2/asio/experimental/parallel_group.hpp, строка 441 · function

```
ASIO_NODISCARD ranged_parallel_group<decay_t<Range>,Allocator> asio::experimental::make_parallel_group(allocator_arg_t,const Allocator & allocator,Range && range,constraint_t<is_async_operation_range<decay_t<Range>>::value>=0)
```

AST · строки 441–448

```
446 Возвращает ranged_parallel_group<decay_t<Range>, Allocator>( std::forward<Range>(range), allocator)
```

<a id="sym-2077184"></a>

## asio::experimental::promise::cancel

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 106 · function

```
void asio::experimental::promise::cancel(cancellation_type level=cancellation_type::all)
```

AST · строки 106–113

```
108 Если (impl_ && !impl_->done)
110   Вызывает asio::dispatch(impl_->executor, [level, impl = impl_]{ impl->cancel.emit(level); })
```

<a id="sym-2077185"></a>

## asio::experimental::promise::cancel::__anon11f556780102

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 111 · function

```
asio::experimental::promise::cancel::__anon11f556780102
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [level, impl = impl_]
111 Вызывает impl->cancel.emit(level)
```

<a id="sym-2077186"></a>

## asio::experimental::promise::completed

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 116 · function

```
bool asio::experimental::promise::completed() const
```

AST · строки 116–119

```
118 Возвращает impl_ && impl_->done
```

<a id="sym-2077187"></a>

## asio::experimental::promise::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 123 · function

```
asio::experimental::promise::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (Ts...))
```

Границы Ctags · строки 123–130

```
126 Вызывает assert(impl_)
128 Возвращает async_initiate<CompletionToken, void(Ts...)>( initiate_async_wait{impl_}, token)
```

<a id="sym-2077188"></a>

## asio::experimental::promise::promise

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 132 · prototype

```
asio::experimental::promise::promise()
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2077189"></a>

## asio::experimental::promise::promise

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 133 · prototype

```
asio::experimental::promise::promise(const promise &)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2077190"></a>

## asio::experimental::promise::promise

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 134 · prototype

```
asio::experimental::promise::promise(promise &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2077191"></a>

## asio::experimental::promise::~promise

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 140 · function

```
asio::experimental::promise::~promise()
```

Передаёт управление cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает cancel()
```

<a id="sym-2077192"></a>

## asio::experimental::promise::promise

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 152 · function

```
asio::experimental::promise::promise(std::shared_ptr<detail::promise_impl<void (Ts...),Executor,Allocator>> impl)
```

AST · строки 152–157

```
155 Инициализирует — : impl_(impl)
156 Пустое тело функции.
```

<a id="sym-2077193"></a>

## asio::experimental::promise::initiate_async_wait::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 165 · function

```
void asio::experimental::promise::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST · строки 165–214

```
167 Объявляет — const auto alloc = get_associated_allocator( handler, self_->get_allocator());
170 Объявляет — auto cancel = get_associated_cancellation_slot(handler);
172 Если (self_->done)
174   Объявляет — auto exec = asio::get_associated_executor( handler, self_->get_executor());
177   Вызывает asio::post(exec, [self = std::move(self_), handler = std::forward<WaitHandler>(handler)]() mutable { self->apply(std::move(handler)); })
184 Иначе
186   Если (cancel.is_connected())
188     Операция — struct cancel_handler { std::weak_ptr<detail::promise_impl< void(Ts...), Executor, Allocator>> self; cancel_handler( std::weak_ptr<detail::promise_impl< void(Ts...), Executor, Allocator>> self) : self(std::move(self)) { } void operator()(cancellation_type level) const { if (auto p = self.lock()) { p->cancel.emit(level); p->cancel_(); } } }
209     Вызывает cancel.template emplace<cancel_handler>(self_)
212   Вызывает self_->set_completion(alloc, std::forward<WaitHandler>(handler))
```

<a id="sym-2077194"></a>

## asio::experimental::promise::initiate_async_wait::operator ()::__anon11f556780202

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 180 · function

```
asio::experimental::promise::initiate_async_wait::operator ()::__anon11f556780202()
```

Лямбда AST · строки 180–182

```
178 Захват лямбды — [self = std::move(self_), handler = std::forward<WaitHandler>(handler)]
181 Вызывает self->apply(std::move(handler))
```

<a id="sym-2077195"></a>

## asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::cancel_handler

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 193 · function

```
asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::cancel_handler(std::weak_ptr<detail::promise_impl<void (Ts...),Executor,Allocator>> self)
```

AST · строки 193–198

```
196 Инициализирует — : self(std::move(self))
197 Пустое тело функции.
```

<a id="sym-2077196"></a>

## asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/experimental/promise.hpp, строка 200 · function

```
void asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::operator ()(cancellation_type level) const
```

AST · строки 200–207

```
202 Если (auto p = self.lock())
204   Вызывает p->cancel.emit(level)
205   Вызывает p->cancel_()
```

<a id="sym-2077197"></a>

## asio::experimental::use_coro_t::use_coro_t

Source/ThirdParty/asio/1.30.2/asio/experimental/use_coro.hpp, строка 62 · function

```
asio::experimental::use_coro_t::use_coro_t(allocator_type allocator=allocator_type{} ,asio::detail::source_location location=asio::detail::source_location::current ())
```

Границы Ctags · строки 62–84

```
83 Пустое тело функции.
```

<a id="sym-2077198"></a>

## asio::experimental::use_coro_t::rebind

Source/ThirdParty/asio/1.30.2/asio/experimental/use_coro.hpp, строка 89 · function

```
use_coro_t<OtherAllocator> asio::experimental::use_coro_t::rebind(const OtherAllocator & allocator) const
```

AST · строки 89–92

```
91 Возвращает use_future_t<OtherAllocator>(allocator)
```

<a id="sym-2077199"></a>

## asio::experimental::use_coro_t::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/use_coro.hpp, строка 95 · function

```
allocator_type asio::experimental::use_coro_t::get_allocator() const
```

AST · строки 95–98

```
97 Возвращает allocator_
```

<a id="sym-2077200"></a>

## asio::experimental::use_coro_t::use_coro_t

Source/ThirdParty/asio/1.30.2/asio/experimental/use_coro.hpp, строка 101 · function

```
asio::experimental::use_coro_t::use_coro_t(const char * file_name,int line,const char * function_name,allocator_type allocator=allocator_type{})
```

Границы Ctags · строки 101–116

```
111 Ветка препроцессора — #if !defined(ASIO_ENABLE_HANDLER_TRACKING)
112   Операция — (void)file_name
113   Операция — (void)line
114   Операция — (void)function_name
```

<a id="sym-2077201"></a>

## asio::experimental::use_coro_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/experimental/use_coro.hpp, строка 128 · function

```
asio::experimental::use_coro_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 128–138

```
136 Инициализирует — : InnerExecutor(ex)
137 Пустое тело функции.
```

<a id="sym-2077202"></a>

## asio::experimental::use_coro_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/experimental/use_coro.hpp, строка 153 · function

```
decay_t<T>::rebind_executor::other asio::experimental::use_coro_t::as_default_on(T && object)
```

AST с фрагментами · строки 153–158

```
155 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2077203"></a>

## asio::experimental::use_promise_t::use_promise_t

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 36 · function

```
asio::experimental::use_promise_t::use_promise_t()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-2077204"></a>

## asio::experimental::use_promise_t::use_promise_t

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 41 · function

```
asio::experimental::use_promise_t::use_promise_t(const Allocator & allocator)
```

AST · строки 41–44

```
42 Инициализирует — : allocator_(allocator)
43 Пустое тело функции.
```

<a id="sym-2077205"></a>

## asio::experimental::use_promise_t::get_allocator

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 47 · function

```
allocator_type asio::experimental::use_promise_t::get_allocator() const
```

AST · строки 47–50

```
49 Возвращает allocator_
```

<a id="sym-2077206"></a>

## asio::experimental::use_promise_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 61 · function

```
asio::experimental::use_promise_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 61–64

```
62 Инициализирует — : InnerExecutor(ex)
63 Пустое тело функции.
```

<a id="sym-2077207"></a>

## asio::experimental::use_promise_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 69 · function

```
asio::experimental::use_promise_t::executor_with_default::executor_with_default(const OtherExecutor & ex,constraint_t<is_convertible<OtherExecutor,InnerExecutor>::value>=0)
```

AST · строки 69–75

```
73 Инициализирует — : InnerExecutor(ex)
74 Пустое тело функции.
```

<a id="sym-2077208"></a>

## asio::experimental::use_promise_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 84 · function

```
decay_t<T>::rebind_executor::other asio::experimental::use_promise_t::as_default_on(T && object)
```

AST с фрагментами · строки 84–89

```
86 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2077209"></a>

## asio::experimental::use_promise_t::rebind

Source/ThirdParty/asio/1.30.2/asio/experimental/use_promise.hpp, строка 93 · function

```
use_promise_t<OtherAllocator> asio::experimental::use_promise_t::rebind(const OtherAllocator & allocator) const
```

AST · строки 93–96

```
95 Возвращает use_promise_t<OtherAllocator>(allocator)
```

<a id="sym-2077210"></a>

## asio::file_base::~file_base

Source/ThirdParty/asio/1.30.2/asio/file_base.hpp, строка 154 · function

```
asio::file_base::~file_base()
```

AST · строки 154–156

```
155 Пустое тело функции.
```

<a id="sym-2077211"></a>

## asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 57 · function

```
asio::generic::basic_endpoint::basic_endpoint()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-2077212"></a>

## asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 62 · function

```
asio::generic::basic_endpoint::basic_endpoint(const void * socket_address,std::size_t socket_address_size,int socket_protocol=0)
```

AST · строки 62–66

```
64 Инициализирует — : impl_(socket_address, socket_address_size, socket_protocol)
65 Пустое тело функции.
```

<a id="sym-2077213"></a>

## asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 70 · function

```
asio::generic::basic_endpoint::basic_endpoint(const Endpoint & endpoint)
```

AST · строки 70–73

```
71 Инициализирует — : impl_(endpoint.data(), endpoint.size(), endpoint.protocol().protocol())
72 Пустое тело функции.
```

<a id="sym-2077214"></a>

## asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 76 · function

```
asio::generic::basic_endpoint::basic_endpoint(const basic_endpoint & other)
```

AST · строки 76–79

```
77 Инициализирует — : impl_(other.impl_)
78 Пустое тело функции.
```

<a id="sym-2077215"></a>

## asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 82 · function

```
asio::generic::basic_endpoint::basic_endpoint(basic_endpoint && other)
```

AST · строки 82–85

```
83 Инициализирует — : impl_(other.impl_)
84 Пустое тело функции.
```

<a id="sym-2077216"></a>

## asio::generic::basic_endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 88 · function

```
basic_endpoint & asio::generic::basic_endpoint::operator =(const basic_endpoint & other)
```

Границы Ctags · строки 88–92

```
90 Записывает в impl_ значение other.impl_
91 Возвращает *this
```

<a id="sym-2077217"></a>

## asio::generic::basic_endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 95 · function

```
basic_endpoint & asio::generic::basic_endpoint::operator =(basic_endpoint && other)
```

Границы Ctags · строки 95–99

```
97 Записывает в impl_ значение other.impl_
98 Возвращает *this
```

<a id="sym-2077218"></a>

## asio::generic::basic_endpoint::protocol

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 102 · function

```
protocol_type asio::generic::basic_endpoint::protocol() const
```

AST · строки 102–105

```
104 Возвращает protocol_type(impl_.family(), impl_.protocol())
```

<a id="sym-2077219"></a>

## asio::generic::basic_endpoint::data

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 108 · function

```
data_type * asio::generic::basic_endpoint::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает impl_.data()
```

<a id="sym-2077220"></a>

## asio::generic::basic_endpoint::data

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 114 · function

```
const data_type * asio::generic::basic_endpoint::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает impl_.data()
```

<a id="sym-2077221"></a>

## asio::generic::basic_endpoint::size

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 120 · function

```
std::size_t asio::generic::basic_endpoint::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает impl_.size()
```

<a id="sym-2077222"></a>

## asio::generic::basic_endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 126 · function

```
void asio::generic::basic_endpoint::resize(std::size_t new_size)
```

Передаёт управление impl_.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает impl_.resize(new_size)
```

<a id="sym-2077223"></a>

## asio::generic::basic_endpoint::capacity

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 132 · function

```
std::size_t asio::generic::basic_endpoint::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает impl_.capacity()
```

<a id="sym-2077224"></a>

## asio::generic::operator ==

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 138 · function

```
bool asio::generic::operator ==(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор == для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 138–142

```
141 Возвращает e1.impl_ == e2.impl_
```

<a id="sym-2077225"></a>

## asio::generic::operator !=

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 145 · function

```
bool asio::generic::operator !=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 145–149

```
148 Возвращает !(e1.impl_ == e2.impl_)
```

<a id="sym-2077226"></a>

## asio::generic::operator <

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 152 · function

```
bool asio::generic::operator <(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 152–156

```
155 Возвращает e1.impl_ < e2.impl_
```

<a id="sym-2077227"></a>

## asio::generic::operator >

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 159 · function

```
bool asio::generic::operator >(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e2.impl_ и правого операнда e1.impl_.

AST · строки 159–163

```
162 Возвращает e2.impl_ < e1.impl_
```

<a id="sym-2077228"></a>

## asio::generic::operator <=

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 166 · function

```
bool asio::generic::operator <=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 166–170

```
169 Возвращает !(e2 < e1)
```

<a id="sym-2077229"></a>

## asio::generic::operator >=

Source/ThirdParty/asio/1.30.2/asio/generic/basic_endpoint.hpp, строка 173 · function

```
bool asio::generic::operator >=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 173–177

```
176 Возвращает !(e1 < e2)
```

<a id="sym-2077230"></a>

## asio::generic::datagram_protocol::datagram_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 53 · function

```
asio::generic::datagram_protocol::datagram_protocol(int address_family,int socket_protocol)
```

AST · строки 53–57

```
54 Инициализирует — : family_(address_family), protocol_(socket_protocol)
56 Пустое тело функции.
```

<a id="sym-2077231"></a>

## asio::generic::datagram_protocol::datagram_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 64 · function

```
asio::generic::datagram_protocol::datagram_protocol(const Protocol & source_protocol)
```

AST · строки 64–73

```
65 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
68 Если (source_protocol.type() != type())
70   Объявляет — std::bad_cast ex;
71   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077232"></a>

## asio::generic::datagram_protocol::type

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 76 · function

```
int asio::generic::datagram_protocol::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_DGRAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает ASIO_OS_DEF(SOCK_DGRAM)
```

<a id="sym-2077233"></a>

## asio::generic::datagram_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 82 · function

```
int asio::generic::datagram_protocol::protocol() const
```

AST · строки 82–85

```
84 Возвращает protocol_
```

<a id="sym-2077234"></a>

## asio::generic::datagram_protocol::family

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 88 · function

```
int asio::generic::datagram_protocol::family() const
```

AST · строки 88–91

```
90 Возвращает family_
```

<a id="sym-2077235"></a>

## asio::generic::operator ==

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 94 · function

```
bool asio::generic::operator ==(const datagram_protocol & p1,const datagram_protocol & p2)
```

AST · строки 94–98

```
97 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-2077236"></a>

## asio::generic::operator !=

Source/ThirdParty/asio/1.30.2/asio/generic/datagram_protocol.hpp, строка 101 · function

```
bool asio::generic::operator !=(const datagram_protocol & p1,const datagram_protocol & p2)
```

AST · строки 101–105

```
104 Возвращает !(p1 == p2)
```

<a id="sym-2077237"></a>

## asio::generic::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 34 · prototype

```
ASIO_DECL asio::generic::detail::endpoint::endpoint()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-2077238"></a>

## asio::generic::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 37 · prototype

```
ASIO_DECL asio::generic::detail::endpoint::endpoint(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

Комментарий исходника

```
Construct an endpoint from the specified raw bytes.
```

<a id="sym-2077239"></a>

## asio::generic::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 41 · function

```
asio::generic::detail::endpoint::endpoint(const endpoint & other)
```

AST · строки 41–46

```
42 Инициализирует — : data_(other.data_), size_(other.size_), protocol_(other.protocol_)
45 Пустое тело функции.
```

<a id="sym-2077240"></a>

## asio::generic::detail::endpoint::operator =

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 49 · function

```
endpoint & asio::generic::detail::endpoint::operator =(const endpoint & other)
```

Границы Ctags · строки 49–55

```
51 Записывает в data_ значение other.data_
52 Записывает в size_ значение other.size_
53 Записывает в protocol_ значение other.protocol_
54 Возвращает *this
```

<a id="sym-2077241"></a>

## asio::generic::detail::endpoint::family

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 58 · function

```
int asio::generic::detail::endpoint::family() const
```

AST · строки 58–61

```
60 Возвращает data_.base.sa_family
```

<a id="sym-2077242"></a>

## asio::generic::detail::endpoint::protocol

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 64 · function

```
int asio::generic::detail::endpoint::protocol() const
```

AST · строки 64–67

```
66 Возвращает protocol_
```

<a id="sym-2077243"></a>

## asio::generic::detail::endpoint::data

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 70 · function

```
asio::detail::socket_addr_type * asio::generic::detail::endpoint::data()
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 70–73

```
72 Возвращает &data_.base
```

<a id="sym-2077244"></a>

## asio::generic::detail::endpoint::data

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 76 · function

```
const asio::detail::socket_addr_type * asio::generic::detail::endpoint::data() const
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 76–79

```
78 Возвращает &data_.base
```

<a id="sym-2077245"></a>

## asio::generic::detail::endpoint::size

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 82 · function

```
std::size_t asio::generic::detail::endpoint::size() const
```

AST · строки 82–85

```
84 Возвращает size_
```

<a id="sym-2077246"></a>

## asio::generic::detail::endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 88 · prototype

```
ASIO_DECL void asio::generic::detail::endpoint::resize(std::size_t size)
```

Комментарий исходника

```
Set the underlying size of the endpoint in the native type.
```

<a id="sym-2077247"></a>

## asio::generic::detail::endpoint::capacity

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 91 · function

```
std::size_t asio::generic::detail::endpoint::capacity() const
```

Возвращает результат sizeof с аргументами asio::detail::sockaddr_storage_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает sizeof(asio::detail::sockaddr_storage_type)
```

<a id="sym-2077248"></a>

## asio::generic::detail::endpoint::init

Source/ThirdParty/asio/1.30.2/asio/generic/detail/endpoint.hpp, строка 119 · prototype

```
ASIO_DECL void asio::generic::detail::endpoint::init(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

Комментарий исходника

```
Initialise with a specified memory.
```

<a id="sym-2077249"></a>

## asio::generic::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/detail/impl/endpoint.ipp, строка 34 · function

```
asio::generic::detail::endpoint::endpoint()
```

Передаёт управление init с аргументами 0, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает init(0, 0, 0)
```

<a id="sym-2077250"></a>

## asio::generic::detail::endpoint::endpoint

Source/ThirdParty/asio/1.30.2/asio/generic/detail/impl/endpoint.ipp, строка 39 · function

```
asio::generic::detail::endpoint::endpoint(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

Передаёт управление init с аргументами sock_addr, sock_addr_size, sock_protocol. Сам вызов записан как отдельная инструкция.

AST · строки 39–43

```
42 Вызывает init(sock_addr, sock_addr_size, sock_protocol)
```

<a id="sym-2077251"></a>

## asio::generic::detail::endpoint::resize

Source/ThirdParty/asio/1.30.2/asio/generic/detail/impl/endpoint.ipp, строка 45 · function

```
void asio::generic::detail::endpoint::resize(std::size_t new_size)
```

AST · строки 45–57

```
47 Если (new_size > sizeof(asio::detail::sockaddr_storage_type))
49   Объявляет — asio::error_code ec(asio::error::invalid_argument);
50   Вызывает asio::detail::throw_error(ec)
52 Иначе
54   Записывает в size_ значение new_size
55   Записывает в protocol_ значение 0
```

<a id="sym-2077252"></a>

## asio::generic::detail::operator ==

Source/ThirdParty/asio/1.30.2/asio/generic/detail/impl/endpoint.ipp, строка 59 · function

```
bool asio::generic::detail::operator ==(const endpoint & e1,const endpoint & e2)
```

AST · строки 59–63

```
61 Объявляет — using namespace std;
62 Возвращает e1.size() == e2.size() && memcmp(e1.data(), e2.data(), e1.size()) == 0
```

<a id="sym-2077253"></a>

## asio::generic::detail::operator <

Source/ThirdParty/asio/1.30.2/asio/generic/detail/impl/endpoint.ipp, строка 65 · function

```
bool asio::generic::detail::operator <(const endpoint & e1,const endpoint & e2)
```

AST · строки 65–84

```
67 Если (e1.protocol() < e2.protocol())
68   Возвращает true
70 Если (e1.protocol() > e2.protocol())
71   Возвращает false
73 Объявляет — using namespace std;
74 Объявляет — std::size_t compare_size = e1.size() < e2.size() ? e1.size() : e2.size();
75 Объявляет — int compare_result = memcmp(e1.data(), e2.data(), compare_size);
77 Если (compare_result < 0)
78   Возвращает true
80 Если (compare_result > 0)
81   Возвращает false
83 Возвращает e1.size() < e2.size()
```

<a id="sym-2077254"></a>

## asio::generic::detail::endpoint::init

Source/ThirdParty/asio/1.30.2/asio/generic/detail/impl/endpoint.ipp, строка 86 · function

```
void asio::generic::detail::endpoint::init(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

AST · строки 86–102

```
89 Если (sock_addr_size > sizeof(asio::detail::sockaddr_storage_type))
91   Объявляет — asio::error_code ec(asio::error::invalid_argument);
92   Вызывает asio::detail::throw_error(ec)
95 Объявляет — using namespace std;
96 Вызывает memset(&data_.generic, 0, sizeof(asio::detail::sockaddr_storage_type))
97 Если (sock_addr_size > 0)
98   Вызывает memcpy(&data_.generic, sock_addr, sock_addr_size)
100 Записывает в size_ значение sock_addr_size
101 Записывает в protocol_ значение sock_protocol
```

<a id="sym-2077255"></a>

## asio::generic::raw_protocol::raw_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 53 · function

```
asio::generic::raw_protocol::raw_protocol(int address_family,int socket_protocol)
```

AST · строки 53–57

```
54 Инициализирует — : family_(address_family), protocol_(socket_protocol)
56 Пустое тело функции.
```

<a id="sym-2077256"></a>

## asio::generic::raw_protocol::raw_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 64 · function

```
asio::generic::raw_protocol::raw_protocol(const Protocol & source_protocol)
```

AST · строки 64–73

```
65 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
68 Если (source_protocol.type() != type())
70   Объявляет — std::bad_cast ex;
71   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077257"></a>

## asio::generic::raw_protocol::type

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 76 · function

```
int asio::generic::raw_protocol::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_RAW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает ASIO_OS_DEF(SOCK_RAW)
```

<a id="sym-2077258"></a>

## asio::generic::raw_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 82 · function

```
int asio::generic::raw_protocol::protocol() const
```

AST · строки 82–85

```
84 Возвращает protocol_
```

<a id="sym-2077259"></a>

## asio::generic::raw_protocol::family

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 88 · function

```
int asio::generic::raw_protocol::family() const
```

AST · строки 88–91

```
90 Возвращает family_
```

<a id="sym-2077260"></a>

## asio::generic::operator ==

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 94 · function

```
bool asio::generic::operator ==(const raw_protocol & p1,const raw_protocol & p2)
```

AST · строки 94–97

```
96 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-2077261"></a>

## asio::generic::operator !=

Source/ThirdParty/asio/1.30.2/asio/generic/raw_protocol.hpp, строка 100 · function

```
bool asio::generic::operator !=(const raw_protocol & p1,const raw_protocol & p2)
```

AST · строки 100–103

```
102 Возвращает !(p1 == p2)
```

<a id="sym-2077262"></a>

## asio::generic::seq_packet_protocol::seq_packet_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 51 · function

```
asio::generic::seq_packet_protocol::seq_packet_protocol(int address_family,int socket_protocol)
```

AST · строки 51–55

```
52 Инициализирует — : family_(address_family), protocol_(socket_protocol)
54 Пустое тело функции.
```

<a id="sym-2077263"></a>

## asio::generic::seq_packet_protocol::seq_packet_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 63 · function

```
asio::generic::seq_packet_protocol::seq_packet_protocol(const Protocol & source_protocol)
```

AST · строки 63–72

```
64 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
67 Если (source_protocol.type() != type())
69   Объявляет — std::bad_cast ex;
70   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077264"></a>

## asio::generic::seq_packet_protocol::type

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 75 · function

```
int asio::generic::seq_packet_protocol::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_SEQPACKET. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ASIO_OS_DEF(SOCK_SEQPACKET)
```

<a id="sym-2077265"></a>

## asio::generic::seq_packet_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 81 · function

```
int asio::generic::seq_packet_protocol::protocol() const
```

AST · строки 81–84

```
83 Возвращает protocol_
```

<a id="sym-2077266"></a>

## asio::generic::seq_packet_protocol::family

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 87 · function

```
int asio::generic::seq_packet_protocol::family() const
```

AST · строки 87–90

```
89 Возвращает family_
```

<a id="sym-2077267"></a>

## asio::generic::operator ==

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 93 · function

```
bool asio::generic::operator ==(const seq_packet_protocol & p1,const seq_packet_protocol & p2)
```

AST · строки 93–97

```
96 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-2077268"></a>

## asio::generic::operator !=

Source/ThirdParty/asio/1.30.2/asio/generic/seq_packet_protocol.hpp, строка 100 · function

```
bool asio::generic::operator !=(const seq_packet_protocol & p1,const seq_packet_protocol & p2)
```

AST · строки 100–104

```
103 Возвращает !(p1 == p2)
```

<a id="sym-2077269"></a>

## asio::generic::stream_protocol::stream_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 54 · function

```
asio::generic::stream_protocol::stream_protocol(int address_family,int socket_protocol)
```

AST · строки 54–58

```
55 Инициализирует — : family_(address_family), protocol_(socket_protocol)
57 Пустое тело функции.
```

<a id="sym-2077270"></a>

## asio::generic::stream_protocol::stream_protocol

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 65 · function

```
asio::generic::stream_protocol::stream_protocol(const Protocol & source_protocol)
```

AST · строки 65–74

```
66 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
69 Если (source_protocol.type() != type())
71   Объявляет — std::bad_cast ex;
72   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077271"></a>

## asio::generic::stream_protocol::type

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 77 · function

```
int asio::generic::stream_protocol::type() const
```

Возвращает результат ASIO_OS_DEF с аргументами SOCK_STREAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает ASIO_OS_DEF(SOCK_STREAM)
```

<a id="sym-2077272"></a>

## asio::generic::stream_protocol::protocol

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 83 · function

```
int asio::generic::stream_protocol::protocol() const
```

AST · строки 83–86

```
85 Возвращает protocol_
```

<a id="sym-2077273"></a>

## asio::generic::stream_protocol::family

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 89 · function

```
int asio::generic::stream_protocol::family() const
```

AST · строки 89–92

```
91 Возвращает family_
```

<a id="sym-2077274"></a>

## asio::generic::operator ==

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 95 · function

```
bool asio::generic::operator ==(const stream_protocol & p1,const stream_protocol & p2)
```

AST · строки 95–98

```
97 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-2077275"></a>

## asio::generic::operator !=

Source/ThirdParty/asio/1.30.2/asio/generic/stream_protocol.hpp, строка 101 · function

```
bool asio::generic::operator !=(const stream_protocol & p1,const stream_protocol & p2)
```

AST · строки 101–104

```
103 Возвращает !(p1 == p2)
```

<a id="sym-2077276"></a>

## asio::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/handler_continuation_hook.hpp, строка 45 · function

```
bool asio::asio_handler_is_continuation(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-2077277"></a>

## asio::any_completion_executor::any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 28 · function

```
asio::any_completion_executor::any_completion_executor()
```

AST · строки 28–31

```
29 Инициализирует — : base_type()
30 Пустое тело функции.
```

<a id="sym-2077278"></a>

## asio::any_completion_executor::any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 33 · function

```
asio::any_completion_executor::any_completion_executor(nullptr_t)
```

AST · строки 33–36

```
34 Инициализирует — : base_type(nullptr_t())
35 Пустое тело функции.
```

<a id="sym-2077279"></a>

## asio::any_completion_executor::any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 38 · function

```
asio::any_completion_executor::any_completion_executor(const any_completion_executor & e)
```

AST · строки 38–42

```
40 Инициализирует — : base_type(static_cast<const base_type&>(e))
41 Пустое тело функции.
```

<a id="sym-2077280"></a>

## asio::any_completion_executor::any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 44 · function

```
asio::any_completion_executor::any_completion_executor(std::nothrow_t,const any_completion_executor & e)
```

AST · строки 44–48

```
46 Инициализирует — : base_type(static_cast<const base_type&>(e))
47 Пустое тело функции.
```

<a id="sym-2077281"></a>

## asio::any_completion_executor::any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 50 · function

```
asio::any_completion_executor::any_completion_executor(any_completion_executor && e)
```

AST · строки 50–54

```
52 Инициализирует — : base_type(static_cast<base_type&&>(e))
53 Пустое тело функции.
```

<a id="sym-2077282"></a>

## asio::any_completion_executor::any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 56 · function

```
asio::any_completion_executor::any_completion_executor(std::nothrow_t,any_completion_executor && e)
```

AST · строки 56–60

```
58 Инициализирует — : base_type(static_cast<base_type&&>(e))
59 Пустое тело функции.
```

<a id="sym-2077283"></a>

## asio::any_completion_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 62 · function

```
any_completion_executor & asio::any_completion_executor::operator =(const any_completion_executor & e)
```

Границы Ctags · строки 62–67

```
65 Вызывает base_type::operator=(static_cast<const base_type&>(e))
66 Возвращает *this
```

<a id="sym-2077284"></a>

## asio::any_completion_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 69 · function

```
any_completion_executor & asio::any_completion_executor::operator =(any_completion_executor && e)
```

Границы Ctags · строки 69–74

```
72 Вызывает base_type::operator=(static_cast<base_type&&>(e))
73 Возвращает *this
```

<a id="sym-2077285"></a>

## asio::any_completion_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 76 · function

```
any_completion_executor & asio::any_completion_executor::operator =(nullptr_t)
```

Границы Ctags · строки 76–80

```
78 Вызывает base_type::operator=(nullptr_t())
79 Возвращает *this
```

<a id="sym-2077286"></a>

## asio::any_completion_executor::~any_completion_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 82 · function

```
asio::any_completion_executor::~any_completion_executor()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-2077287"></a>

## asio::any_completion_executor::swap

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 86 · function

```
void asio::any_completion_executor::swap(any_completion_executor & other)
```

AST · строки 86–90

```
89 Вызывает static_cast<base_type&>(*this).swap(static_cast<base_type&>(other))
```

<a id="sym-2077288"></a>

## asio::any_completion_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 93 · function

```
any_completion_executor asio::any_completion_executor::prefer(const execution::outstanding_work_t::tracked_t & p,int) const
```

AST · строки 93–97

```
96 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077289"></a>

## asio::any_completion_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 100 · function

```
any_completion_executor asio::any_completion_executor::prefer(const execution::outstanding_work_t::untracked_t & p,int) const
```

AST · строки 100–104

```
103 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077290"></a>

## asio::any_completion_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 107 · function

```
any_completion_executor asio::any_completion_executor::prefer(const execution::relationship_t::fork_t & p,int) const
```

AST · строки 107–111

```
110 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077291"></a>

## asio::any_completion_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_completion_executor.ipp, строка 114 · function

```
any_completion_executor asio::any_completion_executor::prefer(const execution::relationship_t::continuation_t & p,int) const
```

AST · строки 114–118

```
117 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077292"></a>

## asio::any_io_executor::any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 28 · function

```
asio::any_io_executor::any_io_executor()
```

AST · строки 28–31

```
29 Инициализирует — : base_type()
30 Пустое тело функции.
```

<a id="sym-2077293"></a>

## asio::any_io_executor::any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 33 · function

```
asio::any_io_executor::any_io_executor(nullptr_t)
```

AST · строки 33–36

```
34 Инициализирует — : base_type(nullptr_t())
35 Пустое тело функции.
```

<a id="sym-2077294"></a>

## asio::any_io_executor::any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 38 · function

```
asio::any_io_executor::any_io_executor(const any_io_executor & e)
```

AST · строки 38–41

```
39 Инициализирует — : base_type(static_cast<const base_type&>(e))
40 Пустое тело функции.
```

<a id="sym-2077295"></a>

## asio::any_io_executor::any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 43 · function

```
asio::any_io_executor::any_io_executor(std::nothrow_t,const any_io_executor & e)
```

AST · строки 43–47

```
45 Инициализирует — : base_type(static_cast<const base_type&>(e))
46 Пустое тело функции.
```

<a id="sym-2077296"></a>

## asio::any_io_executor::any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 49 · function

```
asio::any_io_executor::any_io_executor(any_io_executor && e)
```

AST · строки 49–52

```
50 Инициализирует — : base_type(static_cast<base_type&&>(e))
51 Пустое тело функции.
```

<a id="sym-2077297"></a>

## asio::any_io_executor::any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 54 · function

```
asio::any_io_executor::any_io_executor(std::nothrow_t,any_io_executor && e)
```

AST · строки 54–57

```
55 Инициализирует — : base_type(static_cast<base_type&&>(e))
56 Пустое тело функции.
```

<a id="sym-2077298"></a>

## asio::any_io_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 59 · function

```
any_io_executor & asio::any_io_executor::operator =(const any_io_executor & e)
```

Границы Ctags · строки 59–63

```
61 Вызывает base_type::operator=(static_cast<const base_type&>(e))
62 Возвращает *this
```

<a id="sym-2077299"></a>

## asio::any_io_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 65 · function

```
any_io_executor & asio::any_io_executor::operator =(any_io_executor && e)
```

Границы Ctags · строки 65–69

```
67 Вызывает base_type::operator=(static_cast<base_type&&>(e))
68 Возвращает *this
```

<a id="sym-2077300"></a>

## asio::any_io_executor::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 71 · function

```
any_io_executor & asio::any_io_executor::operator =(nullptr_t)
```

Границы Ctags · строки 71–75

```
73 Вызывает base_type::operator=(nullptr_t())
74 Возвращает *this
```

<a id="sym-2077301"></a>

## asio::any_io_executor::~any_io_executor

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 77 · function

```
asio::any_io_executor::~any_io_executor()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-2077302"></a>

## asio::any_io_executor::swap

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 81 · function

```
void asio::any_io_executor::swap(any_io_executor & other)
```

AST · строки 81–84

```
83 Вызывает static_cast<base_type&>(*this).swap(static_cast<base_type&>(other))
```

<a id="sym-2077303"></a>

## asio::any_io_executor::require

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 87 · function

```
any_io_executor asio::any_io_executor::require(const execution::blocking_t::never_t & p,int) const
```

AST · строки 87–91

```
90 Возвращает static_cast<const base_type&>(*this).require(p)
```

<a id="sym-2077304"></a>

## asio::any_io_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 94 · function

```
any_io_executor asio::any_io_executor::prefer(const execution::blocking_t::possibly_t & p,int) const
```

AST · строки 94–98

```
97 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077305"></a>

## asio::any_io_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 101 · function

```
any_io_executor asio::any_io_executor::prefer(const execution::outstanding_work_t::tracked_t & p,int) const
```

AST · строки 101–105

```
104 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077306"></a>

## asio::any_io_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 108 · function

```
any_io_executor asio::any_io_executor::prefer(const execution::outstanding_work_t::untracked_t & p,int) const
```

AST · строки 108–112

```
111 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077307"></a>

## asio::any_io_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 115 · function

```
any_io_executor asio::any_io_executor::prefer(const execution::relationship_t::fork_t & p,int) const
```

AST · строки 115–119

```
118 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077308"></a>

## asio::any_io_executor::prefer

Source/ThirdParty/asio/1.30.2/asio/impl/any_io_executor.ipp, строка 122 · function

```
any_io_executor asio::any_io_executor::prefer(const execution::relationship_t::continuation_t & p,int) const
```

AST · строки 122–126

```
125 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-2077309"></a>

## asio::detail::append_handler::append_handler

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 38 · function

```
asio::detail::append_handler::append_handler(H && handler,std::tuple<Values...> values)
```

AST · строки 38–42

```
39 Инициализирует — : handler_(static_cast<H&&>(handler)), values_(static_cast<std::tuple<Values...>&&>(values))
41 Пустое тело функции.
```

<a id="sym-2077310"></a>

## asio::detail::append_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 45 · function

```
void asio::detail::append_handler::operator ()(Args &&...args)
```

AST · строки 45–50

```
47 Вызывает this->invoke( index_sequence_for<Values...>{}, static_cast<Args&&>(args)...)
```

<a id="sym-2077311"></a>

## asio::detail::append_handler::invoke

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 53 · function

```
void asio::detail::append_handler::invoke(index_sequence<I...>,Args &&...args)
```

AST · строки 53–58

```
55 Вызывает static_cast<Handler&&>(handler_)( static_cast<Args&&>(args)..., static_cast<Values&&>(std::get<I>(values_))...)
```

<a id="sym-2077312"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 66 · function

```
bool asio::detail::asio_handler_is_continuation(append_handler<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–71

```
69 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077313"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 98 · function

```
asio::async_result::init_wrapper::init_wrapper(Initiation init)
```

AST · строки 98–101

```
99 Инициализирует — : initiation_(static_cast<Initiation&&>(init))
100 Пустое тело функции.
```

<a id="sym-2077314"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 104 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args)
```

AST · строки 104–112

```
107 Вызывает static_cast<Initiation&&>(initiation_)( detail::append_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-2077315"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 118 · function

```
decltype(async_initiate<CompletionToken,signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.token_,static_cast<std::tuple<Values...> &&> (token.values_),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 118–133

```
127 Возвращает async_initiate<CompletionToken, signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<std::tuple<Values...>&&>(token.values_), static_cast<Args&&>(args)...)
```

<a id="sym-2077316"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 142 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::append_handler<Handler,Values...> & h)
```

AST · строки 142–146

```
145 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077317"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/append.hpp, строка 148 · function

```
auto asio::associator::get(const detail::append_handler<Handler,Values...> & h,const DefaultCandidate & c)
```

AST · строки 148–153

```
152 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077318"></a>

## asio::detail::as_tuple_handler::as_tuple_handler

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 38 · function

```
asio::detail::as_tuple_handler::as_tuple_handler(as_tuple_t<CompletionToken> e)
```

AST · строки 38–41

```
39 Инициализирует — : handler_(static_cast<CompletionToken&&>(e.token_))
40 Пустое тело функции.
```

<a id="sym-2077319"></a>

## asio::detail::as_tuple_handler::as_tuple_handler

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 44 · function

```
asio::detail::as_tuple_handler::as_tuple_handler(RedirectedHandler && h)
```

AST · строки 44–47

```
45 Инициализирует — : handler_(static_cast<RedirectedHandler&&>(h))
46 Пустое тело функции.
```

<a id="sym-2077320"></a>

## asio::detail::as_tuple_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 50 · function

```
void asio::detail::as_tuple_handler::operator ()(Args &&...args)
```

AST · строки 50–54

```
52 Вызывает static_cast<Handler&&>(handler_)( std::make_tuple(static_cast<Args&&>(args)...))
```

<a id="sym-2077321"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 61 · function

```
bool asio::detail::asio_handler_is_continuation(as_tuple_handler<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–66

```
64 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077322"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 123 · function

```
asio::async_result::init_wrapper::init_wrapper(Initiation init)
```

AST · строки 123–126

```
124 Инициализирует — : initiation_(static_cast<Initiation&&>(init))
125 Пустое тело функции.
```

<a id="sym-2077323"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 129 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 129–135

```
131 Вызывает static_cast<Initiation&&>(initiation_)( detail::as_tuple_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2077324"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 141 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,typename detail::as_tuple_signature<Signatures>::type...> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 141–161

```
153 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, typename detail::as_tuple_signature<Signatures>::type...>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<Args&&>(args)...)
```

<a id="sym-2077325"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 176 · function

```
asio::async_result::init_wrapper::init_wrapper(Initiation init)
```

AST · строки 176–179

```
177 Инициализирует — : initiation_(static_cast<Initiation&&>(init))
178 Пустое тело функции.
```

<a id="sym-2077326"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 182 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 182–188

```
184 Вызывает static_cast<Initiation&&>(initiation_)( detail::as_tuple_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2077327"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 194 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,typename detail::as_tuple_signature<Signature>::type> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 194–214

```
206 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, typename detail::as_tuple_signature<Signature>::type>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<Args&&>(args)...)
```

<a id="sym-2077328"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 225 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::as_tuple_handler<Handler> & h)
```

AST · строки 225–229

```
228 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077329"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/as_tuple.hpp, строка 231 · function

```
auto asio::associator::get(const detail::as_tuple_handler<Handler> & h,const DefaultCandidate & c)
```

AST · строки 231–236

```
235 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077330"></a>

## asio::detail::awaitable_frame_base::operator new

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 89 · function

```
void * asio::detail::awaitable_frame_base::operator new(std::size_t size)
```

AST · строки 89–95

```
91 Возвращает asio::detail::thread_info_base::allocate( asio::detail::thread_info_base::awaitable_frame_tag(), asio::detail::thread_context::top_of_thread_call_stack(), size)
```

<a id="sym-2077331"></a>

## asio::detail::awaitable_frame_base::operator delete

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 97 · function

```
void asio::detail::awaitable_frame_base::operator delete(void * pointer,std::size_t size)
```

AST · строки 97–103

```
99 Вызывает asio::detail::thread_info_base::deallocate( asio::detail::thread_info_base::awaitable_frame_tag(), asio::detail::thread_context::top_of_thread_call_stack(), pointer, size)
```

<a id="sym-2077332"></a>

## asio::detail::awaitable_frame_base::initial_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 108 · function

```
auto asio::detail::awaitable_frame_base::initial_suspend()
```

Возвращает результат suspend_always без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает suspend_always()
```

<a id="sym-2077333"></a>

## asio::detail::awaitable_frame_base::final_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 114 · function

```
auto asio::detail::awaitable_frame_base::final_suspend()
```

AST · строки 114–136

```
116 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return false; } void await_suspend(coroutine_handle<void>) noexcept { this->this_->pop_frame(); } void await_resume() const noexcept { } }
135 Возвращает result{this}
```

<a id="sym-2077334"></a>

## asio::detail::awaitable_frame_base::final_suspend::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 120 · function

```
bool asio::detail::awaitable_frame_base::final_suspend::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–123

```
122 Возвращает false
```

<a id="sym-2077335"></a>

## asio::detail::awaitable_frame_base::final_suspend::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 125 · function

```
void asio::detail::awaitable_frame_base::final_suspend::result::await_suspend(coroutine_handle<void>)
```

Передаёт управление this->this_->pop_frame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает this->this_->pop_frame()
```

<a id="sym-2077336"></a>

## asio::detail::awaitable_frame_base::final_suspend::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 130 · function

```
void asio::detail::awaitable_frame_base::final_suspend::result::await_resume() const
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-2077337"></a>

## asio::detail::awaitable_frame_base::set_except

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 138 · function

```
void asio::detail::awaitable_frame_base::set_except(std::exception_ptr e)
```

Выполняет присваивание pending_exception_ из e. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в pending_exception_ значение e
```

<a id="sym-2077338"></a>

## asio::detail::awaitable_frame_base::set_error

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 143 · function

```
void asio::detail::awaitable_frame_base::set_error(const asio::error_code & ec)
```

AST · строки 143–146

```
145 Вызывает this->set_except(std::make_exception_ptr(asio::system_error(ec)))
```

<a id="sym-2077339"></a>

## asio::detail::awaitable_frame_base::unhandled_exception

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 148 · function

```
void asio::detail::awaitable_frame_base::unhandled_exception()
```

AST · строки 148–151

```
150 Вызывает set_except(std::current_exception())
```

<a id="sym-2077340"></a>

## asio::detail::awaitable_frame_base::rethrow_exception

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 153 · function

```
void asio::detail::awaitable_frame_base::rethrow_exception()
```

AST · строки 153–160

```
155 Если (pending_exception_)
157   Объявляет — std::exception_ptr ex = std::exchange(pending_exception_, nullptr);
158   Вызывает std::rethrow_exception(ex)
```

<a id="sym-2077341"></a>

## asio::detail::awaitable_frame_base::clear_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 162 · function

```
void asio::detail::awaitable_frame_base::clear_cancellation_slot()
```

AST · строки 162–165

```
164 Вызывает this->attached_thread_->entry_point()->cancellation_state_.slot().clear()
```

<a id="sym-2077342"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 168 · function

```
auto asio::detail::awaitable_frame_base::await_transform(awaitable<T,Executor> a) const
```

AST · строки 168–174

```
170 Если (attached_thread_->entry_point()->throw_if_cancelled_)
171   Если (!!attached_thread_->get_cancellation_state().cancelled())
172     Вызывает throw_error(asio::error::operation_aborted, "co_await")
173 Возвращает a
```

<a id="sym-2077343"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 177 · function

```
auto asio::detail::awaitable_frame_base::await_transform(Op && op,constraint_t<is_async_operation<Op>::value>=0,detail::source_location location=detail::source_location::current ())
```

Границы Ctags с фрагментами · строки 177–199

```
186 Если (attached_thread_->entry_point()->throw_if_cancelled_)
187   Если (!!attached_thread_->get_cancellation_state().cancelled())
188     Вызывает throw_error(asio::error::operation_aborted, "co_await")
190 Возвращает awaitable_async_op< completion_signature_of_t<Op>, decay_t<Op>, Executor>{ std::forward<Op>(op), this #if defined(ASIO_ENABLE_HANDLER_TRACKING) # if defined(ASIO_HAS_SOURCE_LOCATION) , location # endif // defined(ASIO_HAS_SOURCE_LOCATION) #endif // defined(ASIO_ENABLE_HANDLER_TRACKING) }
```

<a id="sym-2077344"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 203 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::executor_t)
```

AST · строки 203–225

```
205 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const noexcept { return this_->attached_thread_->get_executor(); } }
224 Возвращает result{this}
```

<a id="sym-2077345"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 209 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–212

```
211 Возвращает true
```

<a id="sym-2077346"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 214 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 214–216

```
215 Пустое тело функции.
```

<a id="sym-2077347"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 218 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Возвращает результат this_->attached_thread_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает this_->attached_thread_->get_executor()
```

<a id="sym-2077348"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 229 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::cancellation_state_t)
```

AST · строки 229–251

```
231 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const noexcept { return this_->attached_thread_->get_cancellation_state(); } }
250 Возвращает result{this}
```

<a id="sym-2077349"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 235 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 235–238

```
237 Возвращает true
```

<a id="sym-2077350"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 240 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 240–242

```
241 Пустое тело функции.
```

<a id="sym-2077351"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 244 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Возвращает результат this_->attached_thread_->get_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает this_->attached_thread_->get_cancellation_state()
```

<a id="sym-2077352"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 254 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::reset_cancellation_state_0_t)
```

AST · строки 254–276

```
256 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const { return this_->attached_thread_->reset_cancellation_state(); } }
275 Возвращает result{this}
```

<a id="sym-2077353"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 260 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 260–263

```
262 Возвращает true
```

<a id="sym-2077354"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 265 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 265–267

```
266 Пустое тело функции.
```

<a id="sym-2077355"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 269 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Возвращает результат this_->attached_thread_->reset_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает this_->attached_thread_->reset_cancellation_state()
```

<a id="sym-2077356"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 280 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::reset_cancellation_state_1_t<Filter> reset)
```

AST · строки 280–305

```
283 Операция — struct result { awaitable_frame_base* this_; Filter filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return this_->attached_thread_->reset_cancellation_state( static_cast<Filter&&>(filter_)); } }
304 Возвращает result{this, static_cast<Filter&&>(reset.filter)}
```

<a id="sym-2077357"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 288 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 288–291

```
290 Возвращает true
```

<a id="sym-2077358"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 293 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 293–295

```
294 Пустое тело функции.
```

<a id="sym-2077359"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 297 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

AST · строки 297–301

```
299 Возвращает this_->attached_thread_->reset_cancellation_state( static_cast<Filter&&>(filter_))
```

<a id="sym-2077360"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 309 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::reset_cancellation_state_2_t<InFilter,OutFilter> reset)
```

AST · строки 309–339

```
313 Операция — struct result { awaitable_frame_base* this_; InFilter in_filter_; OutFilter out_filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return this_->attached_thread_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_)); } }
336 Возвращает result{this, static_cast<InFilter&&>(reset.in_filter), static_cast<OutFilter&&>(reset.out_filter)}
```

<a id="sym-2077361"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 319 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–322

```
321 Возвращает true
```

<a id="sym-2077362"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 324 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 324–326

```
325 Пустое тело функции.
```

<a id="sym-2077363"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 328 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

AST · строки 328–333

```
330 Возвращает this_->attached_thread_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_))
```

<a id="sym-2077364"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 343 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::throw_if_cancelled_0_t)
```

AST · строки 343–366

```
346 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return this_->attached_thread_->throw_if_cancelled(); } }
365 Возвращает result{this}
```

<a id="sym-2077365"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 350 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 350–353

```
352 Возвращает true
```

<a id="sym-2077366"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 355 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 355–357

```
356 Пустое тело функции.
```

<a id="sym-2077367"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 359 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

Возвращает результат this_->attached_thread_->throw_if_cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает this_->attached_thread_->throw_if_cancelled()
```

<a id="sym-2077368"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 370 · function

```
auto asio::detail::awaitable_frame_base::await_transform(this_coro::throw_if_cancelled_1_t throw_if_cancelled)
```

AST · строки 370–394

```
373 Операция — struct result { awaitable_frame_base* this_; bool value_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { this_->attached_thread_->throw_if_cancelled(value_); } }
393 Возвращает result{this, throw_if_cancelled.value}
```

<a id="sym-2077369"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 378 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–381

```
380 Возвращает true
```

<a id="sym-2077370"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 383 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 383–385

```
384 Пустое тело функции.
```

<a id="sym-2077371"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 387 · function

```
auto asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

Передаёт управление this_->attached_thread_->throw_if_cancelled с аргументами value_. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает this_->attached_thread_->throw_if_cancelled(value_)
```

<a id="sym-2077372"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 401 · function

```
auto asio::detail::awaitable_frame_base::await_transform(Function f,enable_if_t<is_convertible<result_of_t<Function (awaitable_frame_base *)>,awaitable_thread<Executor> * >::value> * =nullptr)
```

AST · строки 401–435

```
409 Операция — struct result { Function function_; awaitable_frame_base* this_; bool await_ready() const noexcept { return false; } void await_suspend(coroutine_handle<void>) noexcept { this_->after_suspend( [](void* arg) { result* r = static_cast<result*>(arg); r->function_(r->this_); }, this); } void await_resume() const noexcept { } }
434 Возвращает result{std::move(f), this}
```

<a id="sym-2077373"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 414 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 414–417

```
416 Возвращает false
```

<a id="sym-2077374"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 419 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 419–427

```
421 Вызывает this_->after_suspend( [](void* arg) { result* r = static_cast<result*>(arg); r->function_(r->this_); }, this)
```

<a id="sym-2077375"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend::__anonfaf68fe70102

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 423 · function

```
asio::detail::awaitable_frame_base::await_transform::result::await_suspend::__anonfaf68fe70102(void* arg)
```

Лямбда AST · строки 423–426

```
422 Захват лямбды — []
424 Объявляет — result* r = static_cast<result*>(arg);
425 Вызывает r->function_(r->this_)
```

<a id="sym-2077376"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 429 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

AST · строки 429–431

```
430 Пустое тело функции.
```

<a id="sym-2077377"></a>

## asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 438 · function

```
auto asio::detail::awaitable_frame_base::await_transform(detail::awaitable_thread_has_context_switched)
```

AST · строки 438–460

```
440 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } bool& await_resume() const noexcept { return this_->attached_thread_->entry_point()->has_context_switched_; } }
459 Возвращает result{this}
```

<a id="sym-2077378"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 444 · function

```
bool asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 444–447

```
446 Возвращает true
```

<a id="sym-2077379"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 449 · function

```
void asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 449–451

```
450 Пустое тело функции.
```

<a id="sym-2077380"></a>

## asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 453 · function

```
bool & asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Границы Ctags · строки 453–456

```
455 Возвращает this_->attached_thread_->entry_point()->has_context_switched_
```

<a id="sym-2077381"></a>

## asio::detail::awaitable_frame_base::attach_thread

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 462 · function

```
void asio::detail::awaitable_frame_base::attach_thread(awaitable_thread<Executor> * handler)
```

Выполняет присваивание attached_thread_ из handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–465

```
464 Записывает в attached_thread_ значение handler
```

<a id="sym-2077382"></a>

## asio::detail::awaitable_frame_base::detach_thread

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 467 · function

```
awaitable_thread<Executor> * asio::detail::awaitable_frame_base::detach_thread()
```

AST · строки 467–471

```
469 Записывает в attached_thread_->entry_point()->has_context_switched_ значение true
470 Возвращает std::exchange(attached_thread_, nullptr)
```

<a id="sym-2077383"></a>

## asio::detail::awaitable_frame_base::push_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 473 · function

```
void asio::detail::awaitable_frame_base::push_frame(awaitable_frame_base<Executor> * caller)
```

AST · строки 473–479

```
475 Записывает в caller_ значение caller
476 Записывает в attached_thread_ значение caller_->attached_thread_
477 Записывает в attached_thread_->entry_point()->top_of_stack_ значение this
478 Записывает в caller_->attached_thread_ значение nullptr
```

<a id="sym-2077384"></a>

## asio::detail::awaitable_frame_base::pop_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 481 · function

```
void asio::detail::awaitable_frame_base::pop_frame()
```

AST · строки 481–488

```
483 Если (caller_)
484   Записывает в caller_->attached_thread_ значение attached_thread_
485 Записывает в attached_thread_->entry_point()->top_of_stack_ значение caller_
486 Записывает в attached_thread_ значение nullptr
487 Записывает в caller_ значение nullptr
```

<a id="sym-2077385"></a>

## asio::detail::awaitable_frame_base::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 496 · function

```
void asio::detail::awaitable_frame_base::resume()
```

AST · строки 496–503

```
498 Объявляет — resume_context context;
499 Записывает в resume_context_ значение &context
500 Вызывает coro_.resume()
501 Если (context.after_suspend_fn_)
502   Вызывает context.after_suspend_fn_(context.after_suspend_arg_)
```

<a id="sym-2077386"></a>

## asio::detail::awaitable_frame_base::after_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 505 · function

```
void asio::detail::awaitable_frame_base::after_suspend(void (* fn)(void *),void * arg)
```

AST · строки 505–509

```
507 Записывает в resume_context_->after_suspend_fn_ значение fn
508 Записывает в resume_context_->after_suspend_arg_ значение arg
```

<a id="sym-2077387"></a>

## asio::detail::awaitable_frame_base::destroy

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 511 · function

```
void asio::detail::awaitable_frame_base::destroy()
```

Передаёт управление coro_.destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает coro_.destroy()
```

<a id="sym-2077388"></a>

## asio::detail::awaitable_frame::awaitable_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 529 · function

```
asio::detail::awaitable_frame::awaitable_frame()
```

AST · строки 529–531

```
530 Пустое тело функции.
```

<a id="sym-2077389"></a>

## asio::detail::awaitable_frame::awaitable_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 533 · function

```
asio::detail::awaitable_frame::awaitable_frame(awaitable_frame && other)
```

AST · строки 533–536

```
534 Инициализирует — : awaitable_frame_base<Executor>(std::move(other))
535 Пустое тело функции.
```

<a id="sym-2077390"></a>

## asio::detail::awaitable_frame::~awaitable_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 538 · function

```
asio::detail::awaitable_frame::~awaitable_frame()
```

AST · строки 538–542

```
540 Если (has_result_)
541   Вызывает std::launder(static_cast<T*>(static_cast<void*>(result_)))->~T()
```

<a id="sym-2077391"></a>

## asio::detail::awaitable_frame::get_return_object

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 544 · function

```
awaitable<T,Executor> asio::detail::awaitable_frame::get_return_object()
```

AST · строки 544–548

```
546 Записывает в this->coro_ значение coroutine_handle<awaitable_frame>::from_promise(*this)
547 Возвращает awaitable<T, Executor>(this)
```

<a id="sym-2077392"></a>

## asio::detail::awaitable_frame::return_value

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 551 · function

```
void asio::detail::awaitable_frame::return_value(U && u)
```

AST · строки 551–555

```
553 Операция — new (&result_) T(std::forward<U>(u))
554 Записывает в has_result_ значение true
```

<a id="sym-2077393"></a>

## asio::detail::awaitable_frame::return_values

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 558 · function

```
void asio::detail::awaitable_frame::return_values(Us &&...us)
```

AST · строки 558–561

```
560 Вызывает this->return_value(std::forward_as_tuple(std::forward<Us>(us)...))
```

<a id="sym-2077394"></a>

## asio::detail::awaitable_frame::get

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 563 · function

```
T asio::detail::awaitable_frame::get()
```

AST · строки 563–569

```
565 Записывает в this->caller_ значение nullptr
566 Вызывает this->rethrow_exception()
567 Возвращает std::move(*std::launder( static_cast<T*>(static_cast<void*>(result_))))
```

<a id="sym-2077395"></a>

## asio::detail::awaitable_frame::get_return_object

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 581 · function

```
awaitable<void,Executor> asio::detail::awaitable_frame::get_return_object()
```

AST · строки 581–585

```
583 Записывает в this->coro_ значение coroutine_handle<awaitable_frame>::from_promise(*this)
584 Возвращает awaitable<void, Executor>(this)
```

<a id="sym-2077396"></a>

## asio::detail::awaitable_frame::return_void

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 587 · function

```
void asio::detail::awaitable_frame::return_void()
```

AST · строки 587–589

```
588 Пустое тело функции.
```

<a id="sym-2077397"></a>

## asio::detail::awaitable_frame::get

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 591 · function

```
void asio::detail::awaitable_frame::get()
```

AST · строки 591–595

```
593 Записывает в this->caller_ значение nullptr
594 Вызывает this->rethrow_exception()
```

<a id="sym-2077398"></a>

## asio::detail::awaitable_frame::awaitable_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 605 · function

```
asio::detail::awaitable_frame::awaitable_frame()
```

AST · строки 605–611

```
606 Инициализирует — : top_of_stack_(0), has_executor_(false), has_context_switched_(false), throw_if_cancelled_(true)
610 Пустое тело функции.
```

<a id="sym-2077399"></a>

## asio::detail::awaitable_frame::~awaitable_frame

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 613 · function

```
asio::detail::awaitable_frame::~awaitable_frame()
```

AST · строки 613–617

```
615 Если (has_executor_)
616   Вызывает u_.executor_.~Executor()
```

<a id="sym-2077400"></a>

## asio::detail::awaitable_frame::get_return_object

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 619 · function

```
awaitable<awaitable_thread_entry_point,Executor> asio::detail::awaitable_frame::get_return_object()
```

AST · строки 619–623

```
621 Записывает в this->coro_ значение coroutine_handle<awaitable_frame>::from_promise(*this)
622 Возвращает awaitable<awaitable_thread_entry_point, Executor>(this)
```

<a id="sym-2077401"></a>

## asio::detail::awaitable_frame::return_void

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 625 · function

```
void asio::detail::awaitable_frame::return_void()
```

AST · строки 625–627

```
626 Пустое тело функции.
```

<a id="sym-2077402"></a>

## asio::detail::awaitable_frame::get

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 629 · function

```
void asio::detail::awaitable_frame::get()
```

AST · строки 629–633

```
631 Записывает в this->caller_ значение nullptr
632 Вызывает this->rethrow_exception()
```

<a id="sym-2077403"></a>

## asio::detail::awaitable_frame::u::u

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 643 · function

```
asio::detail::awaitable_frame::u::u()
```

AST · строки 643–643

```
643 Пустое тело функции.
```

<a id="sym-2077404"></a>

## asio::detail::awaitable_frame::u::~u

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 644 · function

```
asio::detail::awaitable_frame::u::~u()
```

AST · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-2077405"></a>

## asio::detail::awaitable_thread::awaitable_thread

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 665 · function

```
asio::detail::awaitable_thread::awaitable_thread(awaitable<awaitable_thread_entry_point,Executor> p,const Executor & ex,cancellation_slot parent_cancel_slot,cancellation_state cancel_state)
```

AST · строки 665–675

```
668 Инициализирует — : bottom_of_stack_(std::move(p))
670 Записывает в bottom_of_stack_.frame_->top_of_stack_ значение bottom_of_stack_.frame_
671 Операция — new (&bottom_of_stack_.frame_->u_.executor_) Executor(ex)
672 Записывает в bottom_of_stack_.frame_->has_executor_ значение true
673 Записывает в bottom_of_stack_.frame_->parent_cancellation_slot_ значение parent_cancel_slot
674 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancel_state
```

<a id="sym-2077406"></a>

## asio::detail::awaitable_thread::awaitable_thread

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 678 · function

```
asio::detail::awaitable_thread::awaitable_thread(awaitable_thread && other)
```

AST · строки 678–681

```
679 Инициализирует — : bottom_of_stack_(std::move(other.bottom_of_stack_))
680 Пустое тело функции.
```

<a id="sym-2077407"></a>

## asio::detail::awaitable_thread::~awaitable_thread

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 685 · function

```
asio::detail::awaitable_thread::~awaitable_thread()
```

AST · строки 685–698

```
687 Если (bottom_of_stack_.valid())
690   Объявляет — auto* bottom_frame = bottom_of_stack_.frame_;
691   Вызывает (post)(bottom_frame->u_.executor_, [a = std::move(bottom_of_stack_)]() mutable { (void)awaitable<awaitable_thread_entry_point, Executor>( std::move(a)); })
```

<a id="sym-2077408"></a>

## asio::detail::awaitable_thread::~awaitable_thread::__anonfaf68fe70202

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 693 · function

```
asio::detail::awaitable_thread::~awaitable_thread::__anonfaf68fe70202()
```

Лямбда AST · строки 693–696

```
692 Захват лямбды — [a = std::move(bottom_of_stack_)]
694 Операция — (void)awaitable<awaitable_thread_entry_point, Executor>( std::move(a))
```

<a id="sym-2077409"></a>

## asio::detail::awaitable_thread::entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 700 · function

```
awaitable_frame<awaitable_thread_entry_point,Executor> * asio::detail::awaitable_thread::entry_point()
```

AST · строки 700–703

```
702 Возвращает bottom_of_stack_.frame_
```

<a id="sym-2077410"></a>

## asio::detail::awaitable_thread::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 705 · function

```
executor_type asio::detail::awaitable_thread::get_executor() const
```

AST · строки 705–708

```
707 Возвращает bottom_of_stack_.frame_->u_.executor_
```

<a id="sym-2077411"></a>

## asio::detail::awaitable_thread::get_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 710 · function

```
cancellation_state asio::detail::awaitable_thread::get_cancellation_state() const
```

AST · строки 710–713

```
712 Возвращает bottom_of_stack_.frame_->cancellation_state_
```

<a id="sym-2077412"></a>

## asio::detail::awaitable_thread::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 715 · function

```
void asio::detail::awaitable_thread::reset_cancellation_state()
```

AST · строки 715–719

```
717 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancellation_state(bottom_of_stack_.frame_->parent_cancellation_slot_)
```

<a id="sym-2077413"></a>

## asio::detail::awaitable_thread::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 722 · function

```
void asio::detail::awaitable_thread::reset_cancellation_state(Filter && filter)
```

AST · строки 722–727

```
724 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancellation_state(bottom_of_stack_.frame_->parent_cancellation_slot_, static_cast<Filter&&>(filter))
```

<a id="sym-2077414"></a>

## asio::detail::awaitable_thread::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 730 · function

```
void asio::detail::awaitable_thread::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 730–737

```
733 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancellation_state(bottom_of_stack_.frame_->parent_cancellation_slot_, static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-2077415"></a>

## asio::detail::awaitable_thread::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 739 · function

```
bool asio::detail::awaitable_thread::throw_if_cancelled() const
```

AST · строки 739–742

```
741 Возвращает bottom_of_stack_.frame_->throw_if_cancelled_
```

<a id="sym-2077416"></a>

## asio::detail::awaitable_thread::throw_if_cancelled

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 744 · function

```
void asio::detail::awaitable_thread::throw_if_cancelled(bool value)
```

Выполняет присваивание bottom_of_stack_.frame_->throw_if_cancelled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–747

```
746 Записывает в bottom_of_stack_.frame_->throw_if_cancelled_ значение value
```

<a id="sym-2077417"></a>

## asio::detail::awaitable_thread::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 749 · function

```
cancellation_slot_type asio::detail::awaitable_thread::get_cancellation_slot() const
```

Возвращает результат bottom_of_stack_.frame_->cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает bottom_of_stack_.frame_->cancellation_state_.slot()
```

<a id="sym-2077418"></a>

## asio::detail::awaitable_thread::launch

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 755 · function

```
void asio::detail::awaitable_thread::launch()
```

AST · строки 755–759

```
757 Вызывает bottom_of_stack_.frame_->top_of_stack_->attach_thread(this)
758 Вызывает pump()
```

<a id="sym-2077419"></a>

## asio::detail::awaitable_thread::pump

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 766 · function

```
void asio::detail::awaitable_thread::pump()
```

AST · строки 766–778

```
768 Тело цикла — do
769   Вызывает bottom_of_stack_.frame_->top_of_stack_->resume()
768 Условие продолжения — (bottom_of_stack_.frame_ && bottom_of_stack_.frame_->top_of_stack_)
772 Если (bottom_of_stack_.frame_)
774   Объявляет — awaitable<awaitable_thread_entry_point, Executor> a( std::move(bottom_of_stack_));
776   Вызывает a.frame_->rethrow_exception()
```

<a id="sym-2077420"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 793 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type &)
```

AST · строки 793–797

```
795 Инициализирует — : awaitable_thread<Executor>(std::move(*h))
796 Пустое тело функции.
```

<a id="sym-2077421"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 799 · function

```
void asio::detail::awaitable_async_op_handler::operator ()()
```

AST · строки 799–804

```
801 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
802 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
803 Вызывает this->pump()
```

<a id="sym-2077422"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 806 · function

```
void asio::detail::awaitable_async_op_handler::resume(result_type &)
```

AST · строки 806–808

```
807 Пустое тело функции.
```

<a id="sym-2077423"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 818 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 818–823

```
820 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
822 Пустое тело функции.
```

<a id="sym-2077424"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 825 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(asio::error_code ec)
```

AST · строки 825–831

```
827 Записывает в result_ значение &ec
828 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
829 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
830 Вызывает this->pump()
```

<a id="sym-2077425"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 833 · function

```
void asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

Передаёт управление throw_error с аргументами *result. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает throw_error(*result)
```

<a id="sym-2077426"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 849 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 849–854

```
851 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
853 Пустое тело функции.
```

<a id="sym-2077427"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 856 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(std::exception_ptr ex)
```

AST · строки 856–862

```
858 Записывает в result_ значение &ex
859 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
860 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
861 Вызывает this->pump()
```

<a id="sym-2077428"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 864 · function

```
void asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 864–871

```
866 Если (*result)
868   Объявляет — std::exception_ptr ex = std::exchange(*result, nullptr);
869   Вызывает std::rethrow_exception(ex)
```

<a id="sym-2077429"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 884 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 884–889

```
886 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
888 Пустое тело функции.
```

<a id="sym-2077430"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 891 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(T result)
```

AST · строки 891–897

```
893 Записывает в result_ значение &result
894 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
895 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
896 Вызывает this->pump()
```

<a id="sym-2077431"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 899 · function

```
T asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

Возвращает результат std::move с аргументами *result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает std::move(*result)
```

<a id="sym-2077432"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 919 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 919–924

```
921 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
923 Пустое тело функции.
```

<a id="sym-2077433"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 926 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(asio::error_code ec,T value)
```

AST · строки 926–933

```
928 Записывает в result_.ec_ значение &ec
929 Записывает в result_.value_ значение &value
930 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
931 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
932 Вызывает this->pump()
```

<a id="sym-2077434"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 935 · function

```
T asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 935–939

```
937 Вызывает throw_error(*result.ec_)
938 Возвращает std::move(*result.value_)
```

<a id="sym-2077435"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 956 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 956–961

```
958 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
960 Пустое тело функции.
```

<a id="sym-2077436"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 963 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(std::exception_ptr ex,T value)
```

AST · строки 963–970

```
965 Записывает в result_.ex_ значение &ex
966 Записывает в result_.value_ значение &value
967 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
968 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
969 Вызывает this->pump()
```

<a id="sym-2077437"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 972 · function

```
T asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 972–980

```
974 Если (*result.ex_)
976   Объявляет — std::exception_ptr ex = std::exchange(*result.ex_, nullptr);
977   Вызывает std::rethrow_exception(ex)
979 Возвращает std::move(*result.value_)
```

<a id="sym-2077438"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 993 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 993–998

```
995 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
997 Пустое тело функции.
```

<a id="sym-2077439"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1001 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(Args &&...args)
```

AST · строки 1001–1008

```
1003 Объявляет — std::tuple<Ts...> result(std::forward<Args>(args)...);
1004 Записывает в result_ значение &result
1005 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
1006 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
1007 Вызывает this->pump()
```

<a id="sym-2077440"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1010 · function

```
std::tuple<Ts...> asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

Возвращает результат std::move с аргументами *result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает std::move(*result)
```

<a id="sym-2077441"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1030 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 1030–1035

```
1032 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
1034 Пустое тело функции.
```

<a id="sym-2077442"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1038 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(asio::error_code ec,Args &&...args)
```

AST · строки 1038–1046

```
1040 Записывает в result_.ec_ значение &ec
1041 Объявляет — std::tuple<Ts...> value(std::forward<Args>(args)...);
1042 Записывает в result_.value_ значение &value
1043 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
1044 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
1045 Вызывает this->pump()
```

<a id="sym-2077443"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1048 · function

```
std::tuple<Ts...> asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 1048–1052

```
1050 Вызывает throw_error(*result.ec_)
1051 Возвращает std::move(*result.value_)
```

<a id="sym-2077444"></a>

## asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1069 · function

```
asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 1069–1074

```
1071 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
1073 Пустое тело функции.
```

<a id="sym-2077445"></a>

## asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1077 · function

```
void asio::detail::awaitable_async_op_handler::operator ()(std::exception_ptr ex,Args &&...args)
```

AST · строки 1077–1085

```
1079 Записывает в result_.ex_ значение &ex
1080 Объявляет — std::tuple<Ts...> value(std::forward<Args>(args)...);
1081 Записывает в result_.value_ значение &value
1082 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
1083 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
1084 Вызывает this->pump()
```

<a id="sym-2077446"></a>

## asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1087 · function

```
std::tuple<Ts...> asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 1087–1095

```
1089 Если (*result.ex_)
1091   Объявляет — std::exception_ptr ex = std::exchange(*result.ex_, nullptr);
1092   Вызывает std::rethrow_exception(ex)
1094 Возвращает std::move(*result.value_)
```

<a id="sym-2077447"></a>

## asio::detail::awaitable_async_op::awaitable_async_op

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1107 · function

```
asio::detail::awaitable_async_op::awaitable_async_op(Op && o,awaitable_frame_base<Executor> * frame,const detail::source_location & location)
```

Границы Ctags · строки 1107–1123

```
1122 Пустое тело функции.
```

<a id="sym-2077448"></a>

## asio::detail::awaitable_async_op::await_ready

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1125 · function

```
bool asio::detail::awaitable_async_op::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1125–1128

```
1127 Возвращает false
```

<a id="sym-2077449"></a>

## asio::detail::awaitable_async_op::await_suspend

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1130 · function

```
void asio::detail::awaitable_async_op::await_suspend(coroutine_handle<void>)
```

AST · строки 1130–1145

```
1132 Вызывает frame_->after_suspend( [](void* arg) { awaitable_async_op* self = static_cast<awaitable_async_op*>(arg); #if defined(ASIO_ENABLE_HANDLER_TRACKING) # if defined(ASIO_HAS_SOURCE_LOCATION) ASIO_HANDLER_LOCATION((self->location_.file_name(), self->location_.line(), self->location_.function_name())); # endif // defined(ASIO_HAS_SOURCE_LOCATION) #endif // defined(ASIO_ENABLE_HANDLER_TRACKING) std::forward<Op&&>(self->op_)( handler_type(self->frame_->detach_thread(), self->result_)); }, this)
```

<a id="sym-2077450"></a>

## asio::detail::awaitable_async_op::await_suspend::__anonfaf68fe70302

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1134 · function

```
asio::detail::awaitable_async_op::await_suspend::__anonfaf68fe70302(void* arg)
```

Лямбда AST · строки 1134–1144

```
1133 Захват лямбды — []
1135 Объявляет — awaitable_async_op* self = static_cast<awaitable_async_op*>(arg);
1136 Ветка препроцессора — #if defined(ASIO_ENABLE_HANDLER_TRACKING)
1137   Ветка препроцессора — # if defined(ASIO_HAS_SOURCE_LOCATION)
1138     Вызывает ASIO_HANDLER_LOCATION((self->location_.file_name(), self->location_.line(), self->location_.function_name()))
1142 Вызывает std::forward<Op&&>(self->op_)( handler_type(self->frame_->detach_thread(), self->result_))
```

<a id="sym-2077451"></a>

## asio::detail::awaitable_async_op::await_resume

Source/ThirdParty/asio/1.30.2/asio/impl/awaitable.hpp, строка 1147 · function

```
auto asio::detail::awaitable_async_op::await_resume()
```

Возвращает результат handler_type::resume с аргументами result_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1147–1150

```
1149 Возвращает handler_type::resume(result_)
```

<a id="sym-2077452"></a>

## asio::buffered_read_stream::fill

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 29 · function

```
std::size_t asio::buffered_read_stream::fill()
```

AST · строки 29–40

```
31 Объявляет — detail::buffer_resize_guard<detail::buffered_stream_storage> resize_guard(storage_);
33 Объявляет — std::size_t previous_size = storage_.size();
34 Вызывает storage_.resize(storage_.capacity())
35 Вызывает storage_.resize(previous_size + next_layer_.read_some(buffer( storage_.data() + previous_size, storage_.size() - previous_size)))
38 Вызывает resize_guard.commit()
39 Возвращает storage_.size() - previous_size
```

<a id="sym-2077453"></a>

## asio::buffered_read_stream::fill

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 43 · function

```
std::size_t asio::buffered_read_stream::fill(asio::error_code & ec)
```

AST · строки 43–55

```
45 Объявляет — detail::buffer_resize_guard<detail::buffered_stream_storage> resize_guard(storage_);
47 Объявляет — std::size_t previous_size = storage_.size();
48 Вызывает storage_.resize(storage_.capacity())
49 Вызывает storage_.resize(previous_size + next_layer_.read_some(buffer( storage_.data() + previous_size, storage_.size() - previous_size), ec))
53 Вызывает resize_guard.commit()
54 Возвращает storage_.size() - previous_size
```

<a id="sym-2077454"></a>

## asio::detail::buffered_fill_handler::buffered_fill_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 63 · function

```
asio::detail::buffered_fill_handler::buffered_fill_handler(detail::buffered_stream_storage & storage,std::size_t previous_size,ReadHandler & handler)
```

AST · строки 63–69

```
65 Инициализирует — : storage_(storage), previous_size_(previous_size), handler_(static_cast<ReadHandler&&>(handler))
68 Пустое тело функции.
```

<a id="sym-2077455"></a>

## asio::detail::buffered_fill_handler::buffered_fill_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 71 · function

```
asio::detail::buffered_fill_handler::buffered_fill_handler(const buffered_fill_handler & other)
```

AST · строки 71–76

```
72 Инициализирует — : storage_(other.storage_), previous_size_(other.previous_size_), handler_(other.handler_)
75 Пустое тело функции.
```

<a id="sym-2077456"></a>

## asio::detail::buffered_fill_handler::buffered_fill_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 78 · function

```
asio::detail::buffered_fill_handler::buffered_fill_handler(buffered_fill_handler && other)
```

AST · строки 78–83

```
79 Инициализирует — : storage_(other.storage_), previous_size_(other.previous_size_), handler_(static_cast<ReadHandler&&>(other.handler_))
82 Пустое тело функции.
```

<a id="sym-2077457"></a>

## asio::detail::buffered_fill_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 85 · function

```
void asio::detail::buffered_fill_handler::operator ()(const asio::error_code & ec,const std::size_t bytes_transferred)
```

AST · строки 85–90

```
88 Вызывает storage_.resize(previous_size_ + bytes_transferred)
89 Вызывает static_cast<ReadHandler&&>(handler_)(ec, bytes_transferred)
```

<a id="sym-2077458"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 99 · function

```
bool asio::detail::asio_handler_is_continuation(buffered_fill_handler<ReadHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–104

```
102 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077459"></a>

## asio::detail::initiate_async_buffered_fill::initiate_async_buffered_fill

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 113 · function

```
asio::detail::initiate_async_buffered_fill::initiate_async_buffered_fill(remove_reference_t<Stream> & next_layer)
```

AST · строки 113–117

```
115 Инициализирует — : next_layer_(next_layer)
116 Пустое тело функции.
```

<a id="sym-2077460"></a>

## asio::detail::initiate_async_buffered_fill::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 119 · function

```
executor_type asio::detail::initiate_async_buffered_fill::get_executor() const
```

AST · строки 119–122

```
121 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2077461"></a>

## asio::detail::initiate_async_buffered_fill::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 125 · function

```
void asio::detail::initiate_async_buffered_fill::operator ()(ReadHandler && handler,buffered_stream_storage * storage) const
```

AST с фрагментами · строки 125–141

```
130 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
130 Операция — type_check
132 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
133 Объявляет — std::size_t previous_size = storage->size();
134 Вызывает storage->resize(storage->capacity())
135 Вызывает next_layer_.async_read_some( buffer( storage->data() + previous_size, storage->size() - previous_size), buffered_fill_handler<decay_t<ReadHandler>>( *storage, previous_size, handler2.value))
```

<a id="sym-2077462"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 157 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::buffered_fill_handler<ReadHandler> & h)
```

AST · строки 157–161

```
160 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077463"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 163 · function

```
auto asio::associator::get(const detail::buffered_fill_handler<ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 163–168

```
167 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077464"></a>

## asio::buffered_read_stream::async_fill

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 177 · function

```
decltype(async_initiate<ReadHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_fill<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) asio::buffered_read_stream::async_fill(ReadHandler && handler)
```

AST · строки 177–188

```
184 Возвращает async_initiate<ReadHandler, void (asio::error_code, std::size_t)>( detail::initiate_async_buffered_fill<Stream>(next_layer_), handler, &storage_)
```

<a id="sym-2077465"></a>

## asio::buffered_read_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 192 · function

```
std::size_t asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers)
```

AST · строки 192–203

```
195 Объявляет — using asio::buffer_size;
196 Если (buffer_size(buffers) == 0)
197   Возвращает 0
199 Если (storage_.empty())
200   Вызывает this->fill()
202 Возвращает this->copy(buffers)
```

<a id="sym-2077466"></a>

## asio::buffered_read_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 207 · function

```
std::size_t asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 207–220

```
210 Записывает в ec значение asio::error_code()
212 Объявляет — using asio::buffer_size;
213 Если (buffer_size(buffers) == 0)
214   Возвращает 0
216 Если (storage_.empty() && !this->fill(ec))
217   Возвращает 0
219 Возвращает this->copy(buffers)
```

<a id="sym-2077467"></a>

## asio::detail::buffered_read_some_handler::buffered_read_some_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 228 · function

```
asio::detail::buffered_read_some_handler::buffered_read_some_handler(detail::buffered_stream_storage & storage,const MutableBufferSequence & buffers,ReadHandler & handler)
```

AST · строки 228–234

```
230 Инициализирует — : storage_(storage), buffers_(buffers), handler_(static_cast<ReadHandler&&>(handler))
233 Пустое тело функции.
```

<a id="sym-2077468"></a>

## asio::detail::buffered_read_some_handler::buffered_read_some_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 236 · function

```
asio::detail::buffered_read_some_handler::buffered_read_some_handler(const buffered_read_some_handler & other)
```

AST · строки 236–241

```
237 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(other.handler_)
240 Пустое тело функции.
```

<a id="sym-2077469"></a>

## asio::detail::buffered_read_some_handler::buffered_read_some_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 243 · function

```
asio::detail::buffered_read_some_handler::buffered_read_some_handler(buffered_read_some_handler && other)
```

AST · строки 243–248

```
244 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(static_cast<ReadHandler&&>(other.handler_))
247 Пустое тело функции.
```

<a id="sym-2077470"></a>

## asio::detail::buffered_read_some_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 250 · function

```
void asio::detail::buffered_read_some_handler::operator ()(const asio::error_code & ec,std::size_t)
```

AST · строки 250–264

```
252 Если (ec || storage_.empty())
254   Объявляет — const std::size_t length = 0;
255   Вызывает static_cast<ReadHandler&&>(handler_)(ec, length)
257 Иначе
259   Объявляет — const std::size_t bytes_copied = asio::buffer_copy( buffers_, storage_.data(), storage_.size());
261   Вызывает storage_.consume(bytes_copied)
262   Вызывает static_cast<ReadHandler&&>(handler_)(ec, bytes_copied)
```

<a id="sym-2077471"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 273 · function

```
bool asio::detail::asio_handler_is_continuation(buffered_read_some_handler<MutableBufferSequence,ReadHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–279

```
277 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077472"></a>

## asio::detail::initiate_async_buffered_read_some::initiate_async_buffered_read_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 288 · function

```
asio::detail::initiate_async_buffered_read_some::initiate_async_buffered_read_some(remove_reference_t<Stream> & next_layer)
```

AST · строки 288–292

```
290 Инициализирует — : next_layer_(next_layer)
291 Пустое тело функции.
```

<a id="sym-2077473"></a>

## asio::detail::initiate_async_buffered_read_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 294 · function

```
executor_type asio::detail::initiate_async_buffered_read_some::get_executor() const
```

AST · строки 294–297

```
296 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2077474"></a>

## asio::detail::initiate_async_buffered_read_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 300 · function

```
void asio::detail::initiate_async_buffered_read_some::operator ()(ReadHandler && handler,buffered_stream_storage * storage,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 300–325

```
306 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
306 Операция — type_check
308 Объявляет — using asio::buffer_size;
309 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
310 Если (buffer_size(buffers) == 0 || !storage->empty())
312   Вызывает next_layer_.async_read_some(ASIO_MUTABLE_BUFFER(0, 0), buffered_read_some_handler<MutableBufferSequence, decay_t<ReadHandler>>( *storage, buffers, handler2.value))
317 Иначе
319   Вызывает initiate_async_buffered_fill<Stream>(this->next_layer_)( buffered_read_some_handler<MutableBufferSequence, decay_t<ReadHandler>>( *storage, buffers, handler2.value), storage)
```

<a id="sym-2077475"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 342 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::buffered_read_some_handler<MutableBufferSequence,ReadHandler> & h)
```

AST · строки 342–347

```
346 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077476"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 349 · function

```
auto asio::associator::get(const detail::buffered_read_some_handler<MutableBufferSequence,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 349–356

```
355 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077477"></a>

## asio::buffered_read_stream::async_read_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 365 · function

```
decltype(async_initiate<ReadHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_read_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) asio::buffered_read_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler)
```

AST · строки 365–377

```
373 Возвращает async_initiate<ReadHandler, void (asio::error_code, std::size_t)>( detail::initiate_async_buffered_read_some<Stream>(next_layer_), handler, &storage_, buffers)
```

<a id="sym-2077478"></a>

## asio::buffered_read_stream::peek

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 381 · function

```
std::size_t asio::buffered_read_stream::peek(const MutableBufferSequence & buffers)
```

AST · строки 381–387

```
384 Если (storage_.empty())
385   Вызывает this->fill()
386 Возвращает this->peek_copy(buffers)
```

<a id="sym-2077479"></a>

## asio::buffered_read_stream::peek

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_read_stream.hpp, строка 391 · function

```
std::size_t asio::buffered_read_stream::peek(const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 391–398

```
394 Записывает в ec значение asio::error_code()
395 Если (storage_.empty() && !this->fill(ec))
396   Возвращает 0
397 Возвращает this->peek_copy(buffers)
```

<a id="sym-2077480"></a>

## asio::buffered_write_stream::flush

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 28 · function

```
std::size_t asio::buffered_write_stream::flush()
```

AST · строки 28–34

```
30 Объявляет — std::size_t bytes_written = write(next_layer_, buffer(storage_.data(), storage_.size()));
32 Вызывает storage_.consume(bytes_written)
33 Возвращает bytes_written
```

<a id="sym-2077481"></a>

## asio::buffered_write_stream::flush

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 37 · function

```
std::size_t asio::buffered_write_stream::flush(asio::error_code & ec)
```

AST · строки 37–44

```
39 Объявляет — std::size_t bytes_written = write(next_layer_, buffer(storage_.data(), storage_.size()), transfer_all(), ec);
42 Вызывает storage_.consume(bytes_written)
43 Возвращает bytes_written
```

<a id="sym-2077482"></a>

## asio::detail::buffered_flush_handler::buffered_flush_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 52 · function

```
asio::detail::buffered_flush_handler::buffered_flush_handler(detail::buffered_stream_storage & storage,WriteHandler & handler)
```

AST · строки 52–57

```
54 Инициализирует — : storage_(storage), handler_(static_cast<WriteHandler&&>(handler))
56 Пустое тело функции.
```

<a id="sym-2077483"></a>

## asio::detail::buffered_flush_handler::buffered_flush_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 59 · function

```
asio::detail::buffered_flush_handler::buffered_flush_handler(const buffered_flush_handler & other)
```

AST · строки 59–63

```
60 Инициализирует — : storage_(other.storage_), handler_(other.handler_)
62 Пустое тело функции.
```

<a id="sym-2077484"></a>

## asio::detail::buffered_flush_handler::buffered_flush_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 65 · function

```
asio::detail::buffered_flush_handler::buffered_flush_handler(buffered_flush_handler && other)
```

AST · строки 65–69

```
66 Инициализирует — : storage_(other.storage_), handler_(static_cast<WriteHandler&&>(other.handler_))
68 Пустое тело функции.
```

<a id="sym-2077485"></a>

## asio::detail::buffered_flush_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 71 · function

```
void asio::detail::buffered_flush_handler::operator ()(const asio::error_code & ec,const std::size_t bytes_written)
```

AST · строки 71–76

```
74 Вызывает storage_.consume(bytes_written)
75 Вызывает static_cast<WriteHandler&&>(handler_)(ec, bytes_written)
```

<a id="sym-2077486"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 84 · function

```
bool asio::detail::asio_handler_is_continuation(buffered_flush_handler<WriteHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–89

```
87 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077487"></a>

## asio::detail::initiate_async_buffered_flush::initiate_async_buffered_flush

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 98 · function

```
asio::detail::initiate_async_buffered_flush::initiate_async_buffered_flush(remove_reference_t<Stream> & next_layer)
```

AST · строки 98–102

```
100 Инициализирует — : next_layer_(next_layer)
101 Пустое тело функции.
```

<a id="sym-2077488"></a>

## asio::detail::initiate_async_buffered_flush::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 104 · function

```
executor_type asio::detail::initiate_async_buffered_flush::get_executor() const
```

AST · строки 104–107

```
106 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2077489"></a>

## asio::detail::initiate_async_buffered_flush::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 110 · function

```
void asio::detail::initiate_async_buffered_flush::operator ()(WriteHandler && handler,buffered_stream_storage * storage) const
```

AST с фрагментами · строки 110–121

```
115 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
115 Операция — type_check
117 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
118 Вызывает async_write(next_layer_, buffer(storage->data(), storage->size()), buffered_flush_handler<decay_t<WriteHandler>>( *storage, handler2.value))
```

<a id="sym-2077490"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 137 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::buffered_flush_handler<WriteHandler> & h)
```

AST · строки 137–141

```
140 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077491"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 143 · function

```
auto asio::associator::get(const detail::buffered_flush_handler<WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 143–148

```
147 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077492"></a>

## asio::buffered_write_stream::async_flush

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 157 · function

```
decltype(async_initiate<WriteHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_flush<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) asio::buffered_write_stream::async_flush(WriteHandler && handler)
```

AST · строки 157–168

```
164 Возвращает async_initiate<WriteHandler, void (asio::error_code, std::size_t)>( detail::initiate_async_buffered_flush<Stream>(next_layer_), handler, &storage_)
```

<a id="sym-2077493"></a>

## asio::buffered_write_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 172 · function

```
std::size_t asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers)
```

AST · строки 172–183

```
175 Объявляет — using asio::buffer_size;
176 Если (buffer_size(buffers) == 0)
177   Возвращает 0
179 Если (storage_.size() == storage_.capacity())
180   Вызывает this->flush()
182 Возвращает this->copy(buffers)
```

<a id="sym-2077494"></a>

## asio::buffered_write_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 187 · function

```
std::size_t asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 187–200

```
190 Записывает в ec значение asio::error_code()
192 Объявляет — using asio::buffer_size;
193 Если (buffer_size(buffers) == 0)
194   Возвращает 0
196 Если (storage_.size() == storage_.capacity() && !flush(ec))
197   Возвращает 0
199 Возвращает this->copy(buffers)
```

<a id="sym-2077495"></a>

## asio::detail::buffered_write_some_handler::buffered_write_some_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 208 · function

```
asio::detail::buffered_write_some_handler::buffered_write_some_handler(detail::buffered_stream_storage & storage,const ConstBufferSequence & buffers,WriteHandler & handler)
```

AST · строки 208–214

```
210 Инициализирует — : storage_(storage), buffers_(buffers), handler_(static_cast<WriteHandler&&>(handler))
213 Пустое тело функции.
```

<a id="sym-2077496"></a>

## asio::detail::buffered_write_some_handler::buffered_write_some_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 216 · function

```
asio::detail::buffered_write_some_handler::buffered_write_some_handler(const buffered_write_some_handler & other)
```

AST · строки 216–221

```
217 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(other.handler_)
220 Пустое тело функции.
```

<a id="sym-2077497"></a>

## asio::detail::buffered_write_some_handler::buffered_write_some_handler

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 223 · function

```
asio::detail::buffered_write_some_handler::buffered_write_some_handler(buffered_write_some_handler && other)
```

AST · строки 223–228

```
224 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(static_cast<WriteHandler&&>(other.handler_))
227 Пустое тело функции.
```

<a id="sym-2077498"></a>

## asio::detail::buffered_write_some_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 230 · function

```
void asio::detail::buffered_write_some_handler::operator ()(const asio::error_code & ec,std::size_t)
```

AST · строки 230–250

```
232 Если (ec)
234   Объявляет — const std::size_t length = 0;
235   Вызывает static_cast<WriteHandler&&>(handler_)(ec, length)
237 Иначе
239   Объявляет — using asio::buffer_size;
240   Объявляет — std::size_t orig_size = storage_.size();
241   Объявляет — std::size_t space_avail = storage_.capacity() - orig_size;
242   Объявляет — std::size_t bytes_avail = buffer_size(buffers_);
243   Объявляет — std::size_t length = bytes_avail < space_avail ? bytes_avail : space_avail;
245   Вызывает storage_.resize(orig_size + length)
246   Объявляет — const std::size_t bytes_copied = asio::buffer_copy( storage_.data() + orig_size, buffers_, length);
248   Вызывает static_cast<WriteHandler&&>(handler_)(ec, bytes_copied)
```

<a id="sym-2077499"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 259 · function

```
bool asio::detail::asio_handler_is_continuation(buffered_write_some_handler<ConstBufferSequence,WriteHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–265

```
263 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077500"></a>

## asio::detail::initiate_async_buffered_write_some::initiate_async_buffered_write_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 274 · function

```
asio::detail::initiate_async_buffered_write_some::initiate_async_buffered_write_some(remove_reference_t<Stream> & next_layer)
```

AST · строки 274–278

```
276 Инициализирует — : next_layer_(next_layer)
277 Пустое тело функции.
```

<a id="sym-2077501"></a>

## asio::detail::initiate_async_buffered_write_some::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 280 · function

```
executor_type asio::detail::initiate_async_buffered_write_some::get_executor() const
```

AST · строки 280–283

```
282 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2077502"></a>

## asio::detail::initiate_async_buffered_write_some::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 286 · function

```
void asio::detail::initiate_async_buffered_write_some::operator ()(WriteHandler && handler,buffered_stream_storage * storage,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 286–311

```
292 Вызывает ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
292 Операция — type_check
294 Объявляет — using asio::buffer_size;
295 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
296 Если (buffer_size(buffers) == 0 || storage->size() < storage->capacity())
298   Вызывает next_layer_.async_write_some(ASIO_CONST_BUFFER(0, 0), buffered_write_some_handler<ConstBufferSequence, decay_t<WriteHandler>>( *storage, buffers, handler2.value))
303 Иначе
305   Вызывает initiate_async_buffered_flush<Stream>(this->next_layer_)( buffered_write_some_handler<ConstBufferSequence, decay_t<WriteHandler>>( *storage, buffers, handler2.value), storage)
```

<a id="sym-2077503"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 328 · function

```
Associator<WriteHandler,DefaultCandidate>::type asio::associator::get(const detail::buffered_write_some_handler<ConstBufferSequence,WriteHandler> & h)
```

AST · строки 328–333

```
332 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077504"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 335 · function

```
auto asio::associator::get(const detail::buffered_write_some_handler<ConstBufferSequence,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 335–342

```
341 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077505"></a>

## asio::buffered_write_stream::async_write_some

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 351 · function

```
decltype(async_initiate<WriteHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_write_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) asio::buffered_write_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler)
```

AST · строки 351–363

```
359 Возвращает async_initiate<WriteHandler, void (asio::error_code, std::size_t)>( detail::initiate_async_buffered_write_some<Stream>(next_layer_), handler, &storage_, buffers)
```

<a id="sym-2077506"></a>

## asio::buffered_write_stream::copy

Source/ThirdParty/asio/1.30.2/asio/impl/buffered_write_stream.hpp, строка 367 · function

```
std::size_t asio::buffered_write_stream::copy(const ConstBufferSequence & buffers)
```

AST · строки 367–378

```
370 Объявляет — using asio::buffer_size;
371 Объявляет — std::size_t orig_size = storage_.size();
372 Объявляет — std::size_t space_avail = storage_.capacity() - orig_size;
373 Объявляет — std::size_t bytes_avail = buffer_size(buffers);
374 Объявляет — std::size_t length = bytes_avail < space_avail ? bytes_avail : space_avail;
375 Вызывает storage_.resize(orig_size + length)
376 Возвращает asio::buffer_copy( storage_.data() + orig_size, buffers, length)
```

<a id="sym-2077507"></a>

## asio::cancellation_signal::~cancellation_signal

Source/ThirdParty/asio/1.30.2/asio/impl/cancellation_signal.ipp, строка 27 · function

```
asio::cancellation_signal::~cancellation_signal()
```

AST · строки 27–37

```
29 Если (handler_)
31   Объявляет — std::pair<void*, std::size_t> mem = handler_->destroy();
32   Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
```

<a id="sym-2077508"></a>

## asio::cancellation_slot::clear

Source/ThirdParty/asio/1.30.2/asio/impl/cancellation_signal.ipp, строка 39 · function

```
void asio::cancellation_slot::clear()
```

AST · строки 39–50

```
41 Если (handler_ != 0 && *handler_ != 0)
43   Объявляет — std::pair<void*, std::size_t> mem = (*handler_)->destroy();
44   Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
48   Записывает в *handler_ значение 0
```

<a id="sym-2077509"></a>

## asio::cancellation_slot::prepare_memory

Source/ThirdParty/asio/1.30.2/asio/impl/cancellation_signal.ipp, строка 52 · function

```
std::pair<void *,std::size_t> asio::cancellation_slot::prepare_memory(std::size_t size,std::size_t align)
```

AST · строки 52–79

```
55 Вызывает assert(handler_)
56 Объявляет — std::pair<void*, std::size_t> mem;
57 Если (*handler_)
59   Записывает в mem значение (*handler_)->destroy()
60   Записывает в *handler_ значение 0
62 Если (size > mem.second || reinterpret_cast<std::size_t>(mem.first) % align != 0)
65   Если (mem.first)
67     Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
72   Записывает в mem.first значение detail::thread_info_base::allocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), size, align)
76   Записывает в mem.second значение size
78 Возвращает mem
```

<a id="sym-2077510"></a>

## asio::cancellation_slot::auto_delete_helper::~auto_delete_helper

Source/ThirdParty/asio/1.30.2/asio/impl/cancellation_signal.ipp, строка 81 · function

```
asio::cancellation_slot::auto_delete_helper::~auto_delete_helper()
```

Границы Ctags · строки 81–90

```
83 Если (mem.first)
85   Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
```

<a id="sym-2077511"></a>

## asio::detail::co_spawn_work_guard::co_spawn_work_guard

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 44 · function

```
asio::detail::co_spawn_work_guard::co_spawn_work_guard(const Executor & ex)
```

AST · строки 44–47

```
45 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
46 Пустое тело функции.
```

<a id="sym-2077512"></a>

## asio::detail::co_spawn_work_guard::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 49 · function

```
executor_type asio::detail::co_spawn_work_guard::get_executor() const
```

AST · строки 49–52

```
51 Возвращает executor_
```

<a id="sym-2077513"></a>

## asio::detail::co_spawn_work_guard::co_spawn_work_guard

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 66 · function

```
asio::detail::co_spawn_work_guard::co_spawn_work_guard(const Executor & ex)
```

AST · строки 66–69

```
67 Инициализирует — : executor_work_guard<Executor>(ex)
68 Пустое тело функции.
```

<a id="sym-2077514"></a>

## asio::detail::co_spawn_state::co_spawn_state

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 79 · function

```
asio::detail::co_spawn_state::co_spawn_state(H && h,const Executor & ex,F && f)
```

AST · строки 79–85

```
80 Инициализирует — : handler(std::forward<H>(h)), spawn_work(ex), handler_work(asio::get_associated_executor(handler, ex)), function(std::forward<F>(f))
84 Пустое тело функции.
```

<a id="sym-2077515"></a>

## asio::detail::co_spawn_state::co_spawn_state

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 104 · function

```
asio::detail::co_spawn_state::co_spawn_state(H && h,const Executor & ex,F && f)
```

AST · строки 104–109

```
105 Инициализирует — : handler(std::forward<H>(h)), handler_work(ex), function(std::forward<F>(f))
108 Пустое тело функции.
```

<a id="sym-2077516"></a>

## asio::detail::co_spawn_dispatch::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 119 · function

```
decltype(asio::dispatch (std::forward<CompletionToken> (token))) asio::detail::co_spawn_dispatch::operator ()(CompletionToken && token) const
```

AST · строки 119–123

```
122 Возвращает asio::dispatch(std::forward<CompletionToken>(token))
```

<a id="sym-2077517"></a>

## asio::detail::co_spawn_post::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 129 · function

```
decltype(asio::post (std::forward<CompletionToken> (token))) asio::detail::co_spawn_post::operator ()(CompletionToken && token) const
```

AST · строки 129–133

```
132 Возвращает asio::post(std::forward<CompletionToken>(token))
```

<a id="sym-2077518"></a>

## asio::detail::co_spawn_entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 137 · function

```
awaitable<awaitable_thread_entry_point,Executor> asio::detail::co_spawn_entry_point(awaitable<T,Executor> *,co_spawn_state<Handler,Executor,Function> s)
```

AST · строки 137–186

```
140 Операция — (void) co_await co_spawn_dispatch{}
142 Записывает в (co_await awaitable_thread_has_context_switched{}) значение false
143 Объявляет — std::exception_ptr e = nullptr;
144 Объявляет — bool done = false;
145 Защищённый блок — try
147   Объявляет — T t = co_await s.function();
149   Записывает в done значение true
151   Объявляет — bool switched = (co_await awaitable_thread_has_context_switched{});
152   Если (!switched)
154     Операция — co_await this_coro::throw_if_cancelled(false)
155     Операция — (void) co_await co_spawn_post()
158   Вызывает (dispatch)(s.handler_work.get_executor(), [handler = std::move(s.handler), t = std::move(t)]() mutable { std::move(handler)(std::exception_ptr(), std::move(t)); })
164   Завершает корутину — co_return;
166   Обработчик исключения — catch (...)
168     Если (done)
169       Выбрасывает исключение — throw;
171     Записывает в e значение std::current_exception()
174 Объявляет — bool switched = (co_await awaitable_thread_has_context_switched{});
175 Если (!switched)
177   Операция — co_await this_coro::throw_if_cancelled(false)
178   Операция — (void) co_await co_spawn_post()
181 Вызывает (dispatch)(s.handler_work.get_executor(), [handler = std::move(s.handler), e]() mutable { std::move(handler)(e, T()); })
```

<a id="sym-2077519"></a>

## asio::detail::co_spawn_entry_point::__anon33db56b70102

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 160 · function

```
asio::detail::co_spawn_entry_point::__anon33db56b70102()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [handler = std::move(s.handler), t = std::move(t)]
161 Вызывает std::move(handler)(std::exception_ptr(), std::move(t))
```

<a id="sym-2077520"></a>

## asio::detail::co_spawn_entry_point::__anon33db56b70202

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 183 · function

```
asio::detail::co_spawn_entry_point::__anon33db56b70202()
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [handler = std::move(s.handler), e]
184 Вызывает std::move(handler)(e, T())
```

<a id="sym-2077521"></a>

## asio::detail::co_spawn_entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 189 · function

```
awaitable<awaitable_thread_entry_point,Executor> asio::detail::co_spawn_entry_point(awaitable<void,Executor> *,co_spawn_state<Handler,Executor,Function> s)
```

AST · строки 189–217

```
192 Операция — (void) co_await co_spawn_dispatch{}
194 Записывает в (co_await awaitable_thread_has_context_switched{}) значение false
195 Объявляет — std::exception_ptr e = nullptr;
196 Защищённый блок — try
198   Операция — co_await s.function()
200   Обработчик исключения — catch (...)
202     Записывает в e значение std::current_exception()
205 Объявляет — bool switched = (co_await awaitable_thread_has_context_switched{});
206 Если (!switched)
208   Операция — co_await this_coro::throw_if_cancelled(false)
209   Операция — (void) co_await co_spawn_post()
212 Вызывает (dispatch)(s.handler_work.get_executor(), [handler = std::move(s.handler), e]() mutable { std::move(handler)(e); })
```

<a id="sym-2077522"></a>

## asio::detail::co_spawn_entry_point::__anon33db56b70302

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 214 · function

```
asio::detail::co_spawn_entry_point::__anon33db56b70302()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [handler = std::move(s.handler), e]
215 Вызывает std::move(handler)(e)
```

<a id="sym-2077523"></a>

## asio::detail::awaitable_as_function::awaitable_as_function

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 223 · function

```
asio::detail::awaitable_as_function::awaitable_as_function(awaitable<T,Executor> && a)
```

AST · строки 223–226

```
224 Инициализирует — : awaitable_(std::move(a))
225 Пустое тело функции.
```

<a id="sym-2077524"></a>

## asio::detail::awaitable_as_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 228 · function

```
awaitable<T,Executor> asio::detail::awaitable_as_function::operator ()()
```

Возвращает результат std::move с аргументами awaitable_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает std::move(awaitable_)
```

<a id="sym-2077525"></a>

## asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 241 · function

```
asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler(const Handler &,const Executor & ex)
```

AST · строки 241–247

```
242 Инициализирует — : signal_(detail::allocate_shared<cancellation_signal>( detail::recycling_allocator<cancellation_signal, detail::thread_info_base::cancellation_signal_tag>())), ex_(ex)
246 Пустое тело функции.
```

<a id="sym-2077526"></a>

## asio::detail::co_spawn_cancellation_handler::slot

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 249 · function

```
cancellation_slot asio::detail::co_spawn_cancellation_handler::slot()
```

Возвращает результат signal_->slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает signal_->slot()
```

<a id="sym-2077527"></a>

## asio::detail::co_spawn_cancellation_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 254 · function

```
void asio::detail::co_spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

AST · строки 254–258

```
256 Объявляет — shared_ptr<cancellation_signal> sig = signal_;
257 Вызывает asio::dispatch(ex_, [sig, type]{ sig->emit(type); })
```

<a id="sym-2077528"></a>

## asio::detail::co_spawn_cancellation_handler::operator ()::__anon33db56b70402

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 257 · function

```
asio::detail::co_spawn_cancellation_handler::operator ()::__anon33db56b70402
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [sig, type]
257 Вызывает sig->emit(type)
```

<a id="sym-2077529"></a>

## asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 276 · function

```
asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler(const Handler &,const Executor &)
```

AST · строки 276–278

```
277 Пустое тело функции.
```

<a id="sym-2077530"></a>

## asio::detail::co_spawn_cancellation_handler::slot

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 280 · function

```
cancellation_slot asio::detail::co_spawn_cancellation_handler::slot()
```

Возвращает результат signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает signal_.slot()
```

<a id="sym-2077531"></a>

## asio::detail::co_spawn_cancellation_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 285 · function

```
void asio::detail::co_spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

Передаёт управление signal_.emit с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает signal_.emit(type)
```

<a id="sym-2077532"></a>

## asio::detail::initiate_co_spawn::initiate_co_spawn

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 301 · function

```
asio::detail::initiate_co_spawn::initiate_co_spawn(const OtherExecutor & ex)
```

AST · строки 301–304

```
302 Инициализирует — : ex_(ex)
303 Пустое тело функции.
```

<a id="sym-2077533"></a>

## asio::detail::initiate_co_spawn::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 306 · function

```
executor_type asio::detail::initiate_co_spawn::get_executor() const
```

AST · строки 306–309

```
308 Возвращает ex_
```

<a id="sym-2077534"></a>

## asio::detail::initiate_co_spawn::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 312 · function

```
void asio::detail::initiate_co_spawn::operator ()(Handler && handler,F && f) const
```

AST · строки 312–337

```
314 Операция — typedef result_of_t<F()> awaitable_type;
315 Операция — typedef decay_t<Handler> handler_type;
316 Операция — typedef decay_t<F> function_type;
317 Операция — typedef co_spawn_cancellation_handler< handler_type, Executor> cancel_handler_type;
320 Объявляет — auto slot = asio::get_associated_cancellation_slot(handler);
321 Объявляет — cancel_handler_type* cancel_handler = slot.is_connected() ? &slot.template emplace<cancel_handler_type>(handler, ex_) : nullptr;
325 Объявляет — cancellation_slot proxy_slot( cancel_handler ? cancel_handler->slot() : cancellation_slot());
330 Объявляет — cancellation_state cancel_state(proxy_slot);
332 Объявляет — auto a = (co_spawn_entry_point)(static_cast<awaitable_type*>(nullptr), co_spawn_state<handler_type, Executor, function_type>( std::forward<Handler>(handler), ex_, std::forward<F>(f)));
335 Вызывает awaitable_handler<executor_type, void>(std::move(a), ex_, proxy_slot, cancel_state).launch()
```

<a id="sym-2077535"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 348 · function

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 348–360

```
357 Возвращает async_initiate<CompletionToken, void(std::exception_ptr, T)>( detail::initiate_co_spawn<AwaitableExecutor>(AwaitableExecutor(ex)), token, detail::awaitable_as_function<T, AwaitableExecutor>(std::move(a)))
```

<a id="sym-2077536"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 365 · function

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 365–378

```
374 Возвращает async_initiate<CompletionToken, void(std::exception_ptr)>( detail::initiate_co_spawn<AwaitableExecutor>(AwaitableExecutor(ex)), token, detail::awaitable_as_function< void, AwaitableExecutor>(std::move(a)))
```

<a id="sym-2077537"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 383 · function

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 383–395

```
393 Возвращает (co_spawn)(ctx.get_executor(), std::move(a), std::forward<CompletionToken>(token))
```

<a id="sym-2077538"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 400 · function

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 400–412

```
410 Возвращает (co_spawn)(ctx.get_executor(), std::move(a), std::forward<CompletionToken>(token))
```

<a id="sym-2077539"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 417 · function

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 417–429

```
424 Возвращает async_initiate<CompletionToken, typename detail::awaitable_signature<result_of_t<F()>>::type>( detail::initiate_co_spawn< typename result_of_t<F()>::executor_type>(ex), token, std::forward<F>(f))
```

<a id="sym-2077540"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/impl/co_spawn.hpp, строка 434 · function

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 434–443

```
441 Возвращает (co_spawn)(ctx.get_executor(), std::forward<F>(f), std::forward<CompletionToken>(token))
```

<a id="sym-2077541"></a>

## asio::detail::default_connect_condition::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 40 · function

```
bool asio::detail::default_connect_condition::operator ()(const asio::error_code &,const Endpoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-2077542"></a>

## asio::detail::deref_connect_result

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 47 · function

```
Protocol::endpoint asio::detail::deref_connect_result(Iterator iter,asio::error_code & ec)
```

AST с фрагментами · строки 47–51

```
50 Возвращает ec ? typename Protocol::endpoint() : *iter
```

<a id="sym-2077543"></a>

## asio::detail::legacy_connect_condition_helper::operator fallback_func_type

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 57 · prototype

```
asio::detail::legacy_connect_condition_helper::operator fallback_func_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2077544"></a>

## asio::detail::legacy_connect_condition_helper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 63 · prototype

```
R asio::detail::legacy_connect_condition_helper::operator ()(Arg1,Arg2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2077545"></a>

## asio::detail::legacy_connect_condition_helper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 64 · prototype

```
char asio::detail::legacy_connect_condition_helper::operator ()(...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2077546"></a>

## asio::detail::is_legacy_connect_condition::asio_connect_condition_check

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 70 · prototype

```
char asio::detail::is_legacy_connect_condition::asio_connect_condition_check(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2077547"></a>

## asio::detail::is_legacy_connect_condition::asio_connect_condition_check

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 71 · prototype

```
char (&)[2] asio::detail::is_legacy_connect_condition::asio_connect_condition_check(Iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2077548"></a>

## asio::detail::call_connect_condition

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 81 · function

```
Iterator asio::detail::call_connect_condition(ConnectCondition & connect_condition,const asio::error_code & ec,Iterator next,Iterator end,enable_if_t<is_legacy_connect_condition<ConnectCondition,Iterator>::value> * =0)
```

AST · строки 81–89

```
86 Если (next != end)
87   Возвращает connect_condition(ec, next)
88 Возвращает end
```

<a id="sym-2077549"></a>

## asio::detail::call_connect_condition

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 92 · function

```
Iterator asio::detail::call_connect_condition(ConnectCondition & connect_condition,const asio::error_code & ec,Iterator next,Iterator end,enable_if_t<!is_legacy_connect_condition<ConnectCondition,Iterator>::value> * =0)
```

AST · строки 92–101

```
97 Цикл — for (;next != end; ++next)
98   Если (connect_condition(ec, *next))
99     Возвращает next
100 Возвращает end
```

<a id="sym-2077550"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 105 · function

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 105–113

```
109 Объявляет — asio::error_code ec;
110 Объявляет — typename Protocol::endpoint result = connect(s, endpoints, ec);
111 Вызывает asio::detail::throw_error(ec, "connect")
112 Возвращает result
```

<a id="sym-2077551"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 116 · function

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,asio::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 116–123

```
120 Возвращает detail::deref_connect_result<Protocol>( connect(s, endpoints.begin(), endpoints.end(), detail::default_connect_condition(), ec), ec)
```

<a id="sym-2077552"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 127 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,constraint_t<!is_endpoint_sequence<Iterator>::value>)
```

AST · строки 127–134

```
130 Объявляет — asio::error_code ec;
131 Объявляет — Iterator result = connect(s, begin, ec);
132 Вызывает asio::detail::throw_error(ec, "connect")
133 Возвращает result
```

<a id="sym-2077553"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 137 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,asio::error_code & ec,constraint_t<!is_endpoint_sequence<Iterator>::value>)
```

AST · строки 137–142

```
141 Возвращает connect(s, begin, Iterator(), detail::default_connect_condition(), ec)
```

<a id="sym-2077554"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 146 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end)
```

AST · строки 146–153

```
149 Объявляет — asio::error_code ec;
150 Объявляет — Iterator result = connect(s, begin, end, ec);
151 Вызывает asio::detail::throw_error(ec, "connect")
152 Возвращает result
```

<a id="sym-2077555"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 156 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,asio::error_code & ec)
```

AST · строки 156–160

```
159 Возвращает connect(s, begin, end, detail::default_connect_condition(), ec)
```

<a id="sym-2077556"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 164 · function

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 164–173

```
168 Объявляет — asio::error_code ec;
169 Объявляет — typename Protocol::endpoint result = connect( s, endpoints, connect_condition, ec);
171 Вызывает asio::detail::throw_error(ec, "connect")
172 Возвращает result
```

<a id="sym-2077557"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 177 · function

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,asio::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 177–185

```
182 Возвращает detail::deref_connect_result<Protocol>( connect(s, endpoints.begin(), endpoints.end(), connect_condition, ec), ec)
```

<a id="sym-2077558"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 190 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,ConnectCondition connect_condition,constraint_t<!is_endpoint_sequence<Iterator>::value>)
```

AST · строки 190–198

```
194 Объявляет — asio::error_code ec;
195 Объявляет — Iterator result = connect(s, begin, connect_condition, ec);
196 Вызывает asio::detail::throw_error(ec, "connect")
197 Возвращает result
```

<a id="sym-2077559"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 202 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,ConnectCondition connect_condition,asio::error_code & ec,constraint_t<!is_endpoint_sequence<Iterator>::value>)
```

AST · строки 202–208

```
207 Возвращает connect(s, begin, Iterator(), connect_condition, ec)
```

<a id="sym-2077560"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 213 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition)
```

AST · строки 213–220

```
216 Объявляет — asio::error_code ec;
217 Объявляет — Iterator result = connect(s, begin, end, connect_condition, ec);
218 Вызывает asio::detail::throw_error(ec, "connect")
219 Возвращает result
```

<a id="sym-2077561"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 224 · function

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,asio::error_code & ec)
```

AST · строки 224–248

```
228 Записывает в ec значение asio::error_code()
230 Цикл — for (Iterator iter = begin; iter != end; ++iter)
232   Записывает в iter значение (detail::call_connect_condition(connect_condition, ec, iter, end))
233   Если (iter != end)
235     Вызывает s.close(ec)
236     Вызывает s.connect(*iter, ec)
237     Если (!ec)
238       Возвращает iter
240   Иначе
241     Выходит из ближайшего цикла или switch — break;
244 Если (!ec)
245   Записывает в ec значение asio::error::not_found
247 Возвращает end
```

<a id="sym-2077562"></a>

## asio::detail::base_from_connect_condition::base_from_connect_condition

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 257 · function

```
asio::detail::base_from_connect_condition::base_from_connect_condition(const ConnectCondition & connect_condition)
```

AST · строки 257–261

```
259 Инициализирует — : connect_condition_(connect_condition)
260 Пустое тело функции.
```

<a id="sym-2077563"></a>

## asio::detail::base_from_connect_condition::check_condition

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 264 · function

```
void asio::detail::base_from_connect_condition::check_condition(const asio::error_code & ec,Iterator & iter,Iterator & end)
```

AST · строки 264–268

```
267 Записывает в iter значение detail::call_connect_condition(connect_condition_, ec, iter, end)
```

<a id="sym-2077564"></a>

## asio::detail::base_from_connect_condition::base_from_connect_condition

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 280 · function

```
asio::detail::base_from_connect_condition::base_from_connect_condition(const default_connect_condition &)
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-2077565"></a>

## asio::detail::base_from_connect_condition::check_condition

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 285 · function

```
void asio::detail::base_from_connect_condition::check_condition(const asio::error_code &,Iterator &,Iterator &)
```

AST · строки 285–287

```
286 Пустое тело функции.
```

<a id="sym-2077566"></a>

## asio::detail::range_connect_op::range_connect_op

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 297 · function

```
asio::detail::range_connect_op::range_connect_op(basic_socket<Protocol,Executor> & sock,const EndpointSequence & endpoints,const ConnectCondition & connect_condition,RangeConnectHandler & handler)
```

AST · строки 297–310

```
301 Инициализирует — : base_from_cancellation_state<RangeConnectHandler>( handler, enable_partial_cancellation()), base_from_connect_condition<ConnectCondition>(connect_condition), socket_(sock), endpoints_(endpoints), index_(0), start_(0), handler_(static_cast<RangeConnectHandler&&>(handler))
309 Пустое тело функции.
```

<a id="sym-2077567"></a>

## asio::detail::range_connect_op::range_connect_op

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 312 · function

```
asio::detail::range_connect_op::range_connect_op(const range_connect_op & other)
```

AST · строки 312–321

```
313 Инициализирует — : base_from_cancellation_state<RangeConnectHandler>(other), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), endpoints_(other.endpoints_), index_(other.index_), start_(other.start_), handler_(other.handler_)
320 Пустое тело функции.
```

<a id="sym-2077568"></a>

## asio::detail::range_connect_op::range_connect_op

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 323 · function

```
asio::detail::range_connect_op::range_connect_op(range_connect_op && other)
```

AST · строки 323–334

```
324 Инициализирует — : base_from_cancellation_state<RangeConnectHandler>( static_cast<base_from_cancellation_state<RangeConnectHandler>&&>( other)), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), endpoints_(other.endpoints_), index_(other.index_), start_(other.start_), handler_(static_cast<RangeConnectHandler&&>(other.handler_))
333 Пустое тело функции.
```

<a id="sym-2077569"></a>

## asio::detail::range_connect_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 336 · function

```
void asio::detail::range_connect_op::operator ()(asio::error_code ec,int start=0)
```

AST · строки 336–341

```
338 Вызывает this->process(ec, start, const_cast<const EndpointSequence&>(endpoints_).begin(), const_cast<const EndpointSequence&>(endpoints_).end())
```

<a id="sym-2077570"></a>

## asio::detail::range_connect_op::process

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 345 · function

```
void asio::detail::range_connect_op::process(asio::error_code ec,int start,Iterator begin,Iterator end)
```

AST с фрагментами · строки 345–407

```
348 Объявляет — Iterator iter = begin;
349 Вызывает std::advance(iter, index_)
351 Выбор ветви — switch (start_ = start)
353   Ветка 1
354     Цикл — for (;;)
356       Вызывает this->check_condition(ec, iter, end)
357       Записывает в index_ значение std::distance(begin, iter)
359       Если (iter != end)
361         Вызывает socket_.close(ec)
362         Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
363         Вызывает socket_.async_connect(*iter, static_cast<range_connect_op&&>(*this))
365         Завершает вызов без значения
368       Если (start)
370         Записывает в ec значение asio::error::not_found
371         Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
372         Вызывает asio::post(socket_.get_executor(), detail::bind_handler( static_cast<range_connect_op&&>(*this), ec))
375         Завершает вызов без значения
378       Ветка default
380         Если (iter == end)
381           Выходит из ближайшего цикла или switch — break;
383         Если (!socket_.is_open())
385           Записывает в ec значение asio::error::operation_aborted
386           Выходит из ближайшего цикла или switch — break;
389         Если (!ec)
390           Выходит из ближайшего цикла или switch — break;
392         Если (this->cancelled() != cancellation_type::none)
394           Записывает в ec значение asio::error::operation_aborted
395           Выходит из ближайшего цикла или switch — break;
398         Операция — ++iter
399         Операция — ++index_
402     Вызывает static_cast<RangeConnectHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const typename Protocol::endpoint&>( ec || iter == end ? typename Protocol::endpoint() : *iter))
```

<a id="sym-2077571"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 418 · function

```
bool asio::detail::asio_handler_is_continuation(range_connect_op<Protocol,Executor,EndpointSequence,ConnectCondition,RangeConnectHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–424

```
422 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077572"></a>

## asio::detail::initiate_async_range_connect::initiate_async_range_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 432 · function

```
asio::detail::initiate_async_range_connect::initiate_async_range_connect(basic_socket<Protocol,Executor> & s)
```

AST · строки 432–435

```
433 Инициализирует — : socket_(s)
434 Пустое тело функции.
```

<a id="sym-2077573"></a>

## asio::detail::initiate_async_range_connect::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 437 · function

```
executor_type asio::detail::initiate_async_range_connect::get_executor() const
```

Возвращает результат socket_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает socket_.get_executor()
```

<a id="sym-2077574"></a>

## asio::detail::initiate_async_range_connect::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 444 · function

```
void asio::detail::initiate_async_range_connect::operator ()(RangeConnectHandler && handler,const EndpointSequence & endpoints,const ConnectCondition & connect_condition) const
```

AST с фрагментами · строки 444–458

```
451 Фрагмент с неоднозначным синтаксисом — ASIO_RANGE_CONNECT_HANDLER_CHECK(RangeConnectHandler, handler, typename Protocol::endpoint)
452 Операция — type_check
454 Объявляет — non_const_lvalue<RangeConnectHandler> handler2(handler);
455 Вызывает range_connect_op<Protocol, Executor, EndpointSequence, ConnectCondition, decay_t<RangeConnectHandler>>(socket_, endpoints, connect_condition, handler2.value)(asio::error_code(), 1)
```

<a id="sym-2077575"></a>

## asio::detail::iterator_connect_op::iterator_connect_op

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 471 · function

```
asio::detail::iterator_connect_op::iterator_connect_op(basic_socket<Protocol,Executor> & sock,const Iterator & begin,const Iterator & end,const ConnectCondition & connect_condition,IteratorConnectHandler & handler)
```

AST · строки 471–484

```
475 Инициализирует — : base_from_cancellation_state<IteratorConnectHandler>( handler, enable_partial_cancellation()), base_from_connect_condition<ConnectCondition>(connect_condition), socket_(sock), iter_(begin), end_(end), start_(0), handler_(static_cast<IteratorConnectHandler&&>(handler))
483 Пустое тело функции.
```

<a id="sym-2077576"></a>

## asio::detail::iterator_connect_op::iterator_connect_op

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 486 · function

```
asio::detail::iterator_connect_op::iterator_connect_op(const iterator_connect_op & other)
```

AST · строки 486–495

```
487 Инициализирует — : base_from_cancellation_state<IteratorConnectHandler>(other), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), iter_(other.iter_), end_(other.end_), start_(other.start_), handler_(other.handler_)
494 Пустое тело функции.
```

<a id="sym-2077577"></a>

## asio::detail::iterator_connect_op::iterator_connect_op

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 497 · function

```
asio::detail::iterator_connect_op::iterator_connect_op(iterator_connect_op && other)
```

AST · строки 497–508

```
498 Инициализирует — : base_from_cancellation_state<IteratorConnectHandler>( static_cast<base_from_cancellation_state<IteratorConnectHandler>&&>( other)), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), iter_(other.iter_), end_(other.end_), start_(other.start_), handler_(static_cast<IteratorConnectHandler&&>(other.handler_))
507 Пустое тело функции.
```

<a id="sym-2077578"></a>

## asio::detail::iterator_connect_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 510 · function

```
void asio::detail::iterator_connect_op::operator ()(asio::error_code ec,int start=0)
```

AST · строки 510–565

```
512 Выбор ветви — switch (start_ = start)
514   Ветка 1
515     Цикл — for (;;)
517       Вызывает this->check_condition(ec, iter_, end_)
519       Если (iter_ != end_)
521         Вызывает socket_.close(ec)
522         Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
523         Вызывает socket_.async_connect(*iter_, static_cast<iterator_connect_op&&>(*this))
525         Завершает вызов без значения
528       Если (start)
530         Записывает в ec значение asio::error::not_found
531         Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
532         Вызывает asio::post(socket_.get_executor(), detail::bind_handler( static_cast<iterator_connect_op&&>(*this), ec))
535         Завершает вызов без значения
538       Ветка default
540         Если (iter_ == end_)
541           Выходит из ближайшего цикла или switch — break;
543         Если (!socket_.is_open())
545           Записывает в ec значение asio::error::operation_aborted
546           Выходит из ближайшего цикла или switch — break;
549         Если (!ec)
550           Выходит из ближайшего цикла или switch — break;
552         Если (this->cancelled() != cancellation_type::none)
554           Записывает в ec значение asio::error::operation_aborted
555           Выходит из ближайшего цикла или switch — break;
558         Операция — ++iter_
561     Вызывает static_cast<IteratorConnectHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const Iterator&>(iter_))
```

<a id="sym-2077579"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 577 · function

```
bool asio::detail::asio_handler_is_continuation(iterator_connect_op<Protocol,Executor,Iterator,ConnectCondition,IteratorConnectHandler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–583

```
581 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077580"></a>

## asio::detail::initiate_async_iterator_connect::initiate_async_iterator_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 591 · function

```
asio::detail::initiate_async_iterator_connect::initiate_async_iterator_connect(basic_socket<Protocol,Executor> & s)
```

AST · строки 591–595

```
593 Инициализирует — : socket_(s)
594 Пустое тело функции.
```

<a id="sym-2077581"></a>

## asio::detail::initiate_async_iterator_connect::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 597 · function

```
executor_type asio::detail::initiate_async_iterator_connect::get_executor() const
```

Возвращает результат socket_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает socket_.get_executor()
```

<a id="sym-2077582"></a>

## asio::detail::initiate_async_iterator_connect::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 604 · function

```
void asio::detail::initiate_async_iterator_connect::operator ()(IteratorConnectHandler && handler,Iterator begin,Iterator end,const ConnectCondition & connect_condition) const
```

AST с фрагментами · строки 604–618

```
611 Вызывает ASIO_ITERATOR_CONNECT_HANDLER_CHECK( IteratorConnectHandler, handler, Iterator)
612 Операция — type_check
614 Объявляет — non_const_lvalue<IteratorConnectHandler> handler2(handler);
615 Вызывает iterator_connect_op<Protocol, Executor, Iterator, ConnectCondition, decay_t<IteratorConnectHandler>>(socket_, begin, end, connect_condition, handler2.value)(asio::error_code(), 1)
```

<a id="sym-2077583"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 637 · function

```
Associator<RangeConnectHandler,DefaultCandidate>::type asio::associator::get(const detail::range_connect_op<Protocol,Executor,EndpointSequence,ConnectCondition,RangeConnectHandler> & h)
```

AST · строки 637–642

```
641 Возвращает Associator<RangeConnectHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077584"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 644 · function

```
auto asio::associator::get(const detail::range_connect_op<Protocol,Executor,EndpointSequence,ConnectCondition,RangeConnectHandler> & h,const DefaultCandidate & c)
```

AST · строки 644–654

```
652 Возвращает Associator<RangeConnectHandler, DefaultCandidate>::get( h.handler_, c)
```

<a id="sym-2077585"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 668 · function

```
Associator<IteratorConnectHandler,DefaultCandidate>::type asio::associator::get(const detail::iterator_connect_op<Protocol,Executor,Iterator,ConnectCondition,IteratorConnectHandler> & h)
```

AST · строки 668–673

```
671 Возвращает Associator<IteratorConnectHandler, DefaultCandidate>::get( h.handler_)
```

<a id="sym-2077586"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 675 · function

```
auto asio::associator::get(const detail::iterator_connect_op<Protocol,Executor,Iterator,ConnectCondition,IteratorConnectHandler> & h,const DefaultCandidate & c)
```

AST · строки 675–685

```
683 Возвращает Associator<IteratorConnectHandler, DefaultCandidate>::get( h.handler_, c)
```

<a id="sym-2077587"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 693 · function

```
decltype(async_initiate<RangeConnectToken,void (asio::error_code,typename Protocol::endpoint)> (declval<detail::initiate_async_range_connect<Protocol,Executor>> (),token,endpoints,declval<detail::default_connect_condition> ())) asio::async_connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,RangeConnectToken && token,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 693–706

```
702 Возвращает async_initiate<RangeConnectToken, void (asio::error_code, typename Protocol::endpoint)>( detail::initiate_async_range_connect<Protocol, Executor>(s), token, endpoints, detail::default_connect_condition())
```

<a id="sym-2077588"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 712 · function

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,Iterator (),declval<detail::default_connect_condition> ())) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,IteratorConnectToken && token,constraint_t<!is_endpoint_sequence<Iterator>::value>)
```

AST · строки 712–725

```
721 Возвращает async_initiate<IteratorConnectToken, void (asio::error_code, Iterator)>( detail::initiate_async_iterator_connect<Protocol, Executor>(s), token, begin, Iterator(), detail::default_connect_condition())
```

<a id="sym-2077589"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 731 · function

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,end,declval<detail::default_connect_condition> ())) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,IteratorConnectToken && token)
```

AST · строки 731–743

```
739 Возвращает async_initiate<IteratorConnectToken, void (asio::error_code, Iterator)>( detail::initiate_async_iterator_connect<Protocol, Executor>(s), token, begin, end, detail::default_connect_condition())
```

<a id="sym-2077590"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 749 · function

```
decltype(async_initiate<RangeConnectToken,void (asio::error_code,typename Protocol::endpoint)> (declval<detail::initiate_async_range_connect<Protocol,Executor>> (),token,endpoints,connect_condition)) asio::async_connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,RangeConnectToken && token,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 749–763

```
759 Возвращает async_initiate<RangeConnectToken, void (asio::error_code, typename Protocol::endpoint)>( detail::initiate_async_range_connect<Protocol, Executor>(s), token, endpoints, connect_condition)
```

<a id="sym-2077591"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 770 · function

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,Iterator (),connect_condition)) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,ConnectCondition connect_condition,IteratorConnectToken && token,constraint_t<!is_endpoint_sequence<Iterator>::value>)
```

AST · строки 770–783

```
779 Возвращает async_initiate<IteratorConnectToken, void (asio::error_code, Iterator)>( detail::initiate_async_iterator_connect<Protocol, Executor>(s), token, begin, Iterator(), connect_condition)
```

<a id="sym-2077592"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/impl/connect.hpp, строка 790 · function

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,end,connect_condition)) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,IteratorConnectToken && token)
```

AST · строки 790–803

```
799 Возвращает async_initiate<IteratorConnectToken, void (asio::error_code, Iterator)>( detail::initiate_async_iterator_connect<Protocol, Executor>(s), token, begin, end, connect_condition)
```

<a id="sym-2077593"></a>

## asio::connect_pipe

Source/ThirdParty/asio/1.30.2/asio/impl/connect_pipe.hpp, строка 30 · function

```
void asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end)
```

AST · строки 30–36

```
33 Объявляет — asio::error_code ec;
34 Вызывает asio::connect_pipe(read_end, write_end, ec)
35 Вызывает asio::detail::throw_error(ec, "connect_pipe")
```

<a id="sym-2077594"></a>

## asio::connect_pipe

Source/ThirdParty/asio/1.30.2/asio/impl/connect_pipe.hpp, строка 39 · function

```
ASIO_SYNC_OP_VOID asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end,asio::error_code & ec)
```

AST · строки 39–65

```
42 Объявляет — detail::native_pipe_handle p[2];
43 Вызывает detail::create_pipe(p, ec)
44 Если (ec)
45   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
47 Вызывает read_end.assign(p[0], ec)
48 Если (ec)
50   Вызывает detail::close_pipe(p[0])
51   Вызывает detail::close_pipe(p[1])
52   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
55 Вызывает write_end.assign(p[1], ec)
56 Если (ec)
58   Объявляет — asio::error_code temp_ec;
59   Вызывает read_end.close(temp_ec)
60   Вызывает detail::close_pipe(p[1])
61   Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
64 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077595"></a>

## asio::detail::create_pipe

Source/ThirdParty/asio/1.30.2/asio/impl/connect_pipe.ipp, строка 45 · function

```
void asio::detail::create_pipe(native_pipe_handle p[2],asio::error_code & ec)
```

AST с фрагментами · строки 45–129

```
47 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
48   Объявляет — using namespace std;
50   Объявляет — static long counter1 = 0;
51   Объявляет — static long counter2 = 0;
53   Объявляет — long n1 = ::InterlockedIncrement(&counter1);
54   Объявляет — long n2 = (static_cast<unsigned long>(n1) % 0x10000000) == 0 ? ::InterlockedIncrement(&counter2) : ::InterlockedExchangeAdd(&counter2, 0);
58   Объявляет — wchar_t pipe_name[128];
59   Ветка препроцессора — #if defined(ASIO_HAS_SECURE_RTL)
60     Вызывает swprintf_s( #else // defined(ASIO_HAS_SECURE_RTL) _snwprintf( #endif // defined(ASIO_HAS_SECURE_RTL) pipe_name, 128, L"\\\\.\\pipe\\asio-A0812896-741A-484D-AF23-BE51BF620E22-%u-%ld-%ld", static_cast<unsigned int>(::GetCurrentProcessId()), n1, n2)
68     Записывает в p[0] значение ::CreateNamedPipeW(pipe_name, PIPE_ACCESS_INBOUND | FILE_FLAG_OVERLAPPED, 0, 1, 8192, 8192, 0, 0)
72     Если (p[0] == INVALID_HANDLE_VALUE)
74       Объявляет — DWORD last_error = ::GetLastError();
75       Вызывает ec.assign(last_error, asio::error::get_system_category())
76       Завершает вызов без значения
79     Записывает в p[1] значение ::CreateFileW(pipe_name, GENERIC_WRITE, 0, 0, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, 0)
82     Если (p[1] == INVALID_HANDLE_VALUE)
84       Объявляет — DWORD last_error = ::GetLastError();
85       Вызывает ::CloseHandle(p[0])
86       Вызывает ec.assign(last_error, asio::error::get_system_category())
87       Завершает вызов без значения
90     Ветка препроцессора — # if _WIN32_WINNT >= 0x601
91       Объявляет — unsigned char nonce[16];
92       Если (::BCryptGenRandom(0, nonce, sizeof(nonce), BCRYPT_USE_SYSTEM_PREFERRED_RNG) != 0)
95         Записывает в ec значение asio::error::connection_aborted
96         Вызывает ::CloseHandle(p[0])
97         Вызывает ::CloseHandle(p[1])
98         Завершает вызов без значения
101       Объявляет — DWORD bytes_written = 0;
102       Объявляет — BOOL ok = ::WriteFile(p[1], nonce, sizeof(nonce), &bytes_written, 0);
103       Если (!ok || bytes_written != sizeof(nonce))
105         Записывает в ec значение asio::error::connection_aborted
106         Вызывает ::CloseHandle(p[0])
107         Вызывает ::CloseHandle(p[1])
108         Завершает вызов без значения
111       Объявляет — unsigned char nonce_check[sizeof(nonce)];
112       Объявляет — DWORD bytes_read = 0;
113       Записывает в ok значение ::ReadFile(p[0], nonce_check, sizeof(nonce), &bytes_read, 0)
114       Если (!ok || bytes_read != sizeof(nonce) || memcmp(nonce, nonce_check, sizeof(nonce)) != 0)
117         Записывает в ec значение asio::error::connection_aborted
118         Вызывает ::CloseHandle(p[0])
119         Вызывает ::CloseHandle(p[1])
120         Завершает вызов без значения
124     Вызывает asio::error::clear(ec)
125     Ветка препроцессора — #else // defined(ASIO_HAS_IOCP)
126       Объявляет — int result = ::pipe(p);
127       Вызывает detail::descriptor_ops::get_last_error(ec, result != 0)
```

<a id="sym-2077596"></a>

## asio::detail::close_pipe

Source/ThirdParty/asio/1.30.2/asio/impl/connect_pipe.ipp, строка 131 · function

```
void asio::detail::close_pipe(native_pipe_handle p)
```

AST · строки 131–140

```
133 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
134   Вызывает ::CloseHandle(p)
135   Ветка препроцессора — #else // defined(ASIO_HAS_IOCP)
136     Объявляет — asio::error_code ignored_ec;
137     Объявляет — detail::descriptor_ops::state_type state = 0;
138     Вызывает detail::descriptor_ops::close(p, state, ignored_ec)
```

<a id="sym-2077597"></a>

## asio::detail::consign_handler::consign_handler

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 38 · function

```
asio::detail::consign_handler::consign_handler(H && handler,std::tuple<Values...> values)
```

AST · строки 38–42

```
39 Инициализирует — : handler_(static_cast<H&&>(handler)), values_(static_cast<std::tuple<Values...>&&>(values))
41 Пустое тело функции.
```

<a id="sym-2077598"></a>

## asio::detail::consign_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 45 · function

```
void asio::detail::consign_handler::operator ()(Args &&...args)
```

AST · строки 45–48

```
47 Вызывает static_cast<Handler&&>(handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-2077599"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 56 · function

```
bool asio::detail::asio_handler_is_continuation(consign_handler<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–61

```
59 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077600"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 74 · function

```
asio::async_result::init_wrapper::init_wrapper(Initiation init)
```

AST · строки 74–77

```
75 Инициализирует — : initiation_(static_cast<Initiation&&>(init))
76 Пустое тело функции.
```

<a id="sym-2077601"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 80 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args)
```

AST · строки 80–88

```
83 Вызывает static_cast<Initiation&&>(initiation_)( detail::consign_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-2077602"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 94 · function

```
decltype(async_initiate<CompletionToken,Signatures...> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<std::tuple<Values...> &&> (token.values_),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 94–108

```
103 Возвращает async_initiate<CompletionToken, Signatures...>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<std::tuple<Values...>&&>(token.values_), static_cast<Args&&>(args)...)
```

<a id="sym-2077603"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 117 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::consign_handler<Handler,Values...> & h)
```

AST · строки 117–121

```
120 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077604"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/consign.hpp, строка 123 · function

```
auto asio::associator::get(const detail::consign_handler<Handler,Values...> & h,const DefaultCandidate & c)
```

AST · строки 123–128

```
127 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077605"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/deferred.hpp, строка 30 · function

```
deferred_async_operation<Signature,Initiation,InitArgs...> asio::async_result::initiate(Initiation && initiation,deferred_t,InitArgs &&...args)
```

AST · строки 30–36

```
32 Возвращает deferred_async_operation<Signature, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(args)...)
```

<a id="sym-2077606"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/deferred.hpp, строка 46 · function

```
deferred_async_operation<deferred_signatures<Signatures...>,Initiation,InitArgs...> asio::async_result::initiate(Initiation && initiation,deferred_t,InitArgs &&...args)
```

AST · строки 46–53

```
48 Возвращает deferred_async_operation< deferred_signatures<Signatures...>, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(args)...)
```

<a id="sym-2077607"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/deferred.hpp, строка 61 · function

```
decltype(deferred_sequence<deferred_async_operation<Signature,Initiation,InitArgs...>,Function> (deferred_init_tag{},deferred_async_operation<Signature,Initiation,InitArgs...> (deferred_init_tag{},static_cast<Initiation &&> (initiation),static_cast<InitArgs &&> (init_args)...),static_cast<Function &&> (token.function_))) asio::async_result::initiate(Initiation && initiation,deferred_function<Function> token,InitArgs &&...init_args)
```

AST · строки 61–85

```
75 Возвращает deferred_sequence< deferred_async_operation< Signature, Initiation, InitArgs...>, Function>(deferred_init_tag{}, deferred_async_operation< Signature, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(init_args)...), static_cast<Function&&>(token.function_))
```

<a id="sym-2077608"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/deferred.hpp, строка 93 · function

```
decltype(deferred_sequence<deferred_async_operation<deferred_signatures<Signatures...>,Initiation,InitArgs...>,Function> (deferred_init_tag{},deferred_async_operation<deferred_signatures<Signatures...>,Initiation,InitArgs...> (deferred_init_tag{},static_cast<Initiation &&> (initiation),static_cast<InitArgs &&> (init_args)...),static_cast<Function &&> (token.function_))) asio::async_result::initiate(Initiation && initiation,deferred_function<Function> token,InitArgs &&...init_args)
```

AST · строки 93–117

```
107 Возвращает deferred_sequence< deferred_async_operation< deferred_signatures<Signatures...>, Initiation, InitArgs...>, Function>(deferred_init_tag{}, deferred_async_operation< deferred_signatures<Signatures...>, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(init_args)...), static_cast<Function&&>(token.function_))
```

<a id="sym-2077609"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/deferred.hpp, строка 127 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::deferred_sequence_handler<Handler,Tail> & h)
```

AST · строки 127–131

```
130 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077610"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/deferred.hpp, строка 133 · function

```
auto asio::associator::get(const detail::deferred_sequence_handler<Handler,Tail> & h,const DefaultCandidate & c)
```

AST · строки 133–138

```
137 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077611"></a>

## asio::detail::detached_handler::detached_handler

Source/ThirdParty/asio/1.30.2/asio/impl/detached.hpp, строка 32 · function

```
asio::detail::detached_handler::detached_handler(detached_t)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-2077612"></a>

## asio::detail::detached_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/detached.hpp, строка 37 · function

```
void asio::detail::detached_handler::operator ()(Args...)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-2077613"></a>

## asio::async_result::async_result

Source/ThirdParty/asio/1.30.2/asio/impl/detached.hpp, строка 53 · function

```
asio::async_result::async_result(completion_handler_type &)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-2077614"></a>

## asio::async_result::get

Source/ThirdParty/asio/1.30.2/asio/impl/detached.hpp, строка 57 · function

```
void asio::async_result::get()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-2077615"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/detached.hpp, строка 62 · function

```
return_type asio::async_result::initiate(Initiation && initiation,RawCompletionToken &&,Args &&...args)
```

AST · строки 62–68

```
65 Вызывает static_cast<Initiation&&>(initiation)( detail::detached_handler(detached_t()), static_cast<Args&&>(args)...)
```

<a id="sym-2077616"></a>

## asio::error::detail::netdb_category::name

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 34 · function

```
const char * asio::error::detail::netdb_category::name() const
```

AST · строки 34–37

```
36 Возвращает "asio.netdb"
```

<a id="sym-2077617"></a>

## asio::error::detail::netdb_category::message

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 39 · function

```
std::string asio::error::detail::netdb_category::message(int value) const
```

AST · строки 39–50

```
41 Если (value == error::host_not_found)
42   Возвращает "Host not found (authoritative)"
43 Если (value == error::host_not_found_try_again)
44   Возвращает "Host not found (non-authoritative), try again later"
45 Если (value == error::no_data)
46   Возвращает "The query is valid, but it does not have associated data"
47 Если (value == error::no_recovery)
48   Возвращает "A non-recoverable error occurred during database lookup"
49 Возвращает "asio.netdb error"
```

<a id="sym-2077618"></a>

## asio::error::get_netdb_category

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 55 · function

```
const asio::error_category & asio::error::get_netdb_category()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static detail::netdb_category instance;
58 Возвращает instance
```

<a id="sym-2077619"></a>

## asio::error::detail::addrinfo_category::name

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 66 · function

```
const char * asio::error::detail::addrinfo_category::name() const
```

AST · строки 66–69

```
68 Возвращает "asio.addrinfo"
```

<a id="sym-2077620"></a>

## asio::error::detail::addrinfo_category::message

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 71 · function

```
std::string asio::error::detail::addrinfo_category::message(int value) const
```

AST · строки 71–78

```
73 Если (value == error::service_not_found)
74   Возвращает "Service not found"
75 Если (value == error::socket_type_not_supported)
76   Возвращает "Socket type not supported"
77 Возвращает "asio.addrinfo error"
```

<a id="sym-2077621"></a>

## asio::error::get_addrinfo_category

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 83 · function

```
const asio::error_category & asio::error::get_addrinfo_category()
```

Границы Ctags · строки 83–87

```
85 Объявляет — static detail::addrinfo_category instance;
86 Возвращает instance
```

<a id="sym-2077622"></a>

## asio::error::detail::misc_category::name

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 96 · function

```
const char * asio::error::detail::misc_category::name() const
```

AST · строки 96–99

```
98 Возвращает "asio.misc"
```

<a id="sym-2077623"></a>

## asio::error::detail::misc_category::message

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 101 · function

```
std::string asio::error::detail::misc_category::message(int value) const
```

AST · строки 101–112

```
103 Если (value == error::already_open)
104   Возвращает "Already open"
105 Если (value == error::eof)
106   Возвращает "End of file"
107 Если (value == error::not_found)
108   Возвращает "Element not found"
109 Если (value == error::fd_set_failure)
110   Возвращает "The descriptor does not fit into the select call's fd_set"
111 Возвращает "asio.misc error"
```

<a id="sym-2077624"></a>

## asio::error::get_misc_category

Source/ThirdParty/asio/1.30.2/asio/impl/error.ipp, строка 117 · function

```
const asio::error_category & asio::error::get_misc_category()
```

Границы Ctags · строки 117–121

```
119 Объявляет — static detail::misc_category instance;
120 Возвращает instance
```

<a id="sym-2077625"></a>

## asio::detail::system_category::name

Source/ThirdParty/asio/1.30.2/asio/impl/error_code.ipp, строка 40 · function

```
const char * asio::detail::system_category::name() const
```

AST · строки 40–43

```
42 Возвращает "asio.system"
```

<a id="sym-2077626"></a>

## asio::detail::system_category::message

Source/ThirdParty/asio/1.30.2/asio/impl/error_code.ipp, строка 45 · function

```
std::string asio::detail::system_category::message(int value) const
```

AST · строки 45–107

```
47 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME) || defined(ASIO_WINDOWS_APP)
48   Объявляет — std::wstring wmsg(128, wchar_t());
49   Цикл — for (;;)
51     Объявляет — DWORD wlength = ::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, 0, value, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), &wmsg[0], static_cast<DWORD>(wmsg.size()), 0);
55     Если (wlength == 0 && ::GetLastError() == ERROR_INSUFFICIENT_BUFFER)
57       Вызывает wmsg.resize(wmsg.size() + wmsg.size() / 2)
58       Переходит к следующей итерации — continue;
60     Если (wlength && wmsg[wlength - 1] == '\n')
61       Операция — --wlength
62     Если (wlength && wmsg[wlength - 1] == '\r')
63       Операция — --wlength
64     Если (wlength)
66       Объявляет — std::string msg(wlength * 2, char());
67       Объявляет — int length = ::WideCharToMultiByte(CP_ACP, 0, wmsg.c_str(), static_cast<int>(wlength), &msg[0], static_cast<int>(wlength * 2), 0, 0);
70       Если (length <= 0)
71         Возвращает "asio.system error"
72       Вызывает msg.resize(static_cast<std::size_t>(length))
73       Возвращает msg
75     Иначе
76       Возвращает "asio.system error"
78   Ветка препроцессора — #elif defined(ASIO_WINDOWS) || defined(__CYGWIN__)
79     Объявляет — char* msg = 0;
80     Объявляет — DWORD length = ::FormatMessageA(FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, 0, value, MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT), (char*)&msg, 0, 0);
84     Объявляет — detail::local_free_on_block_exit local_free_obj(msg);
85     Если (length && msg[length - 1] == '\n')
86       Записывает в msg[--length] значение '\0'
87     Если (length && msg[length - 1] == '\r')
88       Записывает в msg[--length] значение '\0'
89     Если (length)
90       Возвращает msg
91     Иначе
92       Возвращает "asio.system error"
93     Ветка препроцессора — #else // defined(ASIO_WINDOWS_DESKTOP) || defined(__CYGWIN__)
94       Ветка препроцессора — #if !defined(__sun)
95         Если (value == ECANCELED)
96           Возвращает "Operation aborted."
98       Ветка препроцессора — #if defined(__sun) || defined(__QNX__) || defined(__SYMBIAN32__)
99         Объявляет — using namespace std;
100         Возвращает strerror(value)
101         Ветка препроцессора — #else
102           Объявляет — char buf[256] = "";
103           Объявляет — using namespace std;
104           Возвращает strerror_result(strerror_r(value, buf, sizeof(buf)), buf)
```

<a id="sym-2077627"></a>

## asio::detail::system_category::default_error_condition

Source/ThirdParty/asio/1.30.2/asio/impl/error_code.ipp, строка 110 · function

```
std::error_condition asio::detail::system_category::default_error_condition(int ev) const
```

AST файла с фрагментами · строки 110–192

```
113 Выбор ветви — switch (ev)
115   Ветка access_denied
116     Возвращает std::errc::permission_denied
117   Ветка address_family_not_supported
118     Возвращает std::errc::address_family_not_supported
119   Ветка address_in_use
120     Возвращает std::errc::address_in_use
121   Ветка already_connected
122     Возвращает std::errc::already_connected
123   Ветка already_started
124     Возвращает std::errc::connection_already_in_progress
125   Ветка broken_pipe
126     Возвращает std::errc::broken_pipe
127   Ветка connection_aborted
128     Возвращает std::errc::connection_aborted
129   Ветка connection_refused
130     Возвращает std::errc::connection_refused
131   Ветка connection_reset
132     Возвращает std::errc::connection_reset
133   Ветка bad_descriptor
134     Возвращает std::errc::bad_file_descriptor
135   Ветка fault
136     Возвращает std::errc::bad_address
137   Ветка host_unreachable
138     Возвращает std::errc::host_unreachable
139   Ветка in_progress
140     Возвращает std::errc::operation_in_progress
141   Ветка interrupted
142     Возвращает std::errc::interrupted
143   Ветка invalid_argument
144     Возвращает std::errc::invalid_argument
145   Ветка message_size
146     Возвращает std::errc::message_size
147   Ветка name_too_long
148     Возвращает std::errc::filename_too_long
149   Ветка network_down
150     Возвращает std::errc::network_down
151   Ветка network_reset
152     Возвращает std::errc::network_reset
153   Ветка network_unreachable
154     Возвращает std::errc::network_unreachable
155   Ветка no_descriptors
156     Возвращает std::errc::too_many_files_open
157   Ветка no_buffer_space
158     Возвращает std::errc::no_buffer_space
159   Ветка no_memory
160     Возвращает std::errc::not_enough_memory
161   Ветка no_permission
162     Возвращает std::errc::operation_not_permitted
163   Ветка no_protocol_option
164     Возвращает std::errc::no_protocol_option
165   Ветка no_such_device
166     Возвращает std::errc::no_such_device
167   Ветка not_connected
168     Возвращает std::errc::not_connected
169   Ветка not_socket
170     Возвращает std::errc::not_a_socket
171   Ветка operation_aborted
172     Возвращает std::errc::operation_canceled
173   Ветка operation_not_supported
174     Возвращает std::errc::operation_not_supported
175   Ветка shut_down
176     Возвращает std::make_error_condition(ev, *this)
177   Ветка timed_out
178     Возвращает std::errc::timed_out
179   Ветка try_again
180     Возвращает std::errc::resource_unavailable_try_again
181   Ветка would_block
182     Возвращает std::errc::operation_would_block
183   Ветка default
184     Возвращает std::make_error_condition(ev, *this)
186 Операция — #endif // defined(ASIO_HAS_STD_ERROR_CODE)
188 Операция — private: // Helper function to adapt the result from glibc's variant of strerror_r. static const char* strerror_result(int, const char* s) { return s; }
191 Вложенное определение — static const char* strerror_result(const char* s, const char*) { return s; }
```

<a id="sym-2077628"></a>

## asio::use_service

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.hpp, строка 29 · function

```
Service & asio::use_service(execution_context & e)
```

Границы Ctags · строки 29–35

```
32 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
34 Возвращает e.service_registry_->template use_service<Service>()
```

<a id="sym-2077629"></a>

## asio::make_service

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.hpp, строка 38 · function

```
Service & asio::make_service(execution_context & e,Args &&...args)
```

Границы Ctags · строки 38–46

```
40 Объявляет — detail::scoped_ptr<Service> svc( new Service(e, static_cast<Args&&>(args)...));
42 Вызывает e.service_registry_->template add_service<Service>(svc.get())
43 Объявляет — Service& result = *svc;
44 Вызывает svc.release()
45 Возвращает result
```

<a id="sym-2077630"></a>

## asio::add_service

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.hpp, строка 49 · function

```
void asio::add_service(execution_context & e,Service * svc)
```

AST · строки 49–55

```
52 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
54 Вызывает e.service_registry_->template add_service<Service>(svc)
```

<a id="sym-2077631"></a>

## asio::has_service

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.hpp, строка 58 · function

```
bool asio::has_service(execution_context & e)
```

AST · строки 58–64

```
61 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
63 Возвращает e.service_registry_->template has_service<Service>()
```

<a id="sym-2077632"></a>

## asio::execution_context::service::context

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.hpp, строка 68 · function

```
execution_context & asio::execution_context::service::context()
```

Границы Ctags · строки 68–71

```
70 Возвращает owner_
```

<a id="sym-2077633"></a>

## asio::execution_context::execution_context

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 26 · function

```
asio::execution_context::execution_context()
```

AST · строки 26–29

```
27 Инициализирует — : service_registry_(new asio::detail::service_registry(*this))
28 Пустое тело функции.
```

<a id="sym-2077634"></a>

## asio::execution_context::~execution_context

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 31 · function

```
asio::execution_context::~execution_context()
```

AST · строки 31–36

```
33 Вызывает shutdown()
34 Вызывает destroy()
35 Операция — delete service_registry_
```

<a id="sym-2077635"></a>

## asio::execution_context::shutdown

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 38 · function

```
void asio::execution_context::shutdown()
```

Передаёт управление service_registry_->shutdown_services без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает service_registry_->shutdown_services()
```

<a id="sym-2077636"></a>

## asio::execution_context::destroy

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 43 · function

```
void asio::execution_context::destroy()
```

Передаёт управление service_registry_->destroy_services без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает service_registry_->destroy_services()
```

<a id="sym-2077637"></a>

## asio::execution_context::notify_fork

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 48 · function

```
void asio::execution_context::notify_fork(asio::execution_context::fork_event event)
```

Передаёт управление service_registry_->notify_fork с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 48–52

```
51 Вызывает service_registry_->notify_fork(event)
```

<a id="sym-2077638"></a>

## asio::execution_context::service::service

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 54 · function

```
asio::execution_context::service::service(execution_context & owner)
```

Границы Ctags · строки 54–58

```
57 Пустое тело функции.
```

<a id="sym-2077639"></a>

## asio::execution_context::service::~service

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 60 · function

```
asio::execution_context::service::~service()
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-2077640"></a>

## asio::execution_context::service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 64 · function

```
void asio::execution_context::service::notify_fork(execution_context::fork_event)
```

Границы Ctags · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-2077641"></a>

## asio::service_already_exists::service_already_exists

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 68 · function

```
asio::service_already_exists::service_already_exists()
```

AST · строки 68–71

```
69 Инициализирует — : std::logic_error("Service already exists.")
70 Пустое тело функции.
```

<a id="sym-2077642"></a>

## asio::invalid_service_owner::invalid_service_owner

Source/ThirdParty/asio/1.30.2/asio/impl/execution_context.ipp, строка 73 · function

```
asio::invalid_service_owner::invalid_service_owner()
```

AST · строки 73–76

```
74 Инициализирует — : std::logic_error("Invalid service owner.")
75 Пустое тело функции.
```

<a id="sym-2077643"></a>

## asio::executor::impl::create

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 43 · function

```
impl_base * asio::executor::impl::create(const Executor & e,Allocator a=Allocator ())
```

AST · строки 43–49

```
45 Объявляет — raw_mem mem(a);
46 Объявляет — impl* p = new (mem.ptr_) impl(e, a);
47 Записывает в mem.ptr_ значение 0
48 Возвращает p
```

<a id="sym-2077644"></a>

## asio::executor::impl::create

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 51 · function

```
impl_base * asio::executor::impl::create(std::nothrow_t,const Executor & e)
```

AST · строки 51–54

```
53 Возвращает new (std::nothrow) impl(e, std::allocator<void>())
```

<a id="sym-2077645"></a>

## asio::executor::impl::impl

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 56 · function

```
asio::executor::impl::impl(const Executor & e,const Allocator & a)
```

AST · строки 56–62

```
57 Инициализирует — : impl_base(false), ref_count_(1), executor_(e), allocator_(a)
61 Пустое тело функции.
```

<a id="sym-2077646"></a>

## asio::executor::impl::clone

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 64 · function

```
impl_base * asio::executor::impl::clone() const
```

AST · строки 64–68

```
66 Вызывает detail::ref_count_up(ref_count_)
67 Возвращает const_cast<impl_base*>(static_cast<const impl_base*>(this))
```

<a id="sym-2077647"></a>

## asio::executor::impl::destroy

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 70 · function

```
void asio::executor::impl::destroy()
```

AST · строки 70–79

```
72 Если (detail::ref_count_down(ref_count_))
74   Объявляет — allocator_type alloc(allocator_);
75   Объявляет — impl* p = this;
76   Вызывает p->~impl()
77   Вызывает alloc.deallocate(p, 1)
```

<a id="sym-2077648"></a>

## asio::executor::impl::on_work_started

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 81 · function

```
void asio::executor::impl::on_work_started()
```

Передаёт управление executor_.on_work_started без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает executor_.on_work_started()
```

<a id="sym-2077649"></a>

## asio::executor::impl::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 86 · function

```
void asio::executor::impl::on_work_finished()
```

Передаёт управление executor_.on_work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает executor_.on_work_finished()
```

<a id="sym-2077650"></a>

## asio::executor::impl::context

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 91 · function

```
execution_context & asio::executor::impl::context()
```

Возвращает результат executor_.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–94

```
93 Возвращает executor_.context()
```

<a id="sym-2077651"></a>

## asio::executor::impl::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 96 · function

```
void asio::executor::impl::dispatch(function && f)
```

AST · строки 96–99

```
98 Вызывает executor_.dispatch(static_cast<function&&>(f), allocator_)
```

<a id="sym-2077652"></a>

## asio::executor::impl::post

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 101 · function

```
void asio::executor::impl::post(function && f)
```

AST · строки 101–104

```
103 Вызывает executor_.post(static_cast<function&&>(f), allocator_)
```

<a id="sym-2077653"></a>

## asio::executor::impl::defer

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 106 · function

```
void asio::executor::impl::defer(function && f)
```

AST · строки 106–109

```
108 Вызывает executor_.defer(static_cast<function&&>(f), allocator_)
```

<a id="sym-2077654"></a>

## asio::executor::impl::target_type

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 111 · function

```
type_id_result_type asio::executor::impl::target_type() const
```

AST · строки 111–114

```
113 Возвращает type_id<Executor>()
```

<a id="sym-2077655"></a>

## asio::executor::impl::target

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 116 · function

```
void * asio::executor::impl::target()
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 116–119

```
118 Возвращает &executor_
```

<a id="sym-2077656"></a>

## asio::executor::impl::target

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 121 · function

```
const void * asio::executor::impl::target() const
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 121–124

```
123 Возвращает &executor_
```

<a id="sym-2077657"></a>

## asio::executor::impl::equals

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 126 · function

```
bool asio::executor::impl::equals(const impl_base * e) const
```

AST · строки 126–133

```
128 Если (this == e)
129   Возвращает true
130 Если (target_type() != e->target_type())
131   Возвращает false
132 Возвращает executor_ == *static_cast<const Executor*>(e->target())
```

<a id="sym-2077658"></a>

## asio::executor::impl::raw_mem::raw_mem

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 145 · function

```
asio::executor::impl::raw_mem::raw_mem(const Allocator & a)
```

AST · строки 145–149

```
146 Инициализирует — : allocator_(a), ptr_(allocator_.allocate(1))
148 Пустое тело функции.
```

<a id="sym-2077659"></a>

## asio::executor::impl::raw_mem::~raw_mem

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 151 · function

```
asio::executor::impl::raw_mem::~raw_mem()
```

AST · строки 151–155

```
153 Если (ptr_)
154   Вызывает allocator_.deallocate(ptr_, 1)
```

<a id="sym-2077660"></a>

## asio::executor::impl::raw_mem::raw_mem

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 159 · prototype

```
asio::executor::impl::raw_mem::raw_mem(const raw_mem &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-2077661"></a>

## asio::executor::impl::raw_mem::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 160 · prototype

```
raw_mem asio::executor::impl::raw_mem::operator =(const raw_mem &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2077662"></a>

## asio::executor::impl::create

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 170 · function

```
impl_base * asio::executor::impl::create(const system_executor &,const Allocator &=Allocator ())
```

AST · строки 170–174

```
173 Возвращает &detail::global<impl<system_executor, std::allocator<void>> >()
```

<a id="sym-2077663"></a>

## asio::executor::impl::create

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 176 · function

```
impl_base * asio::executor::impl::create(std::nothrow_t,const system_executor &)
```

AST · строки 176–179

```
178 Возвращает &detail::global<impl<system_executor, std::allocator<void>> >()
```

<a id="sym-2077664"></a>

## asio::executor::impl::impl

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 181 · function

```
asio::executor::impl::impl()
```

AST · строки 181–184

```
182 Инициализирует — : impl_base(true)
183 Пустое тело функции.
```

<a id="sym-2077665"></a>

## asio::executor::impl::clone

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 186 · function

```
impl_base * asio::executor::impl::clone() const
```

AST · строки 186–189

```
188 Возвращает const_cast<impl_base*>(static_cast<const impl_base*>(this))
```

<a id="sym-2077666"></a>

## asio::executor::impl::destroy

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 191 · function

```
void asio::executor::impl::destroy()
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-2077667"></a>

## asio::executor::impl::on_work_started

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 195 · function

```
void asio::executor::impl::on_work_started()
```

Передаёт управление executor_.on_work_started без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает executor_.on_work_started()
```

<a id="sym-2077668"></a>

## asio::executor::impl::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 200 · function

```
void asio::executor::impl::on_work_finished()
```

Передаёт управление executor_.on_work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает executor_.on_work_finished()
```

<a id="sym-2077669"></a>

## asio::executor::impl::context

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 205 · function

```
execution_context & asio::executor::impl::context()
```

Возвращает результат executor_.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–208

```
207 Возвращает executor_.context()
```

<a id="sym-2077670"></a>

## asio::executor::impl::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 210 · function

```
void asio::executor::impl::dispatch(function && f)
```

AST · строки 210–214

```
212 Вызывает executor_.dispatch(static_cast<function&&>(f), std::allocator<void>())
```

<a id="sym-2077671"></a>

## asio::executor::impl::post

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 216 · function

```
void asio::executor::impl::post(function && f)
```

AST · строки 216–220

```
218 Вызывает executor_.post(static_cast<function&&>(f), std::allocator<void>())
```

<a id="sym-2077672"></a>

## asio::executor::impl::defer

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 222 · function

```
void asio::executor::impl::defer(function && f)
```

AST · строки 222–226

```
224 Вызывает executor_.defer(static_cast<function&&>(f), std::allocator<void>())
```

<a id="sym-2077673"></a>

## asio::executor::impl::target_type

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 228 · function

```
type_id_result_type asio::executor::impl::target_type() const
```

AST · строки 228–231

```
230 Возвращает type_id<system_executor>()
```

<a id="sym-2077674"></a>

## asio::executor::impl::target

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 233 · function

```
void * asio::executor::impl::target()
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 233–236

```
235 Возвращает &executor_
```

<a id="sym-2077675"></a>

## asio::executor::impl::target

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 238 · function

```
const void * asio::executor::impl::target() const
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 238–241

```
240 Возвращает &executor_
```

<a id="sym-2077676"></a>

## asio::executor::impl::equals

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 243 · function

```
bool asio::executor::impl::equals(const impl_base * e) const
```

Результат определяет оператор == для левого операнда this и правого операнда e.

AST · строки 243–246

```
245 Возвращает this == e
```

<a id="sym-2077677"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 253 · function

```
asio::executor::executor(Executor e)
```

AST · строки 253–256

```
254 Инициализирует — : impl_(impl<Executor, std::allocator<void>>::create(e))
255 Пустое тело функции.
```

<a id="sym-2077678"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 259 · function

```
asio::executor::executor(std::nothrow_t,Executor e)
```

AST · строки 259–262

```
260 Инициализирует — : impl_(impl<Executor, std::allocator<void>>::create(std::nothrow, e))
261 Пустое тело функции.
```

<a id="sym-2077679"></a>

## asio::executor::executor

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 265 · function

```
asio::executor::executor(allocator_arg_t,const Allocator & a,Executor e)
```

AST · строки 265–268

```
266 Инициализирует — : impl_(impl<Executor, Allocator>::create(e, a))
267 Пустое тело функции.
```

<a id="sym-2077680"></a>

## asio::executor::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 271 · function

```
void asio::executor::dispatch(Function && f,const Allocator & a) const
```

AST · строки 271–279

```
274 Объявляет — impl_base* i = get_impl();
275 Если (i->fast_dispatch_)
276   Вызывает system_executor().dispatch(static_cast<Function&&>(f), a)
277 Иначе
278   Вызывает i->dispatch(function(static_cast<Function&&>(f), a))
```

<a id="sym-2077681"></a>

## asio::executor::post

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 282 · function

```
void asio::executor::post(Function && f,const Allocator & a) const
```

AST · строки 282–286

```
285 Вызывает get_impl()->post(function(static_cast<Function&&>(f), a))
```

<a id="sym-2077682"></a>

## asio::executor::defer

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 289 · function

```
void asio::executor::defer(Function && f,const Allocator & a) const
```

AST · строки 289–293

```
292 Вызывает get_impl()->defer(function(static_cast<Function&&>(f), a))
```

<a id="sym-2077683"></a>

## asio::executor::target

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 296 · function

```
Executor * asio::executor::target()
```

AST · строки 296–300

```
298 Возвращает impl_ && impl_->target_type() == type_id<Executor>() ? static_cast<Executor*>(impl_->target()) : 0
```

<a id="sym-2077684"></a>

## asio::executor::target

Source/ThirdParty/asio/1.30.2/asio/impl/executor.hpp, строка 303 · function

```
const Executor * asio::executor::target() const
```

AST · строки 303–307

```
305 Возвращает impl_ && impl_->target_type() == type_id<Executor>() ? static_cast<Executor*>(impl_->target()) : 0
```

<a id="sym-2077685"></a>

## asio::bad_executor::bad_executor

Source/ThirdParty/asio/1.30.2/asio/impl/executor.ipp, строка 28 · function

```
asio::bad_executor::bad_executor()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-2077686"></a>

## asio::bad_executor::what

Source/ThirdParty/asio/1.30.2/asio/impl/executor.ipp, строка 32 · function

```
const char * asio::bad_executor::what() const
```

AST · строки 32–35

```
34 Возвращает "bad executor"
```

<a id="sym-2077687"></a>

## asio::use_service

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 34 · function

```
Service & asio::use_service(io_context & ioc)
```

Границы Ctags · строки 34–41

```
37 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
38 Операция — (void)static_cast<const execution_context::id*>(&Service::id)
40 Возвращает ioc.service_registry_->template use_service<Service>(ioc)
```

<a id="sym-2077688"></a>

## asio::use_service

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 44 · function

```
detail::io_context_impl & asio::use_service(io_context & ioc)
```

Границы Ctags · строки 44–48

```
47 Возвращает ioc.impl_
```

<a id="sym-2077689"></a>

## asio::io_context::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 53 · function

```
io_context::executor_type asio::io_context::get_executor()
```

Возвращает результат executor_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает executor_type(*this)
```

<a id="sym-2077690"></a>

## asio::io_context::run_for

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 59 · function

```
std::size_t asio::io_context::run_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 59–63

```
62 Возвращает this->run_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-2077691"></a>

## asio::io_context::run_until

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 66 · function

```
std::size_t asio::io_context::run_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 66–74

```
69 Объявляет — std::size_t n = 0;
70 Цикл с условием — while (this->run_one_until(abs_time))
71   Если (n != (std::numeric_limits<std::size_t>::max)())
72     Операция — ++n
73 Возвращает n
```

<a id="sym-2077692"></a>

## asio::io_context::run_one_for

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 77 · function

```
std::size_t asio::io_context::run_one_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 77–81

```
80 Возвращает this->run_one_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-2077693"></a>

## asio::io_context::run_one_until

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 84 · function

```
std::size_t asio::io_context::run_one_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 84–107

```
87 Объявляет — typename Clock::time_point now = Clock::now();
88 Цикл с условием — while (now < abs_time)
90   Объявляет — typename Clock::duration rel_time = abs_time - now;
91   Если (rel_time > chrono::seconds(1))
92     Записывает в rel_time значение chrono::seconds(1)
94   Объявляет — asio::error_code ec;
95   Объявляет — std::size_t s = impl_.wait_one( static_cast<long>(chrono::duration_cast< chrono::microseconds>(rel_time).count()), ec);
98   Вызывает asio::detail::throw_error(ec)
100   Если (s || impl_.stopped())
101     Возвращает s
103   Записывает в now значение Clock::now()
106 Возвращает 0
```

<a id="sym-2077694"></a>

## asio::io_context::reset

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 111 · function

```
void asio::io_context::reset()
```

Передаёт управление restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает restart()
```

<a id="sym-2077695"></a>

## asio::io_context::initiate_dispatch::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 119 · function

```
void asio::io_context::initiate_dispatch::operator ()(LegacyCompletionHandler && handler,io_context * self) const
```

AST с фрагментами · строки 119–148

```
124 Вызывает ASIO_LEGACY_COMPLETION_HANDLER_CHECK( LegacyCompletionHandler, handler)
125 Операция — type_check
127 Объявляет — detail::non_const_lvalue<LegacyCompletionHandler> handler2(handler);
128 Если (self->impl_.can_dispatch())
130   Объявляет — detail::fenced_block b(detail::fenced_block::full);
131   Вызывает static_cast<decay_t<LegacyCompletionHandler>&&>(handler2.value)()
133 Иначе
136   Операция — typedef detail::completion_handler< decay_t<LegacyCompletionHandler>, executor_type> op;
138   Объявляет — typename op::ptr p = { detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
140   Записывает в p.p значение new (p.v) op(handler2.value, self->get_executor())
142   Вызывает ASIO_HANDLER_CREATION((*self, *p.p, "io_context", self, 0, "dispatch"))
145   Вызывает self->impl_.do_dispatch(p.p)
146   Записывает в p.v значение p.p = 0
```

<a id="sym-2077696"></a>

## asio::io_context::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 152 · function

```
decltype(async_initiate<LegacyCompletionHandler,void ()> (declval<initiate_dispatch> (),handler,this)) asio::io_context::dispatch(LegacyCompletionHandler && handler)
```

AST · строки 152–159

```
157 Возвращает async_initiate<LegacyCompletionHandler, void ()>( initiate_dispatch(), handler, this)
```

<a id="sym-2077697"></a>

## asio::io_context::initiate_post::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 164 · function

```
void asio::io_context::initiate_post::operator ()(LegacyCompletionHandler && handler,io_context * self) const
```

AST с фрагментами · строки 164–189

```
169 Вызывает ASIO_LEGACY_COMPLETION_HANDLER_CHECK( LegacyCompletionHandler, handler)
170 Операция — type_check
172 Объявляет — detail::non_const_lvalue<LegacyCompletionHandler> handler2(handler);
174 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler2.value);
178 Операция — typedef detail::completion_handler< decay_t<LegacyCompletionHandler>, executor_type> op;
180 Объявляет — typename op::ptr p = { detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
182 Записывает в p.p значение new (p.v) op(handler2.value, self->get_executor())
184 Вызывает ASIO_HANDLER_CREATION((*self, *p.p, "io_context", self, 0, "post"))
187 Вызывает self->impl_.post_immediate_completion(p.p, is_continuation)
188 Записывает в p.v значение p.p = 0
```

<a id="sym-2077698"></a>

## asio::io_context::post

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 193 · function

```
decltype(async_initiate<LegacyCompletionHandler,void ()> (declval<initiate_post> (),handler,this)) asio::io_context::post(LegacyCompletionHandler && handler)
```

AST · строки 193–200

```
198 Возвращает async_initiate<LegacyCompletionHandler, void ()>( initiate_post(), handler, this)
```

<a id="sym-2077699"></a>

## asio::io_context::wrap

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 208 · function

```
unspecified asio::io_context::wrap(Handler handler)
```

AST · строки 208–211

```
210 Возвращает detail::wrapped_handler<io_context&, Handler>(*this, handler)
```

<a id="sym-2077700"></a>

## asio::io_context::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 217 · function

```
io_context::basic_executor_type<Allocator,Bits> & asio::io_context::basic_executor_type::operator =(const basic_executor_type & other)
```

Границы Ctags · строки 217–234

```
220 Если (this != &other)
222   Записывает в static_cast<Allocator&>(*this) значение static_cast<const Allocator&>(other)
223   Объявляет — io_context* old_io_context = context_ptr();
224   Записывает в target_ значение other.target_
225   Если (Bits & outstanding_work_tracked)
227     Если (context_ptr())
228       Вызывает context_ptr()->impl_.work_started()
229     Если (old_io_context)
230       Вызывает old_io_context->impl_.work_finished()
233 Возвращает *this
```

<a id="sym-2077701"></a>

## asio::io_context::basic_executor_type::operator =

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 238 · function

```
io_context::basic_executor_type<Allocator,Bits> & asio::io_context::basic_executor_type::operator =(basic_executor_type && other)
```

Границы Ctags · строки 238–254

```
241 Если (this != &other)
243   Записывает в static_cast<Allocator&>(*this) значение static_cast<Allocator&&>(other)
244   Объявляет — io_context* old_io_context = context_ptr();
245   Записывает в target_ значение other.target_
246   Если (Bits & outstanding_work_tracked)
248     Записывает в other.target_ значение 0
249     Если (old_io_context)
250       Вызывает old_io_context->impl_.work_finished()
253 Возвращает *this
```

<a id="sym-2077702"></a>

## asio::io_context::basic_executor_type::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 258 · function

```
bool asio::io_context::basic_executor_type::running_in_this_thread() const
```

Границы Ctags · строки 258–261

```
260 Возвращает context_ptr()->impl_.can_dispatch()
```

<a id="sym-2077703"></a>

## asio::io_context::basic_executor_type::execute

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 265 · function

```
void asio::io_context::basic_executor_type::execute(Function && f) const
```

Границы Ctags с фрагментами · строки 265–308

```
268 Операция — typedef decay_t<Function> function_type;
272 Если ((bits() & blocking_never) == 0 && context_ptr()->impl_.can_dispatch())
275   Объявляет — function_type tmp(static_cast<Function&&>(f));
277   Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
278     Защищённый блок — try
280       Операция — #endif // !defined(ASIO_NO_EXCEPTIONS)
281       Объявляет — detail::fenced_block b(detail::fenced_block::full);
282       Вызывает static_cast<function_type&&>(tmp)()
283       Завершает вызов без значения
284       Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
286       Обработчик исключения — catch (...)
288         Вызывает context_ptr()->impl_.capture_current_exception()
289         Завершает вызов без значения
295 Операция — typedef detail::executor_op<function_type, Allocator, detail::operation> op;
296 Объявляет — typename op::ptr p = { detail::addressof(static_cast<const Allocator&>(*this)), op::ptr::allocate(static_cast<const Allocator&>(*this)), 0 };
299 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), static_cast<const Allocator&>(*this))
302 Вызывает ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "execute"))
305 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, (bits() & relationship_continuation) != 0)
307 Записывает в p.v значение p.p = 0
```

<a id="sym-2077704"></a>

## asio::io_context::basic_executor_type::context

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 313 · function

```
io_context & asio::io_context::basic_executor_type::context() const
```

AST · строки 313–316

```
315 Возвращает *context_ptr()
```

<a id="sym-2077705"></a>

## asio::io_context::basic_executor_type::on_work_started

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 320 · function

```
void asio::io_context::basic_executor_type::on_work_started() const
```

Границы Ctags · строки 320–323

```
322 Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-2077706"></a>

## asio::io_context::basic_executor_type::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 327 · function

```
void asio::io_context::basic_executor_type::on_work_finished() const
```

Границы Ctags · строки 327–330

```
329 Вызывает context_ptr()->impl_.work_finished()
```

<a id="sym-2077707"></a>

## asio::io_context::basic_executor_type::dispatch

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 334 · function

```
void asio::io_context::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 334–361

```
337 Операция — typedef decay_t<Function> function_type;
340 Если (context_ptr()->impl_.can_dispatch())
343   Объявляет — function_type tmp(static_cast<Function&&>(f));
345   Объявляет — detail::fenced_block b(detail::fenced_block::full);
346   Вызывает static_cast<function_type&&>(tmp)()
347   Завершает вызов без значения
351 Операция — typedef detail::executor_op<function_type, OtherAllocator, detail::operation> op;
353 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
354 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
356 Вызывает ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "dispatch"))
359 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, false)
360 Записывает в p.v значение p.p = 0
```

<a id="sym-2077708"></a>

## asio::io_context::basic_executor_type::post

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 365 · function

```
void asio::io_context::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 365–379

```
369 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator, detail::operation> op;
371 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
372 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
374 Вызывает ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "post"))
377 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, false)
378 Записывает в p.v значение p.p = 0
```

<a id="sym-2077709"></a>

## asio::io_context::basic_executor_type::defer

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 383 · function

```
void asio::io_context::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 383–397

```
387 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator, detail::operation> op;
389 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
390 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
392 Вызывает ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "defer"))
395 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, true)
396 Записывает в p.v значение p.p = 0
```

<a id="sym-2077710"></a>

## asio::io_context::work::work

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 401 · function

```
asio::io_context::work::work(asio::io_context & io_context)
```

Передаёт управление io_context_impl_.work_started без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 401–405

```
404 Вызывает io_context_impl_.work_started()
```

<a id="sym-2077711"></a>

## asio::io_context::work::work

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 407 · function

```
asio::io_context::work::work(const work & other)
```

Передаёт управление io_context_impl_.work_started без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 407–411

```
410 Вызывает io_context_impl_.work_started()
```

<a id="sym-2077712"></a>

## asio::io_context::work::~work

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 413 · function

```
asio::io_context::work::~work()
```

Передаёт управление io_context_impl_.work_finished без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 413–416

```
415 Вызывает io_context_impl_.work_finished()
```

<a id="sym-2077713"></a>

## asio::io_context::work::get_io_context

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 418 · function

```
asio::io_context & asio::io_context::work::get_io_context()
```

Границы Ctags · строки 418–421

```
420 Возвращает static_cast<asio::io_context&>(io_context_impl_.context())
```

<a id="sym-2077714"></a>

## asio::io_context::service::get_io_context

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.hpp, строка 424 · function

```
asio::io_context & asio::io_context::service::get_io_context()
```

Границы Ctags · строки 424–427

```
426 Возвращает static_cast<asio::io_context&>(context())
```

<a id="sym-2077715"></a>

## asio::io_context::io_context

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 36 · function

```
asio::io_context::io_context()
```

AST · строки 36–40

```
37 Инициализирует — : impl_(add_impl(new impl_type(*this, ASIO_CONCURRENCY_HINT_DEFAULT, false)))
39 Пустое тело функции.
```

<a id="sym-2077716"></a>

## asio::io_context::io_context

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 42 · function

```
asio::io_context::io_context(int concurrency_hint)
```

AST · строки 42–46

```
43 Инициализирует — : impl_(add_impl(new impl_type(*this, concurrency_hint == 1 ? ASIO_CONCURRENCY_HINT_1 : concurrency_hint, false)))
45 Пустое тело функции.
```

<a id="sym-2077717"></a>

## asio::io_context::add_impl

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 48 · function

```
io_context::impl_type & asio::io_context::add_impl(io_context::impl_type * impl)
```

Границы Ctags · строки 48–53

```
50 Объявляет — asio::detail::scoped_ptr<impl_type> scoped_impl(impl);
51 Вызывает asio::add_service<impl_type>(*this, scoped_impl.get())
52 Возвращает *scoped_impl.release()
```

<a id="sym-2077718"></a>

## asio::io_context::~io_context

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 55 · function

```
asio::io_context::~io_context()
```

Передаёт управление shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает shutdown()
```

<a id="sym-2077719"></a>

## asio::io_context::run

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 60 · function

```
io_context::count_type asio::io_context::run()
```

AST · строки 60–66

```
62 Объявляет — asio::error_code ec;
63 Объявляет — count_type s = impl_.run(ec);
64 Вызывает asio::detail::throw_error(ec)
65 Возвращает s
```

<a id="sym-2077720"></a>

## asio::io_context::run

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 69 · function

```
io_context::count_type asio::io_context::run(asio::error_code & ec)
```

Возвращает результат impl_.run с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает impl_.run(ec)
```

<a id="sym-2077721"></a>

## asio::io_context::run_one

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 75 · function

```
io_context::count_type asio::io_context::run_one()
```

AST · строки 75–81

```
77 Объявляет — asio::error_code ec;
78 Объявляет — count_type s = impl_.run_one(ec);
79 Вызывает asio::detail::throw_error(ec)
80 Возвращает s
```

<a id="sym-2077722"></a>

## asio::io_context::run_one

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 84 · function

```
io_context::count_type asio::io_context::run_one(asio::error_code & ec)
```

Возвращает результат impl_.run_one с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает impl_.run_one(ec)
```

<a id="sym-2077723"></a>

## asio::io_context::poll

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 90 · function

```
io_context::count_type asio::io_context::poll()
```

AST · строки 90–96

```
92 Объявляет — asio::error_code ec;
93 Объявляет — count_type s = impl_.poll(ec);
94 Вызывает asio::detail::throw_error(ec)
95 Возвращает s
```

<a id="sym-2077724"></a>

## asio::io_context::poll

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 99 · function

```
io_context::count_type asio::io_context::poll(asio::error_code & ec)
```

Возвращает результат impl_.poll с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает impl_.poll(ec)
```

<a id="sym-2077725"></a>

## asio::io_context::poll_one

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 105 · function

```
io_context::count_type asio::io_context::poll_one()
```

AST · строки 105–111

```
107 Объявляет — asio::error_code ec;
108 Объявляет — count_type s = impl_.poll_one(ec);
109 Вызывает asio::detail::throw_error(ec)
110 Возвращает s
```

<a id="sym-2077726"></a>

## asio::io_context::poll_one

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 114 · function

```
io_context::count_type asio::io_context::poll_one(asio::error_code & ec)
```

Возвращает результат impl_.poll_one с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает impl_.poll_one(ec)
```

<a id="sym-2077727"></a>

## asio::io_context::stop

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 120 · function

```
void asio::io_context::stop()
```

Передаёт управление impl_.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает impl_.stop()
```

<a id="sym-2077728"></a>

## asio::io_context::stopped

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 125 · function

```
bool asio::io_context::stopped() const
```

Возвращает результат impl_.stopped без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает impl_.stopped()
```

<a id="sym-2077729"></a>

## asio::io_context::restart

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 130 · function

```
void asio::io_context::restart()
```

Передаёт управление impl_.restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает impl_.restart()
```

<a id="sym-2077730"></a>

## asio::io_context::service::service

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 135 · function

```
asio::io_context::service::service(asio::io_context & owner)
```

Границы Ctags · строки 135–138

```
137 Пустое тело функции.
```

<a id="sym-2077731"></a>

## asio::io_context::service::~service

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 140 · function

```
asio::io_context::service::~service()
```

Границы Ctags · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-2077732"></a>

## asio::io_context::service::shutdown

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 144 · function

```
void asio::io_context::service::shutdown()
```

Границы Ctags · строки 144–149

```
146 Ветка препроцессора — #if !defined(ASIO_NO_DEPRECATED)
147   Вызывает shutdown_service()
```

<a id="sym-2077733"></a>

## asio::io_context::service::shutdown_service

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 152 · function

```
void asio::io_context::service::shutdown_service()
```

Границы Ctags · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-2077734"></a>

## asio::io_context::service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 157 · function

```
void asio::io_context::service::notify_fork(io_context::fork_event ev)
```

Границы Ctags · строки 157–164

```
159 Ветка препроцессора — #if !defined(ASIO_NO_DEPRECATED)
160   Вызывает fork_service(ev)
161   Ветка препроцессора — #else // !defined(ASIO_NO_DEPRECATED)
162     Операция — (void)ev
```

<a id="sym-2077735"></a>

## asio::io_context::service::fork_service

Source/ThirdParty/asio/1.30.2/asio/impl/io_context.ipp, строка 167 · function

```
void asio::io_context::service::fork_service(io_context::fork_event)
```

Границы Ctags · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-2077736"></a>

## asio::multiple_exceptions::multiple_exceptions

Source/ThirdParty/asio/1.30.2/asio/impl/multiple_exceptions.ipp, строка 25 · function

```
asio::multiple_exceptions::multiple_exceptions(std::exception_ptr first)
```

AST · строки 25–29

```
27 Инициализирует — : first_(static_cast<std::exception_ptr&&>(first))
28 Пустое тело функции.
```

<a id="sym-2077737"></a>

## asio::multiple_exceptions::what

Source/ThirdParty/asio/1.30.2/asio/impl/multiple_exceptions.ipp, строка 31 · function

```
const char * asio::multiple_exceptions::what() const
```

AST · строки 31–34

```
33 Возвращает "multiple exceptions"
```

<a id="sym-2077738"></a>

## asio::multiple_exceptions::first_exception

Source/ThirdParty/asio/1.30.2/asio/impl/multiple_exceptions.ipp, строка 36 · function

```
std::exception_ptr asio::multiple_exceptions::first_exception() const
```

AST · строки 36–39

```
38 Возвращает first_
```

<a id="sym-2077739"></a>

## asio::detail::prepend_handler::prepend_handler

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 38 · function

```
asio::detail::prepend_handler::prepend_handler(H && handler,std::tuple<Values...> values)
```

AST · строки 38–42

```
39 Инициализирует — : handler_(static_cast<H&&>(handler)), values_(static_cast<std::tuple<Values...>&&>(values))
41 Пустое тело функции.
```

<a id="sym-2077740"></a>

## asio::detail::prepend_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 45 · function

```
void asio::detail::prepend_handler::operator ()(Args &&...args)
```

AST · строки 45–50

```
47 Вызывает this->invoke( index_sequence_for<Values...>{}, static_cast<Args&&>(args)...)
```

<a id="sym-2077741"></a>

## asio::detail::prepend_handler::invoke

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 53 · function

```
void asio::detail::prepend_handler::invoke(index_sequence<I...>,Args &&...args)
```

AST · строки 53–58

```
55 Вызывает static_cast<Handler&&>(handler_)( static_cast<Values&&>(std::get<I>(values_))..., static_cast<Args&&>(args)...)
```

<a id="sym-2077742"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 66 · function

```
bool asio::detail::asio_handler_is_continuation(prepend_handler<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–71

```
69 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077743"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 99 · function

```
asio::async_result::init_wrapper::init_wrapper(Initiation init)
```

AST · строки 99–102

```
100 Инициализирует — : initiation_(static_cast<Initiation&&>(init))
101 Пустое тело функции.
```

<a id="sym-2077744"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 105 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args)
```

AST · строки 105–113

```
108 Вызывает static_cast<Initiation&&>(initiation_)( detail::prepend_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-2077745"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 119 · function

```
decltype(async_initiate<CompletionToken,signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.token_,static_cast<std::tuple<Values...> &&> (token.values_),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 119–134

```
128 Возвращает async_initiate<CompletionToken, signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<std::tuple<Values...>&&>(token.values_), static_cast<Args&&>(args)...)
```

<a id="sym-2077746"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 143 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::prepend_handler<Handler,Values...> & h)
```

AST · строки 143–147

```
146 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077747"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/prepend.hpp, строка 149 · function

```
auto asio::associator::get(const detail::prepend_handler<Handler,Values...> & h,const DefaultCandidate & c)
```

AST · строки 149–154

```
153 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077748"></a>

## asio::detail::read_buffer_seq

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 42 · function

```
std::size_t asio::detail::read_buffer_seq(SyncReadStream & s,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 42–58

```
46 Записывает в ec значение asio::error_code()
47 Объявляет — asio::detail::consuming_buffers<mutable_buffer, MutableBufferSequence, MutableBufferIterator> tmp(buffers);
49 Цикл с условием — while (!tmp.empty())
51   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
53     Вызывает tmp.consume(s.read_some(tmp.prepare(max_size), ec))
54   Иначе
55     Выходит из ближайшего цикла или switch — break;
57 Возвращает tmp.total_consumed()
```

<a id="sym-2077749"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 63 · function

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 63–72

```
69 Возвращает detail::read_buffer_seq(s, buffers, asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-2077750"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 75 · function

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 75–84

```
80 Объявляет — asio::error_code ec;
81 Объявляет — std::size_t bytes_transferred = read(s, buffers, transfer_all(), ec);
82 Вызывает asio::detail::throw_error(ec, "read")
83 Возвращает bytes_transferred
```

<a id="sym-2077751"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 87 · function

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,asio::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 87–94

```
93 Возвращает read(s, buffers, transfer_all(), ec)
```

<a id="sym-2077752"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 98 · function

```
std::size_t asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 98–109

```
104 Объявляет — asio::error_code ec;
105 Объявляет — std::size_t bytes_transferred = read(s, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
107 Вызывает asio::detail::throw_error(ec, "read")
108 Возвращает bytes_transferred
```

<a id="sym-2077753"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 115 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 115–147

```
125 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
128 Записывает в ec значение asio::error_code()
129 Объявляет — std::size_t total_transferred = 0;
130 Объявляет — std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, total_transferred));
132 Объявляет — std::size_t bytes_available = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()));
135 Цикл с условием — while (bytes_available > 0)
137   Объявляет — std::size_t bytes_transferred = s.read_some(b.prepare(bytes_available), ec);
138   Вызывает b.commit(bytes_transferred)
139   Обновляет total_transferred операцией += с bytes_transferred
140   Записывает в max_size значение detail::adapt_completion_condition_result( completion_condition(ec, total_transferred))
142   Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()))
146 Возвращает total_transferred
```

<a id="sym-2077754"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 150 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 150–164

```
159 Объявляет — asio::error_code ec;
160 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec);
162 Вызывает asio::detail::throw_error(ec, "read")
163 Возвращает bytes_transferred
```

<a id="sym-2077755"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 167 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 167–179

```
177 Возвращает read(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec)
```

<a id="sym-2077756"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 183 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 183–199

```
193 Объявляет — asio::error_code ec;
194 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
197 Вызывает asio::detail::throw_error(ec, "read")
198 Возвращает bytes_transferred
```

<a id="sym-2077757"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 206 · function

```
std::size_t asio::read(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 206–212

```
210 Возвращает read(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-2077758"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 215 · function

```
std::size_t asio::read(SyncReadStream & s,asio::basic_streambuf<Allocator> & b)
```

AST · строки 215–219

```
218 Возвращает read(s, basic_streambuf_ref<Allocator>(b))
```

<a id="sym-2077759"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 222 · function

```
std::size_t asio::read(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,asio::error_code & ec)
```

AST · строки 222–227

```
226 Возвращает read(s, basic_streambuf_ref<Allocator>(b), ec)
```

<a id="sym-2077760"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 231 · function

```
std::size_t asio::read(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

AST · строки 231–237

```
235 Возвращает read(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077761"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 245 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 245–275

```
251 Объявляет — DynamicBuffer_v2& b = buffers;
253 Записывает в ec значение asio::error_code()
254 Объявляет — std::size_t total_transferred = 0;
255 Объявляет — std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, total_transferred));
257 Объявляет — std::size_t bytes_available = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()));
260 Цикл с условием — while (bytes_available > 0)
262   Объявляет — std::size_t pos = b.size();
263   Вызывает b.grow(bytes_available)
264   Объявляет — std::size_t bytes_transferred = s.read_some( b.data(pos, bytes_available), ec);
266   Вызывает b.shrink(bytes_available - bytes_transferred)
267   Обновляет total_transferred операцией += с bytes_transferred
268   Записывает в max_size значение detail::adapt_completion_condition_result( completion_condition(ec, total_transferred))
270   Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()))
274 Возвращает total_transferred
```

<a id="sym-2077762"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 278 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 278–288

```
283 Объявляет — asio::error_code ec;
284 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec);
286 Вызывает asio::detail::throw_error(ec, "read")
287 Возвращает bytes_transferred
```

<a id="sym-2077763"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 291 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 291–299

```
297 Возвращает read(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec)
```

<a id="sym-2077764"></a>

## asio::read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 303 · function

```
std::size_t asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 303–315

```
309 Объявляет — asio::error_code ec;
310 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
313 Вызывает asio::detail::throw_error(ec, "read")
314 Возвращает bytes_transferred
```

<a id="sym-2077765"></a>

## asio::detail::read_op::read_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 327 · function

```
asio::detail::read_op::read_op(AsyncReadStream & stream,const MutableBufferSequence & buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 327–337

```
329 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(buffers), start_(0), handler_(static_cast<ReadHandler&&>(handler))
336 Пустое тело функции.
```

<a id="sym-2077766"></a>

## asio::detail::read_op::read_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 339 · function

```
asio::detail::read_op::read_op(const read_op & other)
```

AST · строки 339–347

```
340 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
346 Пустое тело функции.
```

<a id="sym-2077767"></a>

## asio::detail::read_op::read_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 349 · function

```
asio::detail::read_op::read_op(read_op && other)
```

AST · строки 349–359

```
350 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<ReadHandler&&>(other.handler_))
358 Пустое тело функции.
```

<a id="sym-2077768"></a>

## asio::detail::read_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 361 · function

```
void asio::detail::read_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 361–394

```
364 Объявляет — std::size_t max_size;
365 Выбор ветви — switch (start_ = start)
367   Ветка 1
368     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
369     Цикл — for (;;)
372       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read"))
373       Вызывает stream_.async_read_some(buffers_.prepare(max_size), static_cast<read_op&&>(*this))
376       Завершает вызов без значения
376       Ветка default
377         Вызывает buffers_.consume(bytes_transferred)
378         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
379           Выходит из ближайшего цикла или switch — break;
380         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
381         Если (max_size == 0)
382           Выходит из ближайшего цикла или switch — break;
383         Если (this->cancelled() != cancellation_type::none)
385           Записывает в ec значение error::operation_aborted
386           Выходит из ближайшего цикла или switch — break;
390     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-2077769"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 409 · function

```
bool asio::detail::asio_handler_is_continuation(read_op<AsyncReadStream,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 409–416

```
413 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077770"></a>

## asio::detail::start_read_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 421 · function

```
void asio::detail::start_read_op(AsyncReadStream & stream,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 421–429

```
425 Вызывает read_op<AsyncReadStream, MutableBufferSequence, MutableBufferIterator, CompletionCondition, ReadHandler>( stream, buffers, completion_condition, handler)( asio::error_code(), 0, 1)
```

<a id="sym-2077771"></a>

## asio::detail::initiate_async_read::initiate_async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 437 · function

```
asio::detail::initiate_async_read::initiate_async_read(AsyncReadStream & stream)
```

AST · строки 437–440

```
438 Инициализирует — : stream_(stream)
439 Пустое тело функции.
```

<a id="sym-2077772"></a>

## asio::detail::initiate_async_read::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 442 · function

```
executor_type asio::detail::initiate_async_read::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает stream_.get_executor()
```

<a id="sym-2077773"></a>

## asio::detail::initiate_async_read::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 449 · function

```
void asio::detail::initiate_async_read::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 449–462

```
455 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
455 Операция — type_check
457 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
458 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
459 Вызывает start_read_op(stream_, buffers, asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-2077774"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 481 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_op<AsyncReadStream,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h)
```

AST · строки 481–486

```
485 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077775"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 488 · function

```
auto asio::associator::get(const detail::read_op<AsyncReadStream,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 488–495

```
494 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077776"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 504 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read<AsyncReadStream>> (),token,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,ReadToken && token,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 504–519

```
515 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read<AsyncReadStream>(s), token, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077777"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 524 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read<AsyncReadStream>> (),token,buffers,transfer_all ())) asio::async_read(AsyncReadStream & s,const MutableBufferSequence & buffers,ReadToken && token,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 524–539

```
535 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read<AsyncReadStream>(s), token, buffers, transfer_all())
```

<a id="sym-2077778"></a>

## asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 553 · function

```
asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op(AsyncReadStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 553–565

```
556 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), start_(0), total_transferred_(0), handler_(static_cast<ReadHandler&&>(handler))
564 Пустое тело функции.
```

<a id="sym-2077779"></a>

## asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 567 · function

```
asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op(const read_dynbuf_v1_op & other)
```

AST · строки 567–576

```
568 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), total_transferred_(other.total_transferred_), handler_(other.handler_)
575 Пустое тело функции.
```

<a id="sym-2077780"></a>

## asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 578 · function

```
asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op(read_dynbuf_v1_op && other)
```

AST · строки 578–589

```
579 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), start_(other.start_), total_transferred_(other.total_transferred_), handler_(static_cast<ReadHandler&&>(other.handler_))
588 Пустое тело функции.
```

<a id="sym-2077781"></a>

## asio::detail::read_dynbuf_v1_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 591 · function

```
void asio::detail::read_dynbuf_v1_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 591–633

```
594 Объявляет — std::size_t max_size, bytes_available;
595 Выбор ветви — switch (start_ = start)
597   Ветка 1
598     Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
599     Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
604     Цикл — for (;;)
607       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read"))
608       Вызывает stream_.async_read_some(buffers_.prepare(bytes_available), static_cast<read_dynbuf_v1_op&&>(*this))
611       Завершает вызов без значения
611       Ветка default
612         Обновляет total_transferred_ операцией += с bytes_transferred
613         Вызывает buffers_.commit(bytes_transferred)
614         Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
615         Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
620         Если ((!ec && bytes_transferred == 0) || bytes_available == 0)
621           Выходит из ближайшего цикла или switch — break;
622         Если (this->cancelled() != cancellation_type::none)
624           Записывает в ec значение error::operation_aborted
625           Выходит из ближайшего цикла или switch — break;
629     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(total_transferred_))
```

<a id="sym-2077782"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 645 · function

```
bool asio::detail::asio_handler_is_continuation(read_dynbuf_v1_op<AsyncReadStream,DynamicBuffer_v1,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 645–652

```
649 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077783"></a>

## asio::detail::initiate_async_read_dynbuf_v1::initiate_async_read_dynbuf_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 660 · function

```
asio::detail::initiate_async_read_dynbuf_v1::initiate_async_read_dynbuf_v1(AsyncReadStream & stream)
```

AST · строки 660–663

```
661 Инициализирует — : stream_(stream)
662 Пустое тело функции.
```

<a id="sym-2077784"></a>

## asio::detail::initiate_async_read_dynbuf_v1::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 665 · function

```
executor_type asio::detail::initiate_async_read_dynbuf_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает stream_.get_executor()
```

<a id="sym-2077785"></a>

## asio::detail::initiate_async_read_dynbuf_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 672 · function

```
void asio::detail::initiate_async_read_dynbuf_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 672–687

```
678 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
678 Операция — type_check
680 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
681 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
682 Вызывает read_dynbuf_v1_op<AsyncReadStream, decay_t<DynamicBuffer_v1>, CompletionCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), completion_cond2.value, handler2.value)( asio::error_code(), 0, 1)
```

<a id="sym-2077786"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 706 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_dynbuf_v1_op<AsyncReadStream,DynamicBuffer_v1,CompletionCondition,ReadHandler> & h)
```

AST · строки 706–711

```
710 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077787"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 713 · function

```
auto asio::associator::get(const detail::read_dynbuf_v1_op<AsyncReadStream,DynamicBuffer_v1,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 713–720

```
719 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077788"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 728 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),transfer_all ())) asio::async_read(AsyncReadStream & s,DynamicBuffer_v1 && buffers,ReadToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 728–746

```
742 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all())
```

<a id="sym-2077789"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 752 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,ReadToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 752–772

```
767 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077790"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 780 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),transfer_all ())) asio::async_read(AsyncReadStream & s,basic_streambuf<Allocator> & b,ReadToken && token)
```

AST · строки 780–792

```
788 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), transfer_all())
```

<a id="sym-2077791"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 798 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,ReadToken && token)
```

AST · строки 798–812

```
807 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077792"></a>

## asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 828 · function

```
asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op(AsyncReadStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 828–841

```
831 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), start_(0), total_transferred_(0), bytes_available_(0), handler_(static_cast<ReadHandler&&>(handler))
840 Пустое тело функции.
```

<a id="sym-2077793"></a>

## asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 843 · function

```
asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op(const read_dynbuf_v2_op & other)
```

AST · строки 843–853

```
844 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), total_transferred_(other.total_transferred_), bytes_available_(other.bytes_available_), handler_(other.handler_)
852 Пустое тело функции.
```

<a id="sym-2077794"></a>

## asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 855 · function

```
asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op(read_dynbuf_v2_op && other)
```

AST · строки 855–867

```
856 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), start_(other.start_), total_transferred_(other.total_transferred_), bytes_available_(other.bytes_available_), handler_(static_cast<ReadHandler&&>(other.handler_))
866 Пустое тело функции.
```

<a id="sym-2077795"></a>

## asio::detail::read_dynbuf_v2_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 869 · function

```
void asio::detail::read_dynbuf_v2_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 869–913

```
872 Объявляет — std::size_t max_size, pos;
873 Выбор ветви — switch (start_ = start)
875   Ветка 1
876     Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
877     Записывает в bytes_available_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
882     Цикл — for (;;)
884       Записывает в pos значение buffers_.size()
885       Вызывает buffers_.grow(bytes_available_)
887       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read"))
888       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_available_), static_cast<read_dynbuf_v2_op&&>(*this))
891       Завершает вызов без значения
891       Ветка default
892         Обновляет total_transferred_ операцией += с bytes_transferred
893         Вызывает buffers_.shrink(bytes_available_ - bytes_transferred)
894         Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
895         Записывает в bytes_available_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
900         Если ((!ec && bytes_transferred == 0) || bytes_available_ == 0)
901           Выходит из ближайшего цикла или switch — break;
902         Если (this->cancelled() != cancellation_type::none)
904           Записывает в ec значение error::operation_aborted
905           Выходит из ближайшего цикла или switch — break;
909     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(total_transferred_))
```

<a id="sym-2077796"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 926 · function

```
bool asio::detail::asio_handler_is_continuation(read_dynbuf_v2_op<AsyncReadStream,DynamicBuffer_v2,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 926–933

```
930 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077797"></a>

## asio::detail::initiate_async_read_dynbuf_v2::initiate_async_read_dynbuf_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 941 · function

```
asio::detail::initiate_async_read_dynbuf_v2::initiate_async_read_dynbuf_v2(AsyncReadStream & stream)
```

AST · строки 941–944

```
942 Инициализирует — : stream_(stream)
943 Пустое тело функции.
```

<a id="sym-2077798"></a>

## asio::detail::initiate_async_read_dynbuf_v2::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 946 · function

```
executor_type asio::detail::initiate_async_read_dynbuf_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает stream_.get_executor()
```

<a id="sym-2077799"></a>

## asio::detail::initiate_async_read_dynbuf_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 953 · function

```
void asio::detail::initiate_async_read_dynbuf_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 953–968

```
959 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
959 Операция — type_check
961 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
962 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
963 Вызывает read_dynbuf_v2_op<AsyncReadStream, decay_t<DynamicBuffer_v2>, CompletionCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), completion_cond2.value, handler2.value)( asio::error_code(), 0, 1)
```

<a id="sym-2077800"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 987 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_dynbuf_v2_op<AsyncReadStream,DynamicBuffer_v2,CompletionCondition,ReadHandler> & h)
```

AST · строки 987–992

```
991 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077801"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 994 · function

```
auto asio::associator::get(const detail::read_dynbuf_v2_op<AsyncReadStream,DynamicBuffer_v2,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 994–1001

```
1000 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077802"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 1009 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),transfer_all ())) asio::async_read(AsyncReadStream & s,DynamicBuffer_v2 buffers,ReadToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 1009–1024

```
1020 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all())
```

<a id="sym-2077803"></a>

## asio::async_read

Source/ThirdParty/asio/1.30.2/asio/impl/read.hpp, строка 1030 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_dynbuf_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) asio::async_read(AsyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,ReadToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 1030–1047

```
1042 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_dynbuf_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077804"></a>

## asio::detail::read_at_buffer_sequence

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 42 · function

```
std::size_t asio::detail::read_at_buffer_sequence(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 42–62

```
47 Записывает в ec значение asio::error_code()
48 Объявляет — asio::detail::consuming_buffers<mutable_buffer, MutableBufferSequence, MutableBufferIterator> tmp(buffers);
50 Цикл с условием — while (!tmp.empty())
52   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
55     Вызывает tmp.consume(d.read_some_at(offset + tmp.total_consumed(), tmp.prepare(max_size), ec))
58   Иначе
59     Выходит из ближайшего цикла или switch — break;
61 Возвращает tmp.total_consumed()
```

<a id="sym-2077805"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 67 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 67–74

```
71 Возвращает detail::read_at_buffer_sequence(d, offset, buffers, asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-2077806"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 77 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers)
```

AST · строки 77–85

```
80 Объявляет — asio::error_code ec;
81 Объявляет — std::size_t bytes_transferred = read_at( d, offset, buffers, transfer_all(), ec);
83 Вызывает asio::detail::throw_error(ec, "read_at")
84 Возвращает bytes_transferred
```

<a id="sym-2077807"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 88 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 88–93

```
92 Возвращает read_at(d, offset, buffers, transfer_all(), ec)
```

<a id="sym-2077808"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 97 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition)
```

AST · строки 97–106

```
101 Объявляет — asio::error_code ec;
102 Объявляет — std::size_t bytes_transferred = read_at(d, offset, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
104 Вызывает asio::detail::throw_error(ec, "read_at")
105 Возвращает bytes_transferred
```

<a id="sym-2077809"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 113 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,asio::error_code & ec)
```

AST · строки 113–133

```
117 Записывает в ec значение asio::error_code()
118 Объявляет — std::size_t total_transferred = 0;
119 Объявляет — std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, total_transferred));
121 Объявляет — std::size_t bytes_available = read_size_helper(b, max_size);
122 Цикл с условием — while (bytes_available > 0)
124   Объявляет — std::size_t bytes_transferred = d.read_some_at( offset + total_transferred, b.prepare(bytes_available), ec);
126   Вызывает b.commit(bytes_transferred)
127   Обновляет total_transferred операцией += с bytes_transferred
128   Записывает в max_size значение detail::adapt_completion_condition_result( completion_condition(ec, total_transferred))
130   Записывает в bytes_available значение read_size_helper(b, max_size)
132 Возвращает total_transferred
```

<a id="sym-2077810"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 136 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b)
```

AST · строки 136–144

```
139 Объявляет — asio::error_code ec;
140 Объявляет — std::size_t bytes_transferred = read_at( d, offset, b, transfer_all(), ec);
142 Вызывает asio::detail::throw_error(ec, "read_at")
143 Возвращает bytes_transferred
```

<a id="sym-2077811"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 147 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,asio::error_code & ec)
```

AST · строки 147–152

```
151 Возвращает read_at(d, offset, b, transfer_all(), ec)
```

<a id="sym-2077812"></a>

## asio::read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 156 · function

```
std::size_t asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition)
```

AST · строки 156–165

```
160 Объявляет — asio::error_code ec;
161 Объявляет — std::size_t bytes_transferred = read_at(d, offset, b, static_cast<CompletionCondition&&>(completion_condition), ec);
163 Вызывает asio::detail::throw_error(ec, "read_at")
164 Возвращает bytes_transferred
```

<a id="sym-2077813"></a>

## asio::detail::read_at_op::read_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 180 · function

```
asio::detail::read_at_op::read_at_op(AsyncRandomAccessReadDevice & device,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 180–192

```
183 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), device_(device), offset_(offset), buffers_(buffers), start_(0), handler_(static_cast<ReadHandler&&>(handler))
191 Пустое тело функции.
```

<a id="sym-2077814"></a>

## asio::detail::read_at_op::read_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 194 · function

```
asio::detail::read_at_op::read_at_op(const read_at_op & other)
```

AST · строки 194–203

```
195 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), device_(other.device_), offset_(other.offset_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
202 Пустое тело функции.
```

<a id="sym-2077815"></a>

## asio::detail::read_at_op::read_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 205 · function

```
asio::detail::read_at_op::read_at_op(read_at_op && other)
```

AST · строки 205–216

```
206 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), device_(other.device_), offset_(other.offset_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<ReadHandler&&>(other.handler_))
215 Пустое тело функции.
```

<a id="sym-2077816"></a>

## asio::detail::read_at_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 218 · function

```
void asio::detail::read_at_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 218–252

```
221 Объявляет — std::size_t max_size;
222 Выбор ветви — switch (start_ = start)
224   Ветка 1
225     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
226     Цикл — for (;;)
229       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read_at"))
230       Вызывает device_.async_read_some_at( offset_ + buffers_.total_consumed(), buffers_.prepare(max_size), static_cast<read_at_op&&>(*this))
234       Завершает вызов без значения
234       Ветка default
235         Вызывает buffers_.consume(bytes_transferred)
236         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
237           Выходит из ближайшего цикла или switch — break;
238         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
239         Если (max_size == 0)
240           Выходит из ближайшего цикла или switch — break;
241         Если (this->cancelled() != cancellation_type::none)
243           Записывает в ec значение asio::error::operation_aborted
244           Выходит из ближайшего цикла или switch — break;
248     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-2077817"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 268 · function

```
bool asio::detail::asio_handler_is_continuation(read_at_op<AsyncRandomAccessReadDevice,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 268–275

```
272 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077818"></a>

## asio::detail::start_read_at_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 280 · function

```
void asio::detail::start_read_at_op(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 280–289

```
285 Вызывает detail::read_at_op<AsyncRandomAccessReadDevice, MutableBufferSequence, MutableBufferIterator, CompletionCondition, ReadHandler>( d, offset, buffers, completion_condition, handler)( asio::error_code(), 0, 1)
```

<a id="sym-2077819"></a>

## asio::detail::initiate_async_read_at::initiate_async_read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 297 · function

```
asio::detail::initiate_async_read_at::initiate_async_read_at(AsyncRandomAccessReadDevice & device)
```

AST · строки 297–300

```
298 Инициализирует — : device_(device)
299 Пустое тело функции.
```

<a id="sym-2077820"></a>

## asio::detail::initiate_async_read_at::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 302 · function

```
executor_type asio::detail::initiate_async_read_at::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает device_.get_executor()
```

<a id="sym-2077821"></a>

## asio::detail::initiate_async_read_at::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 309 · function

```
void asio::detail::initiate_async_read_at::operator ()(ReadHandler && handler,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 309–322

```
315 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
315 Операция — type_check
317 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
318 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
319 Вызывает start_read_at_op(device_, offset, buffers, asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-2077822"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 341 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_at_op<AsyncRandomAccessReadDevice,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h)
```

AST · строки 341–347

```
346 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077823"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 349 · function

```
auto asio::associator::get(const detail::read_at_op<AsyncRandomAccessReadDevice,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 349–357

```
356 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077824"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 366 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at<AsyncRandomAccessReadDevice>> (),token,offset,buffers,static_cast<CompletionCondition &&> (completion_condition))) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,ReadToken && token)
```

AST · строки 366–381

```
376 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_at<AsyncRandomAccessReadDevice>(d), token, offset, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077825"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 386 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at<AsyncRandomAccessReadDevice>> (),token,offset,buffers,transfer_all ())) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,ReadToken && token)
```

AST · строки 386–398

```
394 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_at<AsyncRandomAccessReadDevice>(d), token, offset, buffers, transfer_all())
```

<a id="sym-2077826"></a>

## asio::detail::read_at_streambuf_op::read_at_streambuf_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 412 · function

```
asio::detail::read_at_streambuf_op::read_at_streambuf_op(AsyncRandomAccessReadDevice & device,uint64_t offset,basic_streambuf<Allocator> & streambuf,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 412–425

```
415 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), device_(device), offset_(offset), streambuf_(streambuf), start_(0), total_transferred_(0), handler_(static_cast<ReadHandler&&>(handler))
424 Пустое тело функции.
```

<a id="sym-2077827"></a>

## asio::detail::read_at_streambuf_op::read_at_streambuf_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 427 · function

```
asio::detail::read_at_streambuf_op::read_at_streambuf_op(const read_at_streambuf_op & other)
```

AST · строки 427–437

```
428 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), device_(other.device_), offset_(other.offset_), streambuf_(other.streambuf_), start_(other.start_), total_transferred_(other.total_transferred_), handler_(other.handler_)
436 Пустое тело функции.
```

<a id="sym-2077828"></a>

## asio::detail::read_at_streambuf_op::read_at_streambuf_op

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 439 · function

```
asio::detail::read_at_streambuf_op::read_at_streambuf_op(read_at_streambuf_op && other)
```

AST · строки 439–451

```
440 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), device_(other.device_), offset_(other.offset_), streambuf_(other.streambuf_), start_(other.start_), total_transferred_(other.total_transferred_), handler_(static_cast<ReadHandler&&>(other.handler_))
450 Пустое тело функции.
```

<a id="sym-2077829"></a>

## asio::detail::read_at_streambuf_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 453 · function

```
void asio::detail::read_at_streambuf_op::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 453–488

```
456 Объявляет — std::size_t max_size, bytes_available;
457 Выбор ветви — switch (start_ = start)
459   Ветка 1
460     Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
461     Записывает в bytes_available значение read_size_helper(streambuf_, max_size)
462     Цикл — for (;;)
465       Вызывает ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read_at"))
466       Вызывает device_.async_read_some_at(offset_ + total_transferred_, streambuf_.prepare(bytes_available), static_cast<read_at_streambuf_op&&>(*this))
470       Завершает вызов без значения
470       Ветка default
471         Обновляет total_transferred_ операцией += с bytes_transferred
472         Вызывает streambuf_.commit(bytes_transferred)
473         Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
474         Записывает в bytes_available значение read_size_helper(streambuf_, max_size)
475         Если ((!ec && bytes_transferred == 0) || bytes_available == 0)
476           Выходит из ближайшего цикла или switch — break;
477         Если (this->cancelled() != cancellation_type::none)
479           Записывает в ec значение asio::error::operation_aborted
480           Выходит из ближайшего цикла или switch — break;
484     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const asio::error_code&>(ec), static_cast<const std::size_t&>(total_transferred_))
```

<a id="sym-2077830"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 501 · function

```
bool asio::detail::asio_handler_is_continuation(read_at_streambuf_op<AsyncRandomAccessReadDevice,Allocator,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 501–508

```
505 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077831"></a>

## asio::detail::initiate_async_read_at_streambuf::initiate_async_read_at_streambuf

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 516 · function

```
asio::detail::initiate_async_read_at_streambuf::initiate_async_read_at_streambuf(AsyncRandomAccessReadDevice & device)
```

AST · строки 516–520

```
518 Инициализирует — : device_(device)
519 Пустое тело функции.
```

<a id="sym-2077832"></a>

## asio::detail::initiate_async_read_at_streambuf::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 522 · function

```
executor_type asio::detail::initiate_async_read_at_streambuf::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает device_.get_executor()
```

<a id="sym-2077833"></a>

## asio::detail::initiate_async_read_at_streambuf::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 529 · function

```
void asio::detail::initiate_async_read_at_streambuf::operator ()(ReadHandler && handler,uint64_t offset,basic_streambuf<Allocator> * b,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 529–543

```
535 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
535 Операция — type_check
537 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
538 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
539 Вызывает read_at_streambuf_op<AsyncRandomAccessReadDevice, Allocator, CompletionCondition, decay_t<ReadHandler>>( device_, offset, *b, completion_cond2.value, handler2.value)( asio::error_code(), 0, 1)
```

<a id="sym-2077834"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 562 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_at_streambuf_op<AsyncRandomAccessReadDevice,Executor,CompletionCondition,ReadHandler> & h)
```

AST · строки 562–567

```
566 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077835"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 569 · function

```
auto asio::associator::get(const detail::read_at_streambuf_op<AsyncRandomAccessReadDevice,Executor,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 569–576

```
575 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077836"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 585 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>> (),token,offset,& b,static_cast<CompletionCondition &&> (completion_condition))) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,ReadToken && token)
```

AST · строки 585–601

```
596 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>(d), token, offset, &b, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-2077837"></a>

## asio::async_read_at

Source/ThirdParty/asio/1.30.2/asio/impl/read_at.hpp, строка 606 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>> (),token,offset,& b,transfer_all ())) asio::async_read_at(AsyncRandomAccessReadDevice & d,uint64_t offset,asio::basic_streambuf<Allocator> & b,ReadToken && token)
```

AST · строки 606–619

```
615 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_at_streambuf<AsyncRandomAccessReadDevice>(d), token, offset, &b, transfer_all())
```

<a id="sym-2077838"></a>

## asio::detail::partial_search

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 47 · function

```
std::pair<Iterator1,bool> asio::detail::partial_search(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator2 last2)
```

AST · строки 47–70

```
50 Цикл — for (Iterator1 iter1 = first1; iter1 != last1; ++iter1)
52   Объявляет — Iterator1 test_iter1 = iter1;
53   Объявляет — Iterator2 test_iter2 = first2;
54   Цикл — for (;; ++test_iter1, ++test_iter2)
56     Если (test_iter2 == last2)
57       Возвращает std::make_pair(iter1, true)
58     Если (test_iter1 == last1)
60       Если (test_iter2 != first2)
61         Возвращает std::make_pair(iter1, false)
62       Иначе
63         Выходит из ближайшего цикла или switch — break;
65     Если (*test_iter1 != *test_iter2)
66       Выходит из ближайшего цикла или switch — break;
69 Возвращает std::make_pair(last1, false)
```

<a id="sym-2077839"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 76 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 76–90

```
85 Объявляет — asio::error_code ec;
86 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), delim, ec);
88 Вызывает asio::detail::throw_error(ec, "read_until")
89 Возвращает bytes_transferred
```

<a id="sym-2077840"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 93 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 93–146

```
103 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
106 Объявляет — std::size_t search_position = 0;
107 Цикл — for (;;)
110   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
111   Операция — typedef buffers_iterator<buffers_type> iterator;
112   Объявляет — buffers_type data_buffers = b.data();
113   Объявляет — iterator begin = iterator::begin(data_buffers);
114   Объявляет — iterator start_pos = begin + search_position;
115   Объявляет — iterator end = iterator::end(data_buffers);
118   Объявляет — iterator iter = std::find(start_pos, end, delim);
119   Если (iter != end)
122     Записывает в ec значение asio::error_code()
123     Возвращает iter - begin + 1
125   Иначе
128     Записывает в search_position значение end - begin
132   Если (b.size() == b.max_size())
134     Записывает в ec значение error::not_found
135     Возвращает 0
139   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
142   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
143   Если (ec)
144     Возвращает 0
```

<a id="sym-2077841"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 149 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 149–164

```
159 Объявляет — asio::error_code ec;
160 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), delim, ec);
162 Вызывает asio::detail::throw_error(ec, "read_until")
163 Возвращает bytes_transferred
```

<a id="sym-2077842"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 167 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,ASIO_STRING_VIEW_PARAM delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 167–229

```
177 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
180 Объявляет — std::size_t search_position = 0;
181 Цикл — for (;;)
184   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
185   Операция — typedef buffers_iterator<buffers_type> iterator;
186   Объявляет — buffers_type data_buffers = b.data();
187   Объявляет — iterator begin = iterator::begin(data_buffers);
188   Объявляет — iterator start_pos = begin + search_position;
189   Объявляет — iterator end = iterator::end(data_buffers);
192   Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim.begin(), delim.end());
194   Если (result.first != end)
196     Если (result.second)
199       Записывает в ec значение asio::error_code()
200       Возвращает result.first - begin + delim.length()
202     Иначе
205       Записывает в search_position значение result.first - begin
208   Иначе
211     Записывает в search_position значение end - begin
215   Если (b.size() == b.max_size())
217     Записывает в ec значение error::not_found
218     Возвращает 0
222   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
225   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
226   Если (ec)
227     Возвращает 0
```

<a id="sym-2077843"></a>

## asio::detail::regex_match_flags::operator T

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 239 · function

```
asio::detail::regex_match_flags::operator T() const
```

Границы Ctags · строки 239–242

```
241 Возвращает T::match_default | T::match_partial
```

<a id="sym-2077844"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 248 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 248–262

```
257 Объявляет — asio::error_code ec;
258 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), expr, ec);
260 Вызывает asio::detail::throw_error(ec, "read_until")
261 Возвращает bytes_transferred
```

<a id="sym-2077845"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 265 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,asio::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 265–328

```
274 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
277 Объявляет — std::size_t search_position = 0;
278 Цикл — for (;;)
281   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
282   Операция — typedef buffers_iterator<buffers_type> iterator;
283   Объявляет — buffers_type data_buffers = b.data();
284   Объявляет — iterator begin = iterator::begin(data_buffers);
285   Объявляет — iterator start_pos = begin + search_position;
286   Объявляет — iterator end = iterator::end(data_buffers);
289   Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
292   Если (regex_search(start_pos, end, match_results, expr, detail::regex_match_flags()))
295     Если (match_results[0].matched)
298       Записывает в ec значение asio::error_code()
299       Возвращает match_results[0].second - begin
301     Иначе
304       Записывает в search_position значение match_results[0].first - begin
307   Иначе
310     Записывает в search_position значение end - begin
314   Если (b.size() == b.max_size())
316     Записывает в ec значение error::not_found
317     Возвращает 0
321   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
324   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
325   Если (ec)
326     Возвращает 0
```

<a id="sym-2077846"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 334 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 334–353

```
347 Объявляет — asio::error_code ec;
348 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), match_condition, ec);
351 Вызывает asio::detail::throw_error(ec, "read_until")
352 Возвращает bytes_transferred
```

<a id="sym-2077847"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 357 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,asio::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 357–418

```
370 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
373 Объявляет — std::size_t search_position = 0;
374 Цикл — for (;;)
377   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
378   Операция — typedef buffers_iterator<buffers_type> iterator;
379   Объявляет — buffers_type data_buffers = b.data();
380   Объявляет — iterator begin = iterator::begin(data_buffers);
381   Объявляет — iterator start_pos = begin + search_position;
382   Объявляет — iterator end = iterator::end(data_buffers);
385   Объявляет — std::pair<iterator, bool> result = match_condition(start_pos, end);
386   Если (result.second)
389     Записывает в ec значение asio::error_code()
390     Возвращает result.first - begin
392   Иначе
392     Если (result.first != end)
395       Записывает в search_position значение result.first - begin
397     Иначе
400       Записывает в search_position значение end - begin
404   Если (b.size() == b.max_size())
406     Записывает в ec значение error::not_found
407     Возвращает 0
411   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
414   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
415   Если (ec)
416     Возвращает 0
```

<a id="sym-2077848"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 423 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,char delim)
```

AST · строки 423–427

```
426 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim)
```

<a id="sym-2077849"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 430 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,char delim,asio::error_code & ec)
```

AST · строки 430–435

```
434 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim, ec)
```

<a id="sym-2077850"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 438 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,ASIO_STRING_VIEW_PARAM delim)
```

AST · строки 438–443

```
442 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim)
```

<a id="sym-2077851"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 446 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,ASIO_STRING_VIEW_PARAM delim,asio::error_code & ec)
```

AST · строки 446–451

```
450 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim, ec)
```

<a id="sym-2077852"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 456 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr)
```

AST · строки 456–461

```
460 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), expr)
```

<a id="sym-2077853"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 464 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,asio::error_code & ec)
```

AST · строки 464–470

```
469 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), expr, ec)
```

<a id="sym-2077854"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 475 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>)
```

AST · строки 475–480

```
479 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), match_condition)
```

<a id="sym-2077855"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 483 · function

```
std::size_t asio::read_until(SyncReadStream & s,asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,asio::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>)
```

AST · строки 483–489

```
488 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), match_condition, ec)
```

<a id="sym-2077856"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 496 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 496–507

```
502 Объявляет — asio::error_code ec;
503 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), delim, ec);
505 Вызывает asio::detail::throw_error(ec, "read_until")
506 Возвращает bytes_transferred
```

<a id="sym-2077857"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 510 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 510–562

```
516 Объявляет — DynamicBuffer_v2& b = buffers;
518 Объявляет — std::size_t search_position = 0;
519 Цикл — for (;;)
522   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
523   Операция — typedef buffers_iterator<buffers_type> iterator;
524   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
526   Объявляет — iterator begin = iterator::begin(data_buffers);
527   Объявляет — iterator start_pos = begin + search_position;
528   Объявляет — iterator end = iterator::end(data_buffers);
531   Объявляет — iterator iter = std::find(start_pos, end, delim);
532   Если (iter != end)
535     Записывает в ec значение asio::error_code()
536     Возвращает iter - begin + 1
538   Иначе
541     Записывает в search_position значение end - begin
545   Если (b.size() == b.max_size())
547     Записывает в ec значение error::not_found
548     Возвращает 0
552   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
555   Объявляет — std::size_t pos = b.size();
556   Вызывает b.grow(bytes_to_read)
557   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
558   Вызывает b.shrink(bytes_to_read - bytes_transferred)
559   Если (ec)
560     Возвращает 0
```

<a id="sym-2077858"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 565 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 565–576

```
571 Объявляет — asio::error_code ec;
572 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), delim, ec);
574 Вызывает asio::detail::throw_error(ec, "read_until")
575 Возвращает bytes_transferred
```

<a id="sym-2077859"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 579 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,ASIO_STRING_VIEW_PARAM delim,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 579–640

```
585 Объявляет — DynamicBuffer_v2& b = buffers;
587 Объявляет — std::size_t search_position = 0;
588 Цикл — for (;;)
591   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
592   Операция — typedef buffers_iterator<buffers_type> iterator;
593   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
595   Объявляет — iterator begin = iterator::begin(data_buffers);
596   Объявляет — iterator start_pos = begin + search_position;
597   Объявляет — iterator end = iterator::end(data_buffers);
600   Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim.begin(), delim.end());
602   Если (result.first != end)
604     Если (result.second)
607       Записывает в ec значение asio::error_code()
608       Возвращает result.first - begin + delim.length()
610     Иначе
613       Записывает в search_position значение result.first - begin
616   Иначе
619     Записывает в search_position значение end - begin
623   Если (b.size() == b.max_size())
625     Записывает в ec значение error::not_found
626     Возвращает 0
630   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
633   Объявляет — std::size_t pos = b.size();
634   Вызывает b.grow(bytes_to_read)
635   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
636   Вызывает b.shrink(bytes_to_read - bytes_transferred)
637   Если (ec)
638     Возвращает 0
```

<a id="sym-2077860"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 646 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 646–657

```
652 Объявляет — asio::error_code ec;
653 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), expr, ec);
655 Вызывает asio::detail::throw_error(ec, "read_until")
656 Возвращает bytes_transferred
```

<a id="sym-2077861"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 660 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,asio::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 660–723

```
666 Объявляет — DynamicBuffer_v2& b = buffers;
668 Объявляет — std::size_t search_position = 0;
669 Цикл — for (;;)
672   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
673   Операция — typedef buffers_iterator<buffers_type> iterator;
674   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
676   Объявляет — iterator begin = iterator::begin(data_buffers);
677   Объявляет — iterator start_pos = begin + search_position;
678   Объявляет — iterator end = iterator::end(data_buffers);
681   Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
684   Если (regex_search(start_pos, end, match_results, expr, detail::regex_match_flags()))
687     Если (match_results[0].matched)
690       Записывает в ec значение asio::error_code()
691       Возвращает match_results[0].second - begin
693     Иначе
696       Записывает в search_position значение match_results[0].first - begin
699   Иначе
702     Записывает в search_position значение end - begin
706   Если (b.size() == b.max_size())
708     Записывает в ec значение error::not_found
709     Возвращает 0
713   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
716   Объявляет — std::size_t pos = b.size();
717   Вызывает b.grow(bytes_to_read)
718   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
719   Вызывает b.shrink(bytes_to_read - bytes_transferred)
720   Если (ec)
721     Возвращает 0
```

<a id="sym-2077862"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 729 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 729–744

```
738 Объявляет — asio::error_code ec;
739 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), match_condition, ec);
742 Вызывает asio::detail::throw_error(ec, "read_until")
743 Возвращает bytes_transferred
```

<a id="sym-2077863"></a>

## asio::read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 748 · function

```
std::size_t asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,asio::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 748–808

```
757 Объявляет — DynamicBuffer_v2& b = buffers;
759 Объявляет — std::size_t search_position = 0;
760 Цикл — for (;;)
763   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
764   Операция — typedef buffers_iterator<buffers_type> iterator;
765   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
767   Объявляет — iterator begin = iterator::begin(data_buffers);
768   Объявляет — iterator start_pos = begin + search_position;
769   Объявляет — iterator end = iterator::end(data_buffers);
772   Объявляет — std::pair<iterator, bool> result = match_condition(start_pos, end);
773   Если (result.second)
776     Записывает в ec значение asio::error_code()
777     Возвращает result.first - begin
779   Иначе
779     Если (result.first != end)
782       Записывает в search_position значение result.first - begin
784     Иначе
787       Записывает в search_position значение end - begin
791   Если (b.size() == b.max_size())
793     Записывает в ec значение error::not_found
794     Возвращает 0
798   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
801   Объявляет — std::size_t pos = b.size();
802   Вызывает b.grow(bytes_to_read)
803   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
804   Вызывает b.shrink(bytes_to_read - bytes_transferred)
805   Если (ec)
806     Возвращает 0
```

<a id="sym-2077864"></a>

## asio::detail::read_until_delim_op_v1::read_until_delim_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 823 · function

```
asio::detail::read_until_delim_op_v1::read_until_delim_op_v1(AsyncReadStream & stream,BufferSequence && buffers,char delim,ReadHandler & handler)
```

AST · строки 823–835

```
826 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
834 Пустое тело функции.
```

<a id="sym-2077865"></a>

## asio::detail::read_until_delim_op_v1::read_until_delim_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 837 · function

```
asio::detail::read_until_delim_op_v1::read_until_delim_op_v1(const read_until_delim_op_v1 & other)
```

AST · строки 837–846

```
838 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
845 Пустое тело функции.
```

<a id="sym-2077866"></a>

## asio::detail::read_until_delim_op_v1::read_until_delim_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 848 · function

```
asio::detail::read_until_delim_op_v1::read_until_delim_op_v1(read_until_delim_op_v1 && other)
```

AST · строки 848–858

```
849 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
857 Пустое тело функции.
```

<a id="sym-2077867"></a>

## asio::detail::read_until_delim_op_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 860 · function

```
void asio::detail::read_until_delim_op_v1::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 860–941

```
863 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
864 Объявляет — std::size_t bytes_to_read;
865 Выбор ветви — switch (start_ = start)
867   Ветка 1
868     Цикл — for (;;)
872       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
874       Операция — typedef buffers_iterator<buffers_type> iterator;
875       Объявляет — buffers_type data_buffers = buffers_.data();
876       Объявляет — iterator begin = iterator::begin(data_buffers);
877       Объявляет — iterator start_pos = begin + search_position_;
878       Объявляет — iterator end = iterator::end(data_buffers);
881       Объявляет — iterator iter = std::find(start_pos, end, delim_);
882       Если (iter != end)
885         Записывает в search_position_ значение iter - begin + 1
886         Записывает в bytes_to_read значение 0
890       Иначе
890         Если (buffers_.size() == buffers_.max_size())
892           Записывает в search_position_ значение not_found
893           Записывает в bytes_to_read значение 0
897         Иначе
900           Записывает в search_position_ значение end - begin
901           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
910       Если (!start && bytes_to_read == 0)
911         Выходит из ближайшего цикла или switch — break;
915       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
917       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_delim_op_v1&&>(*this))
920       Завершает вызов без значения
920       Ветка default
921         Вызывает buffers_.commit(bytes_transferred)
922         Если (ec || bytes_transferred == 0)
923           Выходит из ближайшего цикла или switch — break;
924         Если (this->cancelled() != cancellation_type::none)
926           Записывает в ec значение error::operation_aborted
927           Выходит из ближайшего цикла или switch — break;
931     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
935     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
939     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077868"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 954 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_delim_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> * this_handler)
```

AST · строки 954–961

```
958 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077869"></a>

## asio::detail::initiate_async_read_until_delim_v1::initiate_async_read_until_delim_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 969 · function

```
asio::detail::initiate_async_read_until_delim_v1::initiate_async_read_until_delim_v1(AsyncReadStream & stream)
```

AST · строки 969–972

```
970 Инициализирует — : stream_(stream)
971 Пустое тело функции.
```

<a id="sym-2077870"></a>

## asio::detail::initiate_async_read_until_delim_v1::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 974 · function

```
executor_type asio::detail::initiate_async_read_until_delim_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает stream_.get_executor()
```

<a id="sym-2077871"></a>

## asio::detail::initiate_async_read_until_delim_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 980 · function

```
void asio::detail::initiate_async_read_until_delim_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,char delim) const
```

AST с фрагментами · строки 980–994

```
986 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
986 Операция — type_check
988 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
989 Вызывает read_until_delim_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), delim, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077872"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1012 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_delim_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h)
```

AST · строки 1012–1017

```
1016 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077873"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1019 · function

```
auto asio::associator::get(const detail::read_until_delim_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1019–1026

```
1025 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077874"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1034 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),delim)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,ReadToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 1034–1052

```
1048 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_delim_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), delim)
```

<a id="sym-2077875"></a>

## asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1063 · function

```
asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1(AsyncReadStream & stream,BufferSequence && buffers,const std::string & delim,ReadHandler & handler)
```

AST · строки 1063–1075

```
1066 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
1074 Пустое тело функции.
```

<a id="sym-2077876"></a>

## asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1077 · function

```
asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1(const read_until_delim_string_op_v1 & other)
```

AST · строки 1077–1086

```
1078 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
1085 Пустое тело функции.
```

<a id="sym-2077877"></a>

## asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1088 · function

```
asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1(read_until_delim_string_op_v1 && other)
```

AST · строки 1088–1098

```
1089 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), delim_(static_cast<std::string&&>(other.delim_)), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
1097 Пустое тело функции.
```

<a id="sym-2077878"></a>

## asio::detail::read_until_delim_string_op_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1100 · function

```
void asio::detail::read_until_delim_string_op_v1::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1100–1192

```
1103 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1104 Объявляет — std::size_t bytes_to_read;
1105 Выбор ветви — switch (start_ = start)
1107   Ветка 1
1108     Цикл — for (;;)
1112       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
1114       Операция — typedef buffers_iterator<buffers_type> iterator;
1115       Объявляет — buffers_type data_buffers = buffers_.data();
1116       Объявляет — iterator begin = iterator::begin(data_buffers);
1117       Объявляет — iterator start_pos = begin + search_position_;
1118       Объявляет — iterator end = iterator::end(data_buffers);
1121       Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim_.begin(), delim_.end());
1123       Если (result.first != end && result.second)
1126         Записывает в search_position_ значение result.first - begin + delim_.length()
1127         Записывает в bytes_to_read значение 0
1131       Иначе
1131         Если (buffers_.size() == buffers_.max_size())
1133           Записывает в search_position_ значение not_found
1134           Записывает в bytes_to_read значение 0
1138         Иначе
1140           Если (result.first != end)
1144             Записывает в search_position_ значение result.first - begin
1146           Иначе
1149             Записывает в search_position_ значение end - begin
1152           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1161       Если (!start && bytes_to_read == 0)
1162         Выходит из ближайшего цикла или switch — break;
1166       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1168       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_delim_string_op_v1&&>(*this))
1171       Завершает вызов без значения
1171       Ветка default
1172         Вызывает buffers_.commit(bytes_transferred)
1173         Если (ec || bytes_transferred == 0)
1174           Выходит из ближайшего цикла или switch — break;
1175         Если (this->cancelled() != cancellation_type::none)
1177           Записывает в ec значение error::operation_aborted
1178           Выходит из ближайшего цикла или switch — break;
1182     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1186     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1190     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077879"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1205 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_delim_string_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> * this_handler)
```

AST · строки 1205–1212

```
1209 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077880"></a>

## asio::detail::initiate_async_read_until_delim_string_v1::initiate_async_read_until_delim_string_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1220 · function

```
asio::detail::initiate_async_read_until_delim_string_v1::initiate_async_read_until_delim_string_v1(AsyncReadStream & stream)
```

AST · строки 1220–1223

```
1221 Инициализирует — : stream_(stream)
1222 Пустое тело функции.
```

<a id="sym-2077881"></a>

## asio::detail::initiate_async_read_until_delim_string_v1::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1225 · function

```
executor_type asio::detail::initiate_async_read_until_delim_string_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает stream_.get_executor()
```

<a id="sym-2077882"></a>

## asio::detail::initiate_async_read_until_delim_string_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1231 · function

```
void asio::detail::initiate_async_read_until_delim_string_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,const std::string & delim) const
```

AST с фрагментами · строки 1231–1245

```
1237 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1237 Операция — type_check
1239 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1240 Вызывает read_until_delim_string_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), delim, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077883"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1263 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_delim_string_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h)
```

AST · строки 1263–1268

```
1267 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077884"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1270 · function

```
auto asio::associator::get(const detail::read_until_delim_string_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1270–1277

```
1276 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077885"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1285 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<std::string> (delim))) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,ASIO_STRING_VIEW_PARAM delim,ReadToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 1285–1306

```
1301 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<std::string>(delim))
```

<a id="sym-2077886"></a>

## asio::detail::read_until_expr_op_v1::read_until_expr_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1320 · function

```
asio::detail::read_until_expr_op_v1::read_until_expr_op_v1(AsyncReadStream & stream,BufferSequence && buffers,const boost::basic_regex<char,Traits> & expr,ReadHandler & handler)
```

AST · строки 1320–1331

```
1322 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), expr_(expr), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
1330 Пустое тело функции.
```

<a id="sym-2077887"></a>

## asio::detail::read_until_expr_op_v1::read_until_expr_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1333 · function

```
asio::detail::read_until_expr_op_v1::read_until_expr_op_v1(const read_until_expr_op_v1 & other)
```

AST · строки 1333–1342

```
1334 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
1341 Пустое тело функции.
```

<a id="sym-2077888"></a>

## asio::detail::read_until_expr_op_v1::read_until_expr_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1344 · function

```
asio::detail::read_until_expr_op_v1::read_until_expr_op_v1(read_until_expr_op_v1 && other)
```

AST · строки 1344–1354

```
1345 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
1353 Пустое тело функции.
```

<a id="sym-2077889"></a>

## asio::detail::read_until_expr_op_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1356 · function

```
void asio::detail::read_until_expr_op_v1::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1356–1451

```
1359 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1360 Объявляет — std::size_t bytes_to_read;
1361 Выбор ветви — switch (start_ = start)
1363   Ветка 1
1364     Цикл — for (;;)
1368       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
1370       Операция — typedef buffers_iterator<buffers_type> iterator;
1371       Объявляет — buffers_type data_buffers = buffers_.data();
1372       Объявляет — iterator begin = iterator::begin(data_buffers);
1373       Объявляет — iterator start_pos = begin + search_position_;
1374       Объявляет — iterator end = iterator::end(data_buffers);
1377       Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
1380       Объявляет — bool match = regex_search(start_pos, end, match_results, expr_, regex_match_flags());
1382       Если (match && match_results[0].matched)
1385         Записывает в search_position_ значение match_results[0].second - begin
1386         Записывает в bytes_to_read значение 0
1390       Иначе
1390         Если (buffers_.size() == buffers_.max_size())
1392           Записывает в search_position_ значение not_found
1393           Записывает в bytes_to_read значение 0
1397         Иначе
1399           Если (match)
1403             Записывает в search_position_ значение match_results[0].first - begin
1405           Иначе
1408             Записывает в search_position_ значение end - begin
1411           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1420       Если (!start && bytes_to_read == 0)
1421         Выходит из ближайшего цикла или switch — break;
1425       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1427       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_expr_op_v1&&>(*this))
1430       Завершает вызов без значения
1430       Ветка default
1431         Вызывает buffers_.commit(bytes_transferred)
1432         Если (ec || bytes_transferred == 0)
1433           Выходит из ближайшего цикла или switch — break;
1434         Если (this->cancelled() != cancellation_type::none)
1436           Записывает в ec значение error::operation_aborted
1437           Выходит из ближайшего цикла или switch — break;
1441     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1445     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1449     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077890"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1464 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_expr_op_v1<AsyncReadStream,DynamicBuffer_v1,RegEx,ReadHandler> * this_handler)
```

AST · строки 1464–1471

```
1468 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077891"></a>

## asio::detail::initiate_async_read_until_expr_v1::initiate_async_read_until_expr_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1479 · function

```
asio::detail::initiate_async_read_until_expr_v1::initiate_async_read_until_expr_v1(AsyncReadStream & stream)
```

AST · строки 1479–1482

```
1480 Инициализирует — : stream_(stream)
1481 Пустое тело функции.
```

<a id="sym-2077892"></a>

## asio::detail::initiate_async_read_until_expr_v1::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1484 · function

```
executor_type asio::detail::initiate_async_read_until_expr_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1487

```
1486 Возвращает stream_.get_executor()
```

<a id="sym-2077893"></a>

## asio::detail::initiate_async_read_until_expr_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1490 · function

```
void asio::detail::initiate_async_read_until_expr_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,const RegEx & expr) const
```

AST с фрагментами · строки 1490–1503

```
1495 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1495 Операция — type_check
1497 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1498 Вызывает read_until_expr_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, RegEx, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), expr, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077894"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1521 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_expr_op_v1<AsyncReadStream,DynamicBuffer_v1,RegEx,ReadHandler> & h)
```

AST · строки 1521–1526

```
1525 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077895"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1528 · function

```
auto asio::associator::get(const detail::read_until_expr_op_v1<AsyncReadStream,DynamicBuffer_v1,RegEx,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1528–1535

```
1534 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077896"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1543 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),expr)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,ReadToken && token,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 1543–1561

```
1557 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_expr_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), expr)
```

<a id="sym-2077897"></a>

## asio::detail::read_until_match_op_v1::read_until_match_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1574 · function

```
asio::detail::read_until_match_op_v1::read_until_match_op_v1(AsyncReadStream & stream,BufferSequence && buffers,MatchCondition match_condition,ReadHandler & handler)
```

AST · строки 1574–1586

```
1577 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), match_condition_(match_condition), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
1585 Пустое тело функции.
```

<a id="sym-2077898"></a>

## asio::detail::read_until_match_op_v1::read_until_match_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1588 · function

```
asio::detail::read_until_match_op_v1::read_until_match_op_v1(const read_until_match_op_v1 & other)
```

AST · строки 1588–1597

```
1589 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
1596 Пустое тело функции.
```

<a id="sym-2077899"></a>

## asio::detail::read_until_match_op_v1::read_until_match_op_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1599 · function

```
asio::detail::read_until_match_op_v1::read_until_match_op_v1(read_until_match_op_v1 && other)
```

AST · строки 1599–1609

```
1600 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
1608 Пустое тело функции.
```

<a id="sym-2077900"></a>

## asio::detail::read_until_match_op_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1611 · function

```
void asio::detail::read_until_match_op_v1::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1611–1702

```
1614 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1615 Объявляет — std::size_t bytes_to_read;
1616 Выбор ветви — switch (start_ = start)
1618   Ветка 1
1619     Цикл — for (;;)
1623       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
1625       Операция — typedef buffers_iterator<buffers_type> iterator;
1626       Объявляет — buffers_type data_buffers = buffers_.data();
1627       Объявляет — iterator begin = iterator::begin(data_buffers);
1628       Объявляет — iterator start_pos = begin + search_position_;
1629       Объявляет — iterator end = iterator::end(data_buffers);
1632       Объявляет — std::pair<iterator, bool> result = match_condition_(start_pos, end);
1633       Если (result.second)
1636         Записывает в search_position_ значение result.first - begin
1637         Записывает в bytes_to_read значение 0
1641       Иначе
1641         Если (buffers_.size() == buffers_.max_size())
1643           Записывает в search_position_ значение not_found
1644           Записывает в bytes_to_read значение 0
1648         Иначе
1650           Если (result.first != end)
1654             Записывает в search_position_ значение result.first - begin
1656           Иначе
1659             Записывает в search_position_ значение end - begin
1662           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1671       Если (!start && bytes_to_read == 0)
1672         Выходит из ближайшего цикла или switch — break;
1676       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1678       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_match_op_v1&&>(*this))
1681       Завершает вызов без значения
1681       Ветка default
1682         Вызывает buffers_.commit(bytes_transferred)
1683         Если (ec || bytes_transferred == 0)
1684           Выходит из ближайшего цикла или switch — break;
1685         Если (this->cancelled() != cancellation_type::none)
1687           Записывает в ec значение error::operation_aborted
1688           Выходит из ближайшего цикла или switch — break;
1692     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1696     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1700     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077901"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1715 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_match_op_v1<AsyncReadStream,DynamicBuffer_v1,MatchCondition,ReadHandler> * this_handler)
```

AST · строки 1715–1722

```
1719 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077902"></a>

## asio::detail::initiate_async_read_until_match_v1::initiate_async_read_until_match_v1

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1730 · function

```
asio::detail::initiate_async_read_until_match_v1::initiate_async_read_until_match_v1(AsyncReadStream & stream)
```

AST · строки 1730–1733

```
1731 Инициализирует — : stream_(stream)
1732 Пустое тело функции.
```

<a id="sym-2077903"></a>

## asio::detail::initiate_async_read_until_match_v1::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1735 · function

```
executor_type asio::detail::initiate_async_read_until_match_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1735–1738

```
1737 Возвращает stream_.get_executor()
```

<a id="sym-2077904"></a>

## asio::detail::initiate_async_read_until_match_v1::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1742 · function

```
void asio::detail::initiate_async_read_until_match_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,MatchCondition match_condition) const
```

AST с фрагментами · строки 1742–1756

```
1748 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1748 Операция — type_check
1750 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1751 Вызывает read_until_match_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, MatchCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), match_condition, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077905"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1774 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_match_op_v1<AsyncReadStream,DynamicBuffer_v1,MatchCondition,ReadHandler> & h)
```

AST · строки 1774–1779

```
1778 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077906"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1781 · function

```
auto asio::associator::get(const detail::read_until_match_op_v1<AsyncReadStream,DynamicBuffer_v1,MatchCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1781–1788

```
1787 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077907"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1797 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v1<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),match_condition)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,ReadToken && token,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 1797–1820

```
1815 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_match_v1<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), match_condition)
```

<a id="sym-2077908"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1827 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),delim)) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,char delim,ReadToken && token)
```

AST · строки 1827–1839

```
1835 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_delim_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), delim)
```

<a id="sym-2077909"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1844 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<std::string> (delim))) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,ASIO_STRING_VIEW_PARAM delim,ReadToken && token)
```

AST · строки 1844–1860

```
1855 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_delim_string_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), static_cast<std::string>(delim))
```

<a id="sym-2077910"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1867 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),expr)) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,ReadToken && token)
```

AST · строки 1867–1880

```
1876 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_expr_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), expr)
```

<a id="sym-2077911"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1887 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v1<AsyncReadStream>> (),token,basic_streambuf_ref<Allocator> (b),match_condition)) asio::async_read_until(AsyncReadStream & s,asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,ReadToken && token,constraint_t<is_match_condition<MatchCondition>::value>)
```

AST · строки 1887–1901

```
1897 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_match_v1<AsyncReadStream>(s), token, basic_streambuf_ref<Allocator>(b), match_condition)
```

<a id="sym-2077912"></a>

## asio::detail::read_until_delim_op_v2::read_until_delim_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1916 · function

```
asio::detail::read_until_delim_op_v2::read_until_delim_op_v2(AsyncReadStream & stream,BufferSequence && buffers,char delim,ReadHandler & handler)
```

AST · строки 1916–1929

```
1919 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
1928 Пустое тело функции.
```

<a id="sym-2077913"></a>

## asio::detail::read_until_delim_op_v2::read_until_delim_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1931 · function

```
asio::detail::read_until_delim_op_v2::read_until_delim_op_v2(const read_until_delim_op_v2 & other)
```

AST · строки 1931–1941

```
1932 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
1940 Пустое тело функции.
```

<a id="sym-2077914"></a>

## asio::detail::read_until_delim_op_v2::read_until_delim_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1943 · function

```
asio::detail::read_until_delim_op_v2::read_until_delim_op_v2(read_until_delim_op_v2 && other)
```

AST · строки 1943–1954

```
1944 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
1953 Пустое тело функции.
```

<a id="sym-2077915"></a>

## asio::detail::read_until_delim_op_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 1956 · function

```
void asio::detail::read_until_delim_op_v2::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1956–2041

```
1959 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1960 Объявляет — std::size_t pos;
1961 Выбор ветви — switch (start_ = start)
1963   Ветка 1
1964     Цикл — for (;;)
1968       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
1970       Операция — typedef buffers_iterator<buffers_type> iterator;
1971       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
1974       Объявляет — iterator begin = iterator::begin(data_buffers);
1975       Объявляет — iterator start_pos = begin + search_position_;
1976       Объявляет — iterator end = iterator::end(data_buffers);
1979       Объявляет — iterator iter = std::find(start_pos, end, delim_);
1980       Если (iter != end)
1983         Записывает в search_position_ значение iter - begin + 1
1984         Записывает в bytes_to_read_ значение 0
1988       Иначе
1988         Если (buffers_.size() == buffers_.max_size())
1990           Записывает в search_position_ значение not_found
1991           Записывает в bytes_to_read_ значение 0
1995         Иначе
1998           Записывает в search_position_ значение end - begin
1999           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2008       Если (!start && bytes_to_read_ == 0)
2009         Выходит из ближайшего цикла или switch — break;
2012       Записывает в pos значение buffers_.size()
2013       Вызывает buffers_.grow(bytes_to_read_)
2015       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2017       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_delim_op_v2&&>(*this))
2020       Завершает вызов без значения
2020       Ветка default
2021         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2022         Если (ec || bytes_transferred == 0)
2023           Выходит из ближайшего цикла или switch — break;
2024         Если (this->cancelled() != cancellation_type::none)
2026           Записывает в ec значение error::operation_aborted
2027           Выходит из ближайшего цикла или switch — break;
2031     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2035     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2039     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077916"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2055 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_delim_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> * this_handler)
```

AST · строки 2055–2062

```
2059 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077917"></a>

## asio::detail::initiate_async_read_until_delim_v2::initiate_async_read_until_delim_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2070 · function

```
asio::detail::initiate_async_read_until_delim_v2::initiate_async_read_until_delim_v2(AsyncReadStream & stream)
```

AST · строки 2070–2073

```
2071 Инициализирует — : stream_(stream)
2072 Пустое тело функции.
```

<a id="sym-2077918"></a>

## asio::detail::initiate_async_read_until_delim_v2::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2075 · function

```
executor_type asio::detail::initiate_async_read_until_delim_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2075–2078

```
2077 Возвращает stream_.get_executor()
```

<a id="sym-2077919"></a>

## asio::detail::initiate_async_read_until_delim_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2081 · function

```
void asio::detail::initiate_async_read_until_delim_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,char delim) const
```

AST с фрагментами · строки 2081–2094

```
2086 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2086 Операция — type_check
2088 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2089 Вызывает read_until_delim_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), delim, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077920"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2112 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_delim_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h)
```

AST · строки 2112–2117

```
2116 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077921"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2119 · function

```
auto asio::associator::get(const detail::read_until_delim_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2119–2126

```
2125 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077922"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2134 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),delim)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,char delim,ReadToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 2134–2149

```
2145 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_delim_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), delim)
```

<a id="sym-2077923"></a>

## asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2160 · function

```
asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2(AsyncReadStream & stream,BufferSequence && buffers,const std::string & delim,ReadHandler & handler)
```

AST · строки 2160–2173

```
2163 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
2172 Пустое тело функции.
```

<a id="sym-2077924"></a>

## asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2175 · function

```
asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2(const read_until_delim_string_op_v2 & other)
```

AST · строки 2175–2185

```
2176 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
2184 Пустое тело функции.
```

<a id="sym-2077925"></a>

## asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2187 · function

```
asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2(read_until_delim_string_op_v2 && other)
```

AST · строки 2187–2198

```
2188 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), delim_(static_cast<std::string&&>(other.delim_)), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
2197 Пустое тело функции.
```

<a id="sym-2077926"></a>

## asio::detail::read_until_delim_string_op_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2200 · function

```
void asio::detail::read_until_delim_string_op_v2::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 2200–2296

```
2203 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
2204 Объявляет — std::size_t pos;
2205 Выбор ветви — switch (start_ = start)
2207   Ветка 1
2208     Цикл — for (;;)
2212       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
2214       Операция — typedef buffers_iterator<buffers_type> iterator;
2215       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
2218       Объявляет — iterator begin = iterator::begin(data_buffers);
2219       Объявляет — iterator start_pos = begin + search_position_;
2220       Объявляет — iterator end = iterator::end(data_buffers);
2223       Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim_.begin(), delim_.end());
2225       Если (result.first != end && result.second)
2228         Записывает в search_position_ значение result.first - begin + delim_.length()
2229         Записывает в bytes_to_read_ значение 0
2233       Иначе
2233         Если (buffers_.size() == buffers_.max_size())
2235           Записывает в search_position_ значение not_found
2236           Записывает в bytes_to_read_ значение 0
2240         Иначе
2242           Если (result.first != end)
2246             Записывает в search_position_ значение result.first - begin
2248           Иначе
2251             Записывает в search_position_ значение end - begin
2254           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2263       Если (!start && bytes_to_read_ == 0)
2264         Выходит из ближайшего цикла или switch — break;
2267       Записывает в pos значение buffers_.size()
2268       Вызывает buffers_.grow(bytes_to_read_)
2270       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2272       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_delim_string_op_v2&&>(*this))
2275       Завершает вызов без значения
2275       Ветка default
2276         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2277         Если (ec || bytes_transferred == 0)
2278           Выходит из ближайшего цикла или switch — break;
2279         Если (this->cancelled() != cancellation_type::none)
2281           Записывает в ec значение error::operation_aborted
2282           Выходит из ближайшего цикла или switch — break;
2286     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2290     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2294     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077927"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2310 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_delim_string_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> * this_handler)
```

AST · строки 2310–2317

```
2314 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077928"></a>

## asio::detail::initiate_async_read_until_delim_string_v2::initiate_async_read_until_delim_string_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2325 · function

```
asio::detail::initiate_async_read_until_delim_string_v2::initiate_async_read_until_delim_string_v2(AsyncReadStream & stream)
```

AST · строки 2325–2328

```
2326 Инициализирует — : stream_(stream)
2327 Пустое тело функции.
```

<a id="sym-2077929"></a>

## asio::detail::initiate_async_read_until_delim_string_v2::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2330 · function

```
executor_type asio::detail::initiate_async_read_until_delim_string_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2330–2333

```
2332 Возвращает stream_.get_executor()
```

<a id="sym-2077930"></a>

## asio::detail::initiate_async_read_until_delim_string_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2336 · function

```
void asio::detail::initiate_async_read_until_delim_string_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,const std::string & delim) const
```

AST с фрагментами · строки 2336–2350

```
2342 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2342 Операция — type_check
2344 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2345 Вызывает read_until_delim_string_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), delim, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077931"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2368 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_delim_string_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h)
```

AST · строки 2368–2373

```
2372 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077932"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2375 · function

```
auto asio::associator::get(const detail::read_until_delim_string_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2375–2382

```
2381 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077933"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2391 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_delim_string_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<std::string> (delim))) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,ASIO_STRING_VIEW_PARAM delim,ReadToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 2391–2409

```
2404 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_delim_string_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<std::string>(delim))
```

<a id="sym-2077934"></a>

## asio::detail::read_until_expr_op_v2::read_until_expr_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2423 · function

```
asio::detail::read_until_expr_op_v2::read_until_expr_op_v2(AsyncReadStream & stream,BufferSequence && buffers,const boost::basic_regex<char,Traits> & expr,ReadHandler & handler)
```

AST · строки 2423–2435

```
2425 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), expr_(expr), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
2434 Пустое тело функции.
```

<a id="sym-2077935"></a>

## asio::detail::read_until_expr_op_v2::read_until_expr_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2437 · function

```
asio::detail::read_until_expr_op_v2::read_until_expr_op_v2(const read_until_expr_op_v2 & other)
```

AST · строки 2437–2447

```
2438 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
2446 Пустое тело функции.
```

<a id="sym-2077936"></a>

## asio::detail::read_until_expr_op_v2::read_until_expr_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2449 · function

```
asio::detail::read_until_expr_op_v2::read_until_expr_op_v2(read_until_expr_op_v2 && other)
```

AST · строки 2449–2460

```
2450 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
2459 Пустое тело функции.
```

<a id="sym-2077937"></a>

## asio::detail::read_until_expr_op_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2462 · function

```
void asio::detail::read_until_expr_op_v2::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 2462–2561

```
2465 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
2466 Объявляет — std::size_t pos;
2467 Выбор ветви — switch (start_ = start)
2469   Ветка 1
2470     Цикл — for (;;)
2474       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
2476       Операция — typedef buffers_iterator<buffers_type> iterator;
2477       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
2480       Объявляет — iterator begin = iterator::begin(data_buffers);
2481       Объявляет — iterator start_pos = begin + search_position_;
2482       Объявляет — iterator end = iterator::end(data_buffers);
2485       Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
2488       Объявляет — bool match = regex_search(start_pos, end, match_results, expr_, regex_match_flags());
2490       Если (match && match_results[0].matched)
2493         Записывает в search_position_ значение match_results[0].second - begin
2494         Записывает в bytes_to_read_ значение 0
2498       Иначе
2498         Если (buffers_.size() == buffers_.max_size())
2500           Записывает в search_position_ значение not_found
2501           Записывает в bytes_to_read_ значение 0
2505         Иначе
2507           Если (match)
2511             Записывает в search_position_ значение match_results[0].first - begin
2513           Иначе
2516             Записывает в search_position_ значение end - begin
2519           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2528       Если (!start && bytes_to_read_ == 0)
2529         Выходит из ближайшего цикла или switch — break;
2532       Записывает в pos значение buffers_.size()
2533       Вызывает buffers_.grow(bytes_to_read_)
2535       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2537       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_expr_op_v2&&>(*this))
2540       Завершает вызов без значения
2540       Ветка default
2541         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2542         Если (ec || bytes_transferred == 0)
2543           Выходит из ближайшего цикла или switch — break;
2544         Если (this->cancelled() != cancellation_type::none)
2546           Записывает в ec значение error::operation_aborted
2547           Выходит из ближайшего цикла или switch — break;
2551     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2555     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2559     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077938"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2575 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_expr_op_v2<AsyncReadStream,DynamicBuffer_v2,RegEx,ReadHandler> * this_handler)
```

AST · строки 2575–2582

```
2579 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077939"></a>

## asio::detail::initiate_async_read_until_expr_v2::initiate_async_read_until_expr_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2590 · function

```
asio::detail::initiate_async_read_until_expr_v2::initiate_async_read_until_expr_v2(AsyncReadStream & stream)
```

AST · строки 2590–2593

```
2591 Инициализирует — : stream_(stream)
2592 Пустое тело функции.
```

<a id="sym-2077940"></a>

## asio::detail::initiate_async_read_until_expr_v2::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2595 · function

```
executor_type asio::detail::initiate_async_read_until_expr_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2595–2598

```
2597 Возвращает stream_.get_executor()
```

<a id="sym-2077941"></a>

## asio::detail::initiate_async_read_until_expr_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2601 · function

```
void asio::detail::initiate_async_read_until_expr_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,const RegEx & expr) const
```

AST с фрагментами · строки 2601–2615

```
2607 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2607 Операция — type_check
2609 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2610 Вызывает read_until_expr_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, RegEx, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), expr, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077942"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2633 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_expr_op_v2<AsyncReadStream,DynamicBuffer_v2,RegEx,ReadHandler> & h)
```

AST · строки 2633–2638

```
2637 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077943"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2640 · function

```
auto asio::associator::get(const detail::read_until_expr_op_v2<AsyncReadStream,DynamicBuffer_v2,RegEx,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2640–2647

```
2646 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077944"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2655 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_expr_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),expr)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,ReadToken && token,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 2655–2670

```
2666 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_expr_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), expr)
```

<a id="sym-2077945"></a>

## asio::detail::read_until_match_op_v2::read_until_match_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2683 · function

```
asio::detail::read_until_match_op_v2::read_until_match_op_v2(AsyncReadStream & stream,BufferSequence && buffers,MatchCondition match_condition,ReadHandler & handler)
```

AST · строки 2683–2696

```
2686 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), match_condition_(match_condition), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
2695 Пустое тело функции.
```

<a id="sym-2077946"></a>

## asio::detail::read_until_match_op_v2::read_until_match_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2698 · function

```
asio::detail::read_until_match_op_v2::read_until_match_op_v2(const read_until_match_op_v2 & other)
```

AST · строки 2698–2708

```
2699 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
2707 Пустое тело функции.
```

<a id="sym-2077947"></a>

## asio::detail::read_until_match_op_v2::read_until_match_op_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2710 · function

```
asio::detail::read_until_match_op_v2::read_until_match_op_v2(read_until_match_op_v2 && other)
```

AST · строки 2710–2721

```
2711 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
2720 Пустое тело функции.
```

<a id="sym-2077948"></a>

## asio::detail::read_until_match_op_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2723 · function

```
void asio::detail::read_until_match_op_v2::operator ()(asio::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 2723–2818

```
2726 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
2727 Объявляет — std::size_t pos;
2728 Выбор ветви — switch (start_ = start)
2730   Ветка 1
2731     Цикл — for (;;)
2735       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
2737       Операция — typedef buffers_iterator<buffers_type> iterator;
2738       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
2741       Объявляет — iterator begin = iterator::begin(data_buffers);
2742       Объявляет — iterator start_pos = begin + search_position_;
2743       Объявляет — iterator end = iterator::end(data_buffers);
2746       Объявляет — std::pair<iterator, bool> result = match_condition_(start_pos, end);
2747       Если (result.second)
2750         Записывает в search_position_ значение result.first - begin
2751         Записывает в bytes_to_read_ значение 0
2755       Иначе
2755         Если (buffers_.size() == buffers_.max_size())
2757           Записывает в search_position_ значение not_found
2758           Записывает в bytes_to_read_ значение 0
2762         Иначе
2764           Если (result.first != end)
2768             Записывает в search_position_ значение result.first - begin
2770           Иначе
2773             Записывает в search_position_ значение end - begin
2776           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2785       Если (!start && bytes_to_read_ == 0)
2786         Выходит из ближайшего цикла или switch — break;
2789       Записывает в pos значение buffers_.size()
2790       Вызывает buffers_.grow(bytes_to_read_)
2792       Вызывает ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2794       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_match_op_v2&&>(*this))
2797       Завершает вызов без значения
2797       Ветка default
2798         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2799         Если (ec || bytes_transferred == 0)
2800           Выходит из ближайшего цикла или switch — break;
2801         Если (this->cancelled() != cancellation_type::none)
2803           Записывает в ec значение error::operation_aborted
2804           Выходит из ближайшего цикла или switch — break;
2808     Объявляет — const asio::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2812     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2816     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-2077949"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2832 · function

```
bool asio::detail::asio_handler_is_continuation(read_until_match_op_v2<AsyncReadStream,DynamicBuffer_v2,MatchCondition,ReadHandler> * this_handler)
```

AST · строки 2832–2839

```
2836 Возвращает this_handler->start_ == 0 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077950"></a>

## asio::detail::initiate_async_read_until_match_v2::initiate_async_read_until_match_v2

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2847 · function

```
asio::detail::initiate_async_read_until_match_v2::initiate_async_read_until_match_v2(AsyncReadStream & stream)
```

AST · строки 2847–2850

```
2848 Инициализирует — : stream_(stream)
2849 Пустое тело функции.
```

<a id="sym-2077951"></a>

## asio::detail::initiate_async_read_until_match_v2::get_executor

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2852 · function

```
executor_type asio::detail::initiate_async_read_until_match_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2852–2855

```
2854 Возвращает stream_.get_executor()
```

<a id="sym-2077952"></a>

## asio::detail::initiate_async_read_until_match_v2::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2859 · function

```
void asio::detail::initiate_async_read_until_match_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,MatchCondition match_condition) const
```

AST с фрагментами · строки 2859–2872

```
2865 Вызывает ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2865 Операция — type_check
2867 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2868 Вызывает read_until_match_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, MatchCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), match_condition, handler2.value)(asio::error_code(), 0, 1)
```

<a id="sym-2077953"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2890 · function

```
Associator<ReadHandler,DefaultCandidate>::type asio::associator::get(const detail::read_until_match_op_v2<AsyncReadStream,DynamicBuffer_v2,MatchCondition,ReadHandler> & h)
```

AST · строки 2890–2895

```
2894 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077954"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2897 · function

```
auto asio::associator::get(const detail::read_until_match_op_v2<AsyncReadStream,DynamicBuffer_v2,MatchCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2897–2904

```
2903 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077955"></a>

## asio::async_read_until

Source/ThirdParty/asio/1.30.2/asio/impl/read_until.hpp, строка 2913 · function

```
decltype(async_initiate<ReadToken,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_read_until_match_v2<AsyncReadStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),match_condition)) asio::async_read_until(AsyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,ReadToken && token,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 2913–2933

```
2928 Возвращает async_initiate<ReadToken, void (asio::error_code, std::size_t)>( detail::initiate_async_read_until_match_v2<AsyncReadStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), match_condition)
```

<a id="sym-2077956"></a>

## asio::detail::redirect_error_handler::redirect_error_handler

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 38 · function

```
asio::detail::redirect_error_handler::redirect_error_handler(redirect_error_t<CompletionToken> e)
```

AST · строки 38–42

```
39 Инициализирует — : ec_(e.ec_), handler_(static_cast<CompletionToken&&>(e.token_))
41 Пустое тело функции.
```

<a id="sym-2077957"></a>

## asio::detail::redirect_error_handler::redirect_error_handler

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 45 · function

```
asio::detail::redirect_error_handler::redirect_error_handler(asio::error_code & ec,RedirectedHandler && h)
```

AST · строки 45–50

```
47 Инициализирует — : ec_(ec), handler_(static_cast<RedirectedHandler&&>(h))
49 Пустое тело функции.
```

<a id="sym-2077958"></a>

## asio::detail::redirect_error_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 52 · function

```
void asio::detail::redirect_error_handler::operator ()()
```

AST · строки 52–55

```
54 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-2077959"></a>

## asio::detail::redirect_error_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 61 · function

```
enable_if_t<!is_same<decay_t<Arg>,asio::error_code>::value> asio::detail::redirect_error_handler::operator ()(Arg && arg,Args &&...args)
```

AST · строки 61–66

```
63 Вызывает static_cast<Handler&&>(handler_)( static_cast<Arg&&>(arg), static_cast<Args&&>(args)...)
```

<a id="sym-2077960"></a>

## asio::detail::redirect_error_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 69 · function

```
void asio::detail::redirect_error_handler::operator ()(const asio::error_code & ec,Args &&...args)
```

AST · строки 69–73

```
71 Записывает в ec_ значение ec
72 Вызывает static_cast<Handler&&>(handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-2077961"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 81 · function

```
bool asio::detail::asio_handler_is_continuation(redirect_error_handler<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–86

```
84 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2077962"></a>

## asio::async_result::init_wrapper::init_wrapper

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 188 · function

```
asio::async_result::init_wrapper::init_wrapper(asio::error_code & ec)
```

AST · строки 188–191

```
189 Инициализирует — : ec_(ec)
190 Пустое тело функции.
```

<a id="sym-2077963"></a>

## asio::async_result::init_wrapper::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 194 · function

```
void asio::async_result::init_wrapper::operator ()(Handler && handler,Initiation && initiation,Args &&...args) const
```

AST · строки 194–201

```
197 Вызывает static_cast<Initiation&&>(initiation)( detail::redirect_error_handler<decay_t<Handler>>( ec_, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-2077964"></a>

## asio::async_result::initiate

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 207 · function

```
decltype(async_initiate<CompletionToken,typename detail::redirect_error_signature<Signature>::type> (declval<init_wrapper> (),token.token_,static_cast<Initiation &&> (initiation),static_cast<Args &&> (args)...)) asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 207–221

```
216 Возвращает async_initiate<CompletionToken, typename detail::redirect_error_signature<Signature>::type>( init_wrapper(token.ec_), token.token_, static_cast<Initiation&&>(initiation), static_cast<Args&&>(args)...)
```

<a id="sym-2077965"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 230 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::redirect_error_handler<Handler> & h)
```

AST · строки 230–234

```
233 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2077966"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/impl/redirect_error.hpp, строка 236 · function

```
auto asio::associator::get(const detail::redirect_error_handler<Handler> & h,const DefaultCandidate & c)
```

AST · строки 236–241

```
240 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2077967"></a>

## asio::serial_port_base::baud_rate::baud_rate

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.hpp, строка 23 · function

```
asio::serial_port_base::baud_rate::baud_rate(unsigned int rate)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-2077968"></a>

## asio::serial_port_base::baud_rate::value

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.hpp, строка 28 · function

```
unsigned int asio::serial_port_base::baud_rate::value() const
```

Границы Ctags · строки 28–31

```
30 Возвращает value_
```

<a id="sym-2077969"></a>

## asio::serial_port_base::flow_control::value

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.hpp, строка 34 · function

```
serial_port_base::flow_control::type asio::serial_port_base::flow_control::value() const
```

Границы Ctags · строки 34–37

```
36 Возвращает value_
```

<a id="sym-2077970"></a>

## asio::serial_port_base::parity::value

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.hpp, строка 39 · function

```
serial_port_base::parity::type asio::serial_port_base::parity::value() const
```

Границы Ctags · строки 39–42

```
41 Возвращает value_
```

<a id="sym-2077971"></a>

## asio::serial_port_base::stop_bits::value

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.hpp, строка 45 · function

```
serial_port_base::stop_bits::type asio::serial_port_base::stop_bits::value() const
```

Границы Ctags · строки 45–48

```
47 Возвращает value_
```

<a id="sym-2077972"></a>

## asio::serial_port_base::character_size::value

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.hpp, строка 50 · function

```
unsigned int asio::serial_port_base::character_size::value() const
```

Границы Ctags · строки 50–53

```
52 Возвращает value_
```

<a id="sym-2077973"></a>

## asio::serial_port_base::baud_rate::store

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 40 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::baud_rate::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Границы Ctags · строки 40–125

```
43 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
44   Записывает в storage.BaudRate значение value_
45   Ветка препроцессора — #else
46     Объявляет — speed_t baud;
47     Выбор ветви — switch (value_)
50       Ветка 0
50         Записывает в baud значение B0
50         Выходит из ближайшего цикла или switch — break;
51       Ветка 50
51         Записывает в baud значение B50
51         Выходит из ближайшего цикла или switch — break;
52       Ветка 75
52         Записывает в baud значение B75
52         Выходит из ближайшего цикла или switch — break;
53       Ветка 110
53         Записывает в baud значение B110
53         Выходит из ближайшего цикла или switch — break;
54       Ветка 134
54         Записывает в baud значение B134
54         Выходит из ближайшего цикла или switch — break;
55       Ветка 150
55         Записывает в baud значение B150
55         Выходит из ближайшего цикла или switch — break;
56       Ветка 200
56         Записывает в baud значение B200
56         Выходит из ближайшего цикла или switch — break;
57       Ветка 300
57         Записывает в baud значение B300
57         Выходит из ближайшего цикла или switch — break;
58       Ветка 600
58         Записывает в baud значение B600
58         Выходит из ближайшего цикла или switch — break;
59       Ветка 1200
59         Записывает в baud значение B1200
59         Выходит из ближайшего цикла или switch — break;
60       Ветка 1800
60         Записывает в baud значение B1800
60         Выходит из ближайшего цикла или switch — break;
61       Ветка 2400
61         Записывает в baud значение B2400
61         Выходит из ближайшего цикла или switch — break;
62       Ветка 4800
62         Записывает в baud значение B4800
62         Выходит из ближайшего цикла или switch — break;
63       Ветка 9600
63         Записывает в baud значение B9600
63         Выходит из ближайшего цикла или switch — break;
64       Ветка 19200
64         Записывает в baud значение B19200
64         Выходит из ближайшего цикла или switch — break;
65       Ветка 38400
65         Записывает в baud значение B38400
65         Выходит из ближайшего цикла или switch — break;
67       Ветка препроцессора — # ifdef B7200
68         Ветка 7200
68           Записывает в baud значение B7200
68           Выходит из ближайшего цикла или switch — break;
70       Ветка препроцессора — # ifdef B14400
71         Ветка 14400
71           Записывает в baud значение B14400
71           Выходит из ближайшего цикла или switch — break;
73       Ветка препроцессора — # ifdef B57600
74         Ветка 57600
74           Записывает в baud значение B57600
74           Выходит из ближайшего цикла или switch — break;
76       Ветка препроцессора — # ifdef B115200
77         Ветка 115200
77           Записывает в baud значение B115200
77           Выходит из ближайшего цикла или switch — break;
79       Ветка препроцессора — # ifdef B230400
80         Ветка 230400
80           Записывает в baud значение B230400
80           Выходит из ближайшего цикла или switch — break;
82       Ветка препроцессора — # ifdef B460800
83         Ветка 460800
83           Записывает в baud значение B460800
83           Выходит из ближайшего цикла или switch — break;
85       Ветка препроцессора — # ifdef B500000
86         Ветка 500000
86           Записывает в baud значение B500000
86           Выходит из ближайшего цикла или switch — break;
88       Ветка препроцессора — # ifdef B576000
89         Ветка 576000
89           Записывает в baud значение B576000
89           Выходит из ближайшего цикла или switch — break;
91       Ветка препроцессора — # ifdef B921600
92         Ветка 921600
92           Записывает в baud значение B921600
92           Выходит из ближайшего цикла или switch — break;
94       Ветка препроцессора — # ifdef B1000000
95         Ветка 1000000
95           Записывает в baud значение B1000000
95           Выходит из ближайшего цикла или switch — break;
97       Ветка препроцессора — # ifdef B1152000
98         Ветка 1152000
98           Записывает в baud значение B1152000
98           Выходит из ближайшего цикла или switch — break;
100       Ветка препроцессора — # ifdef B2000000
101         Ветка 2000000
101           Записывает в baud значение B2000000
101           Выходит из ближайшего цикла или switch — break;
103       Ветка препроцессора — # ifdef B3000000
104         Ветка 3000000
104           Записывает в baud значение B3000000
104           Выходит из ближайшего цикла или switch — break;
106       Ветка препроцессора — # ifdef B3500000
107         Ветка 3500000
107           Записывает в baud значение B3500000
107           Выходит из ближайшего цикла или switch — break;
109       Ветка препроцессора — # ifdef B4000000
110         Ветка 4000000
110           Записывает в baud значение B4000000
110           Выходит из ближайшего цикла или switch — break;
112       Ветка default
113         Записывает в ec значение asio::error::invalid_argument
114         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
116     Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
117       Вызывает ::cfsetspeed(&storage, baud)
118       Ветка препроцессора — # else
119         Вызывает ::cfsetispeed(&storage, baud)
120         Вызывает ::cfsetospeed(&storage, baud)
123 Записывает в ec значение asio::error_code()
124 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077974"></a>

## asio::serial_port_base::baud_rate::load

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 127 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::baud_rate::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Границы Ctags · строки 127–207

```
130 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
131   Записывает в value_ значение storage.BaudRate
132   Ветка препроцессора — #else
133     Объявляет — speed_t baud = ::cfgetospeed(&storage);
134     Выбор ветви — switch (baud)
137       Ветка B0
137         Записывает в value_ значение 0
137         Выходит из ближайшего цикла или switch — break;
138       Ветка B50
138         Записывает в value_ значение 50
138         Выходит из ближайшего цикла или switch — break;
139       Ветка B75
139         Записывает в value_ значение 75
139         Выходит из ближайшего цикла или switch — break;
140       Ветка B110
140         Записывает в value_ значение 110
140         Выходит из ближайшего цикла или switch — break;
141       Ветка B134
141         Записывает в value_ значение 134
141         Выходит из ближайшего цикла или switch — break;
142       Ветка B150
142         Записывает в value_ значение 150
142         Выходит из ближайшего цикла или switch — break;
143       Ветка B200
143         Записывает в value_ значение 200
143         Выходит из ближайшего цикла или switch — break;
144       Ветка B300
144         Записывает в value_ значение 300
144         Выходит из ближайшего цикла или switch — break;
145       Ветка B600
145         Записывает в value_ значение 600
145         Выходит из ближайшего цикла или switch — break;
146       Ветка B1200
146         Записывает в value_ значение 1200
146         Выходит из ближайшего цикла или switch — break;
147       Ветка B1800
147         Записывает в value_ значение 1800
147         Выходит из ближайшего цикла или switch — break;
148       Ветка B2400
148         Записывает в value_ значение 2400
148         Выходит из ближайшего цикла или switch — break;
149       Ветка B4800
149         Записывает в value_ значение 4800
149         Выходит из ближайшего цикла или switch — break;
150       Ветка B9600
150         Записывает в value_ значение 9600
150         Выходит из ближайшего цикла или switch — break;
151       Ветка B19200
151         Записывает в value_ значение 19200
151         Выходит из ближайшего цикла или switch — break;
152       Ветка B38400
152         Записывает в value_ значение 38400
152         Выходит из ближайшего цикла или switch — break;
154       Ветка препроцессора — # ifdef B7200
155         Ветка B7200
155           Записывает в value_ значение 7200
155           Выходит из ближайшего цикла или switch — break;
157       Ветка препроцессора — # ifdef B14400
158         Ветка B14400
158           Записывает в value_ значение 14400
158           Выходит из ближайшего цикла или switch — break;
160       Ветка препроцессора — # ifdef B57600
161         Ветка B57600
161           Записывает в value_ значение 57600
161           Выходит из ближайшего цикла или switch — break;
163       Ветка препроцессора — # ifdef B115200
164         Ветка B115200
164           Записывает в value_ значение 115200
164           Выходит из ближайшего цикла или switch — break;
166       Ветка препроцессора — # ifdef B230400
167         Ветка B230400
167           Записывает в value_ значение 230400
167           Выходит из ближайшего цикла или switch — break;
169       Ветка препроцессора — # ifdef B460800
170         Ветка B460800
170           Записывает в value_ значение 460800
170           Выходит из ближайшего цикла или switch — break;
172       Ветка препроцессора — # ifdef B500000
173         Ветка B500000
173           Записывает в value_ значение 500000
173           Выходит из ближайшего цикла или switch — break;
175       Ветка препроцессора — # ifdef B576000
176         Ветка B576000
176           Записывает в value_ значение 576000
176           Выходит из ближайшего цикла или switch — break;
178       Ветка препроцессора — # ifdef B921600
179         Ветка B921600
179           Записывает в value_ значение 921600
179           Выходит из ближайшего цикла или switch — break;
181       Ветка препроцессора — # ifdef B1000000
182         Ветка B1000000
182           Записывает в value_ значение 1000000
182           Выходит из ближайшего цикла или switch — break;
184       Ветка препроцессора — # ifdef B1152000
185         Ветка B1152000
185           Записывает в value_ значение 1152000
185           Выходит из ближайшего цикла или switch — break;
187       Ветка препроцессора — # ifdef B2000000
188         Ветка B2000000
188           Записывает в value_ значение 2000000
188           Выходит из ближайшего цикла или switch — break;
190       Ветка препроцессора — # ifdef B3000000
191         Ветка B3000000
191           Записывает в value_ значение 3000000
191           Выходит из ближайшего цикла или switch — break;
193       Ветка препроцессора — # ifdef B3500000
194         Ветка B3500000
194           Записывает в value_ значение 3500000
194           Выходит из ближайшего цикла или switch — break;
196       Ветка препроцессора — # ifdef B4000000
197         Ветка B4000000
197           Записывает в value_ значение 4000000
197           Выходит из ближайшего цикла или switch — break;
199       Ветка default
200         Записывает в value_ значение 0
201         Записывает в ec значение asio::error::invalid_argument
202         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
205 Записывает в ec значение asio::error_code()
206 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077975"></a>

## asio::serial_port_base::flow_control::flow_control

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 209 · function

```
asio::serial_port_base::flow_control::flow_control(serial_port_base::flow_control::type t)
```

Границы Ctags · строки 209–218

```
213 Если (t != none && t != software && t != hardware)
215   Объявляет — std::out_of_range ex("invalid flow_control value");
216   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077976"></a>

## asio::serial_port_base::flow_control::store

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 220 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::flow_control::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Границы Ctags · строки 220–285

```
223 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
224   Записывает в storage.fOutxCtsFlow значение FALSE
225   Записывает в storage.fOutxDsrFlow значение FALSE
226   Записывает в storage.fTXContinueOnXoff значение TRUE
227   Записывает в storage.fDtrControl значение DTR_CONTROL_ENABLE
228   Записывает в storage.fDsrSensitivity значение FALSE
229   Записывает в storage.fOutX значение FALSE
230   Записывает в storage.fInX значение FALSE
231   Записывает в storage.fRtsControl значение RTS_CONTROL_ENABLE
232   Выбор ветви — switch (value_)
234     Ветка none
235       Выходит из ближайшего цикла или switch — break;
236     Ветка software
237       Записывает в storage.fOutX значение TRUE
238       Записывает в storage.fInX значение TRUE
239       Выходит из ближайшего цикла или switch — break;
240     Ветка hardware
241       Записывает в storage.fOutxCtsFlow значение TRUE
242       Записывает в storage.fRtsControl значение RTS_CONTROL_HANDSHAKE
243       Выходит из ближайшего цикла или switch — break;
244     Ветка default
245       Выходит из ближайшего цикла или switch — break;
247   Ветка препроцессора — #else
248     Выбор ветви — switch (value_)
250       Ветка none
251         Обновляет storage.c_iflag операцией &= с ~(IXOFF | IXON)
252       Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
253         Обновляет storage.c_cflag операцией &= с ~CRTSCTS
254         Ветка препроцессора — # elif defined(__QNXNTO__)
255           Обновляет storage.c_cflag операцией &= с ~(IHFLOW | OHFLOW)
257       Выходит из ближайшего цикла или switch — break;
258       Ветка software
259         Обновляет storage.c_iflag операцией |= с IXOFF | IXON
260       Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
261         Обновляет storage.c_cflag операцией &= с ~CRTSCTS
262         Ветка препроцессора — # elif defined(__QNXNTO__)
263           Обновляет storage.c_cflag операцией &= с ~(IHFLOW | OHFLOW)
265       Выходит из ближайшего цикла или switch — break;
266       Ветка hardware
267       Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
268         Обновляет storage.c_iflag операцией &= с ~(IXOFF | IXON)
269         Обновляет storage.c_cflag операцией |= с CRTSCTS
270         Выходит из ближайшего цикла или switch — break;
271         Ветка препроцессора — # elif defined(__QNXNTO__)
272           Обновляет storage.c_iflag операцией &= с ~(IXOFF | IXON)
273           Обновляет storage.c_cflag операцией |= с (IHFLOW | OHFLOW)
274           Выходит из ближайшего цикла или switch — break;
275           Ветка препроцессора — # else
276             Записывает в ec значение asio::error::operation_not_supported
277             Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
279       Ветка default
280         Выходит из ближайшего цикла или switch — break;
283 Записывает в ec значение asio::error_code()
284 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077977"></a>

## asio::serial_port_base::flow_control::load

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 287 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::flow_control::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Границы Ctags с фрагментами · строки 287–326

```
290 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
291   Если (storage.fOutX && storage.fInX)
293     Записывает в value_ значение software
295   Иначе
295     Если (storage.fOutxCtsFlow && storage.fRtsControl == RTS_CONTROL_HANDSHAKE)
297       Записывает в value_ значение hardware
299     Иначе
301       Записывает в value_ значение none
303   Ветка препроцессора — #else
304     Если (storage.c_iflag & (IXOFF | IXON))
306       Записывает в value_ значение software
308     Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
309       Объявляет — else if (storage.c_cflag & CRTSCTS)
311       Записывает в value_ значение hardware
313       Ветка препроцессора — # elif defined(__QNXNTO__)
314         Объявляет — else if (storage.c_cflag & IHFLOW && storage.c_cflag & OHFLOW)
316         Записывает в value_ значение hardware
319     Операция — else { value_ = none; }
324 Записывает в ec значение asio::error_code()
325 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077978"></a>

## asio::serial_port_base::parity::parity

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 328 · function

```
asio::serial_port_base::parity::parity(serial_port_base::parity::type t)
```

Границы Ctags · строки 328–336

```
331 Если (t != none && t != odd && t != even)
333   Объявляет — std::out_of_range ex("invalid parity value");
334   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077979"></a>

## asio::serial_port_base::parity::store

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 338 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::parity::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Границы Ctags · строки 338–383

```
341 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
342   Выбор ветви — switch (value_)
344     Ветка none
345       Записывает в storage.fParity значение FALSE
346       Записывает в storage.Parity значение NOPARITY
347       Выходит из ближайшего цикла или switch — break;
348     Ветка odd
349       Записывает в storage.fParity значение TRUE
350       Записывает в storage.Parity значение ODDPARITY
351       Выходит из ближайшего цикла или switch — break;
352     Ветка even
353       Записывает в storage.fParity значение TRUE
354       Записывает в storage.Parity значение EVENPARITY
355       Выходит из ближайшего цикла или switch — break;
356     Ветка default
357       Выходит из ближайшего цикла или switch — break;
359   Ветка препроцессора — #else
360     Выбор ветви — switch (value_)
362       Ветка none
363         Обновляет storage.c_iflag операцией |= с IGNPAR
364         Обновляет storage.c_cflag операцией &= с ~(PARENB | PARODD)
365         Выходит из ближайшего цикла или switch — break;
366       Ветка even
367         Обновляет storage.c_iflag операцией &= с ~(IGNPAR | PARMRK)
368         Обновляет storage.c_iflag операцией |= с INPCK
369         Обновляет storage.c_cflag операцией |= с PARENB
370         Обновляет storage.c_cflag операцией &= с ~PARODD
371         Выходит из ближайшего цикла или switch — break;
372       Ветка odd
373         Обновляет storage.c_iflag операцией &= с ~(IGNPAR | PARMRK)
374         Обновляет storage.c_iflag операцией |= с INPCK
375         Обновляет storage.c_cflag операцией |= с (PARENB | PARODD)
376         Выходит из ближайшего цикла или switch — break;
377       Ветка default
378         Выходит из ближайшего цикла или switch — break;
381 Записывает в ec значение asio::error_code()
382 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077980"></a>

## asio::serial_port_base::parity::load

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 385 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::parity::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Границы Ctags · строки 385–420

```
388 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
389   Если (storage.Parity == EVENPARITY)
391     Записывает в value_ значение even
393   Иначе
393     Если (storage.Parity == ODDPARITY)
395       Записывает в value_ значение odd
397     Иначе
399       Записывает в value_ значение none
401   Ветка препроцессора — #else
402     Если (storage.c_cflag & PARENB)
404       Если (storage.c_cflag & PARODD)
406         Записывает в value_ значение odd
408       Иначе
410         Записывает в value_ значение even
413     Иначе
415       Записывает в value_ значение none
418 Записывает в ec значение asio::error_code()
419 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077981"></a>

## asio::serial_port_base::stop_bits::stop_bits

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 422 · function

```
asio::serial_port_base::stop_bits::stop_bits(serial_port_base::stop_bits::type t)
```

Границы Ctags · строки 422–431

```
426 Если (t != one && t != onepointfive && t != two)
428   Объявляет — std::out_of_range ex("invalid stop_bits value");
429   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077982"></a>

## asio::serial_port_base::stop_bits::store

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 433 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::stop_bits::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Границы Ctags · строки 433–467

```
436 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
437   Выбор ветви — switch (value_)
439     Ветка one
440       Записывает в storage.StopBits значение ONESTOPBIT
441       Выходит из ближайшего цикла или switch — break;
442     Ветка onepointfive
443       Записывает в storage.StopBits значение ONE5STOPBITS
444       Выходит из ближайшего цикла или switch — break;
445     Ветка two
446       Записывает в storage.StopBits значение TWOSTOPBITS
447       Выходит из ближайшего цикла или switch — break;
448     Ветка default
449       Выходит из ближайшего цикла или switch — break;
451   Ветка препроцессора — #else
452     Выбор ветви — switch (value_)
454       Ветка one
455         Обновляет storage.c_cflag операцией &= с ~CSTOPB
456         Выходит из ближайшего цикла или switch — break;
457       Ветка two
458         Обновляет storage.c_cflag операцией |= с CSTOPB
459         Выходит из ближайшего цикла или switch — break;
460       Ветка default
461         Записывает в ec значение asio::error::operation_not_supported
462         Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
465 Записывает в ec значение asio::error_code()
466 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077983"></a>

## asio::serial_port_base::stop_bits::load

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 469 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::stop_bits::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Границы Ctags · строки 469–494

```
472 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
473   Если (storage.StopBits == ONESTOPBIT)
475     Записывает в value_ значение one
477   Иначе
477     Если (storage.StopBits == ONE5STOPBITS)
479       Записывает в value_ значение onepointfive
481     Иначе
481       Если (storage.StopBits == TWOSTOPBITS)
483         Записывает в value_ значение two
485       Иначе
487         Записывает в value_ значение one
489   Ветка препроцессора — #else
490     Записывает в value_ значение (storage.c_cflag & CSTOPB) ? two : one
492 Записывает в ec значение asio::error_code()
493 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077984"></a>

## asio::serial_port_base::character_size::character_size

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 496 · function

```
asio::serial_port_base::character_size::character_size(unsigned int t)
```

Границы Ctags · строки 496–504

```
499 Если (t < 5 || t > 8)
501   Объявляет — std::out_of_range ex("invalid character_size value");
502   Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2077985"></a>

## asio::serial_port_base::character_size::store

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 506 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::character_size::store(ASIO_OPTION_STORAGE & storage,asio::error_code & ec) const
```

Границы Ctags · строки 506–524

```
509 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
510   Записывает в storage.ByteSize значение value_
511   Ветка препроцессора — #else
512     Обновляет storage.c_cflag операцией &= с ~CSIZE
513     Выбор ветви — switch (value_)
515       Ветка 5
515         Обновляет storage.c_cflag операцией |= с CS5
515         Выходит из ближайшего цикла или switch — break;
516       Ветка 6
516         Обновляет storage.c_cflag операцией |= с CS6
516         Выходит из ближайшего цикла или switch — break;
517       Ветка 7
517         Обновляет storage.c_cflag операцией |= с CS7
517         Выходит из ближайшего цикла или switch — break;
518       Ветка 8
518         Обновляет storage.c_cflag операцией |= с CS8
518         Выходит из ближайшего цикла или switch — break;
519       Ветка default
519         Выходит из ближайшего цикла или switch — break;
522 Записывает в ec значение asio::error_code()
523 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077986"></a>

## asio::serial_port_base::character_size::load

Source/ThirdParty/asio/1.30.2/asio/impl/serial_port_base.ipp, строка 526 · function

```
ASIO_SYNC_OP_VOID asio::serial_port_base::character_size::load(const ASIO_OPTION_STORAGE & storage,asio::error_code & ec)
```

Границы Ctags · строки 526–544

```
529 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
530   Записывает в value_ значение storage.ByteSize
531   Ветка препроцессора — #else
532     Если ((storage.c_cflag & CSIZE) == CS5)
532       Записывает в value_ значение 5
533     Иначе
533       Если ((storage.c_cflag & CSIZE) == CS6)
533         Записывает в value_ значение 6
534       Иначе
534         Если ((storage.c_cflag & CSIZE) == CS7)
534           Записывает в value_ значение 7
535         Иначе
535           Если ((storage.c_cflag & CSIZE) == CS8)
535             Записывает в value_ значение 8
536           Иначе
539             Записывает в value_ значение 8
542 Записывает в ec значение asio::error_code()
543 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2077987"></a>

## asio::detail::spawned_thread_rethrow

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 44 · function

```
void asio::detail::spawned_thread_rethrow(void * ex)
```

AST · строки 44–48

```
46 Если (*static_cast<exception_ptr*>(ex))
47   Вызывает rethrow_exception(*static_cast<exception_ptr*>(ex))
```

<a id="sym-2077988"></a>

## asio::detail::spawned_coroutine_thread::spawned_coroutine_thread

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 65 · function

```
asio::detail::spawned_coroutine_thread::spawned_coroutine_thread(caller_type & caller)
```

AST · строки 65–70

```
66 Инициализирует — : caller_(caller), on_suspend_fn_(0), on_suspend_arg_(0)
69 Пустое тело функции.
```

<a id="sym-2077989"></a>

## asio::detail::spawned_coroutine_thread::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 73 · function

```
spawned_thread_base * asio::detail::spawned_coroutine_thread::spawn(F && f,const boost::coroutines::attributes & attributes,cancellation_slot parent_cancel_slot=cancellation_slot (),cancellation_state cancel_state=cancellation_state ())
```

AST · строки 73–85

```
78 Объявляет — spawned_coroutine_thread* spawned_thread = 0;
79 Объявляет — callee_type callee(entry_point<decay_t<F>>( static_cast<F&&>(f), &spawned_thread), attributes);
81 Вызывает spawned_thread->callee_.swap(callee)
82 Записывает в spawned_thread->parent_cancellation_slot_ значение parent_cancel_slot
83 Записывает в spawned_thread->cancellation_state_ значение cancel_state
84 Возвращает spawned_thread
```

<a id="sym-2077990"></a>

## asio::detail::spawned_coroutine_thread::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 88 · function

```
spawned_thread_base * asio::detail::spawned_coroutine_thread::spawn(F && f,cancellation_slot parent_cancel_slot=cancellation_slot (),cancellation_state cancel_state=cancellation_state ())
```

AST · строки 88–94

```
92 Возвращает spawn(static_cast<F&&>(f), boost::coroutines::attributes(), parent_cancel_slot, cancel_state)
```

<a id="sym-2077991"></a>

## asio::detail::spawned_coroutine_thread::resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 96 · function

```
void asio::detail::spawned_coroutine_thread::resume()
```

AST · строки 96–106

```
98 Вызывает callee_()
99 Если (on_suspend_fn_)
101   Объявляет — void (*fn)(void*) = on_suspend_fn_;
102   Объявляет — void* arg = on_suspend_arg_;
103   Записывает в on_suspend_fn_ значение 0
104   Вызывает fn(arg)
```

<a id="sym-2077992"></a>

## asio::detail::spawned_coroutine_thread::suspend_with

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 108 · function

```
void asio::detail::spawned_coroutine_thread::suspend_with(void (* fn)(void *),void * arg)
```

AST · строки 108–117

```
110 Если (throw_if_cancelled_)
111   Если (!!cancellation_state_.cancelled())
112     Вызывает throw_error(asio::error::operation_aborted, "yield")
113 Записывает в has_context_switched_ значение true
114 Записывает в on_suspend_fn_ значение fn
115 Записывает в on_suspend_arg_ значение arg
116 Вызывает caller_()
```

<a id="sym-2077993"></a>

## asio::detail::spawned_coroutine_thread::destroy

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 119 · function

```
void asio::detail::spawned_coroutine_thread::destroy()
```

AST · строки 119–125

```
121 Объявляет — callee_type callee;
122 Вызывает callee.swap(callee_)
123 Если (terminal_)
124   Вызывает callee()
```

<a id="sym-2077994"></a>

## asio::detail::spawned_coroutine_thread::entry_point::entry_point

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 133 · function

```
asio::detail::spawned_coroutine_thread::entry_point::entry_point(F && f,spawned_coroutine_thread ** spawned_thread_out)
```

AST · строки 133–138

```
135 Инициализирует — : function_(static_cast<F&&>(f)), spawned_thread_out_(spawned_thread_out)
137 Пустое тело функции.
```

<a id="sym-2077995"></a>

## asio::detail::spawned_coroutine_thread::entry_point::operator ()

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 140 · function

```
void asio::detail::spawned_coroutine_thread::entry_point::operator ()(caller_type & caller)
```

AST с фрагментами · строки 140–167

```
142 Объявляет — Function function(static_cast<Function&&>(function_));
143 Объявляет — spawned_coroutine_thread spawned_thread(caller);
144 Записывает в *spawned_thread_out_ значение &spawned_thread
145 Записывает в spawned_thread_out_ значение 0
146 Вызывает spawned_thread.suspend()
147 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
148   Фрагмент с неоднозначным синтаксисом — try
151 Вызывает function(&spawned_thread)
152 Записывает в spawned_thread.terminal_ значение true
153 Вызывает spawned_thread.suspend()
155 Ветка препроцессора — #if !defined(ASIO_NO_EXCEPTIONS)
156   Вложенное определение — catch (const boost::coroutines::detail::forced_unwind&)
160   Вложенное определение — catch (...)
```

<a id="sym-2077996"></a>

## asio::detail::spawned_fiber_thread::spawned_fiber_thread

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 190 · function

```
asio::detail::spawned_fiber_thread::spawned_fiber_thread(fiber_type && caller)
```

AST · строки 190–195

```
191 Инициализирует — : caller_(static_cast<fiber_type&&>(caller)), on_suspend_fn_(0), on_suspend_arg_(0)
194 Пустое тело функции.
```

<a id="sym-2077997"></a>

## asio::detail::spawned_fiber_thread::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 198 · function

```
spawned_thread_base * asio::detail::spawned_fiber_thread::spawn(allocator_arg_t,StackAllocator && stack_allocator,F && f,cancellation_slot parent_cancel_slot=cancellation_slot (),cancellation_state cancel_state=cancellation_state ())
```

AST · строки 198–214

```
204 Объявляет — spawned_fiber_thread* spawned_thread = 0;
205 Объявляет — fiber_type callee(allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), entry_point<decay_t<F>>( static_cast<F&&>(f), &spawned_thread));
209 Записывает в callee значение fiber_type(static_cast<fiber_type&&>(callee)).resume()
210 Записывает в spawned_thread->callee_ значение static_cast<fiber_type&&>(callee)
211 Записывает в spawned_thread->parent_cancellation_slot_ значение parent_cancel_slot
212 Записывает в spawned_thread->cancellation_state_ значение cancel_state
213 Возвращает spawned_thread
```

<a id="sym-2077998"></a>

## asio::detail::spawned_fiber_thread::spawn

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 217 · function

```
spawned_thread_base * asio::detail::spawned_fiber_thread::spawn(F && f,cancellation_slot parent_cancel_slot=cancellation_slot (),cancellation_state cancel_state=cancellation_state ())
```

AST · строки 217–223

```
221 Возвращает spawn(allocator_arg_t(), boost::context::fixedsize_stack(), static_cast<F&&>(f), parent_cancel_slot, cancel_state)
```

<a id="sym-2077999"></a>

## asio::detail::spawned_fiber_thread::resume

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 225 · function

```
void asio::detail::spawned_fiber_thread::resume()
```

AST · строки 225–235

```
227 Записывает в callee_ значение fiber_type(static_cast<fiber_type&&>(callee_)).resume()
228 Если (on_suspend_fn_)
230   Объявляет — void (*fn)(void*) = on_suspend_fn_;
231   Объявляет — void* arg = on_suspend_arg_;
232   Записывает в on_suspend_fn_ значение 0
233   Вызывает fn(arg)
```

<a id="sym-2078000"></a>

## asio::detail::spawned_fiber_thread::suspend_with

Source/ThirdParty/asio/1.30.2/asio/impl/spawn.hpp, строка 237 · function

```
void asio::detail::spawned_fiber_thread::suspend_with(void (* fn)(void *),void * arg)
```

AST · строки 237–246

```
239 Если (throw_if_cancelled_)
240   Если (!!cancellation_state_.cancelled())
241     Вызывает throw_error(asio::error::operation_aborted, "yield")
242 Записывает в has_context_switched_ значение true
243 Записывает в on_suspend_fn_ значение fn
244 Записывает в on_suspend_arg_ значение arg
245 Записывает в caller_ значение fiber_type(static_cast<fiber_type&&>(caller_)).resume()
```

