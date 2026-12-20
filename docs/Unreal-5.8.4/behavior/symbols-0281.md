# Записи 280001–281000

[По модулям](README.md) · [Предыдущий том](symbols-0280.md) · [Следующий том](symbols-0282.md)

<a id="sym-280001"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 446 · function

```
iree::testing::TEST_F(LoopTest,WaitOneImmediate)
```

AST · строки 446–473

```
447 Вызывает IREE_TRACE_SCOPE()
450 Объявляет — iree_event_t event;
451 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event))
452 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
454 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
457 Вызывает IREE_ASSERT_OK(iree_loop_wait_one( loop, wait_source, iree_immediate_timeout(), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
467 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
469 Вызывает IREE_ASSERT_OK(loop_status)
470 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
472 Вызывает iree_event_deinitialize(&event)
```

<a id="sym-280002"></a>

## iree::testing::TEST_F::__anond5d1aafa1402

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 459 · function

```
iree::testing::TEST_F::__anond5d1aafa1402(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 459–465

```
459 Захват лямбды — []
460 Вызывает IREE_TRACE_SCOPE()
461 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
462 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
463 Записывает в user_data->did_wait_callback значение true
464 Возвращает iree_ok_status()
```

<a id="sym-280003"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 476 · function

```
iree::testing::TEST_F(LoopTest,WaitOneTimeout)
```

AST · строки 476–503

```
477 Вызывает IREE_TRACE_SCOPE()
480 Объявляет — iree_event_t event;
481 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event))
482 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
484 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
487 Вызывает IREE_ASSERT_OK(iree_loop_wait_one( loop, wait_source, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
497 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
499 Вызывает IREE_ASSERT_OK(loop_status)
500 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
502 Вызывает iree_event_deinitialize(&event)
```

<a id="sym-280004"></a>

## iree::testing::TEST_F::__anond5d1aafa1502

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 489 · function

```
iree::testing::TEST_F::__anond5d1aafa1502(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 489–495

```
489 Захват лямбды — []
490 Вызывает IREE_TRACE_SCOPE()
491 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
492 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
493 Записывает в user_data->did_wait_callback значение true
494 Возвращает iree_ok_status()
```

<a id="sym-280005"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 507 · function

```
iree::testing::TEST_F(LoopTest,WaitOneTimeoutNoAbort)
```

AST · строки 507–555

```
508 Вызывает IREE_TRACE_SCOPE()
511 Объявляет — iree_event_t event;
512 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event))
513 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
515 Объявляет — struct UserData { bool did_wait_callback = false; bool did_call_callback = false; } user_data;
521 Вызывает IREE_ASSERT_OK(iree_loop_wait_one( loop, wait_source, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; // Call that should still be issued correctly. // Note that we queue it here as if we did it outside the wait we'd // immediately execute it on out-of-order implementations. IREE_EXPECT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_call_callback); user_data->did_call_callback = true; return iree_ok_status(); }, user_data)); return iree_ok_status(); }, &user_data))
548 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
550 Вызывает IREE_ASSERT_OK(loop_status)
551 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
552 Вызывает EXPECT_TRUE(user_data.did_call_callback)
554 Вызывает iree_event_deinitialize(&event)
```

<a id="sym-280006"></a>

## iree::testing::TEST_F::__anond5d1aafa1602

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 523 · function

```
iree::testing::TEST_F::__anond5d1aafa1602(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 523–545

```
523 Захват лямбды — []
524 Вызывает IREE_TRACE_SCOPE()
525 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
526 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
527 Записывает в user_data->did_wait_callback значение true
532 Вызывает IREE_EXPECT_OK(iree_loop_call( loop, IREE_LOOP_PRIORITY_DEFAULT, +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); EXPECT_FALSE(user_data->did_call_callback); user_data->did_call_callback = true; return iree_ok_status(); }, user_data))
544 Возвращает iree_ok_status()
```

<a id="sym-280007"></a>

## iree::testing::TEST_F::__anond5d1aafa1602::__anond5d1aafa1702

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 534 · function

```
iree::testing::TEST_F::__anond5d1aafa1602::__anond5d1aafa1702(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 534–541

```
534 Захват лямбды — []
535 Вызывает IREE_TRACE_SCOPE()
536 Вызывает IREE_EXPECT_OK(status)
537 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
538 Вызывает EXPECT_FALSE(user_data->did_call_callback)
539 Записывает в user_data->did_call_callback значение true
540 Возвращает iree_ok_status()
```

<a id="sym-280008"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 558 · function

```
iree::testing::TEST_F(LoopTest,WaitOneSignaled)
```

AST · строки 558–585

```
559 Вызывает IREE_TRACE_SCOPE()
562 Объявляет — iree_event_t event;
563 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/true, &event))
564 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
566 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
569 Вызывает IREE_ASSERT_OK(iree_loop_wait_one( loop, wait_source, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
579 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
581 Вызывает IREE_ASSERT_OK(loop_status)
582 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
584 Вызывает iree_event_deinitialize(&event)
```

<a id="sym-280009"></a>

## iree::testing::TEST_F::__anond5d1aafa1802

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 571 · function

```
iree::testing::TEST_F::__anond5d1aafa1802(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 571–577

```
571 Захват лямбды — []
572 Вызывает IREE_TRACE_SCOPE()
573 Вызывает IREE_EXPECT_OK(status)
574 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
575 Записывает в user_data->did_wait_callback значение true
576 Возвращает iree_ok_status()
```

<a id="sym-280010"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 588 · function

```
iree::testing::TEST_F(LoopTest,WaitOneBlocking)
```

AST · строки 588–630

```
589 Вызывает IREE_TRACE_SCOPE()
592 Объявляет — iree_event_t event;
593 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event))
594 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
604 Объявляет — std::thread thread([&]() { IREE_TRACE_SCOPE(); std::this_thread::sleep_for(std::chrono::milliseconds(50)); iree_event_set(&event); });
610 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
613 Вызывает IREE_ASSERT_OK(iree_loop_wait_one( loop, wait_source, iree_make_timeout_ms(2000), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
623 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
625 Вызывает IREE_ASSERT_OK(loop_status)
626 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
628 Вызывает thread.join()
629 Вызывает iree_event_deinitialize(&event)
```

<a id="sym-280011"></a>

## iree::testing::TEST_F::__anond5d1aafa1902

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 604 · function

```
iree::testing::TEST_F::__anond5d1aafa1902()
```

Лямбда AST · строки 604–608

```
604 Захват лямбды — [&]
605 Вызывает IREE_TRACE_SCOPE()
606 Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(50))
607 Вызывает iree_event_set(&event)
```

<a id="sym-280012"></a>

## iree::testing::TEST_F::__anond5d1aafa1a02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 615 · function

```
iree::testing::TEST_F::__anond5d1aafa1a02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 615–621

```
615 Захват лямбды — []
616 Вызывает IREE_TRACE_SCOPE()
617 Вызывает IREE_EXPECT_OK(status)
618 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
619 Записывает в user_data->did_wait_callback значение true
620 Возвращает iree_ok_status()
```

<a id="sym-280013"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 637 · function

```
iree::testing::TEST_F(LoopTest,WaitAnyImmediate)
```

AST · строки 637–673

```
638 Вызывает IREE_TRACE_SCOPE()
641 Объявляет — iree_event_t event_a;
642 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event_a))
643 Объявляет — iree_wait_source_t wait_source_a = iree_event_await(&event_a);
644 Объявляет — iree_event_t event_b;
645 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event_b))
646 Объявляет — iree_wait_source_t wait_source_b = iree_event_await(&event_b);
648 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source_a, wait_source_b, };
652 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
655 Вызывает IREE_ASSERT_OK(iree_loop_wait_any( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_immediate_timeout(), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
666 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
668 Вызывает IREE_ASSERT_OK(loop_status)
669 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
671 Вызывает iree_event_deinitialize(&event_a)
672 Вызывает iree_event_deinitialize(&event_b)
```

<a id="sym-280014"></a>

## iree::testing::TEST_F::__anond5d1aafa1b02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 658 · function

```
iree::testing::TEST_F::__anond5d1aafa1b02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 658–664

```
658 Захват лямбды — []
659 Вызывает IREE_TRACE_SCOPE()
660 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
661 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
662 Записывает в user_data->did_wait_callback значение true
663 Возвращает iree_ok_status()
```

<a id="sym-280015"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 676 · function

```
iree::testing::TEST_F(LoopTest,WaitAnyTimeout)
```

AST · строки 676–712

```
677 Вызывает IREE_TRACE_SCOPE()
680 Объявляет — iree_event_t event_a;
681 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event_a))
682 Объявляет — iree_wait_source_t wait_source_a = iree_event_await(&event_a);
683 Объявляет — iree_event_t event_b;
684 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event_b))
685 Объявляет — iree_wait_source_t wait_source_b = iree_event_await(&event_b);
687 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source_a, wait_source_b, };
691 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
694 Вызывает IREE_ASSERT_OK(iree_loop_wait_any( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
705 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
707 Вызывает IREE_ASSERT_OK(loop_status)
708 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
710 Вызывает iree_event_deinitialize(&event_a)
711 Вызывает iree_event_deinitialize(&event_b)
```

<a id="sym-280016"></a>

## iree::testing::TEST_F::__anond5d1aafa1c02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 697 · function

```
iree::testing::TEST_F::__anond5d1aafa1c02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 697–703

```
697 Захват лямбды — []
698 Вызывает IREE_TRACE_SCOPE()
699 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
700 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
701 Записывает в user_data->did_wait_callback значение true
702 Возвращает iree_ok_status()
```

<a id="sym-280017"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 715 · function

```
iree::testing::TEST_F(LoopTest,WaitAnySignaled)
```

AST · строки 715–755

```
716 Вызывает IREE_TRACE_SCOPE()
719 Объявляет — iree_event_t event;
720 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/true, &event))
721 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
724 Объявляет — iree_event_t unresolved_event;
725 Вызывает IREE_ASSERT_OK( iree_event_initialize(/*initial_state=*/false, &unresolved_event))
727 Объявляет — iree_wait_source_t unresolved_wait_source = iree_event_await(&unresolved_event);
730 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source, unresolved_wait_source, };
734 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
737 Вызывает IREE_ASSERT_OK(iree_loop_wait_any( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
748 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
750 Вызывает IREE_ASSERT_OK(loop_status)
751 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
753 Вызывает iree_event_deinitialize(&event)
754 Вызывает iree_event_deinitialize(&unresolved_event)
```

<a id="sym-280018"></a>

## iree::testing::TEST_F::__anond5d1aafa1d02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 740 · function

```
iree::testing::TEST_F::__anond5d1aafa1d02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 740–746

```
740 Захват лямбды — []
741 Вызывает IREE_TRACE_SCOPE()
742 Вызывает IREE_EXPECT_OK(status)
743 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
744 Записывает в user_data->did_wait_callback значение true
745 Возвращает iree_ok_status()
```

<a id="sym-280019"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 758 · function

```
iree::testing::TEST_F(LoopTest,WaitAnyBlocking)
```

AST · строки 758–813

```
759 Вызывает IREE_TRACE_SCOPE()
762 Объявляет — iree_event_t event;
763 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event))
764 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
767 Объявляет — iree_event_t unresolved_event;
768 Вызывает IREE_ASSERT_OK( iree_event_initialize(/*initial_state=*/false, &unresolved_event))
770 Объявляет — iree_wait_source_t unresolved_wait_source = iree_event_await(&unresolved_event);
781 Объявляет — std::thread thread([&]() { IREE_TRACE_SCOPE(); std::this_thread::sleep_for(std::chrono::milliseconds(50)); iree_event_set(&event); });
787 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source, unresolved_wait_source, };
791 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
794 Вызывает IREE_ASSERT_OK(iree_loop_wait_any( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_make_timeout_ms(2000), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
805 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
807 Вызывает IREE_ASSERT_OK(loop_status)
808 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
810 Вызывает thread.join()
811 Вызывает iree_event_deinitialize(&event)
812 Вызывает iree_event_deinitialize(&unresolved_event)
```

<a id="sym-280020"></a>

## iree::testing::TEST_F::__anond5d1aafa1e02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 781 · function

```
iree::testing::TEST_F::__anond5d1aafa1e02()
```

Лямбда AST · строки 781–785

```
781 Захват лямбды — [&]
782 Вызывает IREE_TRACE_SCOPE()
783 Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(50))
784 Вызывает iree_event_set(&event)
```

<a id="sym-280021"></a>

## iree::testing::TEST_F::__anond5d1aafa1f02

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 797 · function

```
iree::testing::TEST_F::__anond5d1aafa1f02(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 797–803

```
797 Захват лямбды — []
798 Вызывает IREE_TRACE_SCOPE()
799 Вызывает IREE_EXPECT_OK(status)
800 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
801 Записывает в user_data->did_wait_callback значение true
802 Возвращает iree_ok_status()
```

<a id="sym-280022"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 820 · function

```
iree::testing::TEST_F(LoopTest,WaitAllImmediate)
```

AST · строки 820–856

```
821 Вызывает IREE_TRACE_SCOPE()
824 Объявляет — iree_event_t event_a;
825 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event_a))
826 Объявляет — iree_wait_source_t wait_source_a = iree_event_await(&event_a);
827 Объявляет — iree_event_t event_b;
828 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/true, &event_b))
829 Объявляет — iree_wait_source_t wait_source_b = iree_event_await(&event_b);
831 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source_a, wait_source_b, };
835 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
838 Вызывает IREE_ASSERT_OK(iree_loop_wait_all( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_immediate_timeout(), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
849 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
851 Вызывает IREE_ASSERT_OK(loop_status)
852 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
854 Вызывает iree_event_deinitialize(&event_a)
855 Вызывает iree_event_deinitialize(&event_b)
```

<a id="sym-280023"></a>

## iree::testing::TEST_F::__anond5d1aafa2002

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 841 · function

```
iree::testing::TEST_F::__anond5d1aafa2002(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 841–847

```
841 Захват лямбды — []
842 Вызывает IREE_TRACE_SCOPE()
843 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
844 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
845 Записывает в user_data->did_wait_callback значение true
846 Возвращает iree_ok_status()
```

<a id="sym-280024"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 859 · function

```
iree::testing::TEST_F(LoopTest,WaitAllTimeout)
```

AST · строки 859–895

```
860 Вызывает IREE_TRACE_SCOPE()
863 Объявляет — iree_event_t event_a;
864 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event_a))
865 Объявляет — iree_wait_source_t wait_source_a = iree_event_await(&event_a);
866 Объявляет — iree_event_t event_b;
867 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/true, &event_b))
868 Объявляет — iree_wait_source_t wait_source_b = iree_event_await(&event_b);
870 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source_a, wait_source_b, };
874 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
877 Вызывает IREE_ASSERT_OK(iree_loop_wait_all( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
888 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
890 Вызывает IREE_ASSERT_OK(loop_status)
891 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
893 Вызывает iree_event_deinitialize(&event_a)
894 Вызывает iree_event_deinitialize(&event_b)
```

<a id="sym-280025"></a>

## iree::testing::TEST_F::__anond5d1aafa2102

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 880 · function

```
iree::testing::TEST_F::__anond5d1aafa2102(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 880–886

```
880 Захват лямбды — []
881 Вызывает IREE_TRACE_SCOPE()
882 Вызывает IREE_EXPECT_STATUS_IS(IREE_STATUS_DEADLINE_EXCEEDED, status)
883 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
884 Записывает в user_data->did_wait_callback значение true
885 Возвращает iree_ok_status()
```

<a id="sym-280026"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 898 · function

```
iree::testing::TEST_F(LoopTest,WaitAllSignaled)
```

AST · строки 898–934

```
899 Вызывает IREE_TRACE_SCOPE()
902 Объявляет — iree_event_t event_a;
903 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/true, &event_a))
904 Объявляет — iree_wait_source_t wait_source_a = iree_event_await(&event_a);
905 Объявляет — iree_event_t event_b;
906 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/true, &event_b))
907 Объявляет — iree_wait_source_t wait_source_b = iree_event_await(&event_b);
909 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source_a, wait_source_b, };
913 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
916 Вызывает IREE_ASSERT_OK(iree_loop_wait_all( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_make_timeout_ms(10), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
927 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
929 Вызывает IREE_ASSERT_OK(loop_status)
930 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
932 Вызывает iree_event_deinitialize(&event_a)
933 Вызывает iree_event_deinitialize(&event_b)
```

<a id="sym-280027"></a>

## iree::testing::TEST_F::__anond5d1aafa2202

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 919 · function

```
iree::testing::TEST_F::__anond5d1aafa2202(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 919–925

```
919 Захват лямбды — []
920 Вызывает IREE_TRACE_SCOPE()
921 Вызывает IREE_EXPECT_OK(status)
922 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
923 Записывает в user_data->did_wait_callback значение true
924 Возвращает iree_ok_status()
```

<a id="sym-280028"></a>

## iree::testing::TEST_F

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 937 · function

```
iree::testing::TEST_F(LoopTest,WaitAllBlocking)
```

AST · строки 937–991

```
938 Вызывает IREE_TRACE_SCOPE()
941 Объявляет — iree_event_t event;
942 Вызывает IREE_ASSERT_OK(iree_event_initialize(/*initial_state=*/false, &event))
943 Объявляет — iree_wait_source_t wait_source = iree_event_await(&event);
946 Объявляет — iree_event_t resolved_event;
947 Вызывает IREE_ASSERT_OK( iree_event_initialize(/*initial_state=*/true, &resolved_event))
949 Объявляет — iree_wait_source_t resolved_wait_source = iree_event_await(&resolved_event);
959 Объявляет — std::thread thread([&]() { IREE_TRACE_SCOPE(); std::this_thread::sleep_for(std::chrono::milliseconds(50)); iree_event_set(&event); });
965 Объявляет — iree_wait_source_t wait_sources[2] = { wait_source, resolved_wait_source, };
969 Объявляет — struct UserData { bool did_wait_callback = false; } user_data;
972 Вызывает IREE_ASSERT_OK(iree_loop_wait_all( loop, IREE_ARRAYSIZE(wait_sources), wait_sources, iree_make_timeout_ms(2000), +[](void* user_data_ptr, iree_loop_t loop, iree_status_t status) { IREE_TRACE_SCOPE(); IREE_EXPECT_OK(status); auto* user_data = reinterpret_cast<UserData*>(user_data_ptr); user_data->did_wait_callback = true; return iree_ok_status(); }, &user_data))
983 Вызывает IREE_ASSERT_OK(iree_loop_drain(loop, iree_infinite_timeout()))
985 Вызывает IREE_ASSERT_OK(loop_status)
986 Вызывает EXPECT_TRUE(user_data.did_wait_callback)
988 Вызывает thread.join()
989 Вызывает iree_event_deinitialize(&event)
990 Вызывает iree_event_deinitialize(&resolved_event)
```

<a id="sym-280029"></a>

## iree::testing::TEST_F::__anond5d1aafa2302

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 959 · function

```
iree::testing::TEST_F::__anond5d1aafa2302()
```

Лямбда AST · строки 959–963

```
959 Захват лямбды — [&]
960 Вызывает IREE_TRACE_SCOPE()
961 Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(50))
962 Вызывает iree_event_set(&event)
```

<a id="sym-280030"></a>

## iree::testing::TEST_F::__anond5d1aafa2402

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/loop_test.h, строка 975 · function

```
iree::testing::TEST_F::__anond5d1aafa2402(void* user_data_ptr, iree_loop_t loop, iree_status_t status)
```

Лямбда AST · строки 975–981

```
975 Захват лямбды — []
976 Вызывает IREE_TRACE_SCOPE()
977 Вызывает IREE_EXPECT_OK(status)
978 Объявляет — auto* user_data = reinterpret_cast<UserData*>(user_data_ptr);
979 Записывает в user_data->did_wait_callback значение true
980 Возвращает iree_ok_status()
```

<a id="sym-280031"></a>

## iree_snprintf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/printf.h, строка 33 · prototype

```
IREE_PRINTF_ATTRIBUTE (3,4)int iree_snprintf(char * buffer,size_t count,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-280032"></a>

## iree_vsnprintf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/printf.h, строка 36 · prototype

```
int iree_vsnprintf(char * buffer,size_t count,const char * format,va_list varargs)
```

Комментарий исходника

```
Like iree_snprintf but takes a va_list.
```

<a id="sym-280033"></a>

## iree_fctprintf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/printf.h, строка 44 · prototype

```
IREE_PRINTF_ATTRIBUTE (3,4)int iree_fctprintf(iree_printf_callback_t callback,void * user_data,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-280034"></a>

## iree_vfctprintf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/printf.h, строка 48 · prototype

```
int iree_vfctprintf(iree_printf_callback_t callback,void * user_data,const char * format,va_list varargs)
```

Комментарий исходника

```
Like iree_fctprintf but takes a va_list.
```

<a id="sym-280035"></a>

## iree_status_code_from_errno

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 416 · prototype

```
IREE_API_EXPORT iree_status_code_t iree_status_code_from_errno(int error_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-280036"></a>

## iree_status_code_from_win32_error

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 422 · prototype

```
IREE_API_EXPORT iree_status_code_t iree_status_code_from_win32_error(uint32_t error)
```

Реализация для этой записи пока не установлена.

<a id="sym-280037"></a>

## iree_status_code_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 428 · prototype

```
IREE_API_EXPORT const char * iree_status_code_string(iree_status_code_t code)
```

Комментарий исходника

```
Returns a NUL-terminated string constant for the given status code, such as
IREE_STATUS_UNAVAILABLE = "UNAVAILABLE". Do not rely on string-matching the
result as the exact text may change.
```

<a id="sym-280038"></a>

## iree_status_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 441 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_status_allocate(iree_status_code_t code,const char * file,uint32_t line,iree_string_view_t message)
```

Реализация для этой записи пока не установлена.

<a id="sym-280039"></a>

## iree_status_allocate_f

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 448 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t IREE_PRINTF_ATTRIBUTE (4,5) iree_status_allocate_f(iree_status_code_t code,const char * file,uint32_t line,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-280040"></a>

## iree_status_allocate_vf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 452 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_status_allocate_vf(iree_status_code_t code,const char * file,uint32_t line,const char * format,va_list varargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-280041"></a>

## iree_status_allocate_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 461 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_status_allocate_copy(iree_status_code_t code,iree_string_view_t file,uint32_t line,iree_string_view_t message)
```

Реализация для этой записи пока не установлена.

<a id="sym-280042"></a>

## iree_status_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 467 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_status_clone(iree_status_t status)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 139](symbols-0282.md#sym-281806)

<a id="sym-280043"></a>

## iree_status_freeze

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 473 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_status_freeze(iree_status_t status)
```

Реализация для этой записи пока не установлена.

<a id="sym-280044"></a>

## iree_status_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 476 · prototype

```
IREE_API_EXPORT void iree_status_free(iree_status_t status)
```

Комментарий исходника

```
Frees |status| if it has any associated storage.
```

<a id="sym-280045"></a>

## iree_status_ignore

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 480 · prototype

```
IREE_API_EXPORT iree_status_t iree_status_ignore(iree_status_t status)
```

Комментарий исходника

```
Ignores |status| regardless of its value and frees any associated payloads.
Returns an OK status that can be used when chaining.
```

<a id="sym-280046"></a>

## iree_status_join

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 489 · prototype

```
IREE_API_EXPORT iree_status_t iree_status_join(iree_status_t base_status,iree_status_t new_status)
```

Комментарий исходника

```
Returns a new status that is |base_status| if not OK and otherwise returns
|new_status|. This allows for chaining failure handling code that may also
return statuses.

Example:
iree_status_t status = do_something();
return iree_status_join(status, do_cleanup());
```

<a id="sym-280047"></a>

## iree_status_abort

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 495 · prototype

```
IREE_API_EXPORT IREE_ATTRIBUTE_NORETURN void iree_status_abort(iree_status_t status)
```

Комментарий исходника

```
Aborts the program with a failing |status|.
This will trigger a SIGABRT. It's best not to use this at all outside of
demos or tools.
```

<a id="sym-280048"></a>

## iree_status_consume_code

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 500 · prototype

```
IREE_API_EXPORT iree_status_code_t iree_status_consume_code(iree_status_t status)
```

Реализация для этой записи пока не установлена.

<a id="sym-280049"></a>

## iree_status_annotate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 509 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t iree_status_annotate(iree_status_t base_status,iree_string_view_t message)
```

[Одноимённые определения макроса](macros.md#macro-2310)

<a id="sym-280050"></a>

## iree_status_annotate_f

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 514 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT iree_status_t IREE_PRINTF_ATTRIBUTE (2,3) iree_status_annotate_f(iree_status_t base_status,const char * format,...)
```

[Одноимённые определения макроса](macros.md#macro-2311)

<a id="sym-280051"></a>

## iree_status_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 532 · prototype

```
IREE_API_EXPORT bool iree_status_format(iree_status_t status,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Formats the status as a multi-line string containing all associated payloads.
Note that this may contain PII such as file paths and must only be used for
presenting errors to users and not sent to a logs aggregation service.

If |buffer_capacity| is insufficient, then |out_buffer_length| is the
number of characters that would have been written if |buffer_capacity|
had been sufficiently large, not counting the terminating null character.
```

<a id="sym-280052"></a>

## iree_status_format_to

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 550 · prototype

```
IREE_API_EXPORT bool iree_status_format_to(iree_status_t status,iree_status_output_fn_t output_fn,void * user_data)
```

Комментарий исходника

```
Formats the status and streams it to the callback in chunks.
Equivalent to iree_status_format but avoids requiring a contiguous buffer or
pre-measurement pass, making it suitable for streaming to FILE*, syslog, ring
buffers, or other sinks without heap allocation.
Returns false if a callback returned false (indicating early termination).
```

<a id="sym-280053"></a>

## iree_status_to_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 574 · prototype

```
IREE_API_EXPORT bool iree_status_to_string(iree_status_t status,const iree_allocator_t * allocator,char ** out_buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Converts the status to an allocated string value using the given allocator.
|out_buffer| will contain |out_buffer_length| characters as well as a NUL
terminator. The caller must free the buffer with |allocator|.

NOTE: |allocator| is passed as a pointer to avoid a circular dependency with
iree/base/allocator.h (which uses this file a lot more than this file uses
it) and must be non-NULL.

Example:
iree_allocator_t allocator = iree_allocator_system();
char* buffer = NULL;
iree_host_size_t length = 0;
if (iree_status_to_string(status, &allocator, &buffer, &length)) {
// |buffer| is NUL terminated but if possible use the length.
LOG_MESSAGE("%.*s", (int)length, buffer);
iree_allocator_free(allocator, buffer);
} else {
// Could still use iree_status_code_string to get the status code string.
LOG_MESSAGE("failed to convert status to string");
}
```

<a id="sym-280054"></a>

## iree_status_fprint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 582 · prototype

```
IREE_API_EXPORT void iree_status_fprint(FILE * file,iree_status_t status)
```

Комментарий исходника

```
Prints |status| to the given |file| as a string with all available
annotations. This will produce multiple lines of output and should be used
only when dumping a status on failure.
```

<a id="sym-280055"></a>

## iree_status_source_location

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 619 · prototype

```
IREE_API_EXPORT iree_status_source_location_t iree_status_source_location(iree_status_t status)
```

Реализация для этой записи пока не установлена.

<a id="sym-280056"></a>

## iree_status_message

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 628 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_status_message(iree_status_t status)
```

Комментарий исходника

```
Returns the primary message of |status| (the message from the original
iree_status_allocate or iree_make_status call, not including annotations).
Returns an empty string view for OK statuses or when
IREE_STATUS_FEATURE_ANNOTATIONS is disabled.

The returned string view points into the status storage and is valid only
while the status is alive.
```

<a id="sym-280057"></a>

## iree_status_enumerate_payloads

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 642 · prototype

```
IREE_API_EXPORT iree_status_t iree_status_enumerate_payloads(iree_status_t status,iree_status_payload_visitor_fn_t visitor,void * user_data)
```

Комментарий исходника

```
Enumerates all payloads attached to |status|, calling |visitor| for each.
Payloads are visited in the order they were attached (oldest first).
Enumeration stops early if |visitor| returns a non-OK status, which is
propagated as the return value.

Returns iree_ok_status() for OK statuses or statuses with no payloads.
```

<a id="sym-280058"></a>

## iree_status_payload_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 648 · prototype

```
IREE_API_EXPORT iree_status_payload_type_t iree_status_payload_type(const iree_status_payload_t * payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-280059"></a>

## iree_status_payload_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status.h, строка 657 · prototype

```
IREE_API_EXPORT void iree_status_payload_format(const iree_status_payload_t * payload,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Formats |payload| into a human-readable string. Follows the standard
two-pass pattern: call with buffer_capacity=0/buffer=NULL to query the
required length, then call again with a sufficiently sized buffer.

Sets |*out_buffer_length| to the number of characters written (or required),
excluding NUL. Sets |*out_buffer_length| to 0 if the payload has no
formatter.
```

<a id="sym-280060"></a>

## iree::status_impl::exchange

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 32 · function

```
T iree::status_impl::exchange(T & obj,U && new_value)
```

AST · строки 32–36

```
33 Объявляет — T old_value = std::move(obj);
34 Записывает в obj значение std::forward<U>(new_value)
35 Возвращает old_value
```

<a id="sym-280061"></a>

## iree::SourceLocation::SourceLocation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 48 · function

```
iree::SourceLocation::SourceLocation()
```

AST · строки 48–48

```
48 Инициализирует — : line_(0), file_name_(nullptr)
48 Пустое тело функции.
```

<a id="sym-280062"></a>

## iree::SourceLocation::SourceLocation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 52 · function

```
iree::SourceLocation::SourceLocation(std::uint_least32_t line,const char * file_name)
```

AST · строки 52–53

```
53 Инициализирует — : line_(line), file_name_(file_name)
53 Пустое тело функции.
```

<a id="sym-280063"></a>

## iree::SourceLocation::line

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 56 · function

```
std::uint_least32_t iree::SourceLocation::line() const
```

AST · строки 56–56

```
56 Возвращает line_
```

<a id="sym-280064"></a>

## iree::SourceLocation::file_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 59 · function

```
const char * iree::SourceLocation::file_name() const
```

AST · строки 59–59

```
59 Возвращает file_name_
```

<a id="sym-280065"></a>

## iree::StatusCodeToString

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 96 · function

```
const char * iree::StatusCodeToString(StatusCode code)
```

AST · строки 96–98

```
97 Возвращает iree_status_code_string(static_cast<iree_status_code_t>(code))
```

<a id="sym-280066"></a>

## iree::Status::ToString

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 114 · function

```
IREE_MUST_USE_RESULT std::string iree::Status::ToString(iree_status_t status)
```

Границы Ctags · строки 114–129

```
116 Если (iree_status_is_ok(status))
117   Возвращает "OK"
119 Объявляет — std::string result;
120 Вызывает iree_status_format_to( status, [](iree_string_view_t chunk, void* user_data) -> bool { auto* str = static_cast<std::string*>(user_data); str->append(chunk.data, chunk.size); return true; }, &result)
128 Возвращает result
```

<a id="sym-280067"></a>

## iree::Status::ToString::__anon7c7f096a0102

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 122 · function

```
bool iree::Status::ToString::__anon7c7f096a0102(iree_string_view_t chunk, void* user_data)
```

Лямбда AST · строки 122–126

```
122 Захват лямбды — []
123 Объявляет — auto* str = static_cast<std::string*>(user_data);
124 Вызывает str->append(chunk.data, chunk.size)
125 Возвращает true
```

<a id="sym-280068"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 132 · prototype

```
iree::Status::Status()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280069"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 135 · function

```
iree::Status::Status(iree_status_t && status)
```

AST · строки 135–137

```
136 Инициализирует — : value_(status_impl::exchange( status, iree_status_from_code(iree_status_code(status))))
137 Пустое тело функции.
```

<a id="sym-280070"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 140 · function

```
iree::Status::Status(Status & other)
```

AST · строки 140–142

```
141 Инициализирует — : value_(status_impl::exchange(other.value_, iree_status_from_code(other.code())))
142 Пустое тело функции.
```

<a id="sym-280071"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 143 · function

```
iree::Status::Status(Status && other)
```

AST · строки 143–145

```
144 Инициализирует — : value_(status_impl::exchange(other.value_, iree_status_from_code(other.code())))
145 Пустое тело функции.
```

<a id="sym-280072"></a>

## iree::Status::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 146 · function

```
Status & iree::Status::operator =(Status && other)
```

Границы Ctags · строки 146–153

```
147 Если (this != &other)
148   Если (IREE_UNLIKELY(value_))
148     Вызывает iree_status_ignore(value_)
149   Записывает в value_ значение status_impl::exchange(other.value_, iree_status_from_code(other.code()))
152 Возвращает *this
```

<a id="sym-280073"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 155 · function

```
iree::Status::Status(iree_status_code_t code)
```

AST · строки 155–155

```
155 Инициализирует — : value_(iree_status_from_code(code))
155 Пустое тело функции.
```

<a id="sym-280074"></a>

## iree::Status::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 156 · function

```
Status & iree::Status::operator =(const iree_status_code_t & code)
```

Границы Ctags · строки 156–160

```
157 Если (IREE_UNLIKELY(value_))
157   Вызывает iree_status_ignore(value_)
158 Записывает в value_ значение iree_status_from_code(code)
159 Возвращает *this
```

<a id="sym-280075"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 162 · function

```
iree::Status::Status(StatusCode code)
```

AST · строки 162–162

```
162 Инициализирует — : value_(iree_status_from_code(code))
162 Пустое тело функции.
```

<a id="sym-280076"></a>

## iree::Status::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 163 · function

```
Status & iree::Status::operator =(const StatusCode & code)
```

Границы Ctags · строки 163–167

```
164 Если (IREE_UNLIKELY(value_))
164   Вызывает iree_status_ignore(value_)
165 Записывает в value_ значение iree_status_from_code(code)
166 Возвращает *this
```

<a id="sym-280077"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 171 · function

```
iree::Status::Status(StatusCode code,const char * message)
```

AST · строки 171–179

```
172 Если (IREE_UNLIKELY(code != StatusCode::kOk))
173   Записывает в value_ значение (!message || !strlen(message)) ? iree_status_from_code(code) : iree_status_allocate(static_cast<iree_status_code_t>(code), /*file=*/nullptr, /*line=*/0, iree_make_cstring_view(message))
```

<a id="sym-280078"></a>

## iree::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 180 · function

```
iree::Status::Status(StatusCode code,SourceLocation location,const char * message)
```

AST · строки 180–186

```
181 Если (IREE_UNLIKELY(code != StatusCode::kOk))
182   Записывает в value_ значение iree_status_allocate(static_cast<iree_status_code_t>(code), location.file_name(), location.line(), iree_make_cstring_view(message))
```

<a id="sym-280079"></a>

## iree::Status::~Status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 188 · function

```
iree::Status::~Status()
```

AST · строки 188–192

```
189 Если (IREE_UNLIKELY((uintptr_t)(value_) & ~IREE_STATUS_CODE_MASK))
190   Вызывает iree_status_free(value_)
```

<a id="sym-280080"></a>

## iree::Status::ok

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 195 · function

```
IREE_MUST_USE_RESULT bool iree::Status::ok() const
```

Возвращает результат iree_status_is_ok с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает iree_status_is_ok(value_)
```

<a id="sym-280081"></a>

## iree::Status::code

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 198 · function

```
IREE_MUST_USE_RESULT StatusCode iree::Status::code() const
```

AST · строки 198–200

```
199 Возвращает static_cast<StatusCode>(iree_status_code(value_))
```

<a id="sym-280082"></a>

## iree::Status::ToString

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 203 · function

```
IREE_MUST_USE_RESULT std::string iree::Status::ToString() const
```

Возвращает результат Status::ToString с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–205

```
204 Возвращает Status::ToString(value_)
```

<a id="sym-280083"></a>

## iree::Status::IgnoreError

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 208 · function

```
void iree::Status::IgnoreError()
```

AST · строки 208–208

```
208 Записывает в value_ значение iree_status_ignore(value_)
```

<a id="sym-280084"></a>

## iree::Status::operator iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 211 · function

```
IREE_MUST_USE_RESULT iree::Status::operator iree_status_t()
```

Границы Ctags · строки 211–214

```
212 Возвращает status_impl::exchange( value_, iree_status_from_code(iree_status_code(value_)))
```

<a id="sym-280085"></a>

## iree::Status::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 216 · function

```
iree_status_t iree::Status::get() const
```

AST · строки 216–216

```
216 Возвращает value_
```

<a id="sym-280086"></a>

## iree::Status::release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 218 · function

```
IREE_MUST_USE_RESULT iree_status_t iree::Status::release()
```

AST · строки 218–220

```
219 Возвращает status_impl::exchange(value_, iree_ok_status())
```

<a id="sym-280087"></a>

## iree::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 222 · function

```
bool iree::operator ==(const Status & lhs,const Status & rhs)
```

AST · строки 222–224

```
223 Возвращает lhs.code() == rhs.code()
```

<a id="sym-280088"></a>

## iree::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 225 · function

```
bool iree::operator !=(const Status & lhs,const Status & rhs)
```

AST · строки 225–227

```
226 Возвращает !(lhs == rhs)
```

<a id="sym-280089"></a>

## iree::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 229 · function

```
bool iree::operator ==(const Status & lhs,const StatusCode & rhs)
```

AST · строки 229–231

```
230 Возвращает lhs.code() == rhs
```

<a id="sym-280090"></a>

## iree::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 232 · function

```
bool iree::operator !=(const Status & lhs,const StatusCode & rhs)
```

AST · строки 232–234

```
233 Возвращает !(lhs == rhs)
```

<a id="sym-280091"></a>

## iree::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 236 · function

```
bool iree::operator ==(const StatusCode & lhs,const Status & rhs)
```

AST · строки 236–238

```
237 Возвращает lhs == rhs.code()
```

<a id="sym-280092"></a>

## iree::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 239 · function

```
bool iree::operator !=(const StatusCode & lhs,const Status & rhs)
```

AST · строки 239–241

```
240 Возвращает !(lhs == rhs)
```

<a id="sym-280093"></a>

## iree::OkStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 248 · function

```
IREE_MUST_USE_RESULT Status iree::OkStatus()
```

Возвращает результат Status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает Status()
```

<a id="sym-280094"></a>

## iree::IsOk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 250 · function

```
IREE_MUST_USE_RESULT bool iree::IsOk(const Status & status)
```

AST · строки 250–252

```
251 Возвращает status.code() == StatusCode::kOk
```

<a id="sym-280095"></a>

## iree::IsOk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 254 · function

```
IREE_MUST_USE_RESULT bool iree::IsOk(const iree_status_t & status)
```

Возвращает результат iree_status_is_ok с аргументами status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–256

```
255 Возвращает iree_status_is_ok(status)
```

<a id="sym-280096"></a>

## iree::status_impl::in_place_t::in_place_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 287 · prototype

```
iree::status_impl::in_place_t::in_place_t()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280097"></a>

## iree::status_impl::PlacementNew

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 345 · function

```
void iree::status_impl::PlacementNew(void * p,Args &&...args)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
348   Если (p == nullptr)
348     Вызывает __builtin_unreachable()
350 Операция — new (p) T(std::forward<Args>(args)...)
```

<a id="sym-280098"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 362 · prototype

```
iree::status_impl::StatusOrData::StatusOrData()
```

Явное объявление · строки 362–362

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-280099"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 364 · function

```
iree::status_impl::StatusOrData::StatusOrData(const StatusOrData & other)
```

AST · строки 364–371

```
365 Если (other.ok())
366   Вызывает MakeValue(other.data_)
367   Вызывает MakeStatus()
368 Иначе
369   Вызывает MakeStatus(other.status_)
```

<a id="sym-280100"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 373 · function

```
iree::status_impl::StatusOrData::StatusOrData(StatusOrData && other)
```

AST · строки 373–380

```
374 Если (other.ok())
375   Вызывает MakeValue(std::move(other.data_))
376   Вызывает MakeStatus()
377 Иначе
378   Вызывает MakeStatus(status_impl::exchange(other.status_, other.status_.code()))
```

<a id="sym-280101"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 383 · function

```
iree::status_impl::StatusOrData::StatusOrData(const StatusOrData<U> & other)
```

AST · строки 383–390

```
384 Если (other.ok())
385   Вызывает MakeValue(other.data_)
386   Вызывает MakeStatus()
387 Иначе
388   Вызывает MakeStatus(other.status_)
```

<a id="sym-280102"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 393 · function

```
iree::status_impl::StatusOrData::StatusOrData(StatusOrData<U> && other)
```

AST · строки 393–400

```
394 Если (other.ok())
395   Вызывает MakeValue(std::move(other.data_))
396   Вызывает MakeStatus()
397 Иначе
398   Вызывает MakeStatus(status_impl::exchange(other.status_, other.status_.code()))
```

<a id="sym-280103"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 403 · function

```
iree::status_impl::StatusOrData::StatusOrData(status_impl::in_place_t,Args &&...args)
```

AST · строки 403–406

```
404 Инициализирует — : data_(std::forward<Args>(args)...)
405 Вызывает MakeStatus()
```

<a id="sym-280104"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 408 · function

```
iree::status_impl::StatusOrData::StatusOrData(const T & value)
```

AST · строки 408–408

```
408 Инициализирует — : data_(value)
408 Вызывает MakeStatus()
```

<a id="sym-280105"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 409 · function

```
iree::status_impl::StatusOrData::StatusOrData(T && value)
```

AST · строки 409–409

```
409 Инициализирует — : data_(std::move(value))
409 Вызывает MakeStatus()
```

<a id="sym-280106"></a>

## iree::status_impl::StatusOrData::StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 411 · function

```
iree::status_impl::StatusOrData::StatusOrData(Status && status)
```

AST · строки 411–414

```
412 Инициализирует — : status_(status_impl::exchange(status, status.code()))
413 Вызывает EnsureNotOk()
```

<a id="sym-280107"></a>

## iree::status_impl::StatusOrData::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 416 · function

```
StatusOrData & iree::status_impl::StatusOrData::operator =(const StatusOrData & other)
```

Границы Ctags · строки 416–424

```
417 Если (this == &other)
417   Возвращает *this
418 Если (other.ok())
419   Вызывает Assign(other.data_)
420 Иначе
421   Вызывает Assign(other.status_)
423 Возвращает *this
```

<a id="sym-280108"></a>

## iree::status_impl::StatusOrData::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 426 · function

```
StatusOrData & iree::status_impl::StatusOrData::operator =(StatusOrData && other)
```

Границы Ctags · строки 426–434

```
427 Если (this == &other)
427   Возвращает *this
428 Если (other.ok())
429   Вызывает Assign(std::move(other.data_))
430 Иначе
431   Вызывает Assign(status_impl::exchange(other.status_, other.status_.code()))
433 Возвращает *this
```

<a id="sym-280109"></a>

## iree::status_impl::StatusOrData::~StatusOrData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 436 · function

```
iree::status_impl::StatusOrData::~StatusOrData()
```

AST · строки 436–443

```
437 Если (ok())
438   Вызывает status_.~Status()
439   Вызывает data_.~T()
440 Иначе
441   Вызывает status_.~Status()
```

<a id="sym-280110"></a>

## iree::status_impl::StatusOrData::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 445 · function

```
void iree::status_impl::StatusOrData::Assign(const T & value)
```

AST · строки 445–453

```
446 Если (ok())
447   Вызывает data_.~T()
448   Вызывает MakeValue(value)
449 Иначе
450   Вызывает MakeValue(value)
451   Записывает в status_ значение StatusCode::kOk
```

<a id="sym-280111"></a>

## iree::status_impl::StatusOrData::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 455 · function

```
void iree::status_impl::StatusOrData::Assign(T && value)
```

AST · строки 455–463

```
456 Если (ok())
457   Вызывает data_.~T()
458   Вызывает MakeValue(std::move(value))
459 Иначе
460   Вызывает MakeValue(std::move(value))
461   Записывает в status_ значение StatusCode::kOk
```

<a id="sym-280112"></a>

## iree::status_impl::StatusOrData::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 465 · function

```
void iree::status_impl::StatusOrData::Assign(Status && status)
```

AST · строки 465–469

```
466 Вызывает Clear()
467 Записывает в status_ значение status_impl::exchange(status, status.code())
468 Вызывает EnsureNotOk()
```

<a id="sym-280113"></a>

## iree::status_impl::StatusOrData::ok

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 471 · function

```
bool iree::status_impl::StatusOrData::ok() const
```

Возвращает результат status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает status_.ok()
```

<a id="sym-280114"></a>

## iree::status_impl::StatusOrData::Clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 491 · function

```
void iree::status_impl::StatusOrData::Clear()
```

AST · строки 491–493

```
492 Если (ok())
492   Вызывает data_.~T()
```

<a id="sym-280115"></a>

## iree::status_impl::StatusOrData::EnsureOk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 495 · function

```
void iree::status_impl::StatusOrData::EnsureOk() const
```

AST · строки 495–499

```
496 Если (IREE_UNLIKELY(!ok()))
497   Вызывает iree_status_abort(status_.get())
```

<a id="sym-280116"></a>

## iree::status_impl::StatusOrData::EnsureNotOk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 501 · function

```
void iree::status_impl::StatusOrData::EnsureNotOk()
```

AST · строки 501–507

```
502 Если (IREE_UNLIKELY(ok()))
503   Вызывает iree_status_abort(iree_make_status( IREE_STATUS_FAILED_PRECONDITION, "an OK status is not a valid constructor argument to StatusOr<T>"))
```

<a id="sym-280117"></a>

## iree::status_impl::StatusOrData::MakeValue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 511 · function

```
void iree::status_impl::StatusOrData::MakeValue(Arg && arg)
```

AST · строки 511–513

```
512 Вызывает status_impl::PlacementNew<T>(&dummy_, std::forward<Arg>(arg))
```

<a id="sym-280118"></a>

## iree::status_impl::StatusOrData::MakeStatus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 517 · function

```
void iree::status_impl::StatusOrData::MakeStatus(Args &&...args)
```

AST · строки 517–519

```
518 Вызывает status_impl::PlacementNew<Status>(&status_, std::forward<Args>(args)...)
```

<a id="sym-280119"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 528 · prototype

```
iree::status_impl::TraitsBase::TraitsBase()
```

Явное объявление · строки 528–528

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280120"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 529 · prototype

```
iree::status_impl::TraitsBase::TraitsBase(const TraitsBase &)
```

Явное объявление · строки 529–529

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280121"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 530 · prototype

```
iree::status_impl::TraitsBase::TraitsBase(TraitsBase &&)
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280122"></a>

## iree::status_impl::TraitsBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 531 · prototype

```
TraitsBase & iree::status_impl::TraitsBase::operator =(const TraitsBase &)
```

Явное объявление · строки 531–531

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-280123"></a>

## iree::status_impl::TraitsBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 532 · prototype

```
TraitsBase & iree::status_impl::TraitsBase::operator =(TraitsBase &&)
```

Явное объявление · строки 532–532

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-280124"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 537 · prototype

```
iree::status_impl::TraitsBase::TraitsBase()
```

Явное объявление · строки 537–537

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280125"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 538 · prototype

```
iree::status_impl::TraitsBase::TraitsBase(const TraitsBase &)
```

Явное объявление · строки 538–538

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-280126"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 539 · prototype

```
iree::status_impl::TraitsBase::TraitsBase(TraitsBase &&)
```

Явное объявление · строки 539–539

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280127"></a>

## iree::status_impl::TraitsBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 540 · prototype

```
TraitsBase & iree::status_impl::TraitsBase::operator =(const TraitsBase &)
```

Явное объявление · строки 540–540

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-280128"></a>

## iree::status_impl::TraitsBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 541 · prototype

```
TraitsBase & iree::status_impl::TraitsBase::operator =(TraitsBase &&)
```

Явное объявление · строки 541–541

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-280129"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 546 · prototype

```
iree::status_impl::TraitsBase::TraitsBase()
```

Явное объявление · строки 546–546

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280130"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 547 · prototype

```
iree::status_impl::TraitsBase::TraitsBase(const TraitsBase &)
```

Явное объявление · строки 547–547

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-280131"></a>

## iree::status_impl::TraitsBase::TraitsBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 548 · prototype

```
iree::status_impl::TraitsBase::TraitsBase(TraitsBase &&)
```

Явное объявление · строки 548–548

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-280132"></a>

## iree::status_impl::TraitsBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 549 · prototype

```
TraitsBase & iree::status_impl::TraitsBase::operator =(const TraitsBase &)
```

Явное объявление · строки 549–549

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-280133"></a>

## iree::status_impl::TraitsBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 550 · prototype

```
TraitsBase & iree::status_impl::TraitsBase::operator =(TraitsBase &&)
```

Явное объявление · строки 550–550

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-280134"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 573 · prototype

```
iree::StatusOr::StatusOr()
```

[Разбор связанной реализации](symbols-0281.md#sym-280175)

Комментарий исходника

```
Constructs a new StatusOr with StatusCode::kUnknown status.
```

<a id="sym-280135"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 576 · prototype

```
iree::StatusOr::StatusOr(const StatusOr &)
```

Явное объявление · строки 576–576

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280136"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 577 · prototype

```
StatusOr & iree::StatusOr::operator =(const StatusOr &)
```

Явное объявление · строки 577–577

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-280137"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 580 · prototype

```
iree::StatusOr::StatusOr(StatusOr &&)
```

Явное объявление · строки 580–580

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-280138"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 581 · prototype

```
StatusOr & iree::StatusOr::operator =(StatusOr &&)
```

Явное объявление · строки 581–581

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-280139"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 597 · function

```
iree::StatusOr::StatusOr(const StatusOr<U> & other)
```

AST · строки 597–598

```
598 Инициализирует — : Base(static_cast<const typename StatusOr<U>::Base&>(other))
598 Пустое тело функции.
```

<a id="sym-280140"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 609 · function

```
iree::StatusOr::StatusOr(const StatusOr<U> & other)
```

AST · строки 609–610

```
610 Инициализирует — : Base(static_cast<const typename StatusOr<U>::Base&>(other))
610 Пустое тело функции.
```

<a id="sym-280141"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 621 · function

```
iree::StatusOr::StatusOr(StatusOr<U> && other)
```

AST · строки 621–622

```
622 Инициализирует — : Base(static_cast<typename StatusOr<U>::Base&&>(other))
622 Пустое тело функции.
```

<a id="sym-280142"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 633 · function

```
iree::StatusOr::StatusOr(StatusOr<U> && other)
```

AST · строки 633–634

```
634 Инициализирует — : Base(static_cast<typename StatusOr<U>::Base&&>(other))
634 Пустое тело функции.
```

<a id="sym-280143"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 649 · function

```
StatusOr & iree::StatusOr::operator =(const StatusOr<U> & other)
```

Границы Ctags · строки 649–652

```
650 Вызывает this->Assign(other)
651 Возвращает *this
```

<a id="sym-280144"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 662 · function

```
StatusOr & iree::StatusOr::operator =(StatusOr<U> && other)
```

Границы Ctags · строки 662–665

```
663 Вызывает this->Assign(std::move(other))
664 Возвращает *this
```

<a id="sym-280145"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 670 · prototype

```
iree::StatusOr::StatusOr(const T & value)
```

[Разбор связанной реализации](symbols-0281.md#sym-280176)

Комментарий исходника

```
Constructs a new StatusOr with the given value. After calling this
constructor, this->ok() will be true and the contained value may be
retrieved with value(), operator*(), or operator->().
```

<a id="sym-280146"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 673 · function

```
iree::StatusOr::StatusOr(iree_status_t && status)
```

AST · строки 673–675

```
674 Инициализирует — : Base(status_impl::exchange( status, iree_status_from_code(iree_status_code(status))))
675 Пустое тело функции.
```

<a id="sym-280147"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 680 · prototype

```
iree::StatusOr::StatusOr(const Status & status)
```

[Разбор связанной реализации](symbols-0281.md#sym-280178)

Комментарий исходника

```
Constructs a new StatusOr with the given non-ok status. After calling this
constructor, this->ok() will be false and calls to value() will
IREE_CHECK-fail.
```

<a id="sym-280148"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 681 · prototype

```
StatusOr & iree::StatusOr::operator =(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-280149"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 686 · prototype

```
iree::StatusOr::StatusOr(T && value)
```

[Разбор связанной реализации](symbols-0281.md#sym-280177)

Комментарий исходника

```
Similar to the `const T&` overload.

REQUIRES: T is move constructible.
```

<a id="sym-280150"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 689 · prototype

```
iree::StatusOr::StatusOr(Status && status)
```

[Разбор связанной реализации](symbols-0281.md#sym-280179)

Комментарий исходника

```
RValue versions of the operations declared above.
```

<a id="sym-280151"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 690 · prototype

```
StatusOr & iree::StatusOr::operator =(Status && status)
```

Реализация для этой записи пока не установлена.

<a id="sym-280152"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 695 · prototype

```
iree::StatusOr::StatusOr(status_impl::in_place_t,Args &&...args)
```

[Разбор связанной реализации](symbols-0281.md#sym-280184)

Комментарий исходника

```
Constructs the inner value T in-place using the provided args, using the
T(args...) constructor.
```

<a id="sym-280153"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 697 · prototype

```
iree::StatusOr::StatusOr(status_impl::in_place_t,std::initializer_list<U> ilist,Args &&...args)
```

[Разбор связанной реализации](symbols-0281.md#sym-280185)

<a id="sym-280154"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 712 · function

```
iree::StatusOr::StatusOr(U && u)
```

AST · строки 712–713

```
713 Инициализирует — : StatusOr(status_impl::in_place, std::forward<U>(u))
713 Пустое тело функции.
```

<a id="sym-280155"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 722 · function

```
iree::StatusOr::StatusOr(U && u)
```

AST · строки 722–723

```
723 Инициализирует — : StatusOr(status_impl::in_place, std::forward<U>(u))
723 Пустое тело функции.
```

<a id="sym-280156"></a>

## iree::StatusOr::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 726 · function

```
iree::StatusOr::operator bool() const
```

Возвращает результат ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 726–726

```
726 Возвращает ok()
```

<a id="sym-280157"></a>

## iree::StatusOr::ok

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 729 · function

```
IREE_MUST_USE_RESULT bool iree::StatusOr::ok() const
```

Возвращает результат this->status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–729

```
729 Возвращает this->status_.ok()
```

<a id="sym-280158"></a>

## iree::StatusOr::status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 733 · prototype

```
const Status & iree::StatusOr::status() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280186)

Комментарий исходника

```
Returns a reference to our status. If this contains a T, then
returns OkStatus().
```

<a id="sym-280159"></a>

## iree::StatusOr::status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 734 · prototype

```
Status iree::StatusOr::status()
```

[Разбор связанной реализации](symbols-0281.md#sym-280187)

<a id="sym-280160"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 740 · prototype

```
const T & iree::StatusOr::value() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280188)

Комментарий исходника

```
Returns a reference to the held value if `this->ok()`, or IREE_CHECK-fails.
If you have already checked the status using `this->ok()` or
`operator bool()`, you probably want to use `operator*()` or `operator->()`
to access the value instead of `value`.
```

<a id="sym-280161"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 741 · prototype

```
T & iree::StatusOr::value()
```

[Разбор связанной реализации](symbols-0281.md#sym-280189)

<a id="sym-280162"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 742 · prototype

```
const T && iree::StatusOr::value() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280190)

<a id="sym-280163"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 743 · prototype

```
T && iree::StatusOr::value()
```

[Разбор связанной реализации](symbols-0281.md#sym-280191)

<a id="sym-280164"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 748 · prototype

```
const T & iree::StatusOr::operator *() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280192)

Комментарий исходника

```
Returns a reference to the current value.

REQUIRES: this->ok() == true, otherwise the behavior is undefined.
```

<a id="sym-280165"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 749 · prototype

```
T & iree::StatusOr::operator *()
```

[Разбор связанной реализации](symbols-0281.md#sym-280193)

<a id="sym-280166"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 750 · prototype

```
const T && iree::StatusOr::operator *() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280194)

<a id="sym-280167"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 751 · prototype

```
T && iree::StatusOr::operator *()
```

[Разбор связанной реализации](symbols-0281.md#sym-280195)

<a id="sym-280168"></a>

## iree::StatusOr::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 756 · prototype

```
const T * iree::StatusOr::operator ->() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280196)

Комментарий исходника

```
Returns a pointer to the current value.

REQUIRES: this->ok() == true, otherwise the behavior is undefined.
```

<a id="sym-280169"></a>

## iree::StatusOr::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 757 · prototype

```
T * iree::StatusOr::operator ->()
```

[Разбор связанной реализации](symbols-0281.md#sym-280197)

<a id="sym-280170"></a>

## iree::StatusOr::value_or

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 762 · prototype

```
T iree::StatusOr::value_or(U && default_value) const
```

[Разбор связанной реализации](symbols-0281.md#sym-280198)

Комментарий исходника

```
Returns a copy of the current value if this->ok() == true. Otherwise
returns a default value.
```

<a id="sym-280171"></a>

## iree::StatusOr::value_or

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 764 · prototype

```
T iree::StatusOr::value_or(U && default_value)
```

[Разбор связанной реализации](symbols-0281.md#sym-280199)

<a id="sym-280172"></a>

## iree::StatusOr::IgnoreError

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 769 · prototype

```
void iree::StatusOr::IgnoreError() const
```

[Разбор связанной реализации](symbols-0281.md#sym-280200)

Комментарий исходника

```
Ignores any errors. This method does nothing except potentially suppress
complaints from any tools that are checking that errors are not dropped on
the floor.
```

<a id="sym-280173"></a>

## iree::StatusOr::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 774 · prototype

```
void iree::StatusOr::Assign(const StatusOr<U> & other)
```

[Разбор связанной реализации](symbols-0281.md#sym-280182)

<a id="sym-280174"></a>

## iree::StatusOr::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 776 · prototype

```
void iree::StatusOr::Assign(StatusOr<U> && other)
```

[Разбор связанной реализации](symbols-0281.md#sym-280183)

<a id="sym-280175"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 783 · function

```
iree::StatusOr::StatusOr()
```

AST · строки 783–783

```
783 Инициализирует — : Base(Status(StatusCode::kUnknown, ""))
783 Пустое тело функции.
```

<a id="sym-280176"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 786 · function

```
iree::StatusOr::StatusOr(const T & value)
```

AST · строки 786–786

```
786 Инициализирует — : Base(value)
786 Пустое тело функции.
```

<a id="sym-280177"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 789 · function

```
iree::StatusOr::StatusOr(T && value)
```

AST · строки 789–789

```
789 Инициализирует — : Base(std::move(value))
789 Пустое тело функции.
```

<a id="sym-280178"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 792 · function

```
iree::StatusOr::StatusOr(const Status & status)
```

AST · строки 792–792

```
792 Инициализирует — : Base(status)
792 Пустое тело функции.
```

<a id="sym-280179"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 795 · function

```
iree::StatusOr::StatusOr(Status && status)
```

AST · строки 795–795

```
795 Инициализирует — : Base(std::move(status))
795 Пустое тело функции.
```

<a id="sym-280180"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 798 · function

```
StatusOr<T> & iree::StatusOr::operator =(const Status & status)
```

Границы Ctags · строки 798–801

```
799 Вызывает this->Assign(status)
800 Возвращает *this
```

<a id="sym-280181"></a>

## iree::StatusOr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 804 · function

```
StatusOr<T> & iree::StatusOr::operator =(Status && status)
```

Границы Ctags · строки 804–807

```
805 Вызывает this->Assign(std::move(status))
806 Возвращает *this
```

<a id="sym-280182"></a>

## iree::StatusOr::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 811 · function

```
void iree::StatusOr::Assign(const StatusOr<U> & other)
```

AST · строки 811–817

```
812 Если (other.ok())
813   Вызывает this->Assign(other.value())
814 Иначе
815   Вызывает this->Assign(other.status())
```

<a id="sym-280183"></a>

## iree::StatusOr::Assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 821 · function

```
void iree::StatusOr::Assign(StatusOr<U> && other)
```

AST · строки 821–827

```
822 Если (other.ok())
823   Вызывает this->Assign(std::move(other).value())
824 Иначе
825   Вызывает this->Assign(std::move(other).status())
```

<a id="sym-280184"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 830 · function

```
iree::StatusOr::StatusOr(status_impl::in_place_t,Args &&...args)
```

AST · строки 830–831

```
831 Инициализирует — : Base(status_impl::in_place, std::forward<Args>(args)...)
831 Пустое тело функции.
```

<a id="sym-280185"></a>

## iree::StatusOr::StatusOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 835 · function

```
iree::StatusOr::StatusOr(status_impl::in_place_t,std::initializer_list<U> ilist,Args &&...args)
```

AST · строки 835–837

```
837 Инициализирует — : Base(status_impl::in_place, ilist, std::forward<Args>(args)...)
837 Пустое тело функции.
```

<a id="sym-280186"></a>

## iree::StatusOr::status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 840 · function

```
const Status & iree::StatusOr::status() const
```

Границы Ctags · строки 840–842

```
841 Возвращает this->status_
```

<a id="sym-280187"></a>

## iree::StatusOr::status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 845 · function

```
Status iree::StatusOr::status()
```

AST · строки 845–851

```
846 Если (ok())
847   Возвращает OkStatus()
848 Иначе
849   Возвращает status_impl::exchange(this->status_, this->status_.code())
```

<a id="sym-280188"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 854 · function

```
const T & iree::StatusOr::value() const
```

Границы Ctags · строки 854–857

```
855 Вызывает this->EnsureOk()
856 Возвращает this->data_
```

<a id="sym-280189"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 860 · function

```
T & iree::StatusOr::value()
```

Границы Ctags · строки 860–863

```
861 Вызывает this->EnsureOk()
862 Возвращает this->data_
```

<a id="sym-280190"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 866 · function

```
const T && iree::StatusOr::value() const
```

Границы Ctags · строки 866–869

```
867 Вызывает this->EnsureOk()
868 Возвращает std::move(this->data_)
```

<a id="sym-280191"></a>

## iree::StatusOr::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 872 · function

```
T && iree::StatusOr::value()
```

Границы Ctags · строки 872–875

```
873 Вызывает this->EnsureOk()
874 Возвращает std::move(this->data_)
```

<a id="sym-280192"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 878 · function

```
const T & iree::StatusOr::operator *() const
```

Границы Ctags · строки 878–881

```
879 Вызывает this->EnsureOk()
880 Возвращает this->data_
```

<a id="sym-280193"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 884 · function

```
T & iree::StatusOr::operator *()
```

Границы Ctags · строки 884–887

```
885 Вызывает this->EnsureOk()
886 Возвращает this->data_
```

<a id="sym-280194"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 890 · function

```
const T && iree::StatusOr::operator *() const
```

Границы Ctags · строки 890–893

```
891 Вызывает this->EnsureOk()
892 Возвращает std::move(this->data_)
```

<a id="sym-280195"></a>

## iree::StatusOr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 896 · function

```
T && iree::StatusOr::operator *()
```

Границы Ctags · строки 896–899

```
897 Вызывает this->EnsureOk()
898 Возвращает std::move(this->data_)
```

<a id="sym-280196"></a>

## iree::StatusOr::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 902 · function

```
const T * iree::StatusOr::operator ->() const
```

AST · строки 902–905

```
903 Вызывает this->EnsureOk()
904 Возвращает &this->data_
```

<a id="sym-280197"></a>

## iree::StatusOr::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 908 · function

```
T * iree::StatusOr::operator ->()
```

AST · строки 908–911

```
909 Вызывает this->EnsureOk()
910 Возвращает &this->data_
```

<a id="sym-280198"></a>

## iree::StatusOr::value_or

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 915 · function

```
T iree::StatusOr::value_or(U && default_value) const
```

AST · строки 915–920

```
916 Если (ok())
917   Возвращает this->data_
919 Возвращает std::forward<U>(default_value)
```

<a id="sym-280199"></a>

## iree::StatusOr::value_or

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 924 · function

```
T iree::StatusOr::value_or(U && default_value)
```

AST · строки 924–929

```
925 Если (ok())
926   Возвращает std::move(this->data_)
928 Возвращает std::forward<U>(default_value)
```

<a id="sym-280200"></a>

## iree::StatusOr::IgnoreError

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 932 · function

```
void iree::StatusOr::IgnoreError() const
```

Передаёт управление this->status_.IgnoreError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 932–934

```
933 Вызывает this->status_.IgnoreError()
```

<a id="sym-280201"></a>

## iree::IsOk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_cc.h, строка 937 · function

```
IREE_MUST_USE_RESULT bool iree::IsOk(const StatusOr<T> & status_or)
```

Возвращает результат status_or.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–939

```
938 Возвращает status_or.ok()
```

<a id="sym-280202"></a>

## iree_status_append_payload

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/status_payload.h, строка 64 · prototype

```
iree_status_t iree_status_append_payload(iree_status_t status,iree_status_storage_t * storage,iree_status_payload_t * payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-280203"></a>

## iree_string_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 55 · prototype

```
IREE_API_EXPORT void iree_string_builder_initialize(iree_allocator_t allocator,iree_string_builder_t * out_builder)
```

Комментарий исходника

```
Initializes a string builder in |out_builder| with the given |allocator|.
```

<a id="sym-280204"></a>

## iree_string_builder_initialize_with_storage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 60 · prototype

```
IREE_API_EXPORT void iree_string_builder_initialize_with_storage(char * buffer,iree_host_size_t buffer_capacity,iree_string_builder_t * out_builder)
```

Комментарий исходника

```
Initializes a string builder in |out_builder| using the given storage.
Once the capacity is reached further appending will fail.
```

<a id="sym-280205"></a>

## iree_string_builder_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 65 · prototype

```
IREE_API_EXPORT void iree_string_builder_deinitialize(iree_string_builder_t * builder)
```

Комментарий исходника

```
Deinitializes |builder| and releases allocated storage.
```

<a id="sym-280206"></a>

## iree_string_builder_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 71 · prototype

```
IREE_API_EXPORT const char * iree_string_builder_buffer(const iree_string_builder_t * builder)
```

Комментарий исходника

```
Returns a pointer into the builder storage.
The pointer is only valid so long as the string builder is initialized and
unmodified.
```

<a id="sym-280207"></a>

## iree_string_builder_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 77 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_string_builder_size(const iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-280208"></a>

## iree_string_builder_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 81 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_string_builder_capacity(const iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-280209"></a>

## iree_string_builder_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 87 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_builder_view(const iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-280210"></a>

## iree_string_builder_take_storage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 102 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT char * iree_string_builder_take_storage(iree_string_builder_t * builder)
```

Комментарий исходника

```
Releases the storage from the builder and returns ownership to the caller.
The caller must free the string using the same allocator used by the builder.
Returns NULL if the string builder is empty.

Usage:
iree_string_builder_t builder;
iree_string_builder_initialize(iree_allocator_system(), &builder);
...
char* buffer = iree_string_builder_take_storage(&builder);
iree_host_size_t buffer_size = iree_string_builder_size(&builder);
iree_string_builder_deinitialize(&builder);
...
iree_allocator_free(iree_allocator_system(), buffer);
```

<a id="sym-280211"></a>

## iree_string_builder_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 106 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_builder_reserve(iree_string_builder_t * builder,iree_host_size_t minimum_capacity)
```

Комментарий исходника

```
Reserves storage for at least |minimum_capacity|.
```

<a id="sym-280212"></a>

## iree_string_builder_reserve_for_append

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 120 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_builder_reserve_for_append(iree_string_builder_t * builder,iree_host_size_t minimum_additional_capacity,char ** out_buffer,iree_host_size_t * out_capacity)
```

Комментарий исходника

```
Reserves storage for at least |minimum_additional_capacity| beyond the
current size. Return a pointer in |out_buffer| that can have up to
|out_capacity| characters written to it. Generally, any contents added
in this way should be committed upon success via
|iree_string_builder_commit_append|.
Always reserves one extra char than requested for a NUL, to be added by
a subsequent call to |iree_string_builder_commit_append|.
This function is not recommended for general use (prefer
|iree_string_builder_append_inline|) but is provided to ease interop with OS
functions that return strings/capacities in loops until given a big enough
buffer.
```

<a id="sym-280213"></a>

## iree_string_builder_commit_append

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 133 · prototype

```
IREE_API_EXPORT void iree_string_builder_commit_append(iree_string_builder_t * builder,iree_host_size_t append_size)
```

Комментарий исходника

```
Resizes the string builder after direct modification of the backing buffer
has been performed (i.e. via |iree_string_builder_reserve_for_append| or
equivalent). It is illegal to resize the builder to a size greater than has
been reserved.
This function is not recommended for general use (prefer
|iree_string_builder_append_inline|) but is provided to ease interop with OS
functions that return strings/capacities in loops until given a big enough
buffer.
```

<a id="sym-280214"></a>

## iree_string_builder_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 137 · prototype

```
IREE_API_EXPORT void iree_string_builder_reset(iree_string_builder_t * builder)
```

Комментарий исходника

```
Resets the string builder length to 0 without releasing storage.
```

<a id="sym-280215"></a>

## iree_string_builder_append_inline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 145 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_builder_append_inline(iree_string_builder_t * builder,iree_host_size_t count,char ** out_head)
```

Комментарий исходника

```
Reserves storage for |count| characters (including NUL) and returns a mutable
pointer in |out_head| for the caller to write the characters.
The pointer is only valid so long as the string builder is initialized and
unmodified. No NUL terminator is added by this call.
|out_head| will be NULL if the string builder is operating in size
calculation mode.
```

<a id="sym-280216"></a>

## iree_string_builder_append_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 149 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_builder_append_string(iree_string_builder_t * builder,iree_string_view_t value)
```

Комментарий исходника

```
Appends a string to the builder.
```

<a id="sym-280217"></a>

## iree_string_builder_append_cstring

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 153 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_builder_append_cstring(iree_string_builder_t * builder,const char * value)
```

Комментарий исходника

```
Appends a NUL-terminated C string to the builder.
```

<a id="sym-280218"></a>

## iree_string_builder_append_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 158 · prototype

```
iree_string_builder_append_format(iree_string_builder_t * builder,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-280219"></a>

## iree_string_builder_append_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 165 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_builder_append_status(iree_string_builder_t * builder,iree_status_t status)
```

Комментарий исходника

```
Appends the fully-formatted representation of |status| to the builder.
This is the textual form produced by iree_status_format (status code,
source location, message, and all payload annotations).
Does not consume or free |status|.
```

<a id="sym-280220"></a>

## iree_string_pair_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 188 · prototype

```
IREE_API_EXPORT void iree_string_pair_builder_initialize(iree_allocator_t allocator,iree_string_pair_builder_t * out_builder)
```

Комментарий исходника

```
Initializes a string pair builder in |out_builder| with the given
|allocator|.
```

<a id="sym-280221"></a>

## iree_string_pair_builder_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 192 · prototype

```
IREE_API_EXPORT void iree_string_pair_builder_deinitialize(iree_string_pair_builder_t * builder)
```

Комментарий исходника

```
Deinitializes |builder| and releases allocated storage.
```

<a id="sym-280222"></a>

## iree_string_pair_builder_pairs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 197 · function

```
iree_string_pair_t * iree_string_pair_builder_pairs(iree_string_pair_builder_t * builder)
```

AST · строки 197–200

```
199 Возвращает builder->pairs
```

<a id="sym-280223"></a>

## iree_string_pair_builder_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 203 · function

```
iree_host_size_t iree_string_pair_builder_size(iree_string_pair_builder_t * builder)
```

AST · строки 203–206

```
205 Возвращает builder->pairs_size
```

<a id="sym-280224"></a>

## iree_string_pair_builder_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 209 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_pair_builder_add(iree_string_pair_builder_t * builder,iree_string_pair_t pair)
```

Комментарий исходника

```
Adds a string pair to |builder|.
```

<a id="sym-280225"></a>

## iree_string_pair_builder_add_int32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 213 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_pair_builder_add_int32(iree_string_pair_builder_t * builder,iree_string_view_t key,int32_t value)
```

Комментарий исходника

```
Adds a string/int pair to |builder|.
```

<a id="sym-280226"></a>

## iree_string_pair_builder_emplace_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_builder.h, строка 218 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_pair_builder_emplace_string(iree_string_pair_builder_t * builder,iree_string_view_t * inout_string)
```

Комментарий исходника

```
Adds a string to the list of temporary allocated strings, updating the
|inout_string| to be the allocated version.
```

<a id="sym-280227"></a>

## iree_string_view_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 34 · function

```
iree_string_view_t iree_string_view_empty(void)
```

AST · строки 34–37

```
35 Объявляет — iree_string_view_t v = {0, 0};
36 Возвращает v
```

<a id="sym-280228"></a>

## iree_make_string_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 42 · function

```
iree_string_view_t iree_make_string_view(const char * str,iree_host_size_t str_length)
```

AST · строки 42–46

```
44 Объявляет — iree_string_view_t v = {str, str_length};
45 Возвращает v
```

<a id="sym-280229"></a>

## iree_make_cstring_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 50 · function

```
iree_string_view_t iree_make_cstring_view(const char * str)
```

AST · строки 50–53

```
51 Объявляет — iree_string_view_t v = {str, str ? strlen(str) : 0};
52 Возвращает v
```

<a id="sym-280230"></a>

## iree_mutable_string_view_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 64 · function

```
iree_mutable_string_view_t iree_mutable_string_view_empty(void)
```

AST · строки 64–67

```
65 Объявляет — iree_mutable_string_view_t v = {NULL, 0};
66 Возвращает v
```

<a id="sym-280231"></a>

## iree_make_mutable_string_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 73 · function

```
iree_mutable_string_view_t iree_make_mutable_string_view(char * str,iree_host_size_t str_length)
```

AST · строки 73–77

```
75 Объявляет — iree_mutable_string_view_t v = {str, str_length};
76 Возвращает v
```

<a id="sym-280232"></a>

## iree_make_const_string_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 80 · function

```
iree_string_view_t iree_make_const_string_view(iree_mutable_string_view_t mutable_view)
```

AST · строки 80–84

```
82 Объявляет — iree_string_view_t v = {mutable_view.data, mutable_view.size};
83 Возвращает v
```

<a id="sym-280233"></a>

## iree_string_pair_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 99 · function

```
iree_string_pair_t iree_string_pair_empty(void)
```

AST · строки 99–103

```
100 Объявляет — iree_string_pair_t v = {{iree_string_view_empty()}, {iree_string_view_empty()}};
102 Возвращает v
```

<a id="sym-280234"></a>

## iree_make_string_pair

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 106 · function

```
iree_string_pair_t iree_make_string_pair(iree_string_view_t first,iree_string_view_t second)
```

AST · строки 106–110

```
108 Объявляет — iree_string_pair_t v = {{first}, {second}};
109 Возвращает v
```

<a id="sym-280235"></a>

## iree_make_cstring_pair

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 114 · function

```
iree_string_pair_t iree_make_cstring_pair(const char * first,const char * second)
```

AST · строки 114–121

```
116 Объявляет — iree_string_pair_t v = { {iree_make_cstring_view(first)}, {iree_make_cstring_view(second)}, };
120 Возвращает v
```

<a id="sym-280236"></a>

## iree_string_pair_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 132 · function

```
iree_string_pair_list_t iree_string_pair_list_empty(void)
```

AST · строки 132–135

```
133 Объявляет — iree_string_pair_list_t v = {0, NULL};
134 Возвращает v
```

<a id="sym-280237"></a>

## iree_string_view_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 156 · function

```
iree_string_view_list_t iree_string_view_list_empty(void)
```

AST · строки 156–159

```
157 Объявляет — iree_string_view_list_t v = {0, NULL};
158 Возвращает v
```

<a id="sym-280238"></a>

## iree_string_view_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 162 · prototype

```
IREE_API_EXPORT bool iree_string_view_equal(iree_string_view_t lhs,iree_string_view_t rhs)
```

Комментарий исходника

```
Returns true if the two strings are equal (compare == 0).
```

<a id="sym-280239"></a>

## iree_string_view_equal_case

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 166 · prototype

```
IREE_API_EXPORT bool iree_string_view_equal_case(iree_string_view_t lhs,iree_string_view_t rhs)
```

Комментарий исходника

```
Returns true if the two strings are equal (compare == 0) ignoring case.
Equivalent to strcasecmp.
```

<a id="sym-280240"></a>

## iree_string_view_compare

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 170 · prototype

```
IREE_API_EXPORT int iree_string_view_compare(iree_string_view_t lhs,iree_string_view_t rhs)
```

Комментарий исходника

```
Like std::string::compare but with iree_string_view_t values.
```

<a id="sym-280241"></a>

## iree_string_view_find_char

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 175 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_string_view_find_char(iree_string_view_t value,char c,iree_host_size_t pos)
```

Комментарий исходника

```
Finds the first occurrence of |c| in |value| starting at |pos|.
Returns the found character position or IREE_STRING_VIEW_NPOS if not found.
```

<a id="sym-280242"></a>

## iree_string_view_find_first_of

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 180 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_string_view_find_first_of(iree_string_view_t value,iree_string_view_t s,iree_host_size_t pos)
```

Комментарий исходника

```
Returns the index of the first occurrence of one of the characters in |s| or
IREE_STRING_VIEW_NPOS if none of the characters were found.
```

<a id="sym-280243"></a>

## iree_string_view_find_last_of

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 185 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_string_view_find_last_of(iree_string_view_t value,iree_string_view_t s,iree_host_size_t pos)
```

Комментарий исходника

```
Returns the index of the last occurrence of one of the characters in |s| or
IREE_STRING_VIEW_NPOS if none of the characters were found.
```

<a id="sym-280244"></a>

## iree_string_view_starts_with

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 189 · prototype

```
IREE_API_EXPORT bool iree_string_view_starts_with(iree_string_view_t value,iree_string_view_t prefix)
```

Комментарий исходника

```
Returns true if the string starts with the given prefix.
```

<a id="sym-280245"></a>

## iree_string_view_ends_with

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 193 · prototype

```
IREE_API_EXPORT bool iree_string_view_ends_with(iree_string_view_t value,iree_string_view_t suffix)
```

Комментарий исходника

```
Returns true if the string starts with the given suffix.
```

<a id="sym-280246"></a>

## iree_string_view_remove_prefix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 198 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_view_remove_prefix(iree_string_view_t value,iree_host_size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-280247"></a>

## iree_string_view_remove_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 202 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_view_remove_suffix(iree_string_view_t value,iree_host_size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-280248"></a>

## iree_string_view_strip_prefix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 205 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_view_strip_prefix(iree_string_view_t value,iree_string_view_t prefix)
```

Комментарий исходника

```
Removes the given substring prefix from the string view if present.
```

<a id="sym-280249"></a>

## iree_string_view_strip_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 209 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_view_strip_suffix(iree_string_view_t value,iree_string_view_t suffix)
```

Комментарий исходника

```
Removes the given substring suffix from the string view if present.
```

<a id="sym-280250"></a>

## iree_string_view_consume_prefix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 214 · prototype

```
IREE_API_EXPORT bool iree_string_view_consume_prefix(iree_string_view_t * value,iree_string_view_t prefix)
```

Комментарий исходника

```
Removes the given substring prefix from the string view if present in-place.
Returns true if the strip succeeded.
```

<a id="sym-280251"></a>

## iree_string_view_consume_prefix_char

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 221 · function

```
bool iree_string_view_consume_prefix_char(iree_string_view_t * value,char c)
```

AST · строки 221–229

```
223 Если (value->size > 0 && value->data[0] == c)
224   Операция — value->data++
225   Операция — value->size--
226   Возвращает true
228 Возвращает false
```

<a id="sym-280252"></a>

## iree_string_view_starts_with_char

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 233 · function

```
bool iree_string_view_starts_with_char(iree_string_view_t value,char c)
```

AST · строки 233–236

```
235 Возвращает value.size > 0 && value.data[0] == c
```

<a id="sym-280253"></a>

## iree_string_view_consume_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 240 · prototype

```
IREE_API_EXPORT bool iree_string_view_consume_suffix(iree_string_view_t * value,iree_string_view_t suffix)
```

Комментарий исходника

```
Removes the given substring suffix from the string view if present in-place.
Returns true if the strip succeeded.
```

<a id="sym-280254"></a>

## iree_string_view_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 245 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_view_trim(iree_string_view_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280255"></a>

## iree_string_view_substr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 250 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_string_view_substr(iree_string_view_t value,iree_host_size_t pos,iree_host_size_t n)
```

Комментарий исходника

```
Returns a substring of the string view at offset |pos| and length |n|.
Use |n| == IREE_HOST_SIZE_MAX to take the remainder of the string after
|pos|. Returns empty string on failure.
```

<a id="sym-280256"></a>

## iree_string_view_split

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 256 · prototype

```
IREE_API_EXPORT intptr_t iree_string_view_split(iree_string_view_t value,char split_char,iree_string_view_t * out_lhs,iree_string_view_t * out_rhs)
```

Комментарий исходника

```
Splits |value| into two parts based on the first occurrence of |split_char|.
Returns the index of the |split_char| in the original |value| or -1 if not
found.
```

<a id="sym-280257"></a>

## iree_string_view_replace_char

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 262 · prototype

```
IREE_API_EXPORT void iree_string_view_replace_char(iree_string_view_t value,char old_char,char new_char)
```

Комментарий исходника

```
Replaces all occurrences of |old_char| with |new_char|.
```

<a id="sym-280258"></a>

## iree_string_view_match_pattern

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 274 · prototype

```
IREE_API_EXPORT bool iree_string_view_match_pattern(iree_string_view_t value,iree_string_view_t pattern)
```

Комментарий исходника

```
Returns true if the given |value| matches |pattern| (normal * and ? rules).
This accepts wildcards in the form of '*' and '?' for any delimited value.
'*' will match zero or more of any character and '?' will match exactly one
of any character.

For example,
'foo-*-bar' matches: 'foo-123-bar', 'foo-456-789-bar'
'foo-10?' matches: 'foo-101', 'foo-102'
```

<a id="sym-280259"></a>

## iree_string_view_to_cstring

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 279 · prototype

```
IREE_API_EXPORT void iree_string_view_to_cstring(iree_string_view_t value,char * buffer,iree_host_size_t buffer_length)
```

Комментарий исходника

```
Copies the string view |value| to |buffer| with |buffer_length| available
bytes and adds a NUL terminator. Truncates if capacity would be exceeded.
```

<a id="sym-280260"></a>

## iree_string_view_append_to_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 284 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_string_view_append_to_buffer(iree_string_view_t source_value,iree_string_view_t * target_value,char * buffer)
```

Комментарий исходника

```
Copies the string bytes into the target buffer and returns the number of
characters copied. Does not include a NUL terminator.
```

<a id="sym-280261"></a>

## iree_string_view_atoi_int32_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 288 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_int32_base(iree_string_view_t value,int base,int32_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280262"></a>

## iree_string_view_atoi_int32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 291 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_int32(iree_string_view_t value,int32_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280263"></a>

## iree_string_view_atoi_uint32_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 293 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_uint32_base(iree_string_view_t value,int base,uint32_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280264"></a>

## iree_string_view_atoi_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 296 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_uint32(iree_string_view_t value,uint32_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280265"></a>

## iree_string_view_atoi_int64_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 298 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_int64_base(iree_string_view_t value,int base,int64_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280266"></a>

## iree_string_view_atoi_int64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 301 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_int64(iree_string_view_t value,int64_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280267"></a>

## iree_string_view_atoi_uint64_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 303 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_uint64_base(iree_string_view_t value,int base,uint64_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280268"></a>

## iree_string_view_atoi_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 306 · prototype

```
IREE_API_EXPORT bool iree_string_view_atoi_uint64(iree_string_view_t value,uint64_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280269"></a>

## iree_string_view_atof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 308 · prototype

```
IREE_API_EXPORT bool iree_string_view_atof(iree_string_view_t value,float * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280270"></a>

## iree_string_view_atod

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 310 · prototype

```
IREE_API_EXPORT bool iree_string_view_atod(iree_string_view_t value,double * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280271"></a>

## iree_string_view_parse_hex_bytes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 321 · prototype

```
IREE_API_EXPORT bool iree_string_view_parse_hex_bytes(iree_string_view_t value,iree_host_size_t buffer_length,uint8_t * out_buffer)
```

Комментарий исходника

```
Parses a |buffer_length|-byte hex byte string into |out_buffer|.
Ignores interior `-` characters and spaces as common in UUIDs.
Returns true if the entire buffer was successfully parsed.
Returns false if there are invalid, insufficient, or extra characters.

Examples:
754d9ae28df5f8e33502182434a12876
754d9ae2-8df5-f8e3-3502-182434a12876
```

<a id="sym-280272"></a>

## iree_string_view_parse_device_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/string_view.h, строка 331 · prototype

```
IREE_API_EXPORT iree_status_t iree_string_view_parse_device_size(iree_string_view_t value,iree_device_size_t * out_size)
```

Комментарий исходника

```
Parses a byte size in |value| and returns the value in |out_size|.

Examples:
1073741824 => 1073741824
1gb => 1000000000
1gib => 1073741824
```

<a id="sym-280273"></a>

## iree_futex_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 127 · prototype

```
iree_status_code_t iree_futex_wait(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

Комментарий исходника

```
Waits in the OS for the value at the specified |address| to change.
If the contents of |address| do not match |expected_value| the wait will
fail and return IREE_STATUS_UNAVAILABLE and should be retried.

|deadline_ns| can be either IREE_TIME_INFINITE_FUTURE to wait forever or an
absolute time to wait until prior to returning early with
IREE_STATUS_DEADLINE_EXCEEDED.

Returns:
IREE_STATUS_OK: Woken by another thread or value changed.
IREE_STATUS_DEADLINE_EXCEEDED: Timeout reached before wake.
IREE_STATUS_UNAVAILABLE: Value at address != expected_value (retry needed).
```

<a id="sym-280274"></a>

## iree_futex_wake

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 135 · prototype

```
void iree_futex_wake(void * address,int32_t count)
```

Комментарий исходника

```
Wakes at most |count| threads waiting for the |address| to change.
Use IREE_ALL_WAITERS to wake all waiters. Which waiters are woken is
undefined and it is not guaranteed that higher priority waiters will be woken
over lower priority waiters.
```

<a id="sym-280275"></a>

## iree_futex_wait_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 156 · prototype

```
iree_status_code_t iree_futex_wait_shared(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

Комментарий исходника

```
Cross-process variants that operate on physical page addresses instead of
virtual addresses. On Linux, this omits FUTEX_PRIVATE_FLAG, causing the
kernel to hash by physical page rather than {mm, virtual address}. This
allows futex operations to work across processes sharing the same physical
page (e.g., via mmap MAP_SHARED or shm_open).

On Windows, WaitOnAddress/WakeByAddress already hash by physical page, so
these are identical to the private variants.

On Emscripten, cross-process shared memory is not meaningful, so these are
identical to the private variants.

Performance: ~20ns slower per operation on Linux due to the kernel page table
walk. Use the private variants (iree_futex_wait/wake) when cross-process
semantics are not needed.
```

<a id="sym-280276"></a>

## iree_futex_wake_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 158 · prototype

```
void iree_futex_wake_shared(void * address,int32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-280277"></a>

## iree_futex_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 166 · function

```
iree_status_code_t iree_futex_wait(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

AST · строки 166–179

```
169 Объявляет — uint32_t timeout_ms = iree_absolute_deadline_to_timeout_ms(deadline_ns);
170 Объявляет — int rc = emscripten_futex_wait(address, expected_value, (double)timeout_ms);
171 Выбор ветви — switch (rc)
172   Ветка default
173     Возвращает IREE_STATUS_OK
174   Ветка -ETIMEDOUT
175     Возвращает IREE_STATUS_DEADLINE_EXCEEDED
176   Ветка -EWOULDBLOCK
177     Возвращает IREE_STATUS_UNAVAILABLE
```

<a id="sym-280278"></a>

## iree_futex_wake

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 181 · function

```
void iree_futex_wake(void * address,int32_t count)
```

Передаёт управление emscripten_futex_wake с аргументами address, count. Сам вызов записан как отдельная инструкция.

AST · строки 181–183

```
182 Вызывает emscripten_futex_wake(address, count)
```

<a id="sym-280279"></a>

## iree_futex_wait_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 186 · function

```
iree_status_code_t iree_futex_wait_shared(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

Возвращает результат iree_futex_wait с аргументами address, expected_value, deadline_ns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает iree_futex_wait(address, expected_value, deadline_ns)
```

<a id="sym-280280"></a>

## iree_futex_wake_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 190 · function

```
void iree_futex_wake_shared(void * address,int32_t count)
```

Передаёт управление iree_futex_wake с аргументами address, count. Сам вызов записан как отдельная инструкция.

AST · строки 190–192

```
191 Вызывает iree_futex_wake(address, count)
```

<a id="sym-280281"></a>

## iree_futex_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 198 · function

```
iree_status_code_t iree_futex_wait(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

AST · строки 198–210

```
201 Объявляет — uint32_t timeout_ms = iree_absolute_deadline_to_timeout_ms(deadline_ns);
202 Если (IREE_LIKELY(WaitOnAddress(address, &expected_value, sizeof(expected_value), timeout_ms) == TRUE))
204   Возвращает IREE_STATUS_OK
206 Если (GetLastError() == ERROR_TIMEOUT)
207   Возвращает IREE_STATUS_DEADLINE_EXCEEDED
209 Возвращает IREE_STATUS_UNAVAILABLE
```

<a id="sym-280282"></a>

## iree_futex_wake

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 212 · function

```
void iree_futex_wake(void * address,int32_t count)
```

AST · строки 212–220

```
213 Если (count == INT32_MAX)
214   Вызывает WakeByAddressAll(address)
215   Завершает вызов без значения
217 Цикл — for (; count > 0; --count)
218   Вызывает WakeByAddressSingle(address)
```

<a id="sym-280283"></a>

## iree_futex_wait_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 223 · function

```
iree_status_code_t iree_futex_wait_shared(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

Возвращает результат iree_futex_wait с аргументами address, expected_value, deadline_ns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает iree_futex_wait(address, expected_value, deadline_ns)
```

<a id="sym-280284"></a>

## iree_futex_wake_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 227 · function

```
void iree_futex_wake_shared(void * address,int32_t count)
```

Передаёт управление iree_futex_wake с аргументами address, count. Сам вызов записан как отдельная инструкция.

AST · строки 227–229

```
228 Вызывает iree_futex_wake(address, count)
```

<a id="sym-280285"></a>

## iree_futex_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 233 · function

```
iree_status_code_t iree_futex_wait(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

AST · строки 233–250

```
236 Объявляет — uint32_t timeout_ms = iree_absolute_deadline_to_timeout_ms(deadline_ns);
237 Объявляет — struct timespec timeout = { .tv_sec = timeout_ms / 1000, .tv_nsec = (timeout_ms % 1000) * 1000000, };
241 Объявляет — int rc = syscall( SYS_futex, address, FUTEX_WAIT | FUTEX_PRIVATE_FLAG, expected_value, timeout_ms == IREE_INFINITE_TIMEOUT_MS ? NULL : &timeout, NULL, 0);
244 Если (IREE_LIKELY(rc == 0) || errno == EAGAIN || errno == EINTR)
245   Возвращает IREE_STATUS_OK
246 Иначе
246   Если (errno == ETIMEDOUT)
247     Возвращает IREE_STATUS_DEADLINE_EXCEEDED
249 Возвращает IREE_STATUS_UNAVAILABLE
```

<a id="sym-280286"></a>

## iree_futex_wake

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 252 · function

```
void iree_futex_wake(void * address,int32_t count)
```

Передаёт управление syscall с аргументами SYS_futex, address, FUTEX_WAKE | FUTEX_PRIVATE_FLAG, count, NULL, NULL, 0. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
253 Вызывает syscall(SYS_futex, address, FUTEX_WAKE | FUTEX_PRIVATE_FLAG, count, NULL, NULL, 0)
```

<a id="sym-280287"></a>

## iree_futex_wait_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 260 · function

```
iree_status_code_t iree_futex_wait_shared(void * address,uint32_t expected_value,iree_time_t deadline_ns)
```

AST · строки 260–276

```
262 Объявляет — uint32_t timeout_ms = iree_absolute_deadline_to_timeout_ms(deadline_ns);
263 Объявляет — struct timespec timeout = { .tv_sec = timeout_ms / 1000, .tv_nsec = (timeout_ms % 1000) * 1000000, };
267 Объявляет — int rc = syscall(SYS_futex, address, FUTEX_WAIT, expected_value, timeout_ms == IREE_INFINITE_TIMEOUT_MS ? NULL : &timeout, NULL, 0);
270 Если (IREE_LIKELY(rc == 0) || errno == EAGAIN || errno == EINTR)
271   Возвращает IREE_STATUS_OK
272 Иначе
272   Если (errno == ETIMEDOUT)
273     Возвращает IREE_STATUS_DEADLINE_EXCEEDED
275 Возвращает IREE_STATUS_UNAVAILABLE
```

<a id="sym-280288"></a>

## iree_futex_wake_shared

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/futex.h, строка 278 · function

```
void iree_futex_wake_shared(void * address,int32_t count)
```

Передаёт управление syscall с аргументами SYS_futex, address, FUTEX_WAKE, count, NULL, NULL, 0. Сам вызов записан как отдельная инструкция.

AST · строки 278–280

```
279 Вызывает syscall(SYS_futex, address, FUTEX_WAKE, count, NULL, NULL, 0)
```

<a id="sym-280289"></a>

## iree_mutex_initialize_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 111 · prototype

```
IREE_API_EXPORT void iree_mutex_initialize_impl(const iree_tracing_location_t * src_loc,iree_mutex_t * out_mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-280290"></a>

## iree_mutex_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 116 · prototype

```
IREE_API_EXPORT void iree_mutex_initialize(iree_mutex_t * out_mutex)
```

[Одноимённые определения макроса](macros.md#macro-2308)

Комментарий исходника

```
Initializes |out_mutex| to the well-defined unlocked contents.
Must be called prior to using any other iree_mutex_* method.
```

<a id="sym-280291"></a>

## iree_mutex_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 121 · prototype

```
IREE_API_EXPORT void iree_mutex_deinitialize(iree_mutex_t * mutex)
```

Комментарий исходника

```
Deinitializes |mutex| (after a prior call to iree_mutex_initialize).
The mutex must not be held by any thread.
```

<a id="sym-280292"></a>

## iree_mutex_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 125 · prototype

```
IREE_API_EXPORT void iree_mutex_lock(iree_mutex_t * mutex)
```

Комментарий исходника

```
Locks the |mutex| and returns when held by the caller.
```

<a id="sym-280293"></a>

## iree_mutex_try_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 129 · prototype

```
IREE_API_EXPORT bool iree_mutex_try_lock(iree_mutex_t * mutex)
```

Комментарий исходника

```
Tries to lock the |mutex| and returns true if the caller holds the lock.
```

<a id="sym-280294"></a>

## iree_mutex_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 133 · prototype

```
IREE_API_EXPORT void iree_mutex_unlock(iree_mutex_t * mutex)
```

Комментарий исходника

```
Unlocks the |mutex|, which must be held by the caller.
```

<a id="sym-280295"></a>

## iree_slim_mutex_initialize_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 253 · prototype

```
IREE_API_EXPORT void iree_slim_mutex_initialize_impl(const iree_tracing_location_t * src_loc,iree_slim_mutex_t * out_mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-280296"></a>

## iree_slim_mutex_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 263 · prototype

```
IREE_API_EXPORT void iree_slim_mutex_initialize(iree_slim_mutex_t * out_mutex)
```

[Одноимённые определения макроса](macros.md#macro-2309)

Комментарий исходника

```
Initializes |out_mutex| to the well-defined unlocked contents.
Must be called prior to using any other iree_slim_mutex_* method.

Though optional (static initialization is fine) this is required to support
lock tracing. Assume it's (mostly) free and always call it if possible. This
also allows us to swap in a non-slim lock for enhanced debugging if we run
into threading issues.
```

<a id="sym-280297"></a>

## iree_slim_mutex_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 268 · prototype

```
IREE_API_EXPORT void iree_slim_mutex_deinitialize(iree_slim_mutex_t * mutex)
```

Комментарий исходника

```
Deinitializes |mutex| (after a prior call to iree_slim_mutex_initialize).
The mutex must not be held by any thread.
```

<a id="sym-280298"></a>

## iree_slim_mutex_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 272 · prototype

```
IREE_API_EXPORT void iree_slim_mutex_lock(iree_slim_mutex_t * mutex)
```

Комментарий исходника

```
Locks the |mutex| and returns when held by the caller.
```

<a id="sym-280299"></a>

## iree_slim_mutex_try_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 279 · prototype

```
IREE_API_EXPORT bool iree_slim_mutex_try_lock(iree_slim_mutex_t * mutex)
```

Комментарий исходника

```
Tries to lock the |mutex| and returns true if the caller holds the lock.

This function is allowed to fail spuriously, i.e. even if the lock isn't
held by another thread.
```

<a id="sym-280300"></a>

## iree_slim_mutex_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/mutex.h, строка 283 · prototype

```
IREE_API_EXPORT void iree_slim_mutex_unlock(iree_slim_mutex_t * mutex)
```

Комментарий исходника

```
Unlocks the |mutex|, which must be held by the caller.
```

<a id="sym-280301"></a>

## iree_notification_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 57 · prototype

```
IREE_API_EXPORT void iree_notification_initialize(iree_notification_t * out_notification)
```

Комментарий исходника

```
Initializes a notification to no waiters and an initial epoch of 0.
```

<a id="sym-280302"></a>

## iree_notification_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 62 · prototype

```
IREE_API_EXPORT void iree_notification_deinitialize(iree_notification_t * notification)
```

Комментарий исходника

```
Deinitializes |notification| (after a prior call to
iree_notification_initialize). No threads may be waiting on the notification.
```

<a id="sym-280303"></a>

## iree_notification_post

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 72 · prototype

```
IREE_API_EXPORT void iree_notification_post(iree_notification_t * notification,int32_t count)
```

Комментарий исходника

```
Notifies up to |count| waiters of a change. Each waiter will wake and can
check to see if they need to do any additional work.
To notify all potential waiters pass IREE_ALL_WAITERS.

Acts as (at least) a memory_order_release operation on the
notification object. See the comment on iree_notification_commit_wait, which
is the memory_order_acquire operation that is meant to pair with that.
```

<a id="sym-280304"></a>

## iree_notification_prepare_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 84 · prototype

```
IREE_API_EXPORT iree_wait_token_t iree_notification_prepare_wait(iree_notification_t * notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-280305"></a>

## iree_notification_commit_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 102 · prototype

```
IREE_API_EXPORT bool iree_notification_commit_wait(iree_notification_t * notification,iree_wait_token_t wait_token,iree_duration_t spin_ns,iree_time_t deadline_ns)
```

Комментарий исходника

```
Commits a pending wait operation when the caller has ensured it must wait.
Waiting will continue until a notification has been posted or |deadline_ns|
is reached. Returns false if the deadline is reached before a notification is
posted.

If |spin_ns| is not IREE_DURATION_ZERO the wait _may_ spin for at least the
specified duration before entering the system wait API.

Acts as (at least) a memory_order_acquire operation on the notification
object. This is meant to be paired with iree_notification_post, which is a
memory_order_release operation. This means the following guarantee:
When iree_notification_commit_wait returns on this thread T1 from having
waited on another thread T2 calling iree_notification_post, all memory read
and write operations performed on thread T2 prior to calling
iree_notification_post are guaranteed to "happen-before" any subsequent
memory read or write on thread T1.
```

<a id="sym-280306"></a>

## iree_notification_cancel_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 112 · prototype

```
IREE_API_EXPORT void iree_notification_cancel_wait(iree_notification_t * notification)
```

Комментарий исходника

```
Cancels a pending wait operation without blocking.

Acts as (at least) a memory_order_relaxed barrier:
Relaxed operation: there are no synchronization or ordering constraints
imposed on other reads or writes, only this operation's atomicity is
guaranteed.
```

<a id="sym-280307"></a>

## iree_notification_await

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/notification.h, строка 136 · prototype

```
IREE_API_EXPORT bool iree_notification_await(iree_notification_t * notification,iree_condition_fn_t condition_fn,void * condition_arg,iree_timeout_t timeout)
```

Комментарий исходника

```
Blocks and waits until |condition_fn| returns true. Other threads must modify
state checked by the |condition_fn| and post the notification.
Returns true if the condition is true before |timeout| is reached. If the
timeout is infinite then the return will always be true.

Example:
thread 1:
bool check_flag_pred(void* arg) {
return iree_atomic_int32_load((iree_atomic_int32_t*)arg,
iree_memory_order_acquire) == 1;
}
iree_atomic_int32_t* flag = ...;
iree_notification_await(&notification, check_flag_pred, flag);
thread 2:
iree_atomic_int32_store(flag, 1, iree_memory_order_release);
iree_notification_post(&notification, IREE_ALL_WAITERS);
```

<a id="sym-280308"></a>

## iree_numa_alloc_options_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 145 · function

```
iree_numa_alloc_options_t iree_numa_alloc_options_default(void)
```

AST · строки 145–149

```
146 Объявляет — iree_numa_alloc_options_t options = {0};
147 Записывает в options.node_id значение IREE_NUMA_NODE_ANY
148 Возвращает options
```

<a id="sym-280309"></a>

## iree_numa_node_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 171 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_numa_node_count(void)
```

Комментарий исходника

```
Returns the total number of online NUMA nodes in the system.
Returns 1 if NUMA is not available or not supported on this platform.
Thread-safe: uses iree_call_once for lazy initialization.
```

<a id="sym-280310"></a>

## iree_numa_online_nodes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 177 · prototype

```
IREE_API_EXPORT iree_bitmap_t iree_numa_online_nodes(void)
```

Комментарий исходника

```
Returns a bitmap of online NUMA nodes in the system.
The bitmap has IREE_NUMA_MAX_NODES bits; bit N is set if node N is online.
The returned bitmap references static storage valid for the process lifetime.
Thread-safe: uses iree_call_once for lazy initialization.
```

<a id="sym-280311"></a>

## iree_numa_node_for_current_thread

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 181 · prototype

```
IREE_API_EXPORT iree_numa_node_id_t iree_numa_node_for_current_thread(void)
```

Комментарий исходника

```
Returns the NUMA node ID of the current thread's CPU.
Returns 0 if NUMA is not available or the query fails.
```

<a id="sym-280312"></a>

## iree_numa_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 199 · prototype

```
IREE_API_EXPORT iree_status_t iree_numa_alloc(iree_host_size_t size,const iree_numa_alloc_options_t * options,void ** out_ptr,iree_numa_alloc_info_t * out_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-280313"></a>

## iree_numa_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 205 · prototype

```
IREE_API_EXPORT void iree_numa_free(void * ptr,const iree_numa_alloc_info_t * info)
```

Комментарий исходника

```
Frees memory allocated with iree_numa_alloc().
|info| must be the same value returned by the corresponding iree_numa_alloc()
call. Passing NULL |ptr| is a no-op.
```

<a id="sym-280314"></a>

## iree_numa_bind_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa.h, строка 217 · prototype

```
IREE_API_EXPORT iree_status_t iree_numa_bind_memory(void * ptr,iree_host_size_t size,iree_numa_node_id_t node_id)
```

Комментарий исходника

```
Binds existing memory to a NUMA node. Best-effort: returns OK even if the
platform does not support post-allocation binding (Windows) or does not have
NUMA at all (macOS, Emscripten). On Linux, uses mbind() to migrate pages.

Passing IREE_NUMA_NODE_ANY for |node_id| is a no-op (returns OK).
```

<a id="sym-280315"></a>

## iree_numa_resolve_huge_page_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa_impl.h, строка 45 · function

```
iree_host_size_t iree_numa_resolve_huge_page_size(iree_host_size_t requested_size)
```

AST · строки 45–48

```
47 Возвращает requested_size == 0 ? IREE_NUMA_HUGE_PAGE_SIZE_2MB : requested_size
```

<a id="sym-280316"></a>

## iree_numa_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa_impl.h, строка 66 · prototype

```
void iree_numa_initialize(void)
```

Комментарий исходника

```
Platform-specific initialization function (called once via iree_call_once).
```

<a id="sym-280317"></a>

## iree_numa_online_nodes_bitmap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/numa_impl.h, строка 69 · function

```
iree_bitmap_t iree_numa_online_nodes_bitmap(void)
```

AST · строки 69–74

```
70 Объявляет — iree_bitmap_t bitmap;
71 Записывает в bitmap.bit_count значение IREE_NUMA_MAX_NODES
72 Записывает в bitmap.words значение iree_numa_online_nodes_storage
73 Возвращает bitmap
```

<a id="sym-280318"></a>

## iree_thread_affinity_set_any

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 115 · prototype

```
IREE_API_EXPORT void iree_thread_affinity_set_any(iree_thread_affinity_t * out_thread_affinity)
```

Комментарий исходника

```
Sets |out_thread_affinity| to match with any processor in the system.
```

<a id="sym-280319"></a>

## iree_thread_affinity_is_unspecified

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 119 · function

```
bool iree_thread_affinity_is_unspecified(iree_thread_affinity_t thread_affinity)
```

AST · строки 119–122

```
121 Возвращает !thread_affinity.group_any && !thread_affinity.id_assigned
```

<a id="sym-280320"></a>

## iree_thread_affinity_set_group_any

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 127 · prototype

```
IREE_API_EXPORT void iree_thread_affinity_set_group_any(uint32_t group,iree_thread_affinity_t * out_thread_affinity)
```

Комментарий исходника

```
Sets |out_thread_affinity| to match all processors associated with the given
processor group (aka NUMA node ID). Any processor within the group may be
selected by the platform.
```

<a id="sym-280321"></a>

## iree_thread_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 173 · prototype

```
IREE_API_EXPORT iree_status_t iree_thread_create(iree_thread_entry_t entry,void * entry_arg,iree_thread_create_params_t params,iree_allocator_t allocator,iree_thread_t ** out_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-280322"></a>

## iree_thread_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 178 · prototype

```
IREE_API_EXPORT void iree_thread_retain(iree_thread_t * thread)
```

Комментарий исходника

```
Retains the given |thread| for the caller.
```

<a id="sym-280323"></a>

## iree_thread_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 181 · prototype

```
IREE_API_EXPORT void iree_thread_release(iree_thread_t * thread)
```

Комментарий исходника

```
Releases the given |thread| from the caller.
```

<a id="sym-280324"></a>

## iree_thread_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 184 · prototype

```
IREE_API_EXPORT uintptr_t iree_thread_id(iree_thread_t * thread)
```

Комментарий исходника

```
Returns a platform-defined thread ID for the given |thread|.
```

<a id="sym-280325"></a>

## iree_thread_priority_class_override_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 198 · prototype

```
IREE_API_EXPORT iree_thread_override_t * iree_thread_priority_class_override_begin(iree_thread_t * thread,iree_thread_priority_class_t priority_class)
```

Реализация для этой записи пока не установлена.

<a id="sym-280326"></a>

## iree_thread_override_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 203 · prototype

```
IREE_API_EXPORT void iree_thread_override_end(iree_thread_override_t * override_token)
```

Комментарий исходника

```
Ends a priority class override that was began for a thread with
iree_thread_priority_class_override_begin.
```

<a id="sym-280327"></a>

## iree_thread_request_affinity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 223 · prototype

```
IREE_API_EXPORT void iree_thread_request_affinity(iree_thread_t * thread,iree_thread_affinity_t affinity)
```

Комментарий исходника

```
Updates the thread affinity of the given |thread|.
Affinities are not sticky and may need to be refreshed over time as CPUs are
enabled/disabled by the OS (such as power mode changes, governor adjustments,
etc). Users wanting to ensure threads have specific affinities may want to
request updates whenever new large amounts of work are about to be performed.

NOTE: thread affinities are just a hint. The OS scheduler is free to do
whatever it wants up to and including entirely ignoring the specified
affinity. In many cases where cores are oversubscribed setting an affinity
mask can pessimize battery/thermals/performance as the OS will sometimes try
to shuffle around threads to disable physical cores/etc.

Compatibility warning: Apple/darwin only support affinity groups, with each
unique affinity sharing time with all others of the same value. This means
that trying to get clever with several thread sets with overlapping
affinities will likely not work as expected. Try to stick with threads that
run only on a single processor.
```

<a id="sym-280328"></a>

## iree_thread_resume

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 228 · prototype

```
IREE_API_EXPORT void iree_thread_resume(iree_thread_t * thread)
```

Комментарий исходника

```
Resumes |thread| if it was created suspended.
This has no effect if the thread is not suspended.
```

<a id="sym-280329"></a>

## iree_thread_join

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 231 · prototype

```
IREE_API_EXPORT void iree_thread_join(iree_thread_t * thread)
```

Комментарий исходника

```
Blocks the current thread until |thread| has finished its execution.
```

<a id="sym-280330"></a>

## iree_thread_yield

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread.h, строка 233 · prototype

```
IREE_API_EXPORT void iree_thread_yield(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 328](symbols-0281.md#sym-280966)

<a id="sym-280331"></a>

## iree_strncpy_s

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread_impl.h, строка 40 · prototype

```
int iree_strncpy_s(char * dest,size_t destsz,const char * src,size_t count)
```

Комментарий исходника

```
strncpy_s shall copy the first N characters of src to dst, where N is the
lesser of MaxCount and the length of src.

We have this here patching over GNU being stubborn about supporting this.
If we start using it other places we can move it into a helper file.
```

<a id="sym-280332"></a>

## iree_thread_override_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread_impl.h, строка 56 · prototype

```
void iree_thread_override_list_initialize(iree_thread_set_priority_fn_t set_priority_fn,iree_thread_priority_class_t base_priority_class,iree_allocator_t allocator,iree_thread_override_list_t * out_list)
```

Комментарий исходника

```
Initializes the override list for a thread with |base_priority_class|.
|set_priority_fn| will be used to update the thread priority when needed.
```

<a id="sym-280333"></a>

## iree_thread_override_list_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread_impl.h, строка 62 · prototype

```
void iree_thread_override_list_deinitialize(iree_thread_override_list_t * list)
```

Комментарий исходника

```
Deinitializes an override list; expects that all overrides have been removed.
```

<a id="sym-280334"></a>

## iree_thread_override_list_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread_impl.h, строка 65 · prototype

```
iree_thread_override_t * iree_thread_override_list_add(iree_thread_override_list_t * list,iree_thread_t * thread,iree_thread_priority_class_t priority_class)
```

Комментарий исходника

```
Adds a new override to the list and returns an allocated handle.
```

<a id="sym-280335"></a>

## iree_thread_override_remove_self

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/threading/thread_impl.h, строка 70 · prototype

```
void iree_thread_override_remove_self(iree_thread_override_t * override)
```

Комментарий исходника

```
Removes an override from its parent list and deallocates it.
```

<a id="sym-280336"></a>

## iree_time_now

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 65 · prototype

```
IREE_API_EXPORT iree_time_t iree_time_now(void)
```

Комментарий исходника

```
Returns monotonically increasing time in nanoseconds.
The epoch is arbitrary (typically system boot) and values are only meaningful
relative to other timestamps from the same process. Guaranteed to never
decrease, making it suitable for measuring elapsed time, computing deadlines,
and all timing operations.

Depending on the system architecture and power mode this time may have a
very coarse granularity (on the order of microseconds to milliseconds).

Implementations:
POSIX (Linux/Android/Apple/Emscripten): CLOCK_MONOTONIC
Windows: QueryPerformanceCounter

This clock is immune to manual clock changes and leap seconds. NTP rate
adjustments may affect CLOCK_MONOTONIC slightly (<0.05%) but this is
negligible for timeout precision. Wall-clock time (for human-readable
timestamps, external system coordination) is not provided by this API.
```

<a id="sym-280337"></a>

## iree_make_duration_ms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 68 · function

```
iree_duration_t iree_make_duration_ms(int64_t timeout_ms)
```

AST · строки 68–70

```
69 Возвращает timeout_ms * 1000000ll
```

<a id="sym-280338"></a>

## iree_relative_timeout_to_deadline_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 76 · prototype

```
IREE_API_EXPORT iree_time_t iree_relative_timeout_to_deadline_ns(iree_duration_t timeout_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-280339"></a>

## iree_absolute_deadline_to_timeout_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 82 · prototype

```
IREE_API_EXPORT iree_duration_t iree_absolute_deadline_to_timeout_ns(iree_time_t deadline_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-280340"></a>

## iree_absolute_deadline_to_timeout_ms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 88 · prototype

```
IREE_API_EXPORT uint32_t iree_absolute_deadline_to_timeout_ms(iree_time_t deadline_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-280341"></a>

## iree_immediate_timeout

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 112 · function

```
iree_timeout_t iree_immediate_timeout(void)
```

AST · строки 112–115

```
113 Объявляет — iree_timeout_t timeout = {IREE_TIMEOUT_ABSOLUTE, IREE_TIME_INFINITE_PAST};
114 Возвращает timeout
```

<a id="sym-280342"></a>

## iree_timeout_is_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 119 · function

```
bool iree_timeout_is_immediate(iree_timeout_t timeout)
```

AST · строки 119–123

```
120 Возвращает timeout.type == IREE_TIMEOUT_ABSOLUTE ? timeout.nanos == IREE_TIME_INFINITE_PAST : timeout.nanos == IREE_DURATION_ZERO
```

<a id="sym-280343"></a>

## iree_infinite_timeout

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 131 · function

```
iree_timeout_t iree_infinite_timeout(void)
```

AST · строки 131–134

```
132 Объявляет — iree_timeout_t timeout = {IREE_TIMEOUT_ABSOLUTE, IREE_TIME_INFINITE_FUTURE};
133 Возвращает timeout
```

<a id="sym-280344"></a>

## iree_timeout_is_infinite

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 137 · function

```
bool iree_timeout_is_infinite(iree_timeout_t timeout)
```

AST · строки 137–141

```
138 Возвращает timeout.type == IREE_TIMEOUT_ABSOLUTE ? timeout.nanos == IREE_TIME_INFINITE_FUTURE : timeout.nanos == IREE_DURATION_INFINITE
```

<a id="sym-280345"></a>

## iree_make_deadline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 144 · function

```
iree_timeout_t iree_make_deadline(iree_time_t deadline_ns)
```

AST · строки 144–147

```
145 Объявляет — iree_timeout_t timeout = {IREE_TIMEOUT_ABSOLUTE, deadline_ns};
146 Возвращает timeout
```

<a id="sym-280346"></a>

## iree_make_timeout_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 150 · function

```
iree_timeout_t iree_make_timeout_ns(iree_duration_t timeout_ns)
```

AST · строки 150–153

```
151 Объявляет — iree_timeout_t timeout = {IREE_TIMEOUT_RELATIVE, timeout_ns};
152 Возвращает timeout
```

<a id="sym-280347"></a>

## iree_make_timeout_ms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 156 · function

```
iree_timeout_t iree_make_timeout_ms(iree_duration_t timeout_ms)
```

AST · строки 156–163

```
157 Объявляет — iree_timeout_t timeout = { IREE_TIMEOUT_RELATIVE, timeout_ms == IREE_DURATION_INFINITE ? IREE_DURATION_INFINITE : timeout_ms * 1000000, };
162 Возвращает timeout
```

<a id="sym-280348"></a>

## iree_convert_timeout_to_absolute

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 179 · function

```
void iree_convert_timeout_to_absolute(iree_timeout_t * timeout)
```

AST · строки 179–184

```
180 Если (timeout->type == IREE_TIMEOUT_RELATIVE)
181   Записывает в timeout->type значение IREE_TIMEOUT_ABSOLUTE
182   Записывает в timeout->nanos значение iree_relative_timeout_to_deadline_ns(timeout->nanos)
```

<a id="sym-280349"></a>

## iree_timeout_as_deadline_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 187 · function

```
iree_time_t iree_timeout_as_deadline_ns(iree_timeout_t timeout)
```

AST · строки 187–191

```
188 Возвращает timeout.type == IREE_TIMEOUT_ABSOLUTE ? timeout.nanos : iree_relative_timeout_to_deadline_ns(timeout.nanos)
```

<a id="sym-280350"></a>

## iree_timeout_as_duration_ns

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 194 · function

```
iree_duration_t iree_timeout_as_duration_ns(iree_timeout_t timeout)
```

AST · строки 194–199

```
196 Возвращает timeout.type == IREE_TIMEOUT_ABSOLUTE ? iree_absolute_deadline_to_timeout_ns(timeout.nanos) : timeout.nanos
```

<a id="sym-280351"></a>

## iree_timeout_min

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 202 · function

```
iree_timeout_t iree_timeout_min(iree_timeout_t lhs,iree_timeout_t rhs)
```

AST · строки 202–207

```
204 Вызывает iree_convert_timeout_to_absolute(&lhs)
205 Вызывает iree_convert_timeout_to_absolute(&rhs)
206 Возвращает iree_make_deadline(lhs.nanos < rhs.nanos ? lhs.nanos : rhs.nanos)
```

<a id="sym-280352"></a>

## iree_wait_until

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/time.h, строка 213 · prototype

```
bool iree_wait_until(iree_time_t deadline_ns)
```

Комментарий исходника

```
Waits until |deadline_ns| (or longer), putting the calling thread to sleep.
The precision of this varies across platforms and may have a minimum
granularity anywhere between microsecond to milliseconds.
Returns true if the sleep completed successfully and false if it was aborted.
```

<a id="sym-280353"></a>

## iree_flag_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 157 · prototype

```
int iree_flag_register(const char * file,int line,iree_flag_type_t type,void * storage,iree_flag_parse_callback_fn_t parse_callback,iree_flag_print_callback_fn_t print_callback,iree_string_view_t name,iree_string_view_t description)
```

Реализация для этой записи пока не установлена.

<a id="sym-280354"></a>

## iree_flag_string_list_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 243 · prototype

```
iree_status_t iree_flag_string_list_parse(iree_string_view_t flag_name,void * storage,iree_string_view_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280355"></a>

## iree_flag_string_list_print

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 246 · prototype

```
void iree_flag_string_list_print(iree_string_view_t flag_name,void * storage,FILE * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-280356"></a>

## iree_flags_set_usage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 309 · prototype

```
void iree_flags_set_usage(const char * program_name,const char * usage)
```

Комментарий исходника

```
Sets the usage information printed when --help is passed on the command line.
Both strings must remain live for the lifetime of the program.
```

<a id="sym-280357"></a>

## iree_flags_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 332 · prototype

```
iree_status_t iree_flags_parse(iree_flags_parse_mode_t mode,int * argc,char *** argv)
```

Комментарий исходника

```
Parses flags from the given command line arguments.
All flag-style arguments ('--foo', '-f', etc) will be consumed and argc/argv
will be updated to contain only the program name (index 0) and any remaining
positional arguments.

Returns 0 if all flags were parsed and execution should continue.
Returns >0 if execution should be cancelled such as when --help is used.
Returns <0 if parsing fails.

Usage:
int main(int argc, char** argv) {
iree_status_t status = iree_flags_parse(&argc, &argv);
if (!iree_status_is_ok(status)) { exit(1); }
consume_positional_args(argc, argv);
return 0;
}

Example:
argc = 4, argv = ['program', 'abc', '--flag=2']
Results:
argc = 2, argv = ['program', 'abc']
```

<a id="sym-280358"></a>

## iree_flags_parse_checked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 339 · prototype

```
void iree_flags_parse_checked(iree_flags_parse_mode_t mode,int * argc,char *** argv)
```

Комментарий исходника

```
Parses flags as with iree_flags_parse but will use exit() or abort().
WARNING: this almost always what you want in a command line tool and *never*
what you want when embedded in a host process. You don't want to have a flag
typo and shut down your entire server/sandbox/Android app/etc.
```

<a id="sym-280359"></a>

## iree_flags_dump

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tooling/flags.h, строка 343 · prototype

```
void iree_flags_dump(iree_flag_dump_mode_t mode,FILE * file)
```

Комментарий исходника

```
Dumps all flags and their current values to the given |file|.
```

<a id="sym-280360"></a>

## iree_tracing_obscure_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing.h, строка 318 · function

```
void * iree_tracing_obscure_ptr(void * ptr)
```

AST · строки 318–318

```
318 Возвращает ptr
```

<a id="sym-280361"></a>

## iree_tracing_console_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 80 · prototype

```
void iree_tracing_console_initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-280362"></a>

## iree_tracing_console_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 81 · prototype

```
void iree_tracing_console_deinitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-280363"></a>

## iree_tracing_set_thread_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 83 · prototype

```
void iree_tracing_set_thread_name(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-280364"></a>

## iree_tracing_zone_begin_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 86 · prototype

```
IREE_MUST_USE_RESULT iree_zone_id_t iree_tracing_zone_begin_impl(const iree_tracing_location_t * src_loc,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280365"></a>

## iree_tracing_zone_begin_external_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 88 · prototype

```
IREE_MUST_USE_RESULT iree_zone_id_t iree_tracing_zone_begin_external_impl(const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280366"></a>

## iree_tracing_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 92 · prototype

```
void iree_tracing_zone_end(iree_zone_id_t zone_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280367"></a>

## iree_tracing_message_cstring

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 94 · prototype

```
void iree_tracing_message_cstring(const char * value,const char * symbol,uint32_t color)
```

Реализация для этой записи пока не установлена.

<a id="sym-280368"></a>

## iree_tracing_message_string_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 96 · prototype

```
void iree_tracing_message_string_view(const char * value,size_t value_length,const char * symbol,uint32_t color)
```

Реализация для этой записи пока не установлена.

<a id="sym-280369"></a>

## iree_tracing_memory_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 99 · prototype

```
void iree_tracing_memory_alloc(const char * name,size_t name_length,void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-280370"></a>

## iree_tracing_memory_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 101 · prototype

```
void iree_tracing_memory_free(const char * name,size_t name_length,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-280371"></a>

## iree_tracing_obscure_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 252 · function

```
void * iree_tracing_obscure_ptr(void * ptr)
```

AST · строки 252–252

```
252 Возвращает ptr
```

<a id="sym-280372"></a>

## iree::ScopedZone::ScopedZone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 280 · prototype

```
iree::ScopedZone::ScopedZone(const ScopedZone &)
```

Явное объявление · строки 280–280

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-280373"></a>

## iree::ScopedZone::ScopedZone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 281 · prototype

```
iree::ScopedZone::ScopedZone(ScopedZone &&)
```

Явное объявление · строки 281–281

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-280374"></a>

## iree::ScopedZone::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 282 · prototype

```
ScopedZone & iree::ScopedZone::operator =(const ScopedZone &)
```

Явное объявление · строки 282–282

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-280375"></a>

## iree::ScopedZone::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 283 · prototype

```
ScopedZone & iree::ScopedZone::operator =(ScopedZone &&)
```

Явное объявление · строки 283–283

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-280376"></a>

## iree::ScopedZone::ScopedZone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 285 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::ScopedZone::ScopedZone(const iree_tracing_location_t * src_loc)
```

AST · строки 285–288

```
287 Записывает в zone_id_ значение iree_tracing_zone_begin_impl(src_loc, NULL, 0)
```

<a id="sym-280377"></a>

## iree::ScopedZone::~ScopedZone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 289 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::ScopedZone::~ScopedZone()
```

Передаёт управление IREE_TRACE_ZONE_END с аргументами zone_id_. Сам вызов записан как отдельная инструкция.

AST · строки 289–289

```
289 Вызывает IREE_TRACE_ZONE_END(zone_id_)
```

<a id="sym-280378"></a>

## iree::ScopedZone::operator iree_zone_id_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/console.h, строка 291 · function

```
iree::ScopedZone::operator iree_zone_id_t() const
```

Границы Ctags · строки 291–291

```
291 Возвращает zone_id_
```

<a id="sym-280379"></a>

## iree_tracing_tracy_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 120 · prototype

```
void iree_tracing_tracy_initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-280380"></a>

## iree_tracing_tracy_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 121 · prototype

```
void iree_tracing_tracy_deinitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-280381"></a>

## iree_tracing_publish_source_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 123 · prototype

```
void iree_tracing_publish_source_file(const void * filename,size_t filename_length,const void * content,size_t content_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280382"></a>

## iree_tracing_zone_begin_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 129 · prototype

```
IREE_MUST_USE_RESULT iree_zone_id_t iree_tracing_zone_begin_impl(const iree_tracing_location_t * src_loc,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280383"></a>

## iree_tracing_zone_begin_external_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 131 · prototype

```
IREE_MUST_USE_RESULT iree_zone_id_t iree_tracing_zone_begin_external_impl(const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280384"></a>

## iree_tracing_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 135 · prototype

```
void iree_tracing_zone_end(iree_zone_id_t zone_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280385"></a>

## iree_tracing_set_plot_type_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 137 · prototype

```
void iree_tracing_set_plot_type_impl(const char * name_literal,uint8_t plot_type,bool step,bool fill,uint32_t color)
```

Реализация для этой записи пока не установлена.

<a id="sym-280386"></a>

## iree_tracing_plot_value_i64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 140 · prototype

```
void iree_tracing_plot_value_i64_impl(const char * name_literal,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280387"></a>

## iree_tracing_plot_value_f32_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 141 · prototype

```
void iree_tracing_plot_value_f32_impl(const char * name_literal,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280388"></a>

## iree_tracing_plot_value_f64_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 142 · prototype

```
void iree_tracing_plot_value_f64_impl(const char * name_literal,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280389"></a>

## iree_tracing_mutex_announce

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 144 · prototype

```
void iree_tracing_mutex_announce(const iree_tracing_location_t * src_loc,uint32_t * out_lock_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280390"></a>

## iree_tracing_mutex_terminate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 146 · prototype

```
void iree_tracing_mutex_terminate(uint32_t lock_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280391"></a>

## iree_tracing_mutex_before_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 147 · prototype

```
void iree_tracing_mutex_before_lock(uint32_t lock_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280392"></a>

## iree_tracing_mutex_after_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 148 · prototype

```
void iree_tracing_mutex_after_lock(uint32_t lock_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280393"></a>

## iree_tracing_mutex_after_try_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 149 · prototype

```
void iree_tracing_mutex_after_try_lock(uint32_t lock_id,bool was_acquired)
```

Реализация для этой записи пока не установлена.

<a id="sym-280394"></a>

## iree_tracing_mutex_after_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 150 · prototype

```
void iree_tracing_mutex_after_unlock(uint32_t lock_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280395"></a>

## iree_tracing_time

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 154 · prototype

```
int64_t iree_tracing_time(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-280396"></a>

## iree_tracing_frequency

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 155 · prototype

```
int64_t iree_tracing_frequency(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-280397"></a>

## iree_tracing_gpu_context_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 157 · prototype

```
uint8_t iree_tracing_gpu_context_allocate(iree_tracing_gpu_context_type_t type,const char * name,size_t name_length,bool is_calibrated,uint64_t cpu_timestamp,uint64_t gpu_timestamp,float timestamp_period)
```

Реализация для этой записи пока не установлена.

<a id="sym-280398"></a>

## iree_tracing_gpu_context_calibrate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 163 · prototype

```
void iree_tracing_gpu_context_calibrate(uint8_t context_id,int64_t cpu_delta,int64_t cpu_timestamp,int64_t gpu_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280399"></a>

## iree_tracing_gpu_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 166 · prototype

```
void iree_tracing_gpu_zone_begin(uint8_t context_id,uint16_t query_id,const iree_tracing_location_t * src_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-280400"></a>

## iree_tracing_gpu_zone_begin_external

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 168 · prototype

```
void iree_tracing_gpu_zone_begin_external(uint8_t context_id,uint16_t query_id,const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280401"></a>

## iree_tracing_gpu_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 172 · prototype

```
void iree_tracing_gpu_zone_end(uint8_t context_id,uint16_t query_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280402"></a>

## iree_tracing_gpu_zone_notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 173 · prototype

```
void iree_tracing_gpu_zone_notify(uint8_t context_id,uint16_t query_id,int64_t gpu_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280403"></a>

## iree_tracing_obscure_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 179 · prototype

```
void * iree_tracing_obscure_ptr(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-280404"></a>

## iree_tracing_context_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 371 · prototype

```
iree_tracing_context_t * iree_tracing_context_allocate(const char * name,iree_host_size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280405"></a>

## iree_tracing_context_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 374 · prototype

```
void iree_tracing_context_free(iree_tracing_context_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-280406"></a>

## iree_tracing_context_calibrate_executor

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 376 · prototype

```
void iree_tracing_context_calibrate_executor(iree_tracing_context_t * context,iree_tracing_executor_id_t executor_id,int64_t cpu_delta,uint64_t host_timestamp,uint64_t executor_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280407"></a>

## iree_tracing_context_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 380 · prototype

```
void iree_tracing_context_zone_begin(iree_tracing_context_t * context,uint64_t timestamp,const iree_tracing_location_t * src_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-280408"></a>

## iree_tracing_context_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 384 · prototype

```
void iree_tracing_context_zone_end(iree_tracing_context_t * context,uint64_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280409"></a>

## iree_tracing_context_zone_value_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 387 · prototype

```
void iree_tracing_context_zone_value_i64(iree_tracing_context_t * context,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280410"></a>

## iree_tracing_context_zone_value_text_literal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 390 · prototype

```
void iree_tracing_context_zone_value_text_literal(iree_tracing_context_t * context,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280411"></a>

## iree_tracing_context_zone_value_text_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 393 · prototype

```
void iree_tracing_context_zone_value_text_dynamic(iree_tracing_context_t * context,const char * value,iree_host_size_t value_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280412"></a>

## iree_tracing_context_execution_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 397 · prototype

```
void iree_tracing_context_execution_zone_begin(iree_tracing_context_t * context,uint64_t timestamp,const iree_tracing_location_t * src_loc,iree_tracing_executor_id_t executor_id,iree_tracing_query_id_t query_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280413"></a>

## iree_tracing_context_execution_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 402 · prototype

```
void iree_tracing_context_execution_zone_end(iree_tracing_context_t * context,uint64_t timestamp,iree_tracing_executor_id_t executor_id,iree_tracing_query_id_t query_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280414"></a>

## iree_tracing_context_execution_zone_notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 406 · prototype

```
void iree_tracing_context_execution_zone_notify(iree_tracing_context_t * context,iree_tracing_executor_id_t executor_id,iree_tracing_query_id_t query_id,uint64_t query_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280415"></a>

## iree_tracing_context_memory_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 410 · prototype

```
void iree_tracing_context_memory_alloc(iree_tracing_context_t * context,uint64_t timestamp,const char * pool,uint64_t ptr,uint64_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-280416"></a>

## iree_tracing_context_memory_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 414 · prototype

```
void iree_tracing_context_memory_free(iree_tracing_context_t * context,uint64_t timestamp,const char * pool,uint64_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-280417"></a>

## iree_tracing_context_message_literal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 418 · prototype

```
void iree_tracing_context_message_literal(iree_tracing_context_t * context,uint64_t timestamp,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280418"></a>

## iree_tracing_context_message_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 422 · prototype

```
void iree_tracing_context_message_dynamic(iree_tracing_context_t * context,uint64_t timestamp,const char * value,iree_host_size_t value_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-280419"></a>

## iree_tracing_context_plot_config

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 426 · prototype

```
void iree_tracing_context_plot_config(iree_tracing_context_t * context,const char * name_literal,uint8_t type,bool step,bool fill,uint32_t color)
```

Реализация для этой записи пока не установлена.

<a id="sym-280420"></a>

## iree_tracing_context_plot_value_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/tracing/tracy.h, строка 430 · prototype

```
void iree_tracing_context_plot_value_i64(iree_tracing_context_t * context,uint64_t timestamp,const char * plot_name,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-280421"></a>

## iree_make_wait_primitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 172 · function

```
iree_wait_primitive_t iree_make_wait_primitive(iree_wait_primitive_type_t type,iree_wait_primitive_value_t value)
```

AST · строки 172–176

```
174 Объявляет — iree_wait_primitive_t primitive = {type, value};
175 Возвращает primitive
```

<a id="sym-280422"></a>

## iree_wait_primitive_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 179 · function

```
iree_wait_primitive_t iree_wait_primitive_immediate(void)
```

AST · строки 179–183

```
180 Объявляет — iree_wait_primitive_value_t dummy_primitive = {0};
181 Возвращает iree_make_wait_primitive(IREE_WAIT_PRIMITIVE_TYPE_NONE, dummy_primitive)
```

<a id="sym-280423"></a>

## iree_wait_primitive_is_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 186 · function

```
bool iree_wait_primitive_is_immediate(iree_wait_primitive_t wait_primitive)
```

Результат определяет оператор == для левого операнда wait_primitive.type и правого операнда IREE_WAIT_PRIMITIVE_TYPE_NONE.

AST · строки 186–189

```
188 Возвращает wait_primitive.type == IREE_WAIT_PRIMITIVE_TYPE_NONE
```

<a id="sym-280424"></a>

## iree_wait_source_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 271 · function

```
iree_wait_source_t iree_wait_source_immediate(void)
```

AST · строки 271–274

```
272 Объявляет — iree_wait_source_t v = {{{NULL, 0ull}}, NULL};
273 Возвращает v
```

<a id="sym-280425"></a>

## iree_wait_source_is_immediate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 278 · function

```
bool iree_wait_source_is_immediate(iree_wait_source_t wait_source)
```

Результат определяет оператор == для левого операнда wait_source.ctl и правого операнда NULL.

AST · строки 278–281

```
280 Возвращает wait_source.ctl == NULL
```

<a id="sym-280426"></a>

## iree_wait_source_delay_ctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 284 · prototype

```
IREE_API_EXPORT iree_status_t iree_wait_source_delay_ctl(iree_wait_source_t wait_source,iree_wait_source_command_t command,const void * params,void ** inout_ptr)
```

Комментарий исходника

```
Wait source control function for iree_wait_source_delay.
```

<a id="sym-280427"></a>

## iree_wait_source_delay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 291 · function

```
iree_wait_source_t iree_wait_source_delay(iree_time_t deadline_ns)
```

AST · строки 291–298

```
293 Объявляет — iree_wait_source_t v = { {{NULL, (uint64_t)deadline_ns}}, iree_wait_source_delay_ctl, };
297 Возвращает v
```

<a id="sym-280428"></a>

## iree_wait_source_is_delay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 302 · function

```
bool iree_wait_source_is_delay(iree_wait_source_t wait_source)
```

Результат определяет оператор == для левого операнда wait_source.ctl и правого операнда iree_wait_source_delay_ctl.

AST · строки 302–304

```
303 Возвращает wait_source.ctl == iree_wait_source_delay_ctl
```

<a id="sym-280429"></a>

## iree_wait_source_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 309 · prototype

```
IREE_API_EXPORT iree_status_t iree_wait_source_import(iree_wait_primitive_t wait_primitive,iree_wait_source_t * out_wait_source)
```

Комментарий исходника

```
Imports a system |wait_primitive| into a wait source in |out_wait_source|.
Ownership of the wait handle remains will the caller and it must remain valid
for the duration the wait source is in use.
```

<a id="sym-280430"></a>

## iree_wait_source_export

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 326 · prototype

```
IREE_API_EXPORT iree_status_t iree_wait_source_export(iree_wait_source_t wait_source,iree_wait_primitive_type_t target_type,iree_timeout_t timeout,iree_wait_primitive_t * out_wait_primitive)
```

Комментарий исходника

```
Exports a |wait_source| to a system wait primitive in |out_wait_primitive|.
If the wait source is already resolved then the wait handle will be set to
immediate and callers can check it with iree_wait_primitive_is_immediate.
If the wait source resolved with a failure then the error status will be
returned. The returned wait handle is owned by the wait source and will
remain valid for the lifetime of the wait source.

Exporting may require a blocking operation and |timeout| can be used to
limit its duration.

Returns IREE_STATUS_UNAVAILABLE if the requested primitive |target_type| is
unavailable on the current platform or from the given wait source.
Passing IREE_WAIT_PRIMITIVE_TYPE_ANY will allow the implementation to return
any primitive that it can.
```

<a id="sym-280431"></a>

## iree_wait_source_query

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 335 · prototype

```
IREE_API_EXPORT iree_status_t iree_wait_source_query(iree_wait_source_t wait_source,iree_status_code_t * out_wait_status_code)
```

Комментарий исходника

```
Queries the state of a |wait_source| without waiting.
|out_wait_status_code| will indicate the status of the source while the
returned value indicates the status of the query. |out_wait_status_code| will
be set to IREE_STATUS_DEFERRED if the wait source has not yet resolved and
IREE_STATUS_OK otherwise.
```

<a id="sym-280432"></a>

## iree_wait_source_wait_one

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/base/wait_source.h, строка 342 · prototype

```
IREE_API_EXPORT iree_status_t iree_wait_source_wait_one(iree_wait_source_t wait_source,iree_timeout_t timeout)
```

Комментарий исходника

```
Blocks the caller and waits for a |wait_source| to resolve.
Returns IREE_STATUS_DEADLINE_EXCEEDED if |timeout| is reached before the
wait source resolves. If the wait source resolved with a failure then the
error status will be returned.
```

<a id="sym-280433"></a>

## iree_h2f_ieee

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/device/device.h, строка 115 · prototype

```
IREE_DEVICE_EXPORT float iree_h2f_ieee(short param)
```

Комментарий исходника

```
Converts a 16-bit floating-point value to a 32-bit C `float`.
```

<a id="sym-280434"></a>

## iree_f2h_ieee

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/device/device.h, строка 118 · prototype

```
IREE_DEVICE_EXPORT short iree_f2h_ieee(float param)
```

Комментарий исходника

```
Converts a 32-bit C `float` value to a 16-bit floating-point value.
```

<a id="sym-280435"></a>

## iree_uk_cpu_arm_64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 27 · function

```
bool iree_uk_cpu_arm_64(const iree_uk_uint64_t * cpu_data)
```

AST · строки 27–30

```
28 Операция — (void)cpu_data
29 Возвращает true
```

<a id="sym-280436"></a>

## iree_uk_cpu_arm_64_fullfp16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 32 · function

```
bool iree_uk_cpu_arm_64_fullfp16(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_ARM_64_FULLFP16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_ARM_64_FULLFP16)
```

<a id="sym-280437"></a>

## iree_uk_cpu_arm_64_fp16fml

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 37 · function

```
bool iree_uk_cpu_arm_64_fp16fml(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_ARM_64_FP16FML. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_ARM_64_FP16FML)
```

<a id="sym-280438"></a>

## iree_uk_cpu_arm_64_bf16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 42 · function

```
bool iree_uk_cpu_arm_64_bf16(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_ARM_64_BF16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_ARM_64_BF16)
```

<a id="sym-280439"></a>

## iree_uk_cpu_arm_64_dotprod

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 46 · function

```
bool iree_uk_cpu_arm_64_dotprod(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_ARM_64_DOTPROD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_ARM_64_DOTPROD)
```

<a id="sym-280440"></a>

## iree_uk_cpu_arm_64_i8mm

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 51 · function

```
bool iree_uk_cpu_arm_64_i8mm(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_ARM_64_I8MM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_ARM_64_I8MM)
```

<a id="sym-280441"></a>

## iree_uk_neon_load_8x4xi8_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 55 · function

```
int8x16x2_t iree_uk_neon_load_8x4xi8_strided(const iree_uk_int8_t * src,iree_uk_index_t stride)
```

AST · строки 55–79

```
57 Объявляет — int32x4_t v0_i32 = vdupq_n_s32(0);
58 Объявляет — int32x4_t v1_i32 = vdupq_n_s32(0);
59 Записывает в v0_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 0 * stride), v0_i32, 0)
61 Записывает в v0_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 1 * stride), v0_i32, 1)
63 Записывает в v0_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 2 * stride), v0_i32, 2)
65 Записывает в v0_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 3 * stride), v0_i32, 3)
67 Записывает в v1_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 4 * stride), v1_i32, 0)
69 Записывает в v1_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 5 * stride), v1_i32, 1)
71 Записывает в v1_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 6 * stride), v1_i32, 2)
73 Записывает в v1_i32 значение vld1q_lane_s32((const iree_uk_int32_t*)(src + 7 * stride), v1_i32, 3)
75 Объявляет — int8x16x2_t v;
76 Записывает в v.val[0] значение vreinterpretq_s8_s32(v0_i32)
77 Записывает в v.val[1] значение vreinterpretq_s8_s32(v1_i32)
78 Возвращает v
```

<a id="sym-280442"></a>

## iree_uk_neon_load_8x8xi8_strided_permute

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 81 · function

```
int8x16x4_t iree_uk_neon_load_8x8xi8_strided_permute(const iree_uk_int8_t * src,iree_uk_index_t stride,int p0,int p1,int p2,int p3,int p4,int p5,int p6,int p7)
```

AST · строки 81–98

```
84 Объявляет — int8x8_t row0 = vld1_s8(src + p0 * stride);
85 Объявляет — int8x8_t row1 = vld1_s8(src + p1 * stride);
86 Объявляет — int8x8_t row2 = vld1_s8(src + p2 * stride);
87 Объявляет — int8x8_t row3 = vld1_s8(src + p3 * stride);
88 Объявляет — int8x8_t row4 = vld1_s8(src + p4 * stride);
89 Объявляет — int8x8_t row5 = vld1_s8(src + p5 * stride);
90 Объявляет — int8x8_t row6 = vld1_s8(src + p6 * stride);
91 Объявляет — int8x8_t row7 = vld1_s8(src + p7 * stride);
92 Объявляет — int8x16x4_t v;
93 Записывает в v.val[0] значение vcombine_s8(row0, row1)
94 Записывает в v.val[1] значение vcombine_s8(row2, row3)
95 Записывает в v.val[2] значение vcombine_s8(row4, row5)
96 Записывает в v.val[3] значение vcombine_s8(row6, row7)
97 Возвращает v
```

<a id="sym-280443"></a>

## iree_uk_neon_load_8x8xi8_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 100 · function

```
int8x16x4_t iree_uk_neon_load_8x8xi8_strided(const iree_uk_int8_t * src,iree_uk_index_t stride)
```

Возвращает результат iree_uk_neon_load_8x8xi8_strided_permute с аргументами src, stride, 0, 1, 2, 3, 4, 5, 6, 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–104

```
102 Возвращает iree_uk_neon_load_8x8xi8_strided_permute(src, stride, 0, 1, 2, 3, 4, 5, 6, 7)
```

<a id="sym-280444"></a>

## iree_uk_neon_zip_16xi8_as_8xi16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 106 · function

```
int16x8x2_t iree_uk_neon_zip_16xi8_as_8xi16(int8x16_t a,int8x16_t b)
```

AST · строки 106–113

```
108 Объявляет — int8x16x2_t z = vzipq_s8(a, b);
109 Объявляет — int16x8x2_t r;
110 Записывает в r.val[0] значение vreinterpretq_s16_s8(z.val[0])
111 Записывает в r.val[1] значение vreinterpretq_s16_s8(z.val[1])
112 Возвращает r
```

<a id="sym-280445"></a>

## iree_uk_neon_zip_8xi16_as_4xi32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 115 · function

```
int32x4x2_t iree_uk_neon_zip_8xi16_as_4xi32(int16x8_t a,int16x8_t b)
```

AST · строки 115–122

```
117 Объявляет — int16x8x2_t z = vzipq_s16(a, b);
118 Объявляет — int32x4x2_t r;
119 Записывает в r.val[0] значение vreinterpretq_s32_s16(z.val[0])
120 Записывает в r.val[1] значение vreinterpretq_s32_s16(z.val[1])
121 Возвращает r
```

<a id="sym-280446"></a>

## iree_uk_neon_zip_4xi32_as_2xi64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 124 · function

```
int64x2x2_t iree_uk_neon_zip_4xi32_as_2xi64(int32x4_t a,int32x4_t b)
```

AST · строки 124–131

```
126 Объявляет — int32x4x2_t z = vzipq_s32(a, b);
127 Объявляет — int64x2x2_t r;
128 Записывает в r.val[0] значение vreinterpretq_s64_s32(z.val[0])
129 Записывает в r.val[1] значение vreinterpretq_s64_s32(z.val[1])
130 Возвращает r
```

<a id="sym-280447"></a>

## iree_uk_neon_copy_8x1xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 133 · function

```
void iree_uk_neon_copy_8x1xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 133–146

```
136 Объявляет — int8x8_t v = vdup_n_s8(0);
137 Записывает в v значение vld1_lane_s8(in_ptr + 0 * in_stride, v, 0)
138 Записывает в v значение vld1_lane_s8(in_ptr + 1 * in_stride, v, 1)
139 Записывает в v значение vld1_lane_s8(in_ptr + 2 * in_stride, v, 2)
140 Записывает в v значение vld1_lane_s8(in_ptr + 3 * in_stride, v, 3)
141 Записывает в v значение vld1_lane_s8(in_ptr + 4 * in_stride, v, 4)
142 Записывает в v значение vld1_lane_s8(in_ptr + 5 * in_stride, v, 5)
143 Записывает в v значение vld1_lane_s8(in_ptr + 6 * in_stride, v, 6)
144 Записывает в v значение vld1_lane_s8(in_ptr + 7 * in_stride, v, 7)
145 Вызывает vst1_s8(out_ptr, v)
```

<a id="sym-280448"></a>

## iree_uk_neon_copy_8x4xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 148 · function

```
void iree_uk_neon_copy_8x4xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 148–154

```
151 Объявляет — int8x16x2_t in = iree_uk_neon_load_8x4xi8_strided(in_ptr, in_stride);
152 Вызывает vst1q_s8(out_ptr + 0, in.val[0])
153 Вызывает vst1q_s8(out_ptr + 16, in.val[1])
```

<a id="sym-280449"></a>

## iree_uk_neon_copy_8x8xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 156 · function

```
void iree_uk_neon_copy_8x8xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 156–164

```
159 Объявляет — int8x16x4_t in = iree_uk_neon_load_8x8xi8_strided(in_ptr, in_stride);
160 Вызывает vst1q_s8(out_ptr + 0, in.val[0])
161 Вызывает vst1q_s8(out_ptr + 16, in.val[1])
162 Вызывает vst1q_s8(out_ptr + 32, in.val[2])
163 Вызывает vst1q_s8(out_ptr + 48, in.val[3])
```

<a id="sym-280450"></a>

## iree_uk_neon_copy_8x8xi8_tiled_1x4_transpose_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 167 · function

```
void iree_uk_neon_copy_8x8xi8_tiled_1x4_transpose_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 167–181

```
171 Объявляет — int8x16x4_t in = iree_uk_neon_load_8x8xi8_strided_permute( in_ptr, in_stride, 0, 2, 1, 3, 4, 6, 5, 7);
173 Объявляет — int32x4x2_t c0 = vtrnq_s32(vreinterpretq_s32_s8(in.val[0]), vreinterpretq_s32_s8(in.val[1]));
175 Объявляет — int32x4x2_t c1 = vtrnq_s32(vreinterpretq_s32_s8(in.val[2]), vreinterpretq_s32_s8(in.val[3]));
177 Вызывает vst1q_s8(out_ptr + 0 + 0 * out_stride, vreinterpretq_s8_s32(c0.val[0]))
178 Вызывает vst1q_s8(out_ptr + 16 + 0 * out_stride, vreinterpretq_s8_s32(c1.val[0]))
179 Вызывает vst1q_s8(out_ptr + 0 + 1 * out_stride, vreinterpretq_s8_s32(c0.val[1]))
180 Вызывает vst1q_s8(out_ptr + 16 + 1 * out_stride, vreinterpretq_s8_s32(c1.val[1]))
```

<a id="sym-280451"></a>

## iree_uk_neon_copy_8x32xi8_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 183 · function

```
void iree_uk_neon_copy_8x32xi8_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 183–190

```
187 Цикл — for (int i = 0; i < 8; ++i)
188   Вызывает iree_uk_memcpy(out_ptr + i * out_stride, in_ptr + i * in_stride, 32)
```

<a id="sym-280452"></a>

## iree_uk_neon_copy_8x8xi8_transpose_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 192 · function

```
void iree_uk_neon_copy_8x8xi8_transpose_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 192–221

```
196 Объявляет — int8x16x4_t in = iree_uk_neon_load_8x8xi8_strided_permute( in_ptr, in_stride, 0, 4, 1, 5, 2, 6, 3, 7);
198 Объявляет — int16x8x2_t zip_i16_0 = iree_uk_neon_zip_16xi8_as_8xi16(in.val[0], in.val[1]);
199 Объявляет — int16x8x2_t zip_i16_1 = iree_uk_neon_zip_16xi8_as_8xi16(in.val[2], in.val[3]);
200 Объявляет — int32x4x2_t zip_i32_0 = iree_uk_neon_zip_8xi16_as_4xi32(zip_i16_0.val[0], zip_i16_1.val[0]);
202 Объявляет — int32x4x2_t zip_i32_1 = iree_uk_neon_zip_8xi16_as_4xi32(zip_i16_0.val[1], zip_i16_1.val[1]);
204 Объявляет — int64x2x2_t zip_i64_0 = iree_uk_neon_zip_4xi32_as_2xi64(zip_i32_0.val[0], zip_i32_1.val[0]);
206 Объявляет — int64x2x2_t zip_i64_1 = iree_uk_neon_zip_4xi32_as_2xi64(zip_i32_0.val[1], zip_i32_1.val[1]);
208 Объявляет — int8x16x4_t out;
209 Записывает в out.val[0] значение vreinterpretq_s8_s64(zip_i64_0.val[0])
210 Записывает в out.val[1] значение vreinterpretq_s8_s64(zip_i64_0.val[1])
211 Записывает в out.val[2] значение vreinterpretq_s8_s64(zip_i64_1.val[0])
212 Записывает в out.val[3] значение vreinterpretq_s8_s64(zip_i64_1.val[1])
213 Вызывает vst1_s8(out_ptr + 0 * out_stride, vget_low_s8(out.val[0]))
214 Вызывает vst1_s8(out_ptr + 1 * out_stride, vget_high_s8(out.val[0]))
215 Вызывает vst1_s8(out_ptr + 2 * out_stride, vget_low_s8(out.val[1]))
216 Вызывает vst1_s8(out_ptr + 3 * out_stride, vget_high_s8(out.val[1]))
217 Вызывает vst1_s8(out_ptr + 4 * out_stride, vget_low_s8(out.val[2]))
218 Вызывает vst1_s8(out_ptr + 5 * out_stride, vget_high_s8(out.val[2]))
219 Вызывает vst1_s8(out_ptr + 6 * out_stride, vget_low_s8(out.val[3]))
220 Вызывает vst1_s8(out_ptr + 7 * out_stride, vget_high_s8(out.val[3]))
```

<a id="sym-280453"></a>

## iree_uk_neon_copy_8x8xi8_transpose_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/arm_64/common_arm_64.h, строка 223 · function

```
void iree_uk_neon_copy_8x8xi8_transpose_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Передаёт управление iree_uk_neon_copy_8x8xi8_transpose_strided_to_strided с аргументами out_ptr, in_ptr, 8, in_stride. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 223–230

```
228 Вызывает iree_uk_neon_copy_8x8xi8_transpose_strided_to_strided(out_ptr, in_ptr, 8, in_stride)
```

<a id="sym-280454"></a>

## iree_uk_cpu_riscv_64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/riscv_64/common_riscv_64.h, строка 23 · function

```
bool iree_uk_cpu_riscv_64(const iree_uk_uint64_t * cpu_data)
```

AST · строки 23–26

```
24 Операция — (void)cpu_data
25 Возвращает true
```

<a id="sym-280455"></a>

## iree_uk_cpu_riscv_64_v

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/riscv_64/common_riscv_64.h, строка 28 · function

```
bool iree_uk_cpu_riscv_64_v(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_RISCV_64_V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_RISCV_64_V)
```

<a id="sym-280456"></a>

## iree_uk_cpu_riscv_64_zvfhmin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/riscv_64/common_riscv_64.h, строка 32 · function

```
bool iree_uk_cpu_riscv_64_zvfhmin(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_RISCV_64_ZVFHMIN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_RISCV_64_ZVFHMIN)
```

<a id="sym-280457"></a>

## iree_uk_cpu_riscv_64_zvfh

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/riscv_64/common_riscv_64.h, строка 37 · function

```
bool iree_uk_cpu_riscv_64_zvfh(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_RISCV_64_ZVFH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_RISCV_64_ZVFH)
```

<a id="sym-280458"></a>

## iree_uk_cpu_x86_64_avx2_fma

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 26 · function

```
bool iree_uk_cpu_x86_64_avx2_fma(const iree_uk_uint64_t * cpu_data)
```

Возвращает результат iree_uk_all_bits_set с аргументами cpu_data[0], IREE_CPU_DATA0_X86_64_AVX2 | IREE_CPU_DATA0_X86_64_FMA | IREE_CPU_DATA0_X86_64_F16C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–31

```
28 Возвращает iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_X86_64_AVX2 | IREE_CPU_DATA0_X86_64_FMA | IREE_CPU_DATA0_X86_64_F16C)
```

<a id="sym-280459"></a>

## iree_uk_cpu_x86_64_avx512_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 33 · function

```
bool iree_uk_cpu_x86_64_avx512_base(const iree_uk_uint64_t * cpu_data)
```

AST · строки 33–41

```
35 Возвращает iree_uk_cpu_x86_64_avx2_fma(cpu_data) && iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_X86_64_AVX512F | IREE_CPU_DATA0_X86_64_AVX512BW | IREE_CPU_DATA0_X86_64_AVX512DQ | IREE_CPU_DATA0_X86_64_AVX512VL | IREE_CPU_DATA0_X86_64_AVX512CD)
```

<a id="sym-280460"></a>

## iree_uk_cpu_x86_64_avx512_vnni

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 43 · function

```
bool iree_uk_cpu_x86_64_avx512_vnni(const iree_uk_uint64_t * cpu_data)
```

AST · строки 43–47

```
45 Возвращает iree_uk_cpu_x86_64_avx512_base(cpu_data) && iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_X86_64_AVX512VNNI)
```

<a id="sym-280461"></a>

## iree_uk_cpu_x86_64_avx512_bf16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 49 · function

```
bool iree_uk_cpu_x86_64_avx512_bf16(const iree_uk_uint64_t * cpu_data)
```

AST · строки 49–53

```
51 Возвращает iree_uk_cpu_x86_64_avx512_base(cpu_data) && iree_uk_all_bits_set(cpu_data[0], IREE_CPU_DATA0_X86_64_AVX512BF16)
```

<a id="sym-280462"></a>

## iree_uk_avx_loadu_2x128

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 57 · function

```
__m256i iree_uk_avx_loadu_2x128(const void * src0,const void * src1)
```

AST · строки 57–62

```
59 Объявляет — __m128i v128_0 = _mm_loadu_si128((const __m128i*)src0);
60 Объявляет — __m128i v128_1 = _mm_loadu_si128((const __m128i*)src1);
61 Возвращает _mm256_inserti128_si256(_mm256_castsi128_si256(v128_0), v128_1, 1)
```

<a id="sym-280463"></a>

## iree_uk_avx_storeu_2x128

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 64 · function

```
void iree_uk_avx_storeu_2x128(void * dst0,void * dst1,__m256i vec256)
```

AST · строки 64–70

```
66 Объявляет — __m128i v128_0 = _mm256_extracti128_si256(vec256, 0);
67 Объявляет — __m128i v128_1 = _mm256_extracti128_si256(vec256, 1);
68 Вызывает _mm_storeu_si128((__m128i*)dst0, v128_0)
69 Вызывает _mm_storeu_si128((__m128i*)dst1, v128_1)
```

<a id="sym-280464"></a>

## iree_uk_copy_8x32xi8_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 72 · function

```
void iree_uk_copy_8x32xi8_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 72–79

```
76 Цикл — for (int i = 0; i < 8; ++i)
77   Вызывает iree_uk_memcpy(out_ptr + i * out_stride, in_ptr + i * in_stride, 32)
```

<a id="sym-280465"></a>

## iree_uk_copy_16x64xi8_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 81 · function

```
void iree_uk_copy_16x64xi8_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 81–88

```
85 Цикл — for (int i = 0; i < 16; ++i)
86   Вызывает iree_uk_memcpy(out_ptr + i * out_stride, in_ptr + i * in_stride, 64)
```

<a id="sym-280466"></a>

## iree_uk_avx2_load_8x4xi8_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 90 · function

```
__m256i iree_uk_avx2_load_8x4xi8_strided(const iree_uk_int8_t * src,iree_uk_index_t stride)
```

AST · строки 90–95

```
92 Объявляет — __m256i indices = _mm256_mullo_epi32( _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7), _mm256_set1_epi32(stride));
94 Возвращает _mm256_i32gather_epi32((const int*)src, indices, 1)
```

<a id="sym-280467"></a>

## iree_uk_avx2_load_8x2xi8_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 97 · function

```
__m128i iree_uk_avx2_load_8x2xi8_strided(const iree_uk_int8_t * src,iree_uk_index_t stride)
```

AST · строки 97–117

```
99 Объявляет — __m128i result = _mm_setzero_si128();
100 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 0 * stride), 0)
102 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 1 * stride), 1)
104 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 2 * stride), 2)
106 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 3 * stride), 3)
108 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 4 * stride), 4)
110 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 5 * stride), 5)
112 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 6 * stride), 6)
114 Записывает в result значение _mm_insert_epi16(result, *(const iree_uk_int16_t*)(src + 7 * stride), 7)
116 Возвращает result
```

<a id="sym-280468"></a>

## iree_uk_avx2_load_16x2xi8_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 119 · function

```
__m256i iree_uk_avx2_load_16x2xi8_strided(const iree_uk_int8_t * src,iree_uk_index_t stride)
```

AST · строки 119–155

```
121 Объявляет — __m256i result = _mm256_setzero_si256();
122 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 0 * stride), 0)
124 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 1 * stride), 1)
126 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 2 * stride), 2)
128 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 3 * stride), 3)
130 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 4 * stride), 4)
132 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 5 * stride), 5)
134 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 6 * stride), 6)
136 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 7 * stride), 7)
138 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 8 * stride), 8)
140 Записывает в result значение _mm256_insert_epi16(result, *(const iree_uk_int16_t*)(src + 9 * stride), 9)
142 Записывает в result значение _mm256_insert_epi16( result, *(const iree_uk_int16_t*)(src + 10 * stride), 10)
144 Записывает в result значение _mm256_insert_epi16( result, *(const iree_uk_int16_t*)(src + 11 * stride), 11)
146 Записывает в result значение _mm256_insert_epi16( result, *(const iree_uk_int16_t*)(src + 12 * stride), 12)
148 Записывает в result значение _mm256_insert_epi16( result, *(const iree_uk_int16_t*)(src + 13 * stride), 13)
150 Записывает в result значение _mm256_insert_epi16( result, *(const iree_uk_int16_t*)(src + 14 * stride), 14)
152 Записывает в result значение _mm256_insert_epi16( result, *(const iree_uk_int16_t*)(src + 15 * stride), 15)
154 Возвращает result
```

<a id="sym-280469"></a>

## iree_uk_avx2_copy_8x4xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 157 · function

```
void iree_uk_avx2_copy_8x4xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 157–162

```
160 Объявляет — __m256i in = iree_uk_avx2_load_8x4xi8_strided(in_ptr, in_stride);
161 Вызывает _mm256_storeu_si256((__m256i*)out_ptr, in)
```

<a id="sym-280470"></a>

## iree_uk_avx2_copy_8x2xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 164 · function

```
void iree_uk_avx2_copy_8x2xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 164–169

```
167 Объявляет — __m128i in = iree_uk_avx2_load_8x2xi8_strided(in_ptr, in_stride);
168 Вызывает _mm_storeu_si128((__m128i*)out_ptr, in)
```

<a id="sym-280471"></a>

## iree_uk_avx2_copy_16x2xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 171 · function

```
void iree_uk_avx2_copy_16x2xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 171–176

```
174 Объявляет — __m256i in = iree_uk_avx2_load_16x2xi8_strided(in_ptr, in_stride);
175 Вызывает _mm256_storeu_si256((__m256i*)out_ptr, in)
```

<a id="sym-280472"></a>

## iree_uk_avx2_copy_8x16xi8_tiled_1x4_transpose_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 179 · function

```
void iree_uk_avx2_copy_8x16xi8_tiled_1x4_transpose_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 179–207

```
183 Объявляет — __m256i r00004444 = iree_uk_avx_loadu_2x128(in_ptr + 0 * in_stride, in_ptr + 4 * in_stride);
185 Объявляет — __m256i r11115555 = iree_uk_avx_loadu_2x128(in_ptr + 1 * in_stride, in_ptr + 5 * in_stride);
187 Объявляет — __m256i r22226666 = iree_uk_avx_loadu_2x128(in_ptr + 2 * in_stride, in_ptr + 6 * in_stride);
189 Объявляет — __m256i r33337777 = iree_uk_avx_loadu_2x128(in_ptr + 3 * in_stride, in_ptr + 7 * in_stride);
191 Объявляет — __m256i r00224466_0 = _mm256_unpacklo_epi64(r00004444, r22226666);
192 Объявляет — __m256i r00224466_1 = _mm256_unpackhi_epi64(r00004444, r22226666);
193 Объявляет — __m256i r11335577_0 = _mm256_unpacklo_epi64(r11115555, r33337777);
194 Объявляет — __m256i r11335577_1 = _mm256_unpackhi_epi64(r11115555, r33337777);
195 Объявляет — __m256i r01014545_0 = _mm256_unpacklo_epi32(r00224466_0, r11335577_0);
196 Объявляет — __m256i r01014545_1 = _mm256_unpacklo_epi32(r00224466_1, r11335577_1);
197 Объявляет — __m256i r23236767_0 = _mm256_unpackhi_epi32(r00224466_0, r11335577_0);
198 Объявляет — __m256i r23236767_1 = _mm256_unpackhi_epi32(r00224466_1, r11335577_1);
199 Объявляет — __m256i r01234567_0 = _mm256_unpacklo_epi64(r01014545_0, r23236767_0);
200 Объявляет — __m256i r01234567_1 = _mm256_unpackhi_epi64(r01014545_0, r23236767_0);
201 Объявляет — __m256i r01234567_2 = _mm256_unpacklo_epi64(r01014545_1, r23236767_1);
202 Объявляет — __m256i r01234567_3 = _mm256_unpackhi_epi64(r01014545_1, r23236767_1);
203 Вызывает _mm256_storeu_si256((__m256i*)(out_ptr + 0 * out_stride), r01234567_0)
204 Вызывает _mm256_storeu_si256((__m256i*)(out_ptr + 1 * out_stride), r01234567_1)
205 Вызывает _mm256_storeu_si256((__m256i*)(out_ptr + 2 * out_stride), r01234567_2)
206 Вызывает _mm256_storeu_si256((__m256i*)(out_ptr + 3 * out_stride), r01234567_3)
```

<a id="sym-280473"></a>

## iree_uk_avx2_copy_8x16xi8_tiled_1x2_transpose_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 210 · function

```
void iree_uk_avx2_copy_8x16xi8_tiled_1x2_transpose_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 210–266

```
214 Объявляет — __m256i r0000000044444444 = iree_uk_avx_loadu_2x128(in_ptr + 0 * in_stride, in_ptr + 4 * in_stride);
216 Объявляет — __m256i r1111111155555555 = iree_uk_avx_loadu_2x128(in_ptr + 1 * in_stride, in_ptr + 5 * in_stride);
218 Объявляет — __m256i r2222222266666666 = iree_uk_avx_loadu_2x128(in_ptr + 2 * in_stride, in_ptr + 6 * in_stride);
220 Объявляет — __m256i r3333333377777777 = iree_uk_avx_loadu_2x128(in_ptr + 3 * in_stride, in_ptr + 7 * in_stride);
222 Объявляет — __m256i r0000111144445555_0 = _mm256_unpacklo_epi64(r0000000044444444, r1111111155555555);
224 Объявляет — __m256i r0000111144445555_1 = _mm256_unpackhi_epi64(r0000000044444444, r1111111155555555);
226 Объявляет — __m256i r2222333366667777_0 = _mm256_unpacklo_epi64(r2222222266666666, r3333333377777777);
228 Объявляет — __m256i r2222333366667777_1 = _mm256_unpackhi_epi64(r2222222266666666, r3333333377777777);
230 Объявляет — __m256i r0022002244664466_0 = _mm256_unpacklo_epi32(r0000111144445555_0, r2222333366667777_0);
232 Объявляет — __m256i r0022002244664466_1 = _mm256_unpacklo_epi32(r0000111144445555_1, r2222333366667777_1);
234 Объявляет — __m256i r1133113355775577_0 = _mm256_unpackhi_epi32(r0000111144445555_0, r2222333366667777_0);
236 Объявляет — __m256i r1133113355775577_1 = _mm256_unpackhi_epi32(r0000111144445555_1, r2222333366667777_1);
238 Объявляет — __m256i r0101232345456767_0 = _mm256_unpacklo_epi16(r0022002244664466_0, r1133113355775577_0);
240 Объявляет — __m256i r0101232345456767_1 = _mm256_unpackhi_epi16(r0022002244664466_0, r1133113355775577_0);
242 Объявляет — __m256i r0101232345456767_2 = _mm256_unpacklo_epi16(r0022002244664466_1, r1133113355775577_1);
244 Объявляет — __m256i r0101232345456767_3 = _mm256_unpackhi_epi16(r0022002244664466_1, r1133113355775577_1);
246 Объявляет — __m256i r0123012345674567_0 = _mm256_shuffle_epi32(r0101232345456767_0, 0xD8);
247 Объявляет — __m256i r0123012345674567_1 = _mm256_shuffle_epi32(r0101232345456767_1, 0xD8);
248 Объявляет — __m256i r0123012345674567_2 = _mm256_shuffle_epi32(r0101232345456767_2, 0xD8);
249 Объявляет — __m256i r0123012345674567_3 = _mm256_shuffle_epi32(r0101232345456767_3, 0xD8);
250 Объявляет — __m256i r0123456701234567_0 = _mm256_permute4x64_epi64(r0123012345674567_0, 0xD8);
252 Объявляет — __m256i r0123456701234567_1 = _mm256_permute4x64_epi64(r0123012345674567_1, 0xD8);
254 Объявляет — __m256i r0123456701234567_2 = _mm256_permute4x64_epi64(r0123012345674567_2, 0xD8);
256 Объявляет — __m256i r0123456701234567_3 = _mm256_permute4x64_epi64(r0123012345674567_3, 0xD8);
258 Вызывает iree_uk_avx_storeu_2x128(out_ptr + 0 * out_stride, out_ptr + 1 * out_stride, r0123456701234567_0)
260 Вызывает iree_uk_avx_storeu_2x128(out_ptr + 2 * out_stride, out_ptr + 3 * out_stride, r0123456701234567_1)
262 Вызывает iree_uk_avx_storeu_2x128(out_ptr + 4 * out_stride, out_ptr + 5 * out_stride, r0123456701234567_2)
264 Вызывает iree_uk_avx_storeu_2x128(out_ptr + 6 * out_stride, out_ptr + 7 * out_stride, r0123456701234567_3)
```

<a id="sym-280474"></a>

## iree_uk_avx512_loadu_4x128

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 270 · function

```
__m512i iree_uk_avx512_loadu_4x128(const void * src0,const void * src1,const void * src2,const void * src3)
```

AST · строки 270–283

```
274 Объявляет — __m128i v128_0 = _mm_loadu_si128((const __m128i*)src0);
275 Объявляет — __m128i v128_1 = _mm_loadu_si128((const __m128i*)src1);
276 Объявляет — __m128i v128_2 = _mm_loadu_si128((const __m128i*)src2);
277 Объявляет — __m128i v128_3 = _mm_loadu_si128((const __m128i*)src3);
278 Объявляет — __m512i result = _mm512_castsi128_si512(v128_0);
279 Записывает в result значение _mm512_inserti32x4(result, v128_1, 1)
280 Записывает в result значение _mm512_inserti32x4(result, v128_2, 2)
281 Записывает в result значение _mm512_inserti32x4(result, v128_3, 3)
282 Возвращает result
```

<a id="sym-280475"></a>

## iree_uk_avx512_storeu_4x128

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 285 · function

```
void iree_uk_avx512_storeu_4x128(void * dst0,void * dst1,void * dst2,void * dst3,__m512i vec512)
```

AST · строки 285–296

```
288 Объявляет — __m128i v128_0 = _mm512_extracti32x4_epi32(vec512, 0);
289 Объявляет — __m128i v128_1 = _mm512_extracti32x4_epi32(vec512, 1);
290 Объявляет — __m128i v128_2 = _mm512_extracti32x4_epi32(vec512, 2);
291 Объявляет — __m128i v128_3 = _mm512_extracti32x4_epi32(vec512, 3);
292 Вызывает _mm_storeu_si128((__m128i*)dst0, v128_0)
293 Вызывает _mm_storeu_si128((__m128i*)dst1, v128_1)
294 Вызывает _mm_storeu_si128((__m128i*)dst2, v128_2)
295 Вызывает _mm_storeu_si128((__m128i*)dst3, v128_3)
```

<a id="sym-280476"></a>

## iree_uk_avx512_loadu_4x128_from_16x16xi32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 298 · function

```
__m512i iree_uk_avx512_loadu_4x128_from_16x16xi32(const iree_uk_int32_t * src,int i0,int j0,int i1,int j1,int i2,int j2,int i3,int j3)
```

Возвращает результат iree_uk_avx512_loadu_4x128 с аргументами src + i0 * 16 + j0, src + i1 * 16 + j1, src + i2 * 16 + j2, src + i3 * 16 + j3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–303

```
301 Возвращает iree_uk_avx512_loadu_4x128(src + i0 * 16 + j0, src + i1 * 16 + j1, src + i2 * 16 + j2, src + i3 * 16 + j3)
```

<a id="sym-280477"></a>

## iree_uk_avx512_storeu_4x128_to_16x16xi32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 305 · function

```
void iree_uk_avx512_storeu_4x128_to_16x16xi32(iree_uk_int32_t * dst,int i0,int j0,int i1,int j1,int i2,int j2,int i3,int j3,__m512i vec512)
```

Передаёт управление iree_uk_avx512_storeu_4x128 с аргументами dst + i0 * 16 + j0, dst + i1 * 16 + j1, dst + i2 * 16 + j2, dst + i3 * 16 + j3, vec512. Сам вызов записан как отдельная инструкция.

AST · строки 305–310

```
308 Вызывает iree_uk_avx512_storeu_4x128(dst + i0 * 16 + j0, dst + i1 * 16 + j1, dst + i2 * 16 + j2, dst + i3 * 16 + j3, vec512)
```

<a id="sym-280478"></a>

## iree_uk_avx512_load_16x4xi8_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 312 · function

```
__m512i iree_uk_avx512_load_16x4xi8_strided(const iree_uk_int8_t * src,iree_uk_index_t stride)
```

AST · строки 312–318

```
314 Объявляет — __m512i indices = _mm512_mullo_epi32( _mm512_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15), _mm512_set1_epi32(stride));
317 Возвращает _mm512_i32gather_epi32(indices, src, 1)
```

<a id="sym-280479"></a>

## iree_uk_avx512_copy_16x4xi8_strided_to_unstrided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 320 · function

```
void iree_uk_avx512_copy_16x4xi8_strided_to_unstrided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t in_stride)
```

Границы Ctags · строки 320–325

```
323 Объявляет — __m512i in = iree_uk_avx512_load_16x4xi8_strided(in_ptr, in_stride);
324 Вызывает _mm512_storeu_si512((__m512i*)out_ptr, in)
```

<a id="sym-280480"></a>

## iree_uk_avx512_copy_16x16xi8_tiled_1x4_transpose_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 328 · function

```
void iree_uk_avx512_copy_16x16xi8_tiled_1x4_transpose_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 328–376

```
332 Объявляет — __m512i r000044448888CCCC = iree_uk_avx512_loadu_4x128( in_ptr + 0 * in_stride, in_ptr + 4 * in_stride, in_ptr + 8 * in_stride, in_ptr + 12 * in_stride);
335 Объявляет — __m512i r111155559999DDDD = iree_uk_avx512_loadu_4x128( in_ptr + 1 * in_stride, in_ptr + 5 * in_stride, in_ptr + 9 * in_stride, in_ptr + 13 * in_stride);
338 Объявляет — __m512i r22226666AAAAEEEE = iree_uk_avx512_loadu_4x128( in_ptr + 2 * in_stride, in_ptr + 6 * in_stride, in_ptr + 10 * in_stride, in_ptr + 14 * in_stride);
341 Объявляет — __m512i r33337777BBBBFFFF = iree_uk_avx512_loadu_4x128( in_ptr + 3 * in_stride, in_ptr + 7 * in_stride, in_ptr + 11 * in_stride, in_ptr + 15 * in_stride);
344 Объявляет — __m512i r0022446688AACCEE_0 = _mm512_unpacklo_epi64(r000044448888CCCC, r22226666AAAAEEEE);
346 Объявляет — __m512i r0022446688AACCEE_1 = _mm512_unpackhi_epi64(r000044448888CCCC, r22226666AAAAEEEE);
348 Объявляет — __m512i r1133557799BBDDFF_0 = _mm512_unpacklo_epi64(r111155559999DDDD, r33337777BBBBFFFF);
350 Объявляет — __m512i r1133557799BBDDFF_1 = _mm512_unpackhi_epi64(r111155559999DDDD, r33337777BBBBFFFF);
352 Объявляет — __m512i r010145458989CDCD_0 = _mm512_unpacklo_epi32(r0022446688AACCEE_0, r1133557799BBDDFF_0);
354 Объявляет — __m512i r010145458989CDCD_1 = _mm512_unpacklo_epi32(r0022446688AACCEE_1, r1133557799BBDDFF_1);
356 Объявляет — __m512i r23236767ABABEFEF_0 = _mm512_unpackhi_epi32(r0022446688AACCEE_0, r1133557799BBDDFF_0);
358 Объявляет — __m512i r23236767ABABEFEF_1 = _mm512_unpackhi_epi32(r0022446688AACCEE_1, r1133557799BBDDFF_1);
360 Объявляет — __m512i r0123456789ABCDEF_0 = _mm512_unpacklo_epi64(r010145458989CDCD_0, r23236767ABABEFEF_0);
362 Объявляет — __m512i r0123456789ABCDEF_1 = _mm512_unpackhi_epi64(r010145458989CDCD_0, r23236767ABABEFEF_0);
364 Объявляет — __m512i r0123456789ABCDEF_2 = _mm512_unpacklo_epi64(r010145458989CDCD_1, r23236767ABABEFEF_1);
366 Объявляет — __m512i r0123456789ABCDEF_3 = _mm512_unpackhi_epi64(r010145458989CDCD_1, r23236767ABABEFEF_1);
368 Вызывает _mm512_storeu_si512((__m512i*)(out_ptr + 0 * out_stride), r0123456789ABCDEF_0)
370 Вызывает _mm512_storeu_si512((__m512i*)(out_ptr + 1 * out_stride), r0123456789ABCDEF_1)
372 Вызывает _mm512_storeu_si512((__m512i*)(out_ptr + 2 * out_stride), r0123456789ABCDEF_2)
374 Вызывает _mm512_storeu_si512((__m512i*)(out_ptr + 3 * out_stride), r0123456789ABCDEF_3)
```

<a id="sym-280481"></a>

## iree_uk_avx512_copy_16x16xi8_tiled_1x2_transpose_strided_to_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/arch/x86_64/common_x86_64.h, строка 379 · function

```
void iree_uk_avx512_copy_16x16xi8_tiled_1x2_transpose_strided_to_strided(iree_uk_int8_t * IREE_UK_RESTRICT out_ptr,const iree_uk_int8_t * IREE_UK_RESTRICT in_ptr,iree_uk_index_t out_stride,iree_uk_index_t in_stride)
```

Границы Ctags · строки 379–447

```
383 Объявляет — __m512i r000044448888CCCC = iree_uk_avx512_loadu_4x128( in_ptr + 0 * in_stride, in_ptr + 4 * in_stride, in_ptr + 8 * in_stride, in_ptr + 12 * in_stride);
386 Объявляет — __m512i r111155559999DDDD = iree_uk_avx512_loadu_4x128( in_ptr + 1 * in_stride, in_ptr + 5 * in_stride, in_ptr + 9 * in_stride, in_ptr + 13 * in_stride);
389 Объявляет — __m512i r22226666AAAAEEEE = iree_uk_avx512_loadu_4x128( in_ptr + 2 * in_stride, in_ptr + 6 * in_stride, in_ptr + 10 * in_stride, in_ptr + 14 * in_stride);
392 Объявляет — __m512i r33337777BBBBFFFF = iree_uk_avx512_loadu_4x128( in_ptr + 3 * in_stride, in_ptr + 7 * in_stride, in_ptr + 11 * in_stride, in_ptr + 15 * in_stride);
395 Объявляет — __m512i r0000111144445555_0 = _mm512_unpacklo_epi64(r000044448888CCCC, r111155559999DDDD);
397 Объявляет — __m512i r0000111144445555_1 = _mm512_unpackhi_epi64(r000044448888CCCC, r111155559999DDDD);
399 Объявляет — __m512i r2222333366667777_0 = _mm512_unpacklo_epi64(r22226666AAAAEEEE, r33337777BBBBFFFF);
401 Объявляет — __m512i r2222333366667777_1 = _mm512_unpackhi_epi64(r22226666AAAAEEEE, r33337777BBBBFFFF);
403 Объявляет — __m512i r0022002244664466_0 = _mm512_unpacklo_epi32(r0000111144445555_0, r2222333366667777_0);
405 Объявляет — __m512i r0022002244664466_1 = _mm512_unpacklo_epi32(r0000111144445555_1, r2222333366667777_1);
407 Объявляет — __m512i r1133113355775577_0 = _mm512_unpackhi_epi32(r0000111144445555_0, r2222333366667777_0);
409 Объявляет — __m512i r1133113355775577_1 = _mm512_unpackhi_epi32(r0000111144445555_1, r2222333366667777_1);
411 Объявляет — __m512i r0101232345456767_0 = _mm512_unpacklo_epi16(r0022002244664466_0, r1133113355775577_0);
413 Объявляет — __m512i r0101232345456767_1 = _mm512_unpackhi_epi16(r0022002244664466_0, r1133113355775577_0);
415 Объявляет — __m512i r0101232345456767_2 = _mm512_unpacklo_epi16(r0022002244664466_1, r1133113355775577_1);
417 Объявляет — __m512i r0101232345456767_3 = _mm512_unpackhi_epi16(r0022002244664466_1, r1133113355775577_1);
419 Объявляет — __m512i r0123012345674567_0 = _mm512_shuffle_epi32(r0101232345456767_0, 0xD8);
420 Объявляет — __m512i r0123012345674567_1 = _mm512_shuffle_epi32(r0101232345456767_1, 0xD8);
421 Объявляет — __m512i r0123012345674567_2 = _mm512_shuffle_epi32(r0101232345456767_2, 0xD8);
422 Объявляет — __m512i r0123012345674567_3 = _mm512_shuffle_epi32(r0101232345456767_3, 0xD8);
423 Объявляет — __m512i r0123456701234567_0 = _mm512_permutex_epi64(r0123012345674567_0, 0xD8);
425 Объявляет — __m512i r0123456701234567_1 = _mm512_permutex_epi64(r0123012345674567_1, 0xD8);
427 Объявляет — __m512i r0123456701234567_2 = _mm512_permutex_epi64(r0123012345674567_2, 0xD8);
429 Объявляет — __m512i r0123456701234567_3 = _mm512_permutex_epi64(r0123012345674567_3, 0xD8);
431 Вызывает iree_uk_avx512_storeu_4x128( out_ptr + 0 * out_stride, out_ptr + 1 * out_stride + 0, out_ptr + 0 * out_stride + 16, out_ptr + 1 * out_stride + 16, r0123456701234567_0)
435 Вызывает iree_uk_avx512_storeu_4x128( out_ptr + 2 * out_stride, out_ptr + 3 * out_stride + 0, out_ptr + 2 * out_stride + 16, out_ptr + 3 * out_stride + 16, r0123456701234567_1)
439 Вызывает iree_uk_avx512_storeu_4x128( out_ptr + 4 * out_stride, out_ptr + 5 * out_stride + 0, out_ptr + 4 * out_stride + 16, out_ptr + 5 * out_stride + 16, r0123456701234567_2)
443 Вызывает iree_uk_avx512_storeu_4x128( out_ptr + 6 * out_stride, out_ptr + 7 * out_stride + 0, out_ptr + 6 * out_stride + 16, out_ptr + 7 * out_stride + 16, r0123456701234567_3)
```

<a id="sym-280482"></a>

## iree_uk_all_bits_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 203 · function

```
bool iree_uk_all_bits_set(const iree_uk_uint64_t val,const iree_uk_uint64_t required_bits)
```

AST · строки 203–206

```
205 Возвращает (val & required_bits) == required_bits
```

<a id="sym-280483"></a>

## iree_uk_index_swap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 277 · function

```
void iree_uk_index_swap(iree_uk_index_t * a,iree_uk_index_t * b)
```

AST · строки 277–281

```
278 Объявляет — iree_uk_index_t t = *a;
279 Записывает в *a значение *b
280 Записывает в *b значение t
```

<a id="sym-280484"></a>

## iree_uk_index_min

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 283 · function

```
iree_uk_index_t iree_uk_index_min(iree_uk_index_t a,iree_uk_index_t b)
```

AST · строки 283–286

```
285 Возвращает a <= b ? a : b
```

<a id="sym-280485"></a>

## iree_uk_index_max

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 288 · function

```
iree_uk_index_t iree_uk_index_max(iree_uk_index_t a,iree_uk_index_t b)
```

AST · строки 288–291

```
290 Возвращает a >= b ? a : b
```

<a id="sym-280486"></a>

## iree_uk_index_clamp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 293 · function

```
iree_uk_index_t iree_uk_index_clamp(iree_uk_index_t val,iree_uk_index_t min,iree_uk_index_t max)
```

AST · строки 293–297

```
296 Возвращает iree_uk_index_min(max, iree_uk_index_max(min, val))
```

<a id="sym-280487"></a>

## iree_uk_assert_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 307 · prototype

```
void iree_uk_assert_fail(const char * file,int line,const char * function,const char * condition)
```

Комментарий исходника

```
Microkernel code needs to be stand-alone, not including the standard library
(see comment in common.h). But it's hard to implement assertion failure
without the standard library. So it's up to each piece of code that uses
microkernels, to provide its own implementation of this function.
```

<a id="sym-280488"></a>

## iree_uk_type_category

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 427 · function

```
iree_uk_uint8_t iree_uk_type_category(iree_uk_type_t t)
```

AST · строки 427–429

```
428 Возвращает t & IREE_UK_TYPE_CATEGORY_MASK
```

<a id="sym-280489"></a>

## iree_uk_type_bit_count_log2

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 431 · function

```
int iree_uk_type_bit_count_log2(iree_uk_type_t t)
```

AST · строки 431–433

```
432 Возвращает t & IREE_UK_TYPE_BIT_COUNT_LOG2_MASK
```

<a id="sym-280490"></a>

## iree_uk_type_mutate_category

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 436 · function

```
iree_uk_uint8_t iree_uk_type_mutate_category(iree_uk_type_t t,iree_uk_uint8_t new_category)
```

AST · строки 436–439

```
438 Возвращает new_category | iree_uk_type_bit_count_log2(t)
```

<a id="sym-280491"></a>

## iree_uk_type_is_integer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 442 · function

```
iree_uk_uint8_t iree_uk_type_is_integer(iree_uk_type_t t)
```

AST · строки 442–451

```
443 Выбор ветви — switch (iree_uk_type_category(t))
444   Ветка IREE_UK_TYPE_CATEGORY_INTEGER_SIGNLESS
445   Ветка IREE_UK_TYPE_CATEGORY_INTEGER_SIGNED
446   Ветка IREE_UK_TYPE_CATEGORY_INTEGER_UNSIGNED
447     Возвращает true
448   Ветка default
449     Возвращает false
```

<a id="sym-280492"></a>

## iree_uk_integer_type_as_signless

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 453 · function

```
iree_uk_uint8_t iree_uk_integer_type_as_signless(iree_uk_type_t t)
```

AST · строки 453–458

```
455 Вызывает IREE_UK_ASSERT(iree_uk_type_is_integer(t))
456 Возвращает iree_uk_type_mutate_category(t, IREE_UK_TYPE_CATEGORY_INTEGER_SIGNLESS)
```

<a id="sym-280493"></a>

## iree_uk_integer_type_as_signed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 460 · function

```
iree_uk_uint8_t iree_uk_integer_type_as_signed(iree_uk_type_t t)
```

AST · строки 460–463

```
461 Вызывает IREE_UK_ASSERT(iree_uk_type_is_integer(t))
462 Возвращает iree_uk_type_mutate_category(t, IREE_UK_TYPE_CATEGORY_INTEGER_SIGNED)
```

<a id="sym-280494"></a>

## iree_uk_integer_type_as_unsigned

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 465 · function

```
iree_uk_uint8_t iree_uk_integer_type_as_unsigned(iree_uk_type_t t)
```

AST · строки 465–470

```
467 Вызывает IREE_UK_ASSERT(iree_uk_type_is_integer(t))
468 Возвращает iree_uk_type_mutate_category(t, IREE_UK_TYPE_CATEGORY_INTEGER_UNSIGNED)
```

<a id="sym-280495"></a>

## iree_uk_type_size_log2

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 475 · function

```
int iree_uk_type_size_log2(iree_uk_type_t t)
```

AST · строки 475–479

```
476 Объявляет — int bit_count_log2 = iree_uk_type_bit_count_log2(t);
477 Вызывает IREE_UK_ASSERT(bit_count_log2 >= 3)
478 Возвращает bit_count_log2 - 3
```

<a id="sym-280496"></a>

## iree_uk_type_bit_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 481 · function

```
int iree_uk_type_bit_count(iree_uk_type_t t)
```

AST · строки 481–483

```
482 Возвращает 1 << iree_uk_type_bit_count_log2(t)
```

<a id="sym-280497"></a>

## iree_uk_type_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 488 · function

```
int iree_uk_type_size(iree_uk_type_t t)
```

AST · строки 488–490

```
489 Возвращает 1 << iree_uk_type_size_log2(t)
```

<a id="sym-280498"></a>

## iree_uk_bits_to_bytes_rounding_up

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 494 · function

```
iree_uk_index_t iree_uk_bits_to_bytes_rounding_up(iree_uk_index_t bits)
```

AST · строки 494–497

```
496 Возвращает (bits + 7) / 8
```

<a id="sym-280499"></a>

## iree_uk_bits_to_bytes_exact

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 501 · function

```
iree_uk_index_t iree_uk_bits_to_bytes_exact(iree_uk_index_t bits)
```

AST · строки 501–505

```
503 Вызывает IREE_UK_ASSERT(!(bits % 8))
504 Возвращает bits / 8
```

<a id="sym-280500"></a>

## iree_uk_tie_2_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 528 · function

```
iree_uk_uint32_t iree_uk_tie_2_types(iree_uk_type_t t0,iree_uk_type_t t1)
```

Возвращает результат IREE_UK_TIE_2_TYPES с аргументами t0, t1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает IREE_UK_TIE_2_TYPES(t0, t1)
```

<a id="sym-280501"></a>

## iree_uk_tie_3_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 533 · function

```
iree_uk_uint32_t iree_uk_tie_3_types(iree_uk_type_t t0,iree_uk_type_t t1,iree_uk_type_t t2)
```

Возвращает результат IREE_UK_TIE_3_TYPES с аргументами t0, t1, t2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–537

```
536 Возвращает IREE_UK_TIE_3_TYPES(t0, t1, t2)
```

<a id="sym-280502"></a>

## iree_uk_untie_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 539 · function

```
iree_uk_type_t iree_uk_untie_type(int pos,iree_uk_uint32_t word)
```

AST · строки 539–542

```
541 Возвращает (word >> (8 * pos)) & 0xFF
```

<a id="sym-280503"></a>

## iree_uk_memcpy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 550 · function

```
void iree_uk_memcpy(void * IREE_UK_RESTRICT dst,const void * IREE_UK_RESTRICT src,iree_uk_index_t size)
```

AST · строки 550–555

```
553 Цикл — for (iree_uk_index_t i = 0; i < size; ++i)
554   Записывает в ((char*)dst)[i] значение ((const char*)src)[i]
```

<a id="sym-280504"></a>

## iree_uk_memset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 557 · function

```
void iree_uk_memset(void * buf,int val,iree_uk_index_t n)
```

AST · строки 557–560

```
559 Цикл — for (iree_uk_index_t i = 0; i < n; ++i)
559   Записывает в ((char*)buf)[i] значение val
```

<a id="sym-280505"></a>

## iree_uk_count_leading_zeros_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 567 · function

```
int iree_uk_count_leading_zeros_u32(const iree_uk_uint32_t n)
```

AST · строки 567–594

```
568 Ветка препроцессора — #if defined(_MSC_VER)
569   Объявляет — unsigned long result = 0;
570   Если (_BitScanReverse(&result, n))
571     Возвращает (int)(31 - result)
573   Возвращает 32
574   Ветка препроцессора — #elif defined(__GNUC__) || defined(__clang__)
575     Ветка препроцессора — #if defined(__LCZNT__)
581       Возвращает (int)__lzcnt32(n)
585     Если (n == 0)
585       Возвращает 32
590     Возвращает (int)__builtin_clz(n)
591     Ветка препроцессора — #else
592       Операция — #error No clz for this arch.
```

<a id="sym-280506"></a>

## iree_uk_is_po2_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 600 · function

```
bool iree_uk_is_po2_u32(const iree_uk_uint32_t n)
```

AST · строки 600–602

```
601 Возвращает !(n & (n - 1))
```

<a id="sym-280507"></a>

## iree_uk_floor_log2_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 604 · function

```
int iree_uk_floor_log2_u32(const iree_uk_uint32_t n)
```

AST · строки 604–606

```
605 Возвращает 31 - iree_uk_count_leading_zeros_u32(n)
```

<a id="sym-280508"></a>

## iree_uk_po2_log2_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 608 · function

```
int iree_uk_po2_log2_u32(const iree_uk_uint32_t n)
```

AST · строки 608–611

```
609 Вызывает IREE_UK_ASSERT(iree_uk_is_po2_u32(n))
610 Возвращает iree_uk_floor_log2_u32(n)
```

<a id="sym-280509"></a>

## iree_uk_ceil_log2_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 613 · function

```
int iree_uk_ceil_log2_u32(const iree_uk_uint32_t n)
```

AST · строки 613–615

```
614 Возвращает n <= 1 ? 0 : (1 + iree_uk_floor_log2_u32(n - 1))
```

<a id="sym-280510"></a>

## iree_uk_generic_fp16_to_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 665 · function

```
float iree_uk_generic_fp16_to_f32(iree_uk_uint16_t f16_value,int exp_bits)
```

AST с фрагментами · строки 665–699

```
667 Вызывает IREE_UK_FP_FORMAT_CONSTANTS(f16_, 16, exp_bits)
668 Вызывает IREE_UK_FP_FORMAT_CONSTANTS(f32_, 32, 8)
669 Объявляет — const iree_uk_uint32_t f16_sign = f16_value & f16_sign_mask;
670 Объявляет — const iree_uk_uint32_t f32_sign = f16_sign << (f32_sign_shift - f16_sign_shift);
672 Объявляет — const iree_uk_uint32_t f16_exp = f16_value & f16_exp_mask;
673 Объявляет — const iree_uk_uint32_t f16_mantissa = f16_value & f16_mantissa_mask;
674 Объявляет — iree_uk_uint32_t f32_exp = 0;
675 Объявляет — iree_uk_uint32_t f32_mantissa = 0;
676 Если (f16_exp == f16_exp_mask)
678   Записывает в f32_exp значение f32_exp_mask
679   Если (f16_mantissa)
681     Записывает в f32_mantissa значение f32_mantissa_mask
682   Иначе
685 Иначе
685   Если (f16_exp == 0)
687   Иначе
689     Объявляет — int arithmetic_f16_exp = f16_exp >> f16_exp_shift;
690     Объявляет — int arithmetic_f32_exp = arithmetic_f16_exp + (1 << (f32_exp_bits - 1)) - (1 << (f16_exp_bits - 1));
692     Записывает в f32_exp значение arithmetic_f32_exp << f32_exp_shift
693     Записывает в f32_mantissa значение f16_mantissa << (f32_mantissa_bits - f16_mantissa_bits)
695 Объявляет — const iree_uk_uint32_t u32_value = f32_sign | f32_exp | f32_mantissa;
696 Объявляет — float f32_value;
697 Вызывает iree_uk_memcpy(&f32_value, &u32_value, sizeof f32_value)
698 Возвращает f32_value
```

<a id="sym-280511"></a>

## iree_uk_f32_to_generic_fp16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 701 · function

```
iree_uk_uint16_t iree_uk_f32_to_generic_fp16(float value,int exp_bits)
```

AST с фрагментами · строки 701–770

```
703 Вызывает IREE_UK_FP_FORMAT_CONSTANTS(f16_, 16, exp_bits)
704 Вызывает IREE_UK_FP_FORMAT_CONSTANTS(f32_, 32, 8)
705 Объявляет — iree_uk_uint32_t u32_value;
706 Вызывает iree_uk_memcpy(&u32_value, &value, sizeof value)
707 Объявляет — const iree_uk_uint32_t f32_sign = u32_value & f32_sign_mask;
708 Объявляет — const iree_uk_uint32_t f16_sign = f32_sign >> (f32_sign_shift - f16_sign_shift);
710 Объявляет — const iree_uk_uint32_t f32_exp = u32_value & f32_exp_mask;
711 Объявляет — const iree_uk_uint32_t f32_mantissa = u32_value & f32_mantissa_mask;
712 Объявляет — iree_uk_uint32_t f16_exp = 0;
713 Объявляет — iree_uk_uint32_t f16_mantissa = 0;
714 Если (f32_exp == f32_exp_mask)
716   Записывает в f16_exp значение f16_exp_mask
717   Если (f32_mantissa)
719     Записывает в f16_mantissa значение f16_mantissa_mask
720   Иначе
723 Иначе
723   Если (f32_exp == 0)
725   Иначе
727     Объявляет — int arithmetic_exp = (f32_exp >> f32_exp_shift) - (1 << (f32_exp_bits - 1));
728     Если (arithmetic_exp >= (1 << (f16_exp_bits - 1)))
730       Записывает в f16_exp значение f16_exp_mask
731     Иначе
731       Если (arithmetic_exp < -(1 << (f16_exp_bits - 1)))
733         Записывает в f16_exp значение 0
734       Иначе
738         Объявляет — int even_bit = 1u << (f32_mantissa_bits - f16_mantissa_bits);
739         Объявляет — int odd_bit = even_bit >> 1;
740         Объявляет — iree_uk_uint32_t biased_f32_mantissa = f32_mantissa + ((f32_mantissa & even_bit) ? (odd_bit) : (odd_bit - 1));
744         Если (biased_f32_mantissa > f32_mantissa_mask)
755           Записывает в biased_f32_mantissa значение 0
756           Операция — ++arithmetic_exp
763         Записывает в f16_exp значение (arithmetic_exp + (1 << (f16_exp_bits - 1))) << f16_exp_shift
764         Записывает в f16_mantissa значение biased_f32_mantissa >> (f32_mantissa_bits - f16_mantissa_bits)
768 Объявляет — iree_uk_uint16_t f16_value = f16_sign | f16_exp | f16_mantissa;
769 Возвращает f16_value
```

<a id="sym-280512"></a>

## iree_uk_f16_to_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 773 · function

```
float iree_uk_f16_to_f32(iree_uk_uint16_t f16_value)
```

Возвращает результат iree_uk_generic_fp16_to_f32 с аргументами f16_value, 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–775

```
774 Возвращает iree_uk_generic_fp16_to_f32(f16_value, 5)
```

<a id="sym-280513"></a>

## iree_uk_f32_to_f16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 779 · function

```
iree_uk_uint16_t iree_uk_f32_to_f16(float value)
```

Возвращает результат iree_uk_f32_to_generic_fp16 с аргументами value, 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–781

```
780 Возвращает iree_uk_f32_to_generic_fp16(value, 5)
```

<a id="sym-280514"></a>

## iree_uk_bf16_to_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 784 · function

```
float iree_uk_bf16_to_f32(iree_uk_uint16_t bf16_value)
```

Возвращает результат iree_uk_generic_fp16_to_f32 с аргументами bf16_value, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–786

```
785 Возвращает iree_uk_generic_fp16_to_f32(bf16_value, 8)
```

<a id="sym-280515"></a>

## iree_uk_f32_to_bf16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/common.h, строка 790 · function

```
iree_uk_uint16_t iree_uk_f32_to_bf16(float value)
```

Возвращает результат iree_uk_f32_to_generic_fp16 с аргументами value, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–792

```
791 Возвращает iree_uk_f32_to_generic_fp16(value, 8)
```

<a id="sym-280516"></a>

## iree_uk_mmt4d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d.h, строка 14 · prototype

```
IREE_UK_EXPORT void iree_uk_mmt4d(const void * lhs_buffer,iree_uk_index_t lhs_offset,iree_uk_index_t lhs_stride0,const void * rhs_buffer,iree_uk_index_t rhs_offset,iree_uk_index_t rhs_stride0,void * out_buffer,iree_uk_index_t out_offset,iree_uk_index_t out_stride0,iree_uk_index_t M,iree_uk_index_t N,iree_uk_index_t K,iree_uk_int32_t M0,iree_uk_int32_t N0,iree_uk_int32_t K0,iree_uk_uint32_t flags,const iree_uk_uint64_t * cpu_data)
```

Комментарий исходника

```
`mmt4d` microkernel. Used on LLVMCPU (as well as VMVX), due to difficulty of
code generation of matrix multiplications kernels.
```

<a id="sym-280517"></a>

## iree_uk_mmt4d_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d.h, строка 26 · prototype

```
IREE_UK_EXPORT iree_uk_uint32_t iree_uk_mmt4d_info(iree_uk_int32_t M0,iree_uk_int32_t N0,iree_uk_int32_t K0,iree_uk_uint32_t flags,const iree_uk_uint64_t * cpu_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-280518"></a>

## iree_uk_mmt4d_p

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 35 · prototype

```
void iree_uk_mmt4d_p(const iree_uk_mmt4d_params_t * params)
```

Комментарий исходника

```
Same as the iree_uk_mmt4d public entry point, but taking the struct.
```

<a id="sym-280519"></a>

## iree_uk_mmt4d_info_p

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 40 · prototype

```
iree_uk_uint32_t iree_uk_mmt4d_info_p(const iree_uk_mmt4d_params_t * params)
```

Комментарий исходника

```
Same as the iree_uk_mmt4d_info public entry point, but taking the struct.
Only the struct fields corresponding to iree_uk_mmt4d_info parameters are
used.
```

<a id="sym-280520"></a>

## iree_uk_mmt4d_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 65 · function

```
iree_uk_mmt4d_type_t iree_uk_mmt4d_type(iree_uk_uint32_t flags)
```

AST · строки 65–99

```
66 Выбор ветви — switch (flags & IREE_UK_FLAG_MMT4D_TYPE_MASK)
67   Ветка IREE_UK_FLAG_MMT4D_TYPE_F32F32F32
68     Возвращает iree_uk_mmt4d_type_f32f32f32
69   Ветка IREE_UK_FLAG_MMT4D_TYPE_S8S8S32
70     Возвращает iree_uk_mmt4d_type_s8s8s32
71   Ветка IREE_UK_FLAG_MMT4D_TYPE_S8S4S32
72     Возвращает iree_uk_mmt4d_type_s8s4s32
73   Ветка IREE_UK_FLAG_MMT4D_TYPE_S16S16S32
74     Возвращает iree_uk_mmt4d_type_s16s16s32
75   Ветка IREE_UK_FLAG_MMT4D_TYPE_S16U4S32
76     Возвращает iree_uk_mmt4d_type_s16u4s32
77   Ветка IREE_UK_FLAG_MMT4D_TYPE_S16S8S32
78     Возвращает iree_uk_mmt4d_type_s16s8s32
79   Ветка IREE_UK_FLAG_MMT4D_TYPE_F16F16F32
80     Возвращает iree_uk_mmt4d_type_f16f16f32
81   Ветка IREE_UK_FLAG_MMT4D_TYPE_F16F16F16
82     Возвращает iree_uk_mmt4d_type_f16f16f16
83   Ветка IREE_UK_FLAG_MMT4D_TYPE_BF16BF16F32
84     Возвращает iree_uk_mmt4d_type_bf16bf16f32
85   Ветка IREE_UK_FLAG_MMT4D_TYPE_BF16BF16BF16
86     Возвращает iree_uk_mmt4d_type_bf16bf16bf16
87   Ветка default
93   Ветка препроцессора — #if defined(IREE_UK_COMPILER_CLANG) && defined(IREE_UK_ARCH_RISCV_32)
94     Вызывает __builtin_unreachable()
97   Возвращает (iree_uk_mmt4d_type_t)0
```

<a id="sym-280521"></a>

## iree_uk_mmt4d_lhs_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 101 · function

```
iree_uk_type_t iree_uk_mmt4d_lhs_type(iree_uk_mmt4d_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 0, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает iree_uk_untie_type(0, type)
```

<a id="sym-280522"></a>

## iree_uk_mmt4d_rhs_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 105 · function

```
iree_uk_type_t iree_uk_mmt4d_rhs_type(iree_uk_mmt4d_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 1, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает iree_uk_untie_type(1, type)
```

<a id="sym-280523"></a>

## iree_uk_mmt4d_out_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 109 · function

```
iree_uk_type_t iree_uk_mmt4d_out_type(iree_uk_mmt4d_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 2, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает iree_uk_untie_type(2, type)
```

<a id="sym-280524"></a>

## iree_uk_mmt4d_select_tile_func_arch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 139 · prototype

```
iree_uk_mmt4d_tile_func_t iree_uk_mmt4d_select_tile_func_arch(const iree_uk_mmt4d_params_t * params)
```

Комментарий исходника

```
Architecture-specific implementation, or generic fallback returning null.
```

<a id="sym-280525"></a>

## iree_uk_mmt4d_select_tile_func_generic

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/mmt4d_internal.h, строка 143 · prototype

```
iree_uk_mmt4d_tile_func_t iree_uk_mmt4d_select_tile_func_generic(const iree_uk_mmt4d_params_t * params)
```

Комментарий исходника

```
Generic fallback.
```

<a id="sym-280526"></a>

## iree_uk_pack

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack.h, строка 26 · prototype

```
IREE_UK_EXPORT void iree_uk_pack(const void * in_buffer,iree_uk_index_t in_offset,iree_uk_index_t in_stride0,iree_uk_index_t in_stride1,void * out_buffer,iree_uk_index_t out_offset,iree_uk_index_t out_stride0,iree_uk_index_t out_stride1,iree_uk_index_t in_size0,iree_uk_index_t in_size1,iree_uk_index_t out_size0,iree_uk_index_t out_size1,iree_uk_index_t out_size2,iree_uk_index_t out_size3,iree_uk_uint64_t padding_value,iree_uk_uint32_t flags,const iree_uk_uint64_t * cpu_data)
```

Комментарий исходника

```
The least significant bits of `padding_value`, up to element size, are used
for padding. As this is based solely on bit-significance and not on byte
addresses, this is independent of endianness.

If the element size is less than 64 bits then the most significant bits
(above element size) are unused.

If the element size is more than 64 bits then only repeating 64-bit
patterns are supported for padding. This covers most cases as floating
point types encode zero as zero bits.
```

<a id="sym-280527"></a>

## iree_uk_pack_p

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack_internal.h, строка 32 · prototype

```
void iree_uk_pack_p(const iree_uk_pack_params_t * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-280528"></a>

## iree_uk_pack_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack_internal.h, строка 43 · function

```
iree_uk_pack_type_t iree_uk_pack_type(iree_uk_uint32_t flags)
```

AST · строки 43–59

```
44 Выбор ветви — switch (flags & IREE_UK_FLAG_PACK_TYPE_MASK)
45   Ветка IREE_UK_FLAG_PACK_TYPE_F32F32
46     Возвращает iree_uk_pack_type_f32f32
47   Ветка IREE_UK_FLAG_PACK_TYPE_I8I8
48     Возвращает iree_uk_pack_type_i8i8
49   Ветка IREE_UK_FLAG_PACK_TYPE_I32I32
50     Возвращает iree_uk_pack_type_i32i32
51   Ветка IREE_UK_FLAG_PACK_TYPE_F16F16
52     Возвращает iree_uk_pack_type_f16f16
53   Ветка IREE_UK_FLAG_PACK_TYPE_BF16BF16
54     Возвращает iree_uk_pack_type_bf16bf16
55   Ветка default
57     Возвращает (iree_uk_pack_type_t)0
```

<a id="sym-280529"></a>

## iree_uk_pack_in_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack_internal.h, строка 61 · function

```
iree_uk_type_t iree_uk_pack_in_type(iree_uk_pack_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 0, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает iree_uk_untie_type(0, type)
```

<a id="sym-280530"></a>

## iree_uk_pack_out_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack_internal.h, строка 65 · function

```
iree_uk_type_t iree_uk_pack_out_type(iree_uk_pack_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 1, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает iree_uk_untie_type(1, type)
```

<a id="sym-280531"></a>

## iree_uk_pack_select_tile_func

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack_internal.h, строка 85 · prototype

```
iree_uk_pack_tile_func_t iree_uk_pack_select_tile_func(const iree_uk_pack_params_t * params)
```

Комментарий исходника

```
Returns the tile function to use for the pack op with the given params.
```

<a id="sym-280532"></a>

## iree_uk_pack_select_tile_func_arch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/pack_internal.h, строка 89 · prototype

```
iree_uk_pack_tile_func_t iree_uk_pack_select_tile_func_arch(const iree_uk_pack_params_t * params)
```

Комментарий исходника

```
Architecture-specific implementation.
```

<a id="sym-280533"></a>

## iree_uk_query_tile_sizes_2d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/query_tile_sizes.h, строка 29 · prototype

```
IREE_UK_EXPORT void iree_uk_query_tile_sizes_2d(const iree_uk_query_tile_sizes_2d_params_t * params,iree_uk_query_tile_sizes_2d_out_params_t * out_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-280534"></a>

## iree_uk_query_tile_sizes_operand_role

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/query_tile_sizes_internal.h, строка 12 · function

```
iree_uk_uint32_t iree_uk_query_tile_sizes_operand_role(iree_uk_uint32_t flags)
```

AST · строки 12–15

```
14 Возвращает flags & IREE_UK_FLAG_QUERY_TILE_SIZES_OPERAND_ROLE_MASK
```

<a id="sym-280535"></a>

## iree_uk_query_tile_sizes_operation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/query_tile_sizes_internal.h, строка 17 · function

```
iree_uk_uint32_t iree_uk_query_tile_sizes_operation(iree_uk_uint32_t flags)
```

AST · строки 17–20

```
19 Возвращает flags & IREE_UK_FLAG_QUERY_TILE_SIZES_OPERATION_MASK
```

<a id="sym-280536"></a>

## iree_uk_query_matmul_tile_sizes_arch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/query_tile_sizes_internal.h, строка 28 · prototype

```
bool iree_uk_query_matmul_tile_sizes_arch(const iree_uk_query_tile_sizes_2d_params_t * params,iree_uk_matmul_tile_sizes_t * out_matmul_tile_sizes)
```

Комментарий исходника

```
Architecture-specific implementation.
```

<a id="sym-280537"></a>

## iree_uk_benchmark_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 17 · prototype

```
void iree_uk_benchmark_initialize(int * argc,char ** argv)
```

Комментарий исходника

```
High level init/register/run/cleanup entry points. Used in main().
```

<a id="sym-280538"></a>

## iree_uk_benchmark_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 18 · prototype

```
void iree_uk_benchmark_register(const char * name,iree_status_t (* benchmark_func)(const iree_benchmark_def_t *,iree_benchmark_state_t *),const void * params,size_t params_size,const char * cpu_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-280539"></a>

## iree_uk_benchmark_run_and_cleanup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 23 · prototype

```
void iree_uk_benchmark_run_and_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-280540"></a>

## iree_uk_benchmark_static_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 28 · prototype

```
void * iree_uk_benchmark_static_alloc(size_t size)
```

Комментарий исходника

```
Like malloc, but any buffers allocated through this are freed by
iree_uk_benchmark_run_and_cleanup. Used during benchmark registration to
allocate buffers that will be accessed when the benchmark is run.
```

<a id="sym-280541"></a>

## iree_uk_benchmark_params

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 31 · prototype

```
const void * iree_uk_benchmark_params(const iree_uk_benchmark_user_data_t * user_data)
```

Комментарий исходника

```
Accessors for iree_uk_benchmark_user_data_t. Used by benchmark payload funcs.
```

<a id="sym-280542"></a>

## iree_uk_benchmark_cpu_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 33 · prototype

```
const iree_uk_uint64_t * iree_uk_benchmark_cpu_data(const iree_uk_benchmark_user_data_t * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-280543"></a>

## iree_uk_benchmark_random_engine

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/benchmark.h, строка 35 · prototype

```
iree_uk_random_engine_t * iree_uk_benchmark_random_engine(const iree_uk_benchmark_user_data_t * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-280544"></a>

## iree_uk_benchmark_register_memcpy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/memcpy_benchmark.h, строка 12 · prototype

```
void iree_uk_benchmark_register_memcpy(int64_t working_set_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-280545"></a>

## iree_uk_test

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/test.h, строка 26 · prototype

```
void iree_uk_test(const char * name,void (* test_func)(iree_uk_test_t *,const void *),const void * params,const char * cpu_features)
```

Комментарий исходника

```
Synchronously run a test --- no registration.

`params` is the "user data" parameters that will be passed as the second
argument to `test_func`.

If `cpu_features` is non-NULL then `test_func` will be called a second time
with the corresponding CPU features enabled in the iree_uk_test_t* passed as
first argument to `test_func`. This is done as a second separate call to
`test_func` so that we maintain test coverage for the fallback logic and
baseline kernels used when CPU features are unavailable.
```

<a id="sym-280546"></a>

## iree_uk_test_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/test.h, строка 34 · prototype

```
void iree_uk_test_fail(iree_uk_test_t * test,const char * file,int line)
```

Комментарий исходника

```
Implementation of IREE_UK_TEST_FAIL.
```

<a id="sym-280547"></a>

## iree_uk_test_random_engine

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/test.h, строка 37 · prototype

```
iree_uk_random_engine_t * iree_uk_test_random_engine(const iree_uk_test_t * test)
```

Комментарий исходника

```
Used by test functions to get a random engine.
```

<a id="sym-280548"></a>

## iree_uk_test_cpu_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/test.h, строка 40 · prototype

```
const iree_uk_uint64_t * iree_uk_test_cpu_data(const iree_uk_test_t * test)
```

Комментарий исходника

```
Used by test functions to get CPU data.
```

<a id="sym-280549"></a>

## iree_uk_test_exit_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/test.h, строка 43 · prototype

```
int iree_uk_test_exit_status(void)
```

Комментарий исходника

```
Must be called by the test `main` function to provide its return value.
```

<a id="sym-280550"></a>

## iree_uk_2d_buffer_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 13 · prototype

```
iree_uk_index_t iree_uk_2d_buffer_length(iree_uk_type_t type,iree_uk_index_t size0,iree_uk_index_t size1)
```

Комментарий исходника

```
Helper to determine the length of test buffers to allocate.
```

<a id="sym-280551"></a>

## iree_uk_2d_buffers_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 17 · prototype

```
bool iree_uk_2d_buffers_equal(const void * buf1,const void * buf2,iree_uk_type_t type,iree_uk_index_t size0,iree_uk_index_t size1,iree_uk_index_t stride0,iree_uk_index_t stride1)
```

Реализация для этой записи пока не установлена.

<a id="sym-280552"></a>

## iree_uk_random_engine_init

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 27 · function

```
iree_uk_random_engine_t iree_uk_random_engine_init(void)
```

AST · строки 27–29

```
28 Возвращает (iree_uk_random_engine_t){.state = 1}
```

<a id="sym-280553"></a>

## iree_uk_random_engine_get_uint32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 31 · prototype

```
iree_uk_uint32_t iree_uk_random_engine_get_uint32(iree_uk_random_engine_t * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-280554"></a>

## iree_uk_random_engine_get_uint64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 32 · prototype

```
iree_uk_uint64_t iree_uk_random_engine_get_uint64(iree_uk_random_engine_t * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-280555"></a>

## iree_uk_random_engine_get_0_65535

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 33 · prototype

```
int iree_uk_random_engine_get_0_65535(iree_uk_random_engine_t * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-280556"></a>

## iree_uk_random_engine_get_0_255

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 34 · prototype

```
int iree_uk_random_engine_get_0_255(iree_uk_random_engine_t * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-280557"></a>

## iree_uk_random_engine_get_0_1

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 35 · prototype

```
int iree_uk_random_engine_get_0_1(iree_uk_random_engine_t * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-280558"></a>

## iree_uk_write_random_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 36 · prototype

```
void iree_uk_write_random_buffer(void * buffer,iree_uk_index_t size_in_bytes,iree_uk_type_t type,iree_uk_random_engine_t * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-280559"></a>

## iree_uk_type_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 45 · prototype

```
int iree_uk_type_str(char * buf,int buf_length,const iree_uk_type_t type)
```

Комментарий исходника

```
Helpers to stringify types and other ukernel parameters. They all work like
snprintf: they take a buffer and buffer length, guarantee they will zero-
terminate the string and won't write more than `length` bytes (so they will
write at most `length - 1` characters before the terminating zero), and
return the number of characters in the output (without the terminating zero).
```

<a id="sym-280560"></a>

## iree_uk_type_pair_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 46 · prototype

```
int iree_uk_type_pair_str(char * buf,int buf_length,const iree_uk_type_pair_t pair)
```

Реализация для этой записи пока не установлена.

<a id="sym-280561"></a>

## iree_uk_type_triple_str

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 48 · prototype

```
int iree_uk_type_triple_str(char * buf,int buf_length,const iree_uk_type_triple_t triple)
```

Реализация для этой записи пока не установлена.

<a id="sym-280562"></a>

## iree_uk_make_cpu_data_for_features

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 51 · prototype

```
void iree_uk_make_cpu_data_for_features(const char * cpu_features,iree_uk_uint64_t * out_cpu_data_fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-280563"></a>

## iree_uk_initialize_cpu_once

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 54 · prototype

```
void iree_uk_initialize_cpu_once(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-280564"></a>

## iree_uk_cpu_supports

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 56 · prototype

```
bool iree_uk_cpu_supports(const iree_uk_uint64_t * cpu_data_fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-280565"></a>

## iree_uk_cpu_first_unsupported_feature

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/tools/util.h, строка 58 · prototype

```
const char * iree_uk_cpu_first_unsupported_feature(const iree_uk_uint64_t * cpu_data_fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-280566"></a>

## iree_uk_unpack

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack.h, строка 17 · prototype

```
IREE_UK_EXPORT void iree_uk_unpack(const void * in_buffer,iree_uk_index_t in_offset,iree_uk_index_t in_stride0,iree_uk_index_t in_stride1,void * out_buffer,iree_uk_index_t out_offset,iree_uk_index_t out_stride0,iree_uk_index_t out_stride1,iree_uk_index_t in_size0,iree_uk_index_t in_size1,iree_uk_index_t in_size2,iree_uk_index_t in_size3,iree_uk_index_t out_size0,iree_uk_index_t out_size1,iree_uk_uint32_t flags,const iree_uk_uint64_t * cpu_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-280567"></a>

## iree_uk_unpack_p

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack_internal.h, строка 31 · prototype

```
void iree_uk_unpack_p(const iree_uk_unpack_params_t * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-280568"></a>

## iree_uk_unpack_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack_internal.h, строка 41 · function

```
iree_uk_unpack_type_t iree_uk_unpack_type(iree_uk_uint32_t flags)
```

AST · строки 41–56

```
43 Выбор ветви — switch (flags & IREE_UK_FLAG_UNPACK_TYPE_MASK)
44   Ветка IREE_UK_FLAG_UNPACK_TYPE_F32F32
45     Возвращает iree_uk_unpack_type_f32f32
46   Ветка IREE_UK_FLAG_UNPACK_TYPE_I32I32
47     Возвращает iree_uk_unpack_type_i32i32
48   Ветка IREE_UK_FLAG_UNPACK_TYPE_F16F16
49     Возвращает iree_uk_unpack_type_f16f16
50   Ветка IREE_UK_FLAG_UNPACK_TYPE_BF16BF16
51     Возвращает iree_uk_unpack_type_bf16bf16
52   Ветка default
54     Возвращает (iree_uk_unpack_type_t)0
```

<a id="sym-280569"></a>

## iree_uk_unpack_in_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack_internal.h, строка 58 · function

```
iree_uk_type_t iree_uk_unpack_in_type(iree_uk_unpack_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 0, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает iree_uk_untie_type(0, type)
```

<a id="sym-280570"></a>

## iree_uk_unpack_out_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack_internal.h, строка 63 · function

```
iree_uk_type_t iree_uk_unpack_out_type(iree_uk_unpack_type_t type)
```

Возвращает результат iree_uk_untie_type с аргументами 1, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает iree_uk_untie_type(1, type)
```

<a id="sym-280571"></a>

## iree_uk_unpack_select_tile_func

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack_internal.h, строка 84 · prototype

```
iree_uk_unpack_tile_func_t iree_uk_unpack_select_tile_func(const iree_uk_unpack_params_t * params)
```

Комментарий исходника

```
Returns the tile function to use for the unpack op with the given params.
```

<a id="sym-280572"></a>

## iree_uk_unpack_select_tile_func_arch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/builtins/ukernel/unpack_internal.h, строка 88 · prototype

```
iree_uk_unpack_tile_func_t iree_uk_unpack_select_tile_func_arch(const iree_uk_unpack_params_t * params)
```

Комментарий исходника

```
Architecture-specific implementation.
```

<a id="sym-280573"></a>

## iree_hal_buffer_compatibility_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 111 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_compatibility_parse(iree_string_view_t value,iree_hal_buffer_compatibility_t * out_value)
```

Комментарий исходника

```
Parses a buffer compatibility bitfield from a string.
See iree_bitfield_parse for usage.
```

<a id="sym-280574"></a>

## iree_hal_buffer_compatibility_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 117 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_buffer_compatibility_format(iree_hal_buffer_compatibility_t value,iree_bitfield_string_temp_t * out_temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280575"></a>

## iree_hal_allocator_statistics_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 330 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_statistics_format(const iree_hal_allocator_statistics_t * statistics,iree_string_builder_t * builder)
```

Комментарий исходника

```
Formats allocator statistics as a pretty-printed multi-line string.
```

<a id="sym-280576"></a>

## iree_hal_allocator_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 341 · prototype

```
IREE_API_EXPORT void iree_hal_allocator_retain(iree_hal_allocator_t * allocator)
```

Комментарий исходника

```
Retains the given |allocator| for the caller.
```

<a id="sym-280577"></a>

## iree_hal_allocator_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 344 · prototype

```
IREE_API_EXPORT void iree_hal_allocator_release(iree_hal_allocator_t * allocator)
```

Комментарий исходника

```
Releases the given |allocator| from the caller.
```

<a id="sym-280578"></a>

## iree_hal_allocator_host_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 348 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_hal_allocator_host_allocator(const iree_hal_allocator_t * IREE_RESTRICT allocator)
```

Комментарий исходника

```
Returns the host allocator used for allocating host objects.
```

<a id="sym-280579"></a>

## iree_hal_allocator_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 353 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_trim(iree_hal_allocator_t * IREE_RESTRICT allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-280580"></a>

## iree_hal_allocator_query_statistics

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 361 · prototype

```
IREE_API_EXPORT void iree_hal_allocator_query_statistics(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_allocator_statistics_t * IREE_RESTRICT out_statistics)
```

Комментарий исходника

```
Queries the aggregate statistics from the allocator since creation.
Thread-safe; statistics are captured at the time the call is made.

NOTE: statistics may be compiled out in some configurations and this call
will become a memset(0).
```

<a id="sym-280581"></a>

## iree_hal_allocator_statistics_fprint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 367 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_statistics_fprint(FILE * file,iree_hal_allocator_t * IREE_RESTRICT allocator)
```

Комментарий исходника

```
Prints the current allocation statistics of |allocator| to |file|.
No-op if statistics are not enabled (IREE_STATISTICS_ENABLE).
```

<a id="sym-280582"></a>

## iree_hal_allocator_query_memory_heaps

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 384 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_query_memory_heaps(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_host_size_t capacity,iree_hal_allocator_memory_heap_t * IREE_RESTRICT heaps,iree_host_size_t * IREE_RESTRICT out_count)
```

Комментарий исходника

```
Queries the available memory heaps used for servicing allocation requests.
The resulting heaps are sorted in preferred performance order for common
execution with the most preferred first.

If |heaps| is NULL then the call will query the heap count. This allows for
preallocation of storage:
iree_host_size_t count = 0;
iree_hal_allocator_query_memory_heaps(allocator, 0, NULL, &count);
... heaps = iree_alloca(sizeof(heap) * count);
iree_hal_allocator_query_memory_heaps(allocator, count, heaps, &count);

Returns the total count in |out_count| and if |capacity| is large enough
will fill |heaps| with the heap information.
Returns IREE_STATUS_OUT_OF_RANGE if |capacity| is too small.
```

<a id="sym-280583"></a>

## iree_hal_allocator_query_buffer_compatibility

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 402 · prototype

```
IREE_API_EXPORT iree_hal_buffer_compatibility_t iree_hal_allocator_query_buffer_compatibility(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_hal_buffer_params_t * out_params,iree_device_size_t * out_allocation_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-280584"></a>

## iree_hal_allocator_allocate_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 421 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_allocate_buffer(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Allocates a buffer from the allocator.

The memory type of the buffer returned may differ from the requested value
if the device can provide more functionality; for example, if requesting
IREE_HAL_MEMORY_TYPE_HOST_VISIBLE but the memory is really host cached you
may get a buffer back with IREE_HAL_MEMORY_TYPE_HOST_VISIBLE |
IREE_HAL_MEMORY_TYPE_HOST_CACHED. The only requirement is that the buffer
satisfy the required bits.

|out_buffer| must be released by the caller.
Fails if the memory type requested for the given usage cannot be serviced.
Callers can use iree_hal_allocator_query_buffer_compatibility to decide their
memory use strategy.
```

<a id="sym-280585"></a>

## iree_hal_allocator_import_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 453 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_import_buffer(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_params_t params,iree_hal_external_buffer_t * IREE_RESTRICT external_buffer,iree_hal_buffer_release_callback_t release_callback,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Imports an externally-owned |external_buffer| to a buffer handle.
See notes on iree_hal_external_buffer_type_t for ownership information;
depending on the type the caller may be responsible for ensuring the external
buffer remains valid for the duration it is in use by the returned
iree_hal_buffer_t. The returned external buffer may only be usable with the
same driver/device.

iree_hal_allocator_query_buffer_compatibility can be used to query whether a
buffer can be imported when using the given memory type and usage. A
compatibility result containing IREE_HAL_BUFFER_COMPATIBILITY_IMPORTABLE
means the import _may_ succeed however if the pointer/page range is not in a
supported mode (no read access, etc) this call will fail with
IREE_STATUS_OUT_OF_RANGE.

An optional |release_callback| can be provided to allow the caller to listen
for when the underlying resource is no longer in use by the HAL. This can
be used to perform lifetime management or flushing.

|out_buffer| must be released by the caller.
Fails with IREE_STATUS_UNAVAILABLE if the allocator cannot import the buffer
into the given memory type. This may be due to unavailable device/platform
capabilities or the memory type the external buffer was allocated with.
```

<a id="sym-280586"></a>

## iree_hal_allocator_export_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 470 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_export_buffer(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT buffer,iree_hal_external_buffer_type_t requested_type,iree_hal_external_buffer_flags_t requested_flags,iree_hal_external_buffer_t * IREE_RESTRICT out_external_buffer)
```

Комментарий исходника

```
Exports an allocator-owned |buffer| to an external buffer handle.
See the notes on iree_hal_external_buffer_type_t for ownership information.
Upon successful return the caller is responsible for any required lifetime
management on the external buffer which may include ensuring that the
provided source |buffer| is kept live. The returned external buffer may only
be usable with the same driver/device.

Fails with IREE_STATUS_UNAVAILABLE if the allocator cannot export the buffer
into the external type. This may be due to unavailable device/platform
capabilities or the memory type the buffer was allocated with.
```

<a id="sym-280587"></a>

## iree_hal_allocator_supports_virtual_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 484 · prototype

```
IREE_API_EXPORT bool iree_hal_allocator_supports_virtual_memory(iree_hal_allocator_t * IREE_RESTRICT allocator)
```

Комментарий исходника

```
Returns true if the allocator supports virtual memory management operations.
When false all virtual/physical memory functions will return
IREE_STATUS_UNAVAILABLE.
```

<a id="sym-280588"></a>

## iree_hal_allocator_virtual_memory_query_granularity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 501 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_query_granularity(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_params_t params,iree_device_size_t * IREE_RESTRICT out_minimum_page_size,iree_device_size_t * IREE_RESTRICT out_recommended_page_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-280589"></a>

## iree_hal_allocator_virtual_memory_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 523 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_reserve(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_queue_affinity_t queue_affinity,iree_device_size_t size,iree_hal_buffer_t ** IREE_RESTRICT out_virtual_buffer)
```

Комментарий исходника

```
Reserves a contiguous virtual address range without allocating physical
memory.

|size| must be aligned to at least the minimum page size from
iree_hal_allocator_virtual_memory_query_granularity. |queue_affinity|
specifies which device queues will access this address range.

The reserved range has no access permissions and cannot be accessed until
physical memory is mapped via iree_hal_allocator_virtual_memory_map and
permissions are granted via iree_hal_allocator_virtual_memory_protect.

The returned |out_virtual_buffer| is a buffer representing the reserved VA
range. It must be released by the caller with
iree_hal_allocator_virtual_memory_release.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280590"></a>

## iree_hal_allocator_virtual_memory_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 534 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_release(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT virtual_buffer)
```

Комментарий исходника

```
Releases a virtual address reservation created by virtual_memory_reserve.

All physical memory must be unmapped before releasing. The |virtual_buffer|
must not be used after this call.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280591"></a>

## iree_hal_allocator_physical_memory_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 549 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_physical_memory_allocate(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_params_t params,iree_device_size_t size,iree_allocator_t host_allocator,iree_hal_physical_memory_t ** IREE_RESTRICT out_physical_memory)
```

Комментарий исходника

```
Allocates a physical memory handle without mapping to virtual address space.

|params| specifies the memory type and usage. |size| must be aligned to at
least the minimum page size from virtual_memory_granularity. The physical
memory can be mapped to one or more virtual address ranges using
iree_hal_allocator_virtual_memory_map.

|out_physical_memory| must be freed by the caller with
iree_hal_allocator_physical_memory_free.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280592"></a>

## iree_hal_allocator_physical_memory_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 562 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_physical_memory_free(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_physical_memory_t * IREE_RESTRICT physical_memory)
```

Комментарий исходника

```
Frees a physical memory handle allocated by
iree_hal_allocator_physical_memory_allocate.

All mappings of this physical memory must be unmapped before freeing. The
|physical_memory| handle must not be used after this call.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280593"></a>

## iree_hal_allocator_virtual_memory_map

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 582 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_map(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT virtual_buffer,iree_device_size_t virtual_offset,iree_hal_physical_memory_t * IREE_RESTRICT physical_memory,iree_device_size_t physical_offset,iree_device_size_t size)
```

Комментарий исходника

```
Maps physical memory into a virtual address range.

|virtual_buffer| is the reserved VA range from
iree_hal_allocator_virtual_memory_reserve. |virtual_offset| is the offset
within the VA range to map at (must be page aligned).

|physical_memory| is the physical allocation to map.
|physical_offset| is the offset within the physical memory (must be page
aligned).

|size| is the number of bytes to map (must be page aligned).

The same physical memory can be mapped to multiple virtual address ranges,
enabling patterns like ringbuffers with aliasing.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280594"></a>

## iree_hal_allocator_virtual_memory_unmap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 596 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_unmap(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT virtual_buffer,iree_device_size_t virtual_offset,iree_device_size_t size)
```

Комментарий исходника

```
Unmaps a virtual address range.

|virtual_buffer| is the reserved VA range. |virtual_offset| and |size|
specify the range to unmap (must be page aligned). The range must have been
previously mapped with iree_hal_allocator_virtual_memory_map.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280595"></a>

## iree_hal_allocator_virtual_memory_protect

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 612 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_protect(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT virtual_buffer,iree_device_size_t virtual_offset,iree_device_size_t size,iree_hal_queue_affinity_t queue_affinity,iree_hal_memory_protection_t protection)
```

Комментарий исходника

```
Sets access permissions for a virtual address range.

|virtual_buffer| is the reserved VA range. |virtual_offset| and |size|
specify the range (must be page aligned). |queue_affinity| specifies which
device queues get the specified permissions. |protection| is a bitmask of
iree_hal_memory_protection_bits_t flags.

By default, reserved VA ranges have no access permissions. Callers must
explicitly grant permissions after mapping physical memory.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280596"></a>

## iree_hal_allocator_virtual_memory_advise

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 632 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_virtual_memory_advise(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT virtual_buffer,iree_device_size_t virtual_offset,iree_device_size_t size,iree_hal_queue_affinity_t queue_affinity,iree_hal_memory_advice_t advice)
```

Комментарий исходника

```
Provides usage hints for a virtual address range to optimize performance.

|virtual_buffer| is the reserved VA range. |virtual_offset| and |size|
specify the range (does not need to be page aligned). |queue_affinity|
specifies which devices the advice applies to. |advice| is a bitmask of
iree_hal_memory_advice_bits_t flags.

Advice is advisory only - incorrect hints may reduce performance but will
not cause incorrect behavior. Unsupported hints are silently ignored. On CPU
this maps to madvise (POSIX). On GPU (CUDA/HIP) this is currently a no-op
but reserved for future prefetch/eviction support.

Returns IREE_STATUS_UNAVAILABLE if virtual memory is not supported.
```

<a id="sym-280597"></a>

## iree_hal_allocator_create_heap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 651 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_allocator_create_heap(iree_string_view_t identifier,iree_allocator_t data_allocator,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a host-local heap allocator that can be used when buffers are
required that will not interact with a real hardware device (such as those
used in file IO or tests). Buffers allocated with this will not be compatible
with real device allocators and will likely incur a copy (or failure) if
used.

The buffers created from the allocator will use |host_allocator| for their
metadata and |data_allocator| for their device storage allocations. If the
two are the same the buffers will be allocated in a single flat slab.
```

<a id="sym-280598"></a>

## iree_hal_allocator_vtable_t::iree_allocator_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 662 · prototype

```
iree_hal_allocator_vtable_t::iree_allocator_t(IREE_API_PTR * host_allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-280599"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 665 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * trim)
```

Реализация для этой записи пока не установлена.

<a id="sym-280600"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 672 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * query_memory_heaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-280601"></a>

## iree_hal_allocator_vtable_t::iree_hal_buffer_compatibility_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 677 · prototype

```
iree_hal_allocator_vtable_t::iree_hal_buffer_compatibility_t(IREE_API_PTR * query_buffer_compatibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-280602"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 682 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * allocate_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280603"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 692 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * import_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280604"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 699 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * export_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280605"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 710 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_query_granularity)
```

Реализация для этой записи пока не установлена.

<a id="sym-280606"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 715 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_reserve)
```

Реализация для этой записи пока не установлена.

<a id="sym-280607"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 719 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_release)
```

Реализация для этой записи пока не установлена.

<a id="sym-280608"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 722 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * physical_memory_allocate)
```

Реализация для этой записи пока не установлена.

<a id="sym-280609"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 727 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * physical_memory_free)
```

Реализация для этой записи пока не установлена.

<a id="sym-280610"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 730 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-280611"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 736 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_unmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-280612"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 740 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_protect)
```

Реализация для этой записи пока не установлена.

<a id="sym-280613"></a>

## iree_hal_allocator_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 746 · prototype

```
iree_hal_allocator_vtable_t::iree_status_t(IREE_API_PTR * virtual_memory_advise)
```

Реализация для этой записи пока не установлена.

<a id="sym-280614"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 753 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_allocator_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-280615"></a>

## iree_hal_allocator_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 755 · prototype

```
IREE_API_EXPORT void iree_hal_allocator_destroy(iree_hal_allocator_t * IREE_RESTRICT allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-280616"></a>

## iree_hal_allocator_deallocate_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 760 · prototype

```
IREE_API_EXPORT void iree_hal_allocator_deallocate_buffer(iree_hal_allocator_t * IREE_RESTRICT allocator,iree_hal_buffer_t * IREE_RESTRICT buffer)
```

Комментарий исходника

```
TODO(#19159): remove iree_hal_allocator_deallocate_buffer when pooling no
longer requires the pooling_allocator on iree_hal_buffer_t.
```

<a id="sym-280617"></a>

## iree_hal_allocator_statistics_record_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 767 · function

```
void iree_hal_allocator_statistics_record_alloc(iree_hal_allocator_statistics_t * statistics,iree_hal_memory_type_t memory_type,iree_device_size_t allocation_size)
```

AST · строки 767–781

```
770 Если (iree_all_bits_set(memory_type, IREE_HAL_MEMORY_TYPE_HOST_LOCAL))
771   Обновляет statistics->host_bytes_allocated операцией += с allocation_size
772   Записывает в statistics->host_bytes_peak значение iree_max(statistics->host_bytes_peak, statistics->host_bytes_allocated - statistics->host_bytes_freed)
775 Иначе
776   Обновляет statistics->device_bytes_allocated операцией += с allocation_size
777   Записывает в statistics->device_bytes_peak значение iree_max( statistics->device_bytes_peak, statistics->device_bytes_allocated - statistics->device_bytes_freed)
```

<a id="sym-280618"></a>

## iree_hal_allocator_statistics_record_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/allocator.h, строка 784 · function

```
void iree_hal_allocator_statistics_record_free(iree_hal_allocator_statistics_t * statistics,iree_hal_memory_type_t memory_type,iree_device_size_t allocation_size)
```

AST · строки 784–792

```
787 Если (iree_all_bits_set(memory_type, IREE_HAL_MEMORY_TYPE_HOST_LOCAL))
788   Обновляет statistics->host_bytes_freed операцией += с allocation_size
789 Иначе
790   Обновляет statistics->device_bytes_freed операцией += с allocation_size
```

<a id="sym-280619"></a>

## iree_hal_memory_type_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 116 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_memory_type_parse(iree_string_view_t value,iree_hal_memory_type_t * out_value)
```

Комментарий исходника

```
Parses a memory type bitfield from a string.
See iree_bitfield_parse for usage.
```

<a id="sym-280620"></a>

## iree_hal_memory_type_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 121 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_memory_type_format(iree_hal_memory_type_t value,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Formats a memory type bitfield as a string.
See iree_bitfield_format for usage.
```

<a id="sym-280621"></a>

## iree_hal_memory_access_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 170 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_memory_access_parse(iree_string_view_t value,iree_hal_memory_access_t * out_value)
```

Комментарий исходника

```
Parses a memory access bitfield from a string.
See iree_bitfield_parse for usage.
```

<a id="sym-280622"></a>

## iree_hal_memory_access_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 175 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_memory_access_format(iree_hal_memory_access_t value,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Formats a memory access bitfield as a string.
See iree_bitfield_format for usage.
```

<a id="sym-280623"></a>

## iree_hal_buffer_usage_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 415 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_usage_parse(iree_string_view_t value,iree_hal_buffer_usage_t * out_value)
```

Комментарий исходника

```
Parses a buffer usage bitfield from a string.
See iree_bitfield_parse for usage.
```

<a id="sym-280624"></a>

## iree_hal_buffer_usage_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 420 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_buffer_usage_format(iree_hal_buffer_usage_t value,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Formats a buffer usage bitfield as a string.
See iree_bitfield_format for usage.
```

<a id="sym-280625"></a>

## iree_hal_buffer_placement_undefined

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 513 · function

```
iree_hal_buffer_placement_t iree_hal_buffer_placement_undefined(void)
```

AST · строки 513–517

```
515 Объявляет — iree_hal_buffer_placement_t placement = {0};
516 Возвращает placement
```

<a id="sym-280626"></a>

## iree_hal_buffer_placement_is_undefined

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 521 · function

```
bool iree_hal_buffer_placement_is_undefined(const iree_hal_buffer_placement_t placement)
```

Результат определяет оператор == для левого операнда placement.device и правого операнда NULL.

AST · строки 521–524

```
523 Возвращает placement.device == NULL
```

<a id="sym-280627"></a>

## iree_hal_buffer_params_canonicalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 585 · function

```
void iree_hal_buffer_params_canonicalize(iree_hal_buffer_params_t * params)
```

AST · строки 585–599

```
587 Если (!params->usage)
588   Записывает в params->usage значение IREE_HAL_BUFFER_USAGE_DEFAULT
590 Если (!params->access)
591   Записывает в params->access значение IREE_HAL_MEMORY_ACCESS_ALL
593 Если (!params->type)
594   Записывает в params->type значение IREE_HAL_MEMORY_TYPE_OPTIMAL
596 Если (!params->queue_affinity)
597   Записывает в params->queue_affinity значение IREE_HAL_QUEUE_AFFINITY_ANY
```

<a id="sym-280628"></a>

## iree_hal_buffer_params_with_usage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 602 · function

```
iree_hal_buffer_params_t iree_hal_buffer_params_with_usage(const iree_hal_buffer_params_t params,iree_hal_buffer_usage_t usage)
```

AST · строки 602–611

```
604 Объявляет — iree_hal_buffer_params_t result = params;
605 Если (!result.usage)
606   Записывает в result.usage значение IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE | IREE_HAL_BUFFER_USAGE_TRANSFER
609 Обновляет result.usage операцией |= с usage
610 Возвращает result
```

<a id="sym-280629"></a>

## iree_hal_buffer_release_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 673 · function

```
iree_hal_buffer_release_callback_t iree_hal_buffer_release_callback_null(void)
```

AST · строки 673–676

```
674 Объявляет — iree_hal_buffer_release_callback_t callback = {NULL, NULL};
675 Возвращает callback
```

<a id="sym-280630"></a>

## iree_hal_buffer_validate_memory_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 721 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_validate_memory_type(iree_hal_memory_type_t actual_memory_type,iree_hal_memory_type_t expected_memory_type)
```

Комментарий исходника

```
Returns success iff the buffer was allocated with the given memory type.
```

<a id="sym-280631"></a>

## iree_hal_buffer_validate_access

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 726 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_validate_access(iree_hal_memory_access_t allowed_memory_access,iree_hal_memory_access_t required_memory_access)
```

Комментарий исходника

```
Returns success iff the buffer allows the requested access.
```

<a id="sym-280632"></a>

## iree_hal_buffer_validate_usage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 732 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_validate_usage(iree_hal_buffer_usage_t allowed_usage,iree_hal_buffer_usage_t required_usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-280633"></a>

## iree_hal_buffer_validate_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 736 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_validate_range(iree_hal_buffer_t * buffer,iree_device_size_t byte_offset,iree_device_size_t byte_length)
```

Комментарий исходника

```
Returns success iff the given byte range falls within the valid buffer.
```

<a id="sym-280634"></a>

## iree_hal_buffer_calculate_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 742 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_calculate_range(iree_device_size_t base_offset,iree_device_size_t max_length,iree_device_size_t offset,iree_device_size_t length,iree_device_size_t * out_adjusted_offset,iree_device_size_t * out_adjusted_length)
```

Комментарий исходника

```
Adjusts the offset and length of a buffer subrange and returns the new
subrange. Fails if the range is invalid.
```

<a id="sym-280635"></a>

## iree_hal_buffer_test_overlap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 751 · prototype

```
IREE_API_EXPORT iree_hal_buffer_overlap_t iree_hal_buffer_test_overlap(iree_hal_buffer_t * lhs_buffer,iree_device_size_t lhs_offset,iree_device_size_t lhs_length,iree_hal_buffer_t * rhs_buffer,iree_device_size_t rhs_offset,iree_device_size_t rhs_length)
```

Комментарий исходника

```
Tests whether the given buffers overlap, including support for subspans.
IREE_HAL_WHOLE_BUFFER may be used for |lhs_length| and/or |rhs_length| to use
the lengths of those buffers, respectively.
```

<a id="sym-280636"></a>

## iree_hal_buffer_subspan

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 766 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_subspan(iree_hal_buffer_t * buffer,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Returns a reference to a subspan of the |buffer|.
If |byte_length| is IREE_HAL_WHOLE_BUFFER the remaining bytes in the buffer
after |byte_offset| (possibly 0) will be selected.

The parent buffer will remain alive for the lifetime of the subspan
returned. If the subspan is a small portion this may cause additional
memory to remain allocated longer than required.

Returns the given |buffer| if the requested span covers the entire range.
|out_buffer| must be released by the caller.
```

<a id="sym-280637"></a>

## iree_hal_buffer_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 772 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_retain(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Retains the given |buffer| for the caller.
```

<a id="sym-280638"></a>

## iree_hal_buffer_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 775 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_release(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Releases the given |buffer| from the caller.
```

<a id="sym-280639"></a>

## iree_hal_buffer_allocated_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 781 · prototype

```
IREE_API_EXPORT iree_hal_buffer_t * iree_hal_buffer_allocated_buffer(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns a pointer to the buffer containing the actual allocation.
The buffer represents a span of the allocated bytes defined by byte_offset
and byte_length. If the provided buffer *is* the allocated buffer then the
returned value will be the provided buffer pointer.
```

<a id="sym-280640"></a>

## iree_hal_buffer_allocation_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 788 · prototype

```
IREE_API_EXPORT iree_device_size_t iree_hal_buffer_allocation_size(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280641"></a>

## iree_hal_buffer_allocation_placement

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 802 · prototype

```
IREE_API_EXPORT iree_hal_buffer_placement_t iree_hal_buffer_allocation_placement(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280642"></a>

## iree_hal_buffer_allocation_preserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 829 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_allocation_preserve(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Preserves the underlying buffer allocation for the caller.
Preservation is a way to track lifetime of an asynchronously-allocated buffer
on multiple device timelines. Incrementing the preserve count indicates that
there is a new co-owner of the buffer lifetime and that owner must make a
corresponding iree_hal_buffer_allocation_discard call to release their
ownership and possibly deallocate the buffer.

Though intended for asynchronously-allocated buffers it is fine to preserve
synchronously-allocated ones. Any code that _may_ receive asynchronously
allocated buffers must properly balance their preserves and discards. Code
that will never receive asynchronously allocated buffers - such as those
using the inline HAL - can ignore tracking.

This preservation roughly translates to retaining logical ownership of the
allocation and may differ from the buffer object reference count. As an
example if the Python GC hasn't run there may still be several references to
the buffer object even after the application has stopped using the buffer.
Tracking the preserve count independently allows the application to eagerly
deallocate the buffer without relying on the lifetime of the object to do so.

A preserved buffer will still be deallocated if there are no longer any
references to the buffer object. Preserving the buffer only prevents any
other owner from deallocating it while there are references outstanding.
See iree_hal_buffer_allocation_discard for more information about releasing
ownership.
```

<a id="sym-280643"></a>

## iree_hal_buffer_allocation_discard

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 863 · prototype

```
IREE_API_EXPORT IREE_MUST_USE_RESULT bool iree_hal_buffer_allocation_discard(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Discards a previously preserved buffer allocation for the caller.
Decrementing the preserve count indicates that the owner is releasing its
ownership. When the last owner discards their ownership it is safe to
deallocate the buffer allocation even if there are still references remaining
to the buffer object.

Any code that _may_ receive asynchronously allocated buffers must properly
balance their preserves and discards. Code that will never receive
asynchronously allocated buffers - such as those using the inline HAL - can
ignore tracking as there's no asynchronous deallocation and allocation
lifetime is tied to buffer object lifetime. Note that unbalanced discards
will result in either correctness issues (buffer is deallocated too early) or
extended lifetime (buffer cannot be deallocated until all buffer object
references have been released).

Returns true if the caller was the last owner of the allocation and it can
now be deallocated.

Example (note that expensive queue operations are guarded):
if (iree_hal_buffer_allocation_discard(buffer)) {
placement = iree_hal_buffer_allocation_placement(buffer);
if (iree_all_bits_set(placement.flags,
IREE_HAL_BUFFER_PLACEMENT_FLAG_ASYNCHRONOUS)) {
<timeline logic>
iree_hal_device_queue_dealloca(
placement.device, placement.queue_affinity,
wait_semaphore_list, signal_semaphore_list,
IREE_HAL_DEALLOCA_FLAG_NONE,
iree_hal_buffer_allocated_buffer(buffer));
}
}
```

<a id="sym-280644"></a>

## iree_hal_buffer_allocation_is_terminal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 885 · prototype

```
IREE_API_EXPORT bool iree_hal_buffer_allocation_is_terminal(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns true if the caller is the last owner preserving an allocation.
This can be used to reuse a buffer that has no other owners.

Note that an allocated buffer may have multiple suballocations referencing it
and this query is only for the entire allocation. When reusing a buffer one
should ensure the allocation size matches (or is within threshold) so that a
reuse of 16MB doesn't keep an underlying allocation of 16GB wired.

Since device allocators are expected to reuse memory if in doubt prefer to
dealloca and alloca. This method should only be used in situations where the
buffer types are known to the application (such as fixed input and output
buffers).

Example:
if (iree_hal_buffer_allocation_is_terminal(buffer)) {
new_buffer = buffer;  // safe to reuse
} else {
iree_hal_device_queue_alloca(..., &new_buffer);  // need a new buffer
}
```

<a id="sym-280645"></a>

## iree_hal_buffer_byte_offset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 890 · prototype

```
IREE_API_EXPORT iree_device_size_t iree_hal_buffer_byte_offset(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280646"></a>

## iree_hal_buffer_byte_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 894 · prototype

```
IREE_API_EXPORT iree_device_size_t iree_hal_buffer_byte_length(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280647"></a>

## iree_hal_buffer_memory_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 898 · prototype

```
IREE_API_EXPORT iree_hal_memory_type_t iree_hal_buffer_memory_type(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280648"></a>

## iree_hal_buffer_allowed_access

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 905 · prototype

```
IREE_API_EXPORT iree_hal_memory_access_t iree_hal_buffer_allowed_access(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280649"></a>

## iree_hal_buffer_allowed_usage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 910 · prototype

```
IREE_API_EXPORT iree_hal_buffer_usage_t iree_hal_buffer_allowed_usage(const iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280650"></a>

## iree_hal_buffer_map_zero

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 922 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_map_zero(iree_hal_buffer_t * buffer,iree_device_size_t byte_offset,iree_device_size_t byte_length)
```

Комментарий исходника

```
Sets a range of the buffer to binary zero.

Requires that the buffer has the IREE_HAL_BUFFER_USAGE_MAPPING bit set.
The byte range in |buffer| will be flushed if needed.

It is strongly recommended that buffer operations are performed on transfer
queues; using this synchronous function may incur additional cache flushes
and synchronous blocking behavior and is not supported on all buffer types.
See iree_hal_command_buffer_fill_buffer.
```

<a id="sym-280651"></a>

## iree_hal_buffer_map_fill

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 936 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_map_fill(iree_hal_buffer_t * buffer,iree_device_size_t byte_offset,iree_device_size_t byte_length,const void * pattern,iree_host_size_t pattern_length)
```

Комментарий исходника

```
Sets a range of the buffer to the given value.
Only |pattern_length| values with 1, 2, or 4 bytes are supported.

Requires that the buffer has the IREE_HAL_BUFFER_USAGE_MAPPING bit set.
The byte range in |buffer| will be flushed if needed.

It is strongly recommended that buffer operations are performed on transfer
queues; using this synchronous function may incur additional cache flushes
and synchronous blocking behavior and is not supported on all buffer types.
See iree_hal_command_buffer_fill_buffer.
```

<a id="sym-280652"></a>

## iree_hal_buffer_map_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 949 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_map_read(iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,void * target_buffer,iree_device_size_t data_length)
```

Комментарий исходника

```
Reads a block of data from the buffer at the given offset.

Requires that the buffer has the IREE_HAL_BUFFER_USAGE_MAPPING bit set.

It is strongly recommended that buffer operations are performed on transfer
queues; using this synchronous function may incur additional cache flushes
and synchronous blocking behavior and is not supported on all buffer types.
See iree_hal_command_buffer_copy_buffer.
```

<a id="sym-280653"></a>

## iree_hal_buffer_map_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 963 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_map_write(iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,const void * source_buffer,iree_device_size_t data_length)
```

Комментарий исходника

```
Writes a block of byte data into the buffer at the given offset.

Requires that the buffer has the IREE_HAL_BUFFER_USAGE_MAPPING bit set.
The byte range in |target_buffer| will be flushed if needed.

It is strongly recommended that buffer operations are performed on transfer
queues; using this synchronous function may incur additional cache flushes
and synchronous blocking behavior and is not supported on all buffer types.
See iree_hal_command_buffer_update_buffer and
iree_hal_command_buffer_copy_buffer.
```

<a id="sym-280654"></a>

## iree_hal_buffer_map_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 977 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_map_copy(iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t data_length)
```

Комментарий исходника

```
Copies data from the provided |source_buffer| into the |target_buffer|.

Requires that both buffers have the IREE_HAL_BUFFER_USAGE_MAPPING bit set.
The byte range in |target_buffer| will be flushed if needed. Both buffers
need not come from the same device.

It is strongly recommended that buffer operations are performed on transfer
queues; using this synchronous function may incur additional cache flushes
and synchronous blocking behavior and is not supported on all buffer types.
See iree_hal_command_buffer_copy_buffer.
```

<a id="sym-280655"></a>

## iree_hal_buffer_map_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 992 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_map_range(iree_hal_buffer_t * buffer,iree_hal_mapping_mode_t mapping_mode,iree_hal_memory_access_t memory_access,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_buffer_mapping_t * out_buffer_mapping)
```

Комментарий исходника

```
Maps the buffer to be accessed as a host pointer into |out_buffer_mapping|.
The byte offset and byte length may be adjusted for device alignment.
The output data pointer will be properly aligned to the start of the data.
Fails if the memory could not be mapped (invalid access type, invalid
range, or unsupported memory type).

Requires that the buffer has the IREE_HAL_BUFFER_USAGE_MAPPING bit set.
If the buffer is not IREE_HAL_MEMORY_TYPE_HOST_COHERENT then the caller must
invalidate the byte range they want to access to update the visibility of the
mapped memory.
```

<a id="sym-280656"></a>

## iree_hal_buffer_prepare_map_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1023 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_prepare_map_range(iree_hal_buffer_t * buffer,iree_hal_mapping_mode_t mapping_mode,iree_hal_memory_access_t memory_access,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_buffer_mapping_t * out_buffer_mapping)
```

Комментарий исходника

```
Prepares for mapping the buffer to be accessed as a host pointer into
|out_buffer_mapping|. The byte offset and byte length may be adjusted for
device alignment. The output data pointer will be properly aligned to the
start of the data. Fails if the memory could not be mapped (invalid access
type, invalid range, or unsupported memory type).

Requires that the buffer has the IREE_HAL_BUFFER_USAGE_MAPPING bit set.
If the buffer is not IREE_HAL_MEMORY_TYPE_HOST_COHERENT then the caller must
invalidate the byte range they want to access to update the visibility of the
mapped memory.

This is the first part of a paired operation with
iree_hal_buffer_commit_map_range. This allows callers to prepare for mapping
(performing all of the validation) without actually resolving the host
pointer yet. Once prepared the mapping must be unmapped with
iree_hal_buffer_unmap_range even if it is never committed.

Callers are allowed to prepare mappings prior to the |buffer| having
allocated storage. Committing the mapping requires that storage has been
bound for the duration the mapping will be live.

Example usage:
iree_hal_buffer_prepare_map_range(..., &mapping);
if (maybe) iree_hal_buffer_commit_map_range(..., &mapping);
iree_hal_buffer_unmap_range(&mapping);
```

<a id="sym-280657"></a>

## iree_hal_buffer_commit_map_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1032 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_commit_map_range(iree_hal_buffer_t * buffer,iree_hal_mapping_mode_t mapping_mode,iree_hal_memory_access_t memory_access,iree_hal_buffer_mapping_t * buffer_mapping)
```

Комментарий исходника

```
Commits a mapping operation from iree_hal_buffer_prepare_map_range.
May fail for internal reasons but not any of those previously validated
during preparation.
```

<a id="sym-280658"></a>

## iree_hal_buffer_unmap_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1046 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_unmap_range(iree_hal_buffer_mapping_t * buffer_mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-280659"></a>

## iree_hal_buffer_mapping_invalidate_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1053 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_mapping_invalidate_range(iree_hal_buffer_mapping_t * buffer_mapping,iree_device_size_t byte_offset,iree_device_size_t byte_length)
```

Комментарий исходника

```
Invalidates ranges of non-coherent memory from the host caches.
This guarantees that device writes to the memory ranges provided are
visible on the host. Use before reading from non-coherent memory.

Only required for memory types without IREE_HAL_MEMORY_TYPE_HOST_COHERENT.
```

<a id="sym-280660"></a>

## iree_hal_buffer_mapping_flush_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1062 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_mapping_flush_range(iree_hal_buffer_mapping_t * buffer_mapping,iree_device_size_t byte_offset,iree_device_size_t byte_length)
```

Комментарий исходника

```
Flushes ranges of non-coherent memory from the host caches.
This guarantees that host writes to the memory ranges provided are available
for device access. Use after writing to non-coherent memory.

Only required for memory types without IREE_HAL_MEMORY_TYPE_HOST_COHERENT.
```

<a id="sym-280661"></a>

## iree_hal_buffer_mapping_subspan

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1075 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_mapping_subspan(iree_hal_buffer_mapping_t * buffer_mapping,iree_hal_memory_access_t memory_access,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_byte_span_t * out_span)
```

Комментарий исходника

```
Calculates and returns a byte subspan range within a buffer mapping.
The byte range provided is local to the mapping. May return a 0-length span.
IREE_HAL_WHOLE_BUFFER can be used for |byte_length|.

Note that the access requirements of the mapping still hold: if the memory is
not host coherent and writeable then the caller must use the
iree_hal_buffer_mapping_invalidate_range and
iree_hal_buffer_mapping_flush_range methods to ensure memory is in the
expected state.
```

<a id="sym-280662"></a>

## iree_hal_subspan_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1087 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_subspan_buffer_create(iree_hal_buffer_t * allocated_buffer,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Creates a buffer referencing a subspan of some base allocation.
Optionally |device_allocator| can be provided if this subspan references
managed buffers that need deallocation callbacks.
```

<a id="sym-280663"></a>

## iree_hal_heap_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1104 · prototype

```
iree_status_t iree_hal_heap_buffer_wrap(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_byte_span_t data,iree_hal_buffer_release_callback_t release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps an existing host allocation in a buffer.
When the buffer is destroyed the provided |release_callback| will be called.

The buffer must be aligned to at least IREE_HAL_HEAP_BUFFER_ALIGNMENT and if
it is not the call will fail with IREE_STATUS_OUT_OF_RANGE.

|out_buffer| must be released by the caller. |data| must be kept live for the
lifetime of the wrapping buffer.
```

<a id="sym-280664"></a>

## iree_hal_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1120 · prototype

```
iree_hal_buffer_vtable_t::iree_status_t(IREE_API_PTR * map_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-280665"></a>

## iree_hal_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1127 · prototype

```
iree_hal_buffer_vtable_t::iree_status_t(IREE_API_PTR * unmap_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-280666"></a>

## iree_hal_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1132 · prototype

```
iree_hal_buffer_vtable_t::iree_status_t(IREE_API_PTR * invalidate_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-280667"></a>

## iree_hal_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1136 · prototype

```
iree_hal_buffer_vtable_t::iree_status_t(IREE_API_PTR * flush_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-280668"></a>

## offsetof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1140 · prototype

```
static_assert (==0,"iree_hal_resource_vtable_t expects destroy at offset 0, we want ""to recycle instead") offsetof(iree_hal_buffer_vtable_t,recycle)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-280669"></a>

## iree_hal_buffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1205 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_initialize(iree_hal_buffer_placement_t placement,iree_hal_buffer_t * allocated_buffer,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,const iree_hal_buffer_vtable_t * vtable,iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280670"></a>

## iree_hal_buffer_recycle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1222 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_recycle(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
TODO(#19159): remove iree_hal_allocator_deallocate_buffer when pooling no
longer requires the pooling_allocator on iree_hal_buffer_t. When buffers can
use their normal destroy callback to return themselves to pools then we won't
need this extra recycle thunk.

Recycles |buffer| by releasing it to the origin it is associated with via the
release callback (or destroying it, if none was specified).
The |buffer| pointer may remain valid if it is returned to a pool but callers
must assume its contents are undefined as if it had been freed.
```

<a id="sym-280671"></a>

## iree_hal_buffer_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer.h, строка 1228 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_destroy(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Destroys |buffer| and frees its memory.
Implementations must use iree_hal_buffer_recycle in their vtables for the
common iree_hal_resource_t destroy callback as this is only to be used by
release callbacks that want to free the buffer.
```

<a id="sym-280672"></a>

## iree_hal_heap_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_heap_impl.h, строка 33 · prototype

```
iree_status_t iree_hal_heap_buffer_create(iree_hal_heap_allocator_statistics_t * statistics,const iree_hal_buffer_params_t * params,iree_device_size_t allocation_size,iree_allocator_t data_allocator,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Allocates a new heap buffer from the specified |data_allocator|.
|host_allocator| is used for the iree_hal_buffer_t metadata. If both
|data_allocator| and |host_allocator| are the same the buffer will be created
as a flat slab. |out_buffer| must be released by the caller.
```

<a id="sym-280673"></a>

## iree_hal_make_host_transfer_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 30 · function

```
iree_hal_transfer_buffer_t iree_hal_make_host_transfer_buffer(iree_byte_span_t host_buffer)
```

AST · строки 30–37

```
32 Объявляет — iree_hal_transfer_buffer_t transfer_buffer = { host_buffer, NULL, };
36 Возвращает transfer_buffer
```

<a id="sym-280674"></a>

## iree_hal_make_host_transfer_buffer_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 40 · function

```
iree_hal_transfer_buffer_t iree_hal_make_host_transfer_buffer_span(void * ptr,iree_host_size_t length)
```

AST · строки 40–46

```
41 Объявляет — iree_hal_transfer_buffer_t transfer_buffer = { iree_make_byte_span(ptr, length), NULL, };
45 Возвращает transfer_buffer
```

<a id="sym-280675"></a>

## iree_hal_make_device_transfer_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 48 · function

```
iree_hal_transfer_buffer_t iree_hal_make_device_transfer_buffer(iree_hal_buffer_t * device_buffer)
```

AST · строки 48–55

```
50 Объявляет — iree_hal_transfer_buffer_t transfer_buffer = { iree_byte_span_empty(), device_buffer, };
54 Возвращает transfer_buffer
```

<a id="sym-280676"></a>

## iree_hal_device_transfer_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 73 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_transfer_range(iree_hal_device_t * device,iree_hal_transfer_buffer_t source,iree_device_size_t source_offset,iree_hal_transfer_buffer_t target,iree_device_size_t target_offset,iree_device_size_t data_length,iree_hal_transfer_buffer_flags_t flags,iree_timeout_t timeout)
```

Комментарий исходника

```
Synchronously copies data from |source| into |target|.

Supports host->device, device->host, and device->device transfer,
including across devices. This method will never fail based on device
capabilities but may incur some extreme transient allocations and copies in
order to perform the transfer.

The ordering of the transfer is undefined with respect to queue execution on
the source or target device; some may require full device flushes in order to
perform this operation while others may immediately perform it while there is
still work outstanding.

It is strongly recommended that buffer operations are performed on transfer
queues; using this synchronous function may incur additional cache flushes
and synchronous blocking behavior and is not supported on all buffer types.
See iree_hal_command_buffer_copy_buffer.
```

<a id="sym-280677"></a>

## iree_hal_device_transfer_h2d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 81 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_transfer_h2d(iree_hal_device_t * device,const void * source,iree_hal_buffer_t * target,iree_device_size_t target_offset,iree_device_size_t data_length,iree_hal_transfer_buffer_flags_t flags,iree_timeout_t timeout)
```

Комментарий исходника

```
Synchronously copies data from host |source| into device |target|.
Convenience wrapper around iree_hal_device_transfer_range.
```

<a id="sym-280678"></a>

## iree_hal_device_transfer_d2h

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 88 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_transfer_d2h(iree_hal_device_t * device,iree_hal_buffer_t * source,iree_device_size_t source_offset,void * target,iree_device_size_t data_length,iree_hal_transfer_buffer_flags_t flags,iree_timeout_t timeout)
```

Комментарий исходника

```
Synchronously copies data from device |source| into host |target|.
Convenience wrapper around iree_hal_device_transfer_range.
```

<a id="sym-280679"></a>

## iree_hal_device_transfer_d2d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 96 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_transfer_d2d(iree_hal_device_t * device,iree_hal_buffer_t * source,iree_device_size_t source_offset,iree_hal_buffer_t * target,iree_device_size_t target_offset,iree_device_size_t data_length,iree_hal_transfer_buffer_flags_t flags,iree_timeout_t timeout)
```

Комментарий исходника

```
Synchronously copies data from device |source| into device |target|.
Convenience wrapper around iree_hal_device_transfer_range.
```

<a id="sym-280680"></a>

## iree_hal_buffer_emulated_map_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 110 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_emulated_map_range(iree_hal_device_t * device,iree_hal_buffer_t * buffer,iree_hal_mapping_mode_t mapping_mode,iree_hal_memory_access_t memory_access,iree_device_size_t local_byte_offset,iree_device_size_t local_byte_length,iree_hal_buffer_mapping_t * mapping)
```

Комментарий исходника

```
Generic implementation of iree_hal_buffer_map_range and unmap_range for when
the buffer is not mappable and a full device transfer is required. This will
allocate additional host-local buffers and submit copy commands.
Implementations able to do this more efficiently should do so.
```

<a id="sym-280681"></a>

## iree_hal_buffer_emulated_unmap_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_transfer.h, строка 116 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_emulated_unmap_range(iree_hal_device_t * device,iree_hal_buffer_t * buffer,iree_device_size_t local_byte_offset,iree_device_size_t local_byte_length,iree_hal_buffer_mapping_t * mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-280682"></a>

## iree_hal_buffer_view_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 206 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_create(iree_hal_buffer_t * buffer,iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_allocator_t host_allocator,iree_hal_buffer_view_t ** out_buffer_view)
```

Комментарий исходника

```
Creates a buffer view with the given |buffer|.
|out_buffer_view| must be released by the caller.
```

<a id="sym-280683"></a>

## iree_hal_buffer_view_create_like

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 214 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_create_like(iree_hal_buffer_t * buffer,iree_hal_buffer_view_t * like_view,iree_allocator_t host_allocator,iree_hal_buffer_view_t ** out_buffer_view)
```

Комментарий исходника

```
Creates a buffer view with the given |buffer| and metadata from |like_view|.
|out_buffer_view| must be released by the caller.
```

<a id="sym-280684"></a>

## iree_hal_buffer_view_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 219 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_view_retain(iree_hal_buffer_view_t * buffer_view)
```

Комментарий исходника

```
Retains the given |buffer_view| for the caller.
```

<a id="sym-280685"></a>

## iree_hal_buffer_view_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 223 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_view_release(iree_hal_buffer_view_t * buffer_view)
```

Комментарий исходника

```
Releases the given |buffer_view| from the caller.
```

<a id="sym-280686"></a>

## iree_hal_buffer_view_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 233 · prototype

```
IREE_API_EXPORT iree_hal_buffer_t * iree_hal_buffer_view_buffer(const iree_hal_buffer_view_t * buffer_view)
```

Комментарий исходника

```
Returns the buffer underlying the buffer view.
The caller must retain the returned buffer if they want to continue using it.

NOTE: the returned buffer length will almost always be larger than the valid
bytes representing this buffer view due to padding. Always query the actual
valid length with iree_hal_buffer_view_byte_length instead of assuming the
buffer is already clamped.
```

<a id="sym-280687"></a>

## iree_hal_buffer_view_shape_rank

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 238 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_buffer_view_shape_rank(const iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280688"></a>

## iree_hal_buffer_view_shape_dims

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 242 · prototype

```
IREE_API_EXPORT const iree_hal_dim_t * iree_hal_buffer_view_shape_dims(const iree_hal_buffer_view_t * buffer_view)
```

Комментарий исходника

```
Returns a pointer to the shape dimensions; the array limit is defined by
iree_hal_buffer_view_shape_rank.
```

<a id="sym-280689"></a>

## iree_hal_buffer_view_shape_dim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 246 · prototype

```
IREE_API_EXPORT iree_hal_dim_t iree_hal_buffer_view_shape_dim(const iree_hal_buffer_view_t * buffer_view,iree_host_size_t index)
```

Комментарий исходника

```
Returns the value of the given dimension.
```

<a id="sym-280690"></a>

## iree_hal_buffer_view_shape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 256 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_shape(const iree_hal_buffer_view_t * buffer_view,iree_host_size_t rank_capacity,iree_hal_dim_t * out_shape,iree_host_size_t * out_shape_rank)
```

Комментарий исходника

```
Returns the dimensions of the shape in |out_shape| and its rank in
|out_shape_rank|. |rank_capacity| indicates the number of dimensions
available in the |out_shape| buffer. If there is not enough capacity to store
all of the dimensions IREE_STATUS_OUT_OF_RANGE is returned
without populating |out_shape|.
If the shape rank of |buffer_view| is 0, |out_shape| can be NULL.
|out_shape_rank| can be omitted if the rank is already known.
```

<a id="sym-280691"></a>

## iree_hal_buffer_view_reshape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 264 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_reshape(iree_hal_buffer_view_t * buffer_view,const iree_hal_dim_t * shape,iree_host_size_t shape_rank)
```

Комментарий исходника

```
Performs a **metadata update-only** reshape.
The new rank and element count must match the existing values. The buffer
contents are left untouched; if the buffer is not dense this may make the
contents undefined.
```

<a id="sym-280692"></a>

## iree_hal_buffer_view_element_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 270 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_buffer_view_element_count(const iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280693"></a>

## iree_hal_buffer_view_element_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 274 · prototype

```
IREE_API_EXPORT iree_hal_element_type_t iree_hal_buffer_view_element_type(const iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280694"></a>

## iree_hal_buffer_view_element_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 279 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_buffer_view_element_size(const iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280695"></a>

## iree_hal_buffer_view_encoding_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 283 · prototype

```
IREE_API_EXPORT iree_hal_encoding_type_t iree_hal_buffer_view_encoding_type(const iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280696"></a>

## iree_hal_buffer_view_byte_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 288 · prototype

```
IREE_API_EXPORT iree_device_size_t iree_hal_buffer_view_byte_length(const iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280697"></a>

## iree_hal_buffer_view_compute_offset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 292 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_compute_offset(const iree_hal_buffer_view_t * buffer_view,iree_host_size_t indices_count,const iree_hal_dim_t * indices,iree_device_size_t * out_offset)
```

Комментарий исходника

```
Calculates a byte offset into the |buffer_view| at the given indices.
Requires that the encoding and element type support indexing.
```

<a id="sym-280698"></a>

## iree_hal_buffer_view_compute_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 298 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_compute_range(const iree_hal_buffer_view_t * buffer_view,iree_host_size_t indices_count,const iree_hal_dim_t * start_indices,iree_host_size_t lengths_count,const iree_hal_dim_t * lengths,iree_device_size_t * out_start_offset,iree_device_size_t * out_length)
```

Комментарий исходника

```
Calculates a byte range into the |buffer_view| of the given contiguous range.
Requires that the encoding and element type support indexing.
```

<a id="sym-280699"></a>

## iree_hal_buffer_view_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view.h, строка 308 · prototype

```
IREE_API_EXPORT void iree_hal_buffer_view_destroy(iree_hal_buffer_view_t * buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280700"></a>

## iree_hal_buffer_compute_view_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 28 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_compute_view_size(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_device_size_t * out_allocation_size)
```

Комментарий исходника

```
Calculates the allocation size of a buffer view.
```

<a id="sym-280701"></a>

## iree_hal_buffer_compute_view_offset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 36 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_compute_view_offset(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_host_size_t indices_count,const iree_hal_dim_t * indices,iree_device_size_t * out_offset)
```

Комментарий исходника

```
Calculates a byte offset into a buffer at the given indices.
Only works with densely-packed representations.
```

<a id="sym-280702"></a>

## iree_hal_buffer_compute_view_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 44 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_compute_view_range(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_host_size_t indices_count,const iree_hal_dim_t * start_indices,iree_host_size_t lengths_count,const iree_hal_dim_t * lengths,iree_device_size_t * out_start_offset,iree_device_size_t * out_length)
```

Комментарий исходника

```
Calculates a byte range into a buffer of the given contiguous range.
Only works with densely-packed representations.
```

<a id="sym-280703"></a>

## iree_hal_buffer_view_allocate_buffer_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 63 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_allocate_buffer_copy(iree_hal_device_t * device,iree_hal_allocator_t * allocator,iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_hal_buffer_params_t buffer_params,iree_const_byte_span_t initial_data,iree_hal_buffer_view_t ** out_buffer_view)
```

Комментарий исходника

```
Allocates a copy of a buffer from |allocator| and wraps it in a buffer view.

This is equivalent to:
1. iree_hal_buffer_compute_view_size
2. iree_hal_allocator_allocate_buffer
3. iree_hal_device_transfer_h2d
4. iree_hal_buffer_view_create
```

<a id="sym-280704"></a>

## iree_hal_buffer_view_generate_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 96 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_generate_buffer(iree_hal_device_t * device,iree_hal_allocator_t * allocator,iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_hal_buffer_params_t buffer_params,iree_hal_buffer_view_generator_callback_t callback,void * user_data,iree_hal_buffer_view_t ** out_buffer_view)
```

Комментарий исходника

```
Generates a buffer view with its initial contents produced by a callback.
When host and device memory are shared this allows direct generation into the
target device buffer. If not shared this can avoid expensive transfer mapping
operations at the cost of a transient host memory allocation. The mapped host
pointer passed to the callback is only valid within the callback.

Buffers allocated like this do not need the IREE_HAL_BUFFER_USAGE_MAPPING bit
set; it will be added automatically if the allocator needs it and otherwise
the memory can remain unmappable (and thus fully device isolated).

As this _may_ require allocation of the entire buffer content in host memory
it is always preferable to stage and issue copy commands via the device
queue. Even better is to do all generation on-device via dispatches without
the need to ever transfer. Usage of this method should be limited to times
where device-side generation isn't possible or memory consumption is not a
concern.

This is equivalent to:
1. iree_hal_buffer_compute_view_size
2. iree_hal_allocator_allocate_buffer
3. iree_hal_buffer_map_range + callback + iree_hal_buffer_unmap_range
4. iree_hal_buffer_view_create
```

<a id="sym-280705"></a>

## iree_hal_buffer_view_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 114 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_parse(iree_string_view_t value,iree_hal_device_t * device,iree_hal_allocator_t * device_allocator,iree_hal_buffer_view_t ** out_buffer_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-280706"></a>

## iree_hal_buffer_view_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 132 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_format(const iree_hal_buffer_view_t * buffer_view,iree_host_size_t max_element_count,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Converts buffer view elements into a fully-specified string-form format like
`2x4xi16=[[1 2][3 4]]`.

|max_element_count| can be used to limit the total number of elements printed
when the count may be large. Elided elements will be replaced with `...`.

|buffer_capacity| defines the size of |buffer| in bytes and
|out_buffer_length| will return the string length in characters. Returns
IREE_STATUS_OUT_OF_RANGE if the buffer capacity is insufficient to hold the
formatted elements and |out_buffer_length| will contain the required size.

Follows the standard API string formatting rules. See iree/base/api.h.
```

<a id="sym-280707"></a>

## iree_hal_buffer_view_fprint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 145 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_fprint(FILE * file,const iree_hal_buffer_view_t * buffer_view,iree_host_size_t max_element_count,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Prints buffer view elements into a fully-specified string-form format like
`2x4xi16=[[1 2][3 4]]`.

|max_element_count| can be used to limit the total number of elements printed
when the count may be large. Elided elements will be replaced with `...`.

|host_allocator| will be used for any transient allocations required while
printing.
```

<a id="sym-280708"></a>

## iree_hal_buffer_view_append_to_builder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/buffer_view_util.h, строка 150 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_buffer_view_append_to_builder(iree_hal_buffer_view_t * buffer_view,iree_host_size_t max_element_count,iree_string_builder_t * builder)
```

Комментарий исходника

```
Appends to |builder| a buffer view with contents without a trailing newline.
```

<a id="sym-280709"></a>

## iree_hal_channel_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 75 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_channel_create(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,iree_hal_channel_params_t params,iree_hal_channel_t ** out_channel)
```

Комментарий исходника

```
Creates a channel on |device| for use by all queues defined in
|queue_affinity|. |params| may specify the channel parameters or leave its
fields as default to indicate that the value should be sourced from the
environment.
```

<a id="sym-280710"></a>

## iree_hal_channel_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 80 · prototype

```
IREE_API_EXPORT void iree_hal_channel_retain(iree_hal_channel_t * channel)
```

Комментарий исходника

```
Retains the given |channel| for the caller.
```

<a id="sym-280711"></a>

## iree_hal_channel_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 83 · prototype

```
IREE_API_EXPORT void iree_hal_channel_release(iree_hal_channel_t * channel)
```

Комментарий исходника

```
Releases the given |channel| from the caller.
```

<a id="sym-280712"></a>

## iree_hal_channel_split

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 92 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_channel_split(iree_hal_channel_t * base_channel,int32_t color,int32_t key,iree_hal_channel_flags_t flags,iree_hal_channel_t ** out_split_channel)
```

Комментарий исходника

```
Splits |base_channel| into a subgroup based on |color| and |key|.
Returns a NULL channel if color is IREE_HAL_CHANNEL_NO_COLOR indicating that
the rank is not a participant in any subgroup.

Equivalent to:
MPI_Comm_split
ncclCommSplit
```

<a id="sym-280713"></a>

## iree_hal_channel_query_rank_and_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 98 · prototype

```
IREE_API_EXPORT void iree_hal_channel_query_rank_and_count(const iree_hal_channel_t * channel,int32_t * out_rank,int32_t * out_count)
```

Комментарий исходника

```
Returns the rank the channel represents as a participant in a collective
group in `[0, count)` and the total participant count.
```

<a id="sym-280714"></a>

## iree_hal_channel_rank

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 104 · prototype

```
IREE_API_EXPORT int32_t iree_hal_channel_rank(const iree_hal_channel_t * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-280715"></a>

## iree_hal_channel_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 108 · prototype

```
IREE_API_EXPORT int32_t iree_hal_channel_count(const iree_hal_channel_t * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-280716"></a>

## iree_hal_channel_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 117 · prototype

```
iree_hal_channel_vtable_t::iree_status_t(IREE_API_PTR * split)
```

Реализация для этой записи пока не установлена.

<a id="sym-280717"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 126 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_channel_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-280718"></a>

## iree_hal_channel_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel.h, строка 128 · prototype

```
IREE_API_EXPORT void iree_hal_channel_destroy(iree_hal_channel_t * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-280719"></a>

## iree_hal_channel_provider_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 30 · prototype

```
IREE_API_EXPORT void iree_hal_channel_provider_retain(iree_hal_channel_provider_t * channel_provider)
```

Комментарий исходника

```
Retains the given |channel_provider| for the caller.
```

<a id="sym-280720"></a>

## iree_hal_channel_provider_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 34 · prototype

```
IREE_API_EXPORT void iree_hal_channel_provider_release(iree_hal_channel_provider_t * channel_provider)
```

Комментарий исходника

```
Releases the given |channel_provider| from the caller.
```

<a id="sym-280721"></a>

## iree_hal_channel_provider_query_default_rank_and_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 42 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_channel_provider_query_default_rank_and_count(iree_hal_channel_provider_t * channel_provider,int32_t * out_rank,int32_t * out_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-280722"></a>

## iree_hal_channel_provider_exchange_default_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 51 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_channel_provider_exchange_default_id(iree_hal_channel_provider_t * channel_provider,iree_byte_span_t id)
```

Комментарий исходника

```
Exchanges the default channel ID used during initial channel configuration.
The caller will provide adequate storage in |id| and the implementation
should do what it needs (ID exchange, etc). The default root participant will
provide an initialized ID and all others will expect that ID to be populated
upon return.
```

<a id="sym-280723"></a>

## iree_hal_channel_provider_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 61 · prototype

```
iree_hal_channel_provider_vtable_t::iree_status_t(IREE_API_PTR * query_default_rank_and_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-280724"></a>

## iree_hal_channel_provider_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 65 · prototype

```
iree_hal_channel_provider_vtable_t::iree_status_t(IREE_API_PTR * exchange_default_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280725"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 68 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_channel_provider_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-280726"></a>

## iree_hal_channel_provider_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/channel_provider.h, строка 70 · prototype

```
IREE_API_EXPORT void iree_hal_channel_provider_destroy(iree_hal_channel_provider_t * channel_provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-280727"></a>

## iree_hal_make_buffer_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 124 · function

```
iree_hal_buffer_ref_t iree_hal_make_buffer_ref(iree_hal_buffer_t * buffer,iree_device_size_t offset,iree_device_size_t length)
```

AST · строки 124–134

```
127 Объявляет — iree_hal_buffer_ref_t buffer_ref = {0};
128 Записывает в buffer_ref.reserved значение 0
129 Записывает в buffer_ref.buffer_slot значение 0
130 Записывает в buffer_ref.buffer значение buffer
131 Записывает в buffer_ref.offset значение offset
132 Записывает в buffer_ref.length значение length
133 Возвращает buffer_ref
```

<a id="sym-280728"></a>

## iree_hal_make_indirect_buffer_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 136 · function

```
iree_hal_buffer_ref_t iree_hal_make_indirect_buffer_ref(uint32_t buffer_slot,iree_device_size_t offset,iree_device_size_t length)
```

AST · строки 136–146

```
139 Объявляет — iree_hal_buffer_ref_t buffer_ref = {0};
140 Записывает в buffer_ref.reserved значение 0
141 Записывает в buffer_ref.buffer_slot значение buffer_slot
142 Записывает в buffer_ref.buffer значение NULL
143 Записывает в buffer_ref.offset значение offset
144 Записывает в buffer_ref.length значение length
145 Возвращает buffer_ref
```

<a id="sym-280729"></a>

## iree_hal_buffer_ref_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 155 · function

```
iree_hal_buffer_ref_list_t iree_hal_buffer_ref_list_empty(void)
```

AST · строки 155–158

```
156 Объявляет — iree_hal_buffer_ref_list_t list = {0};
157 Возвращает list
```

<a id="sym-280730"></a>

## iree_hal_collective_op_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 441 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_collective_op_format(const iree_hal_collective_op_t * op,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Writes a string description of |op| to the |out_temp| storage and returns
a string view into the storage of the resulting value.
```

<a id="sym-280731"></a>

## iree_hal_collective_element_byte_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 445 · prototype

```
IREE_API_EXPORT iree_device_size_t iree_hal_collective_element_byte_count(iree_hal_collective_element_type_t element_type)
```

Комментарий исходника

```
Returns the number of bytes each |element_type| consumes in memory.
```

<a id="sym-280732"></a>

## iree_hal_make_static_dispatch_config

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 480 · function

```
iree_hal_dispatch_config_t iree_hal_make_static_dispatch_config(uint32_t workgroup_count_x,uint32_t workgroup_count_y,uint32_t workgroup_count_z)
```

AST · строки 480–488

```
483 Объявляет — iree_hal_dispatch_config_t config = {};
484 Записывает в config.workgroup_count[0] значение workgroup_count_x
485 Записывает в config.workgroup_count[1] значение workgroup_count_y
486 Записывает в config.workgroup_count[2] значение workgroup_count_z
487 Возвращает config
```

<a id="sym-280733"></a>

## iree_hal_dispatch_uses_indirect_parameters

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 558 · function

```
bool iree_hal_dispatch_uses_indirect_parameters(iree_hal_dispatch_flags_t flags)
```

Возвращает результат iree_any_bit_set с аргументами  flags, IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_PARAMETERS | IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_PARAMETERS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–563

```
560 Возвращает iree_any_bit_set( flags, IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_PARAMETERS | IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_PARAMETERS)
```

<a id="sym-280734"></a>

## iree_hal_dispatch_uses_custom_arguments

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 566 · function

```
bool iree_hal_dispatch_uses_custom_arguments(iree_hal_dispatch_flags_t flags)
```

Возвращает результат iree_any_bit_set с аргументами  flags, IREE_HAL_DISPATCH_FLAG_CUSTOM_DIRECT_ARGUMENTS | IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_ARGUMENTS | IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_ARGUMENTS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–572

```
568 Возвращает iree_any_bit_set( flags, IREE_HAL_DISPATCH_FLAG_CUSTOM_DIRECT_ARGUMENTS | IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_ARGUMENTS | IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_ARGUMENTS)
```

<a id="sym-280735"></a>

## iree_hal_dispatch_uses_indirect_arguments

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 575 · function

```
bool iree_hal_dispatch_uses_indirect_arguments(iree_hal_dispatch_flags_t flags)
```

Возвращает результат iree_any_bit_set с аргументами  flags, IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_ARGUMENTS | IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_ARGUMENTS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–580

```
577 Возвращает iree_any_bit_set( flags, IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_ARGUMENTS | IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_ARGUMENTS)
```

<a id="sym-280736"></a>

## iree_hal_label_color_unspecified

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 602 · function

```
iree_hal_label_color_t iree_hal_label_color_unspecified()
```

AST · строки 602–605

```
603 Объявляет — iree_hal_label_color_t color = {{{0, 0, 0, 0}}};
604 Возвращает color
```

<a id="sym-280737"></a>

## iree_hal_command_buffer_mode_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 610 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_command_buffer_mode_format(iree_hal_command_buffer_mode_t value,iree_bitfield_string_temp_t * out_temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-280738"></a>

## iree_hal_command_category_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 615 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_command_category_format(iree_hal_command_category_t value,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Formats a command category bitfield as a string.
See iree_bitfield_format for usage.
```

<a id="sym-280739"></a>

## iree_hal_buffer_binding_table_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 649 · function

```
iree_hal_buffer_binding_table_t iree_hal_buffer_binding_table_empty(void)
```

AST · строки 649–652

```
650 Объявляет — iree_hal_buffer_binding_table_t table = {0, NULL};
651 Возвращает table
```

<a id="sym-280740"></a>

## iree_hal_buffer_binding_table_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 654 · function

```
bool iree_hal_buffer_binding_table_is_empty(iree_hal_buffer_binding_table_t binding_table)
```

Результат определяет оператор == для левого операнда binding_table.count и правого операнда 0.

AST · строки 654–657

```
656 Возвращает binding_table.count == 0
```

<a id="sym-280741"></a>

## iree_hal_buffer_binding_table_resolve_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 663 · function

```
iree_status_t iree_hal_buffer_binding_table_resolve_ref(iree_hal_buffer_binding_table_t binding_table,iree_hal_buffer_ref_t buffer_ref,iree_hal_buffer_ref_t * out_resolved_ref)
```

AST · строки 663–699

```
666 Если (buffer_ref.buffer)
668   Записывает в *out_resolved_ref значение buffer_ref
669   Возвращает iree_ok_status()
670 Иначе
670   Если (binding_table.count == 0)
672     Вызывает memset(out_resolved_ref, 0, sizeof(*out_resolved_ref))
673     Возвращает iree_ok_status()
674   Иначе
674     Если (IREE_UNLIKELY(buffer_ref.buffer_slot >= binding_table.count))
679       Возвращает iree_make_status(IREE_STATUS_OUT_OF_RANGE, "buffer binding %u out of range of binding table " "with capacity %" PRIhsz, buffer_ref.buffer_slot, binding_table.count)
683     Иначе
686       Объявляет — const iree_hal_buffer_binding_t* binding = &binding_table.bindings[buffer_ref.buffer_slot];
688       Записывает в out_resolved_ref->reserved значение buffer_ref.reserved
689       Записывает в out_resolved_ref->buffer_slot значение 0
690       Записывает в out_resolved_ref->buffer значение binding->buffer
691       Объявляет — const iree_device_size_t max_length = binding->length != IREE_HAL_WHOLE_BUFFER ? binding->length : iree_hal_buffer_byte_length(binding->buffer) - binding->offset;
695       Возвращает iree_hal_buffer_calculate_range( binding->offset, max_length, buffer_ref.offset, buffer_ref.length, &out_resolved_ref->offset, &out_resolved_ref->length)
```

<a id="sym-280742"></a>

## iree_hal_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 759 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_create(iree_hal_device_t * device,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a command buffer ready to begin recording, possibly reusing an
existing one from the |device| pool.

|binding_capacity| specifies the maximum number of indirect binding slots
available for use by iree_hal_command_buffer_push_descriptor_set commands
referencing the binding table. Must only be non-zero for command buffer modes
supporting indirect bindings.

|queue_affinity| specifies the device queues the command buffer may be
submitted to. The queue affinity provided to iree_hal_device_queue_execute
must match or be a subset of the |queue_affinity|.
```

<a id="sym-280743"></a>

## iree_hal_command_buffer_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 766 · prototype

```
IREE_API_EXPORT void iree_hal_command_buffer_retain(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Retains the given |command_buffer| for the caller.
```

<a id="sym-280744"></a>

## iree_hal_command_buffer_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 770 · prototype

```
IREE_API_EXPORT void iree_hal_command_buffer_release(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Releases the given |command_buffer| from the caller.
```

<a id="sym-280745"></a>

## iree_hal_command_buffer_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 775 · prototype

```
IREE_API_EXPORT iree_hal_command_buffer_mode_t iree_hal_command_buffer_mode(const iree_hal_command_buffer_t * command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280746"></a>

## iree_hal_command_buffer_allowed_categories

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 780 · prototype

```
IREE_API_EXPORT iree_hal_command_category_t iree_hal_command_buffer_allowed_categories(const iree_hal_command_buffer_t * command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280747"></a>

## iree_hal_command_buffer_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 787 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_begin(iree_hal_command_buffer_t * command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280748"></a>

## iree_hal_command_buffer_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 792 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_end(iree_hal_command_buffer_t * command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280749"></a>

## iree_hal_command_buffer_begin_debug_group

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 804 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_begin_debug_group(iree_hal_command_buffer_t * command_buffer,iree_string_view_t label,iree_hal_label_color_t label_color,const iree_hal_label_location_t * location)
```

Комментарий исходника

```
Pushes a new debug group with the given |label|.
All commands between this and a mandatory matching call to
iree_hal_command_buffer_end_debug_group will be grouped together with the
given label. If a source location is available it can be provided via
|location| to allow mapping back into the source program that issued the
commands.

An optional RGBA color to show in the debug UI may be provided via
|label_color|; otherwise iree_hal_label_color_unspecified can be used to let
the debug tool choose.
```

<a id="sym-280750"></a>

## iree_hal_command_buffer_end_debug_group

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 810 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_end_debug_group(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Pops a debug group from the stack.
```

<a id="sym-280751"></a>

## iree_hal_command_buffer_execution_barrier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 816 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_execution_barrier(iree_hal_command_buffer_t * command_buffer,iree_hal_execution_stage_t source_stage_mask,iree_hal_execution_stage_t target_stage_mask,iree_hal_execution_barrier_flags_t flags,iree_host_size_t memory_barrier_count,const iree_hal_memory_barrier_t * memory_barriers,iree_host_size_t buffer_barrier_count,const iree_hal_buffer_barrier_t * buffer_barriers)
```

Комментарий исходника

```
Defines a memory dependency between commands recorded before and after the
barrier. One or more memory or buffer barriers can be specified to indicate
between which stages or buffers the dependencies exist.
```

<a id="sym-280752"></a>

## iree_hal_command_buffer_signal_event

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 831 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_signal_event(iree_hal_command_buffer_t * command_buffer,iree_hal_event_t * event,iree_hal_execution_stage_t source_stage_mask)
```

Комментарий исходника

```
Sets an event to the signaled state.
|source_stage_mask| specifies when the event is signaled.

Events are only valid within a single command buffer. Events can only be
used on non-transfer queues.
```

<a id="sym-280753"></a>

## iree_hal_command_buffer_reset_event

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 840 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_reset_event(iree_hal_command_buffer_t * command_buffer,iree_hal_event_t * event,iree_hal_execution_stage_t source_stage_mask)
```

Комментарий исходника

```
Resets an event to the non-signaled state.
|source_stage_mask| specifies when the event is unsignaled.

Events are only valid within a single command buffer. Events can only be
used on non-transfer queues.
```

<a id="sym-280754"></a>

## iree_hal_command_buffer_wait_events

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 854 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_wait_events(iree_hal_command_buffer_t * command_buffer,iree_host_size_t event_count,const iree_hal_event_t ** events,iree_hal_execution_stage_t source_stage_mask,iree_hal_execution_stage_t target_stage_mask,iree_host_size_t memory_barrier_count,const iree_hal_memory_barrier_t * memory_barriers,iree_host_size_t buffer_barrier_count,const iree_hal_buffer_barrier_t * buffer_barriers)
```

Комментарий исходника

```
Waits for one or more events to be signaled and defines a memory dependency
between the synchronization scope of the signal operations and the commands
following the wait.

|source_stage_mask| must include ExecutionStage::kHost for Event::Signal to
be visible.

Events are only valid within a single command buffer. Events remain
signaled even after waiting and must be reset to be reused. Events can only
be used on non-transfer queues.
```

<a id="sym-280755"></a>

## iree_hal_command_buffer_advise_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 867 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_advise_buffer(iree_hal_command_buffer_t * command_buffer,iree_hal_buffer_ref_t buffer_ref,iree_hal_memory_advise_flags_t flags,uint64_t arg0,uint64_t arg1)
```

Комментарий исходника

```
Advises the device about the usage of the given buffer.
The device may use this information to perform cache management or ignore it
entirely.
```

<a id="sym-280756"></a>

## iree_hal_command_buffer_fill_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 876 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_fill_buffer(iree_hal_command_buffer_t * command_buffer,iree_hal_buffer_ref_t target_ref,const void * pattern,iree_host_size_t pattern_length,iree_hal_fill_flags_t flags)
```

Комментарий исходника

```
Fills the target buffer with the given repeating value.
Expects that |pattern_length| is one of 1, 2, or 4 and that the offset and
length are aligned to the natural alignment of the value.
The target buffer must be compatible with the devices owned by this
device queue and be allocated with IREE_HAL_BUFFER_USAGE_TRANSFER.
```

<a id="sym-280757"></a>

## iree_hal_command_buffer_update_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 890 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_update_buffer(iree_hal_command_buffer_t * command_buffer,const void * source_buffer,iree_host_size_t source_offset,iree_hal_buffer_ref_t target_ref,iree_hal_update_flags_t flags)
```

Комментарий исходника

```
Updates a range of the given target buffer from the source host memory.
The source host memory is copied immediately into the command buffer and
occupies command buffer space. It is strongly recommended that large buffer
updates are performed via iree_hal_command_buffer_copy_buffer where there is
the possibility of a zero-copy path.
The |source_buffer| may be released by the caller immediately after this
call returns.
The |target_buffer| must be compatible with the devices owned by this
device queue and be allocated with IREE_HAL_BUFFER_USAGE_TRANSFER.
```

<a id="sym-280758"></a>

## iree_hal_command_buffer_copy_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 903 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_copy_buffer(iree_hal_command_buffer_t * command_buffer,iree_hal_buffer_ref_t source_ref,iree_hal_buffer_ref_t target_ref,iree_hal_copy_flags_t flags)
```

Комментарий исходника

```
Copies a range of one buffer to another.
Both buffers must be compatible with the devices owned by this device
queue and be allocated with IREE_HAL_BUFFER_USAGE_TRANSFER. Though the source
and target buffer may be the same the ranges must not overlap (as with
memcpy).

This can be used to perform device->host, host->device, and device->device
copies.
```

<a id="sym-280759"></a>

## iree_hal_command_buffer_collective

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 910 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_collective(iree_hal_command_buffer_t * command_buffer,iree_hal_channel_t * channel,iree_hal_collective_op_t op,uint32_t param,iree_hal_buffer_ref_t send_ref,iree_hal_buffer_ref_t recv_ref,iree_device_size_t element_count)
```

Комментарий исходника

```
Dispatches a collective operation defined by |op| using the given buffers.
|param| must be specified for operations that require a root/peer rank
identifier and is otherwise ignored.
```

<a id="sym-280760"></a>

## iree_hal_command_buffer_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 948 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_dispatch(iree_hal_command_buffer_t * command_buffer,iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_dispatch_config_t config,iree_const_byte_span_t constants,const iree_hal_buffer_ref_list_t bindings,iree_hal_dispatch_flags_t flags)
```

Комментарий исходника

```
Dispatches an execution request over a 3D grid of workgroups.
The request may execute overlapped with any other transfer operation or
dispatch made within the same barrier-defined sequence. The executable
specified must be registered for use with the device driver owning the
queue it is scheduled on.

The provided constant data and binding list will be recorded into the command
buffer and need not remain live beyond the call. If binding buffers are
specified directly they will be retained by the command buffer until it is
destroyed and otherwise substituted with binding table values provided during
submission.

By default the IREE HAL ABI is used to pass |constants| and |bindings| to the
target function. If IREE_HAL_DISPATCH_FLAG_CUSTOM_DIRECT_ARGUMENTS is set
then the |bindings| are ignored and |constants| are passed directly to the
dispatch function without modification. When
IREE_HAL_DISPATCH_FLAG_STATIC_INDIRECT_ARGUMENTS or
IREE_HAL_DISPATCH_FLAG_DYNAMIC_INDIRECT_ARGUMENTS are specified |constants|
are ignored and |bindings| must be a single binding referencing the argument
data that is fetched from device visible memory. Targets may have specific
requirements on alignment and padding. Only the argument buffer will be
retained and any buffer references inside the arguments are not tracked. The
argument buffer must have been allocated with
IREE_HAL_BUFFER_USAGE_DISPATCH_INDIRECT_PARAMETERS and be of
IREE_HAL_MEMORY_TYPE_DEVICE_VISIBLE.

Fails if the queue does not support dispatch operations or
IREE_HAL_COMMAND_CATEGORY_DISPATCH was not set.

May fail during recording if validation is enabled and the dispatch
configuration is not supported by the device or exported entry point. Some
implementations cannot verify statically and may fail asynchronously during
execution.
```

<a id="sym-280761"></a>

## iree_hal_command_buffer_validate_submission

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 963 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_command_buffer_validate_submission(iree_hal_command_buffer_t * command_buffer,iree_hal_buffer_binding_table_t binding_table)
```

Комментарий исходника

```
Validates that all bindings in the provided |binding_table| match the
requirements of |command_buffer| as recorded. If the command buffer does not
use any indirect bindings the table will be ignored. If more bindings than
are used by the command buffer are provided they will be ignored.
```

<a id="sym-280762"></a>

## iree_hal_create_transfer_command_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1023 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_create_transfer_command_buffer(iree_hal_device_t * device,iree_hal_command_buffer_mode_t mode,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t transfer_count,const iree_hal_transfer_command_t * transfer_commands,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Builds a command buffer containing a recording of all |transfer_commands|.
All buffers must be compatible with |device| and ranges must not overlap
(same as with memcpy). All commands are executed concurrently with no
barriers. The provided commands and any referenced data needs only remain
live during recording, while all referenced buffers must be kept valid by
the caller until the command buffer has completed execution.

This is just a utility to make it easier to quickly construct batches of
transfer operations. If more control is required then record the command
buffer as normal.
```

<a id="sym-280763"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1036 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * begin)
```

Реализация для этой записи пока не установлена.

<a id="sym-280764"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1037 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-280765"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1039 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * begin_debug_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-280766"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1043 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * end_debug_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-280767"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1046 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * execution_barrier)
```

Реализация для этой записи пока не установлена.

<a id="sym-280768"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1056 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * signal_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-280769"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1060 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * reset_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-280770"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1064 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * wait_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-280771"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1074 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * advise_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280772"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1079 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * fill_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280773"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1084 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * update_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280774"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1089 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * copy_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280775"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1094 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * collective)
```

Реализация для этой записи пока не установлена.

<a id="sym-280776"></a>

## iree_hal_command_buffer_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1100 · prototype

```
iree_hal_command_buffer_vtable_t::iree_status_t(IREE_API_PTR * dispatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-280777"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1107 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_command_buffer_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-280778"></a>

## iree_hal_command_buffer_validation_state_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1121 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_command_buffer_validation_state_size(iree_hal_command_buffer_mode_t mode,iree_host_size_t binding_capacity)
```

Комментарий исходника

```
Returns the total size of the additional command buffer storage required for
validating the command buffer. Returns 0 if no validation state is required.
```

<a id="sym-280779"></a>

## iree_hal_command_buffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1124 · prototype

```
IREE_API_EXPORT void iree_hal_command_buffer_initialize(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,void * validation_state,const iree_hal_command_buffer_vtable_t * vtable,iree_hal_command_buffer_t * command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280780"></a>

## iree_hal_command_buffer_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer.h, строка 1131 · prototype

```
IREE_API_EXPORT void iree_hal_command_buffer_destroy(iree_hal_command_buffer_t * command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280781"></a>

## iree_hal_command_buffer_initialize_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 47 · prototype

```
void iree_hal_command_buffer_initialize_validation(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * out_validation_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-280782"></a>

## iree_hal_command_buffer_begin_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 52 · prototype

```
iree_status_t iree_hal_command_buffer_begin_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-280783"></a>

## iree_hal_command_buffer_end_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 56 · prototype

```
iree_status_t iree_hal_command_buffer_end_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-280784"></a>

## iree_hal_command_buffer_begin_debug_group_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 60 · prototype

```
iree_status_t iree_hal_command_buffer_begin_debug_group_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_string_view_t label,iree_hal_label_color_t label_color,const iree_hal_label_location_t * location)
```

Реализация для этой записи пока не установлена.

<a id="sym-280785"></a>

## iree_hal_command_buffer_end_debug_group_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 66 · prototype

```
iree_status_t iree_hal_command_buffer_end_debug_group_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-280786"></a>

## iree_hal_command_buffer_execution_barrier_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 70 · prototype

```
iree_status_t iree_hal_command_buffer_execution_barrier_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_execution_stage_t source_stage_mask,iree_hal_execution_stage_t target_stage_mask,iree_hal_execution_barrier_flags_t flags,iree_host_size_t memory_barrier_count,const iree_hal_memory_barrier_t * memory_barriers,iree_host_size_t buffer_barrier_count,const iree_hal_buffer_barrier_t * buffer_barriers)
```

Реализация для этой записи пока не установлена.

<a id="sym-280787"></a>

## iree_hal_command_buffer_signal_event_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 81 · prototype

```
iree_status_t iree_hal_command_buffer_signal_event_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_event_t * event,iree_hal_execution_stage_t source_stage_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-280788"></a>

## iree_hal_command_buffer_reset_event_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 86 · prototype

```
iree_status_t iree_hal_command_buffer_reset_event_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_event_t * event,iree_hal_execution_stage_t source_stage_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-280789"></a>

## iree_hal_command_buffer_wait_events_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 91 · prototype

```
iree_status_t iree_hal_command_buffer_wait_events_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_host_size_t event_count,const iree_hal_event_t ** events,iree_hal_execution_stage_t source_stage_mask,iree_hal_execution_stage_t target_stage_mask,iree_host_size_t memory_barrier_count,const iree_hal_memory_barrier_t * memory_barriers,iree_host_size_t buffer_barrier_count,const iree_hal_buffer_barrier_t * buffer_barriers)
```

Реализация для этой записи пока не установлена.

<a id="sym-280790"></a>

## iree_hal_command_buffer_advise_buffer_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 102 · prototype

```
iree_status_t iree_hal_command_buffer_advise_buffer_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_buffer_ref_t buffer_ref,iree_hal_memory_advise_flags_t flags,uint64_t arg0,uint64_t arg1)
```

Реализация для этой записи пока не установлена.

<a id="sym-280791"></a>

## iree_hal_command_buffer_fill_buffer_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 108 · prototype

```
iree_status_t iree_hal_command_buffer_fill_buffer_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_buffer_ref_t target_ref,const void * pattern,iree_host_size_t pattern_length,iree_hal_fill_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-280792"></a>

## iree_hal_command_buffer_update_buffer_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 114 · prototype

```
iree_status_t iree_hal_command_buffer_update_buffer_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,const void * source_buffer,iree_host_size_t source_offset,iree_hal_buffer_ref_t target_ref,iree_hal_update_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-280793"></a>

## iree_hal_command_buffer_copy_buffer_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 120 · prototype

```
iree_status_t iree_hal_command_buffer_copy_buffer_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_buffer_ref_t source_ref,iree_hal_buffer_ref_t target_ref,iree_hal_copy_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-280794"></a>

## iree_hal_command_buffer_collective_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 126 · prototype

```
iree_status_t iree_hal_command_buffer_collective_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_channel_t * channel,iree_hal_collective_op_t op,uint32_t param,iree_hal_buffer_ref_t send_ref,iree_hal_buffer_ref_t recv_ref,iree_device_size_t element_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-280795"></a>

## iree_hal_command_buffer_dispatch_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 133 · prototype

```
iree_status_t iree_hal_command_buffer_dispatch_validation(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_dispatch_config_t config,iree_const_byte_span_t constants,iree_hal_buffer_ref_list_t bindings,iree_hal_dispatch_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-280796"></a>

## iree_hal_command_buffer_submission_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 141 · prototype

```
iree_status_t iree_hal_command_buffer_submission_validation(iree_hal_command_buffer_t * command_buffer,const iree_hal_command_buffer_validation_state_t * validation_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-280797"></a>

## iree_hal_command_buffer_binding_table_validation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/command_buffer_validation.h, строка 145 · prototype

```
iree_status_t iree_hal_command_buffer_binding_table_validation(iree_hal_command_buffer_t * command_buffer,const iree_hal_command_buffer_validation_state_t * validation_state,iree_hal_buffer_binding_table_t binding_table)
```

Реализация для этой записи пока не установлена.

<a id="sym-280798"></a>

## iree::hal::cts::BackendName::operator ()

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 150 · function

```
std::string iree::hal::cts::BackendName::operator ()(const::testing::TestParamInfo<BackendInfo> & info) const
```

AST · строки 150–153

```
152 Возвращает info.param.name
```

<a id="sym-280799"></a>

## iree::hal::cts::PrintTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 158 · function

```
void iree::hal::cts::PrintTo(const BackendInfo & info,std::ostream * os)
```

AST · строки 158–160

```
159 Операция — *os << info.name
```

<a id="sym-280800"></a>

## iree::hal::cts::CtsRegistry::RegisterSuite

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 212 · prototype

```
void iree::hal::cts::CtsRegistry::RegisterSuite(TestSuiteInfo info)
```

Комментарий исходника

```
Register a test suite. Called by CTS_REGISTER_TEST_SUITE macro.
```

<a id="sym-280801"></a>

## iree::hal::cts::CtsRegistry::RegisterBackend

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 215 · prototype

```
void iree::hal::cts::CtsRegistry::RegisterBackend(BackendConfig config)
```

Комментарий исходника

```
Register a backend configuration. Called by backend factory files.
```

<a id="sym-280802"></a>

## iree::hal::cts::CtsRegistry::RegisterExecutableFormat

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 222 · prototype

```
void iree::hal::cts::CtsRegistry::RegisterExecutableFormat(const char * backend_name,ExecutableFormat format)
```

Комментарий исходника

```
Register an executable format for an already-registered (or
not-yet-registered) backend. Formats are stored in a pending list and
merged into their backends at InstantiateAll() time, so static init
ordering between RegisterBackend() and RegisterExecutableFormat() does
not matter.
```

<a id="sym-280803"></a>

## iree::hal::cts::CtsRegistry::InstantiateAll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 230 · prototype

```
void iree::hal::cts::CtsRegistry::InstantiateAll()
```

Комментарий исходника

```
Instantiate all suites × all backends, respecting tag filters.
```

<a id="sym-280804"></a>

## iree::hal::cts::CtsRegistry::Instantiate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 233 · prototype

```
void iree::hal::cts::CtsRegistry::Instantiate(const char * suite_name,const char * backend_name)
```

Комментарий исходника

```
Instantiate specific suite for specific backend (for debugging).
```

<a id="sym-280805"></a>

## iree::hal::cts::CtsRegistry::ListSuites

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 239 · prototype

```
std::vector<std::string> iree::hal::cts::CtsRegistry::ListSuites()
```

Реализация для этой записи пока не установлена.

<a id="sym-280806"></a>

## iree::hal::cts::CtsRegistry::ListBackends

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 240 · prototype

```
std::vector<std::string> iree::hal::cts::CtsRegistry::ListBackends()
```

Реализация для этой записи пока не установлена.

<a id="sym-280807"></a>

## iree::hal::cts::CtsRegistry::TagsMatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 244 · prototype

```
bool iree::hal::cts::CtsRegistry::TagsMatch(const BackendConfig & backend,const std::vector<std::string> & required,const std::vector<std::string> & excluded)
```

Комментарий исходника

```
Check if backend has all required tags and none of the excluded tags.
```

<a id="sym-280808"></a>

## iree::hal::cts::internal::GetBackendName

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/registry.h, строка 256 · function

```
std::string iree::hal::cts::internal::GetBackendName(const::testing::TestParamInfo<BackendInfo> & info)
```

AST · строки 256–259

```
258 Возвращает BackendName()(info)
```

<a id="sym-280809"></a>

## iree::hal::cts::GetBackendCache

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 53 · function

```
std::map<std::string,CachedBackendResources> & iree::hal::cts::GetBackendCache()
```

Границы Ctags · строки 53–56

```
54 Объявляет — static std::map<std::string, CachedBackendResources> cache;
55 Возвращает cache
```

<a id="sym-280810"></a>

## iree::hal::cts::CtsBackendCacheEnvironment::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 62 · function

```
void iree::hal::cts::CtsBackendCacheEnvironment::TearDown()
```

AST · строки 62–72

```
63 Перебор — for (auto& [name, resources] : GetBackendCache())
64   Вызывает iree_hal_allocator_release(resources.allocator)
65   Вызывает iree_hal_device_release(resources.device)
68   Вызывает iree_hal_device_group_release(resources.device_group)
69   Вызывает iree_hal_driver_release(resources.driver)
71 Вызывает GetBackendCache().clear()
```

<a id="sym-280811"></a>

## iree::hal::cts::CtsTestBase::SetUp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 80 · function

```
void iree::hal::cts::CtsTestBase::SetUp()
```

AST · строки 80–153

```
81 Объявляет — const BackendInfo& backend = this->GetParam();
82 Объявляет — std::string test_identity = ExtractTestIdentity();
85 Перебор — for (const auto& entry : backend.unsupported_tests)
86   Объявляет — iree_string_view_t pattern = iree_make_cstring_view(entry.pattern.c_str());
88   Объявляет — iree_string_view_t value = iree_make_cstring_view(test_identity.c_str());
89   Если (iree_string_view_match_pattern(value, pattern))
90     Операция — GTEST_SKIP() << "Unsupported on '" << backend.name << "': " << entry.reason
92     Завершает вызов без значения
97 Перебор — for (const auto& entry : backend.expected_failures)
98   Объявляет — iree_string_view_t pattern = iree_make_cstring_view(entry.pattern.c_str());
100   Объявляет — iree_string_view_t value = iree_make_cstring_view(test_identity.c_str());
101   Если (iree_string_view_match_pattern(value, pattern))
102     Если (VerifyXfailsEnabled())
104       Записывает в xfail_active_ значение true
105       Записывает в xfail_identity_ значение test_identity
106       Записывает в xfail_reason_ значение entry.reason
107       Выходит из ближайшего цикла или switch — break;
109     Операция — GTEST_SKIP() << "Expected failure (xfail) on '" << backend.name << "': " << entry.reason
111     Завершает вызов без значения
119 Объявляет — auto& cached = GetBackendCache()[backend.name];
120 Если (!cached.device && !cached.unavailable)
121   Объявляет — iree_hal_driver_t* driver = nullptr;
122   Объявляет — iree_hal_device_t* device = nullptr;
123   Объявляет — iree_status_t status = backend.factory(&driver, &device);
124   Если (iree_status_is_unavailable(status))
125     Вызывает iree_status_ignore(status)
126     Записывает в cached.unavailable значение true
127   Иначе
128     Вызывает IREE_ASSERT_OK(status)
129     Записывает в cached.driver значение driver
130     Записывает в cached.device значение device
131     Вызывает IREE_ASSERT_OK(iree_hal_device_group_create_from_device( device, iree_allocator_system(), &cached.device_group))
133     Записывает в cached.allocator значение iree_hal_device_allocator(device)
134     Вызывает iree_hal_allocator_retain(cached.allocator)
137 Если (cached.unavailable)
138   Операция — GTEST_SKIP() << "Backend '" << backend.name << "' unavailable on this system"
140   Завершает вызов без значения
145 Записывает в driver_ значение cached.driver
146 Вызывает iree_hal_driver_retain(driver_)
147 Записывает в device_group_ значение cached.device_group
148 Вызывает iree_hal_device_group_retain(device_group_)
149 Записывает в device_ значение cached.device
150 Вызывает iree_hal_device_retain(device_)
151 Записывает в device_allocator_ значение cached.allocator
152 Вызывает iree_hal_allocator_retain(device_allocator_)
```

<a id="sym-280812"></a>

## iree::hal::cts::CtsTestBase::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 155 · function

```
void iree::hal::cts::CtsTestBase::TearDown()
```

AST · строки 155–175

```
158 Если (xfail_active_ && !this->HasFailure() && !this->IsSkipped())
159   Операция — ADD_FAILURE() << "XPASS: '" << xfail_identity_ << "' was expected to fail but passed. Remove the xfail " << "entry: " << xfail_reason_
163 Записывает в xfail_active_ значение false
167 Вызывает iree_hal_allocator_release(device_allocator_)
168 Записывает в device_allocator_ значение nullptr
169 Вызывает iree_hal_device_release(device_)
170 Записывает в device_ значение nullptr
171 Вызывает iree_hal_device_group_release(device_group_)
172 Записывает в device_group_ значение nullptr
173 Вызывает iree_hal_driver_release(driver_)
174 Записывает в driver_ значение nullptr
```

<a id="sym-280813"></a>

## iree::hal::cts::CtsTestBase::recording_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 180 · function

```
RecordingMode iree::hal::cts::CtsTestBase::recording_mode() const
```

AST · строки 180–182

```
181 Возвращает this->GetParam().recording_mode
```

<a id="sym-280814"></a>

## iree::hal::cts::CtsTestBase::executable_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 186 · function

```
const char * iree::hal::cts::CtsTestBase::executable_format() const
```

AST · строки 186–188

```
187 Возвращает this->GetParam().executable_format
```

<a id="sym-280815"></a>

## iree::hal::cts::CtsTestBase::executable_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 193 · function

```
iree_const_byte_span_t iree::hal::cts::CtsTestBase::executable_data(iree_string_view_t file_name) const
```

AST · строки 193–197

```
194 Объявляет — ExecutableDataFn data_fn = this->GetParam().executable_data;
195 Если (!data_fn)
195   Возвращает iree_const_byte_span_empty()
196 Возвращает data_fn(file_name)
```

<a id="sym-280816"></a>

## iree::hal::cts::CtsTestBase::CreateUninitializedDeviceBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 203 · function

```
void iree::hal::cts::CtsTestBase::CreateUninitializedDeviceBuffer(iree_device_size_t buffer_size,iree_hal_buffer_t ** out_buffer)
```

AST · строки 203–214

```
205 Объявляет — iree_hal_buffer_params_t params = {0};
206 Записывает в params.type значение IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL | IREE_HAL_MEMORY_TYPE_HOST_VISIBLE
208 Записывает в params.usage значение IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE | IREE_HAL_BUFFER_USAGE_TRANSFER
210 Объявляет — iree_hal_buffer_t* buffer = nullptr;
211 Вызывает IREE_ASSERT_OK(iree_hal_allocator_allocate_buffer(device_allocator_, params, buffer_size, &buffer))
213 Записывает в *out_buffer значение buffer
```

<a id="sym-280817"></a>

## iree::hal::cts::CtsTestBase::CreateZeroedDeviceBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 216 · function

```
void iree::hal::cts::CtsTestBase::CreateZeroedDeviceBuffer(iree_device_size_t buffer_size,iree_hal_buffer_t ** out_buffer)
```

AST · строки 216–229

```
218 Объявляет — iree_hal_buffer_params_t params = {0};
219 Записывает в params.type значение IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL | IREE_HAL_MEMORY_TYPE_HOST_VISIBLE
221 Записывает в params.usage значение IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE | IREE_HAL_BUFFER_USAGE_TRANSFER | IREE_HAL_BUFFER_USAGE_MAPPING
224 Объявляет — iree_hal_buffer_t* buffer = nullptr;
225 Вызывает IREE_ASSERT_OK(iree_hal_allocator_allocate_buffer(device_allocator_, params, buffer_size, &buffer))
227 Вызывает IREE_ASSERT_OK(iree_hal_buffer_map_zero(buffer, 0, IREE_HAL_WHOLE_BUFFER))
228 Записывает в *out_buffer значение buffer
```

<a id="sym-280818"></a>

## iree::hal::cts::CtsTestBase::CreateDeviceBufferWithData

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 231 · function

```
void iree::hal::cts::CtsTestBase::CreateDeviceBufferWithData(const void * source_data,iree_device_size_t buffer_size,iree_hal_buffer_t ** out_buffer)
```

AST · строки 231–246

```
234 Объявляет — iree_hal_buffer_params_t params = {0};
235 Записывает в params.type значение IREE_HAL_MEMORY_TYPE_DEVICE_LOCAL | IREE_HAL_MEMORY_TYPE_HOST_VISIBLE
237 Записывает в params.usage значение IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE | IREE_HAL_BUFFER_USAGE_TRANSFER
239 Объявляет — iree_hal_buffer_t* buffer = nullptr;
240 Вызывает IREE_ASSERT_OK(iree_hal_allocator_allocate_buffer(device_allocator_, params, buffer_size, &buffer))
242 Вызывает IREE_ASSERT_OK(iree_hal_device_transfer_h2d( device_, source_data, buffer, /*target_offset=*/0, buffer_size, IREE_HAL_TRANSFER_BUFFER_FLAG_DEFAULT, iree_infinite_timeout()))
245 Записывает в *out_buffer значение buffer
```

<a id="sym-280819"></a>

## iree::hal::cts::CtsTestBase::CreateFilledDeviceBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 249 · function

```
void iree::hal::cts::CtsTestBase::CreateFilledDeviceBuffer(iree_device_size_t buffer_size,PatternType pattern,iree_hal_buffer_t ** out_buffer)
```

AST · строки 249–264

```
252 Объявляет — iree_hal_buffer_params_t params = {0};
253 Записывает в params.type значение IREE_HAL_MEMORY_TYPE_OPTIMAL_FOR_DEVICE | IREE_HAL_MEMORY_TYPE_HOST_VISIBLE
255 Записывает в params.usage значение IREE_HAL_BUFFER_USAGE_DISPATCH_STORAGE | IREE_HAL_BUFFER_USAGE_TRANSFER | IREE_HAL_BUFFER_USAGE_MAPPING
258 Объявляет — iree_hal_buffer_t* buffer = nullptr;
259 Вызывает IREE_ASSERT_OK(iree_hal_allocator_allocate_buffer(device_allocator_, params, buffer_size, &buffer))
261 Вызывает IREE_ASSERT_OK(iree_hal_buffer_map_fill(buffer, 0, IREE_HAL_WHOLE_BUFFER, &pattern, sizeof(pattern)))
263 Записывает в *out_buffer значение buffer
```

<a id="sym-280820"></a>

## iree::hal::cts::CtsTestBase::SubmitCommandBufferAndWait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 271 · function

```
iree_status_t iree::hal::cts::CtsTestBase::SubmitCommandBufferAndWait(iree_hal_command_buffer_t * command_buffer,iree_hal_buffer_binding_table_t binding_table=iree_hal_buffer_binding_table_empty ())
```

AST · строки 271–300

```
275 Объявляет — iree_hal_semaphore_list_t wait_semaphores = iree_hal_semaphore_list_empty();
277 Объявляет — iree_hal_semaphore_t* signal_semaphore = nullptr;
278 Вызывает IREE_RETURN_IF_ERROR(iree_hal_semaphore_create( device_, IREE_HAL_QUEUE_AFFINITY_ANY, 0ull, IREE_HAL_SEMAPHORE_FLAG_DEFAULT, &signal_semaphore))
281 Объявляет — uint64_t target_payload_value = 1ull;
282 Объявляет — iree_hal_semaphore_list_t signal_semaphores = { /*count=*/1, /*semaphores=*/&signal_semaphore, /*payload_values=*/&target_payload_value, };
288 Объявляет — iree_status_t status = iree_hal_device_queue_execute( device_, IREE_HAL_QUEUE_AFFINITY_ANY, wait_semaphores, signal_semaphores, command_buffer, binding_table, IREE_HAL_EXECUTE_FLAG_NONE);
292 Если (iree_status_is_ok(status))
293   Записывает в status значение iree_hal_semaphore_wait(signal_semaphore, target_payload_value, iree_infinite_timeout(), IREE_HAL_WAIT_FLAG_DEFAULT)
298 Вызывает iree_hal_semaphore_release(signal_semaphore)
299 Возвращает status
```

<a id="sym-280821"></a>

## iree::hal::cts::CtsTestBase::CreateEmptyCommandBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 307 · function

```
iree_hal_command_buffer_t * iree::hal::cts::CtsTestBase::CreateEmptyCommandBuffer(iree_host_size_t binding_capacity=0)
```

AST · строки 307–317

```
309 Объявляет — iree_hal_command_buffer_t* command_buffer = nullptr;
310 Вызывает IREE_EXPECT_OK(iree_hal_command_buffer_create( device_, IREE_HAL_COMMAND_BUFFER_MODE_ONE_SHOT, IREE_HAL_COMMAND_CATEGORY_DISPATCH, IREE_HAL_QUEUE_AFFINITY_ANY, binding_capacity, &command_buffer))
314 Вызывает IREE_EXPECT_OK(iree_hal_command_buffer_begin(command_buffer))
315 Вызывает IREE_EXPECT_OK(iree_hal_command_buffer_end(command_buffer))
316 Возвращает command_buffer
```

<a id="sym-280822"></a>

## iree::hal::cts::CtsTestBase::CreateSemaphore

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 319 · function

```
iree_hal_semaphore_t * iree::hal::cts::CtsTestBase::CreateSemaphore()
```

AST · строки 319–325

```
320 Объявляет — iree_hal_semaphore_t* semaphore = nullptr;
321 Вызывает IREE_EXPECT_OK( iree_hal_semaphore_create(device_, IREE_HAL_QUEUE_AFFINITY_ANY, 0ull, IREE_HAL_SEMAPHORE_FLAG_DEFAULT, &semaphore))
324 Возвращает semaphore
```

<a id="sym-280823"></a>

## iree::hal::cts::CtsTestBase::CheckSemaphoreValue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 327 · function

```
void iree::hal::cts::CtsTestBase::CheckSemaphoreValue(iree_hal_semaphore_t * semaphore,uint64_t expected_value)
```

AST · строки 327–332

```
329 Объявляет — uint64_t value;
330 Вызывает IREE_EXPECT_OK(iree_hal_semaphore_query(semaphore, &value))
331 Вызывает EXPECT_EQ(expected_value, value)
```

<a id="sym-280824"></a>

## iree::hal::cts::CtsTestBase::ExtractTestIdentity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 348 · function

```
std::string iree::hal::cts::CtsTestBase::ExtractTestIdentity()
```

AST · строки 348–367

```
349 Объявляет — const ::testing::TestInfo* test_info = ::testing::UnitTest::GetInstance()->current_test_info();
351 Объявляет — std::string suite_name = test_info->test_suite_name();
352 Объявляет — std::string test_name = test_info->name();
355 Объявляет — auto slash_pos = suite_name.find('/');
356 Если (slash_pos != std::string::npos)
357   Записывает в suite_name значение suite_name.substr(slash_pos + 1)
361 Записывает в slash_pos значение test_name.find('/')
362 Если (slash_pos != std::string::npos)
363   Записывает в test_name значение test_name.substr(0, slash_pos)
366 Возвращает suite_name + "." + test_name
```

<a id="sym-280825"></a>

## iree::hal::cts::CtsTestBase::VerifyXfailsEnabled

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/cts/util/test_base.h, строка 371 · function

```
bool iree::hal::cts::CtsTestBase::VerifyXfailsEnabled()
```

AST · строки 371–374

```
372 Объявляет — const char* value = std::getenv("IREE_CTS_VERIFY_XFAILS");
373 Возвращает value && std::string(value) == "1"
```

<a id="sym-280826"></a>

## iree_hal_make_host_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 230 · function

```
iree_hal_host_call_t iree_hal_make_host_call(iree_hal_host_call_fn_t fn,void * user_data)
```

AST · строки 230–234

```
232 Объявляет — iree_hal_host_call_t call = {fn, user_data};
233 Возвращает call
```

<a id="sym-280827"></a>

## iree_hal_device_topology_query_edge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 358 · function

```
iree_hal_topology_edge_t iree_hal_device_topology_query_edge(const iree_hal_device_topology_info_t * src_info,const iree_hal_device_topology_info_t * dst_info)
```

AST · строки 358–366

```
361 Если (!src_info->topology || src_info->topology != dst_info->topology)
362   Возвращает iree_hal_topology_edge_empty()
364 Возвращает iree_hal_topology_query_edge( src_info->topology, src_info->topology_index, dst_info->topology_index)
```

<a id="sym-280828"></a>

## iree_hal_device_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 375 · prototype

```
IREE_API_EXPORT void iree_hal_device_retain(iree_hal_device_t * device)
```

Комментарий исходника

```
Retains the given |device| for the caller.
```

<a id="sym-280829"></a>

## iree_hal_device_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 378 · prototype

```
IREE_API_EXPORT void iree_hal_device_release(iree_hal_device_t * device)
```

Комментарий исходника

```
Releases the given |device| from the caller.
```

<a id="sym-280830"></a>

## iree_hal_device_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 384 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_device_id(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280831"></a>

## iree_hal_device_host_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 388 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_hal_device_host_allocator(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280832"></a>

## iree_hal_device_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 392 · prototype

```
IREE_API_EXPORT iree_hal_allocator_t * iree_hal_device_allocator(iree_hal_device_t * device)
```

Комментарий исходника

```
Returns a reference to the allocator of the device that can be used for
allocating buffers.
```

<a id="sym-280833"></a>

## iree_hal_device_replace_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 416 · prototype

```
IREE_API_EXPORT void iree_hal_device_replace_allocator(iree_hal_device_t * device,iree_hal_allocator_t * new_allocator)
```

Комментарий исходника

```
Replaces the default device memory allocator.
The |new_allocator| will be retained for the lifetime of the device or until
the allocator is replaced again. The common usage pattern is to shim the
default allocator with a wrapper:
// Retain the existing allocator in the new wrapper.
wrap_allocator(iree_hal_device_allocator(device), &new_allocator);
// Update the device to use the wrapper for allocations.
iree_hal_device_replace_allocator(device, new_allocator);

WARNING: this is not thread-safe and must only be performed when the device
is idle and all buffers that may have been allocated from the existing
allocator have been released. In general the only safe time to call this is
immediately after device creation and before any buffers have been allocated.
Beware: there are no internal checks for this condition!

TODO(benvanik): remove this method and instead allow allocators to be
composed without the safety caveats. This may take the form of unbound
allocators that the device can inject the base allocator into. Another
approach would be to replace the singular allocator with queue-specific pools
and make the user register those pools explicitly with the implementation
they desire.
```

<a id="sym-280834"></a>

## iree_hal_device_replace_channel_provider

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 428 · prototype

```
IREE_API_EXPORT void iree_hal_device_replace_channel_provider(iree_hal_device_t * device,iree_hal_channel_provider_t * new_provider)
```

Комментарий исходника

```
Replaces the current collective channel provider.
The |new_provider| will be retained for the lifetime of the device or until
the provider is replaced again.

WARNING: this is not thread-safe and must only be performed when the device
is idle and all channels that may have been created from the existing
provider have been released. In general the only safe time to call this is
immediately after device creation and before any channels have been created.
Beware: there are no internal checks for this condition!
```

<a id="sym-280835"></a>

## iree_hal_device_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 435 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_trim(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280836"></a>

## iree_hal_device_query_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 456 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_query_i64(iree_hal_device_t * device,iree_string_view_t category,iree_string_view_t key,int64_t * out_value)
```

Комментарий исходника

```
Queries a configuration value as an int64_t.
The |category| and |key| will be provided to the device driver to interpret
in a device-specific way and if recognized the value will be converted to an
int64_t and returned in |out_value|. Fails if the value represented by the
key is not convertible.

This is roughly equivalent to the `sysconf` linux syscall
(https://man7.org/linux/man-pages/man3/sysconf.3.html) in that the exact
set of categories and keys available and their interpretation is
target-dependent.

Well-known queries (category :: key):
hal.device.id :: some-pattern-*
hal.device.feature :: some-pattern-*
hal.device.architecture :: some-pattern-*
hal.executable.format :: some-pattern-*

Returned values must remain the same for the lifetime of the device as
callers may cache them to avoid redundant calls.
```

<a id="sym-280837"></a>

## iree_hal_device_query_capabilities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 464 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_query_capabilities(iree_hal_device_t * device,iree_hal_device_capabilities_t * out_capabilities)
```

Комментарий исходника

```
Queries device capabilities for topology construction.
Returns all information needed for cross-driver edge building.
If the device doesn't support topology queries, returns OK with zeroed
struct.
```

<a id="sym-280838"></a>

## iree_hal_device_topology_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 472 · prototype

```
IREE_API_EXPORT const iree_hal_device_topology_info_t * iree_hal_device_topology_info(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280839"></a>

## iree_hal_device_refine_topology_edge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 478 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_refine_topology_edge(iree_hal_device_t * src_device,iree_hal_device_t * dst_device,iree_hal_topology_edge_t * edge)
```

Комментарий исходника

```
Refines a topology edge from |src_device| to |dst_device|.
This is called ONLY for same-driver device pairs during topology
construction. If the device doesn't support refinement, returns OK without
modification.
```

<a id="sym-280840"></a>

## iree_hal_device_assign_topology_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 487 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_assign_topology_info(iree_hal_device_t * device,const iree_hal_device_topology_info_t * topology_info)
```

Комментарий исходника

```
Assigns topology information to |device| after device group construction.
Called exactly once during device group creation. The |topology_info|
struct is copied into the device's internal storage. The topology pointer
within |topology_info| must remain valid for the lifetime of the device
(ensured by the device group retaining all its devices).
```

<a id="sym-280841"></a>

## iree_hal_device_query_semaphore_compatibility

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 493 · prototype

```
IREE_API_EXPORT iree_hal_semaphore_compatibility_t iree_hal_device_query_semaphore_compatibility(iree_hal_device_t * device,iree_hal_semaphore_t * semaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-280842"></a>

## iree_hal_device_queue_alloca

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 512 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_alloca(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_allocator_pool_t pool,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_hal_alloca_flags_t flags,iree_hal_buffer_t ** IREE_RESTRICT out_buffer)
```

Комментарий исходника

```
Reserves and returns a device-local queue-ordered transient buffer.
The allocation will not be committed until the entire |wait_semaphore_list|
has been reached. Once the storage is available for use the
|signal_semaphore_list| will be signaled. The contents of the buffer are
undefined until signaled even if all waits have been resolved and callers
must always wait for the signal.

For optimal performance and minimal memory consumption the returned buffer
should be deallocated using iree_hal_device_queue_dealloca as soon as
possible. It's still safe to synchronously release the buffer but the
lifetime will then be controlled by all potential retainers.

Usage:
iree_hal_device_queue_alloca(wait(0), signal(1), &buffer);
iree_hal_device_queue_execute(wait(1), signal(2), commands...);
iree_hal_device_queue_dealloca(wait(2), signal(3), buffer);
```

<a id="sym-280843"></a>

## iree_hal_device_queue_dealloca

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 532 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_dealloca(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * buffer,iree_hal_dealloca_flags_t flags)
```

Комментарий исходника

```
Deallocates a queue-ordered transient buffer.
The deallocation will not be made until the entire |wait_semaphore_list| has
been reached. Once the storage is available for reuse the
|signal_semaphore_list| will be signaled. After all waits have been resolved
the contents of the buffer are immediately undefined even if the signal has
not yet occurred. If the buffer was not allocated asynchronously a barrier
will be inserted to preserve fence timelines.

Deallocations will only be queue-ordered if the |buffer| was originally
allocated with iree_hal_device_queue_alloca. Any synchronous allocations will
be ignored and deallocated when the |buffer| has been released but a queue
barrier will be inserted to preserve the timeline.
```

<a id="sym-280844"></a>

## iree_hal_device_queue_fill

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 546 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_fill(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,const void * pattern,iree_host_size_t pattern_length,iree_hal_fill_flags_t flags)
```

Комментарий исходника

```
Enqueues a single queue-ordered fill operation.
The |target_buffer| must be visible to the device queue performing the fill.

WARNING: individual fills have a high overhead and batching should be
performed by the caller instead of calling this multiple times. The
iree_hal_create_transfer_command_buffer utility makes it easy to create
batches of transfer operations (fill, update, copy) and is only a few lines
more code.
```

<a id="sym-280845"></a>

## iree_hal_device_queue_update

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 568 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_update(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,const void * source_buffer,iree_host_size_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,iree_hal_update_flags_t flags)
```

Комментарий исходника

```
Enqueues a single queue-ordered buffer update operation.
The provided |source_buffer| will be captured and need not remain live or
unchanged while the operation is queued. The |target_buffer| must be visible
to the device queue performing the update.

Some implementations may have limits on the size of the update or may perform
poorly if the size is larger than an implementation-defined limit. Updates
should be kept as small and infrequent as possible.

WARNING: individual copies have a high overhead and batching should be
performed by the caller instead of calling this multiple times. The
iree_hal_create_transfer_command_buffer utility makes it easy to create
batches of transfer operations (fill, update, copy) and is only a few lines
more code.
```

<a id="sym-280846"></a>

## iree_hal_device_queue_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 585 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_copy(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,iree_hal_copy_flags_t flags)
```

Комментарий исходника

```
Enqueues a single queue-ordered copy operation.
The |source_buffer| and |target_buffer| must both be visible to the device
queue performing the copy.

WARNING: individual copies have a high overhead and batching should be
performed by the caller instead of calling this multiple times. The
iree_hal_create_transfer_command_buffer utility makes it easy to create
batches of transfer operations (fill, update, copy) and is only a few lines
more code.
```

<a id="sym-280847"></a>

## iree_hal_device_queue_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 598 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_read(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_file_t * source_file,uint64_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,iree_hal_read_flags_t flags)
```

Комментарий исходника

```
Enqueues a file read operation that streams a segment of the |source_file|
defined by the |source_offset| and |length| into the HAL |target_buffer| at
the specified |target_offset|. The |queue_affinity| should be set to where
the target buffer will be consumed. The source file must have read permission
and the target buffer must have transfer-target usage.
```

<a id="sym-280848"></a>

## iree_hal_device_queue_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 611 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_write(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,iree_hal_file_t * target_file,uint64_t target_offset,iree_device_size_t length,iree_hal_write_flags_t flags)
```

Комментарий исходника

```
Enqueues a file write operation that streams a segment of the HAL
|source_buffer| defined by the |source_offset| and |length| into the
|target_file| at the specified |target_offset|. The |queue_affinity| should
be set to where the source buffer was produced. The source buffer must have
transfer-source usage and the target file must have write permission.
```

<a id="sym-280849"></a>

## iree_hal_device_queue_host_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 672 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_host_call(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_host_call_t call,const uint64_t args[4],iree_hal_host_call_flags_t flags)
```

Комментарий исходника

````
Enqueues a host call request.
The device will issue the host call once all waits are satisfied. Host calls
receive the signal semaphores provided and can be either synchronous (signal
inline) or asynchronous (signal at any point in the future). A non-blocking
mode is provided for unidirectional/post-style calls.

WARNING: re-entrancy is not supported. It is safe to perform semaphore
queries and signals and synchronously allocate/deallocate buffers and
resources but queue operations _may_ lead to hangs/crashes. Avoid using any
iree_hal_device_queue_* API or performing any blocking waits. If queuing is
required then bounce the call to another thread and have it performed there.

Arguments are passed without modification from the enqueue operation to the
callback. If the arguments contain pointers those must remain live until the
host call has executed.

Calls block dependent work by default. Once all waits have been satisfied the
queue will issue the call to the host with the signals provided and the host
call is responsible for either completing its work and returning OK to
automatically signal the semaphores. Note that other independent work in the
queue is allowed to progress while the host call is in-flight. Calls can be
implemented asynchronously by cloning and retaining the signal semaphores
they are provided, returning IREE_STATUS_DEFERRED, and signaling them at any
point in the future (from an async completion callback, another queue, etc).

The IREE_HAL_HOST_CALL_FLAG_NON_BLOCKING flag can be used to instead have the
queue issue the call after waits have been satisfied and then immediately
signal dependencies prior to the host call being executed. This allows post
style notifications without blocking subsequent device work and can be used
as a generic signaling mechanism.

Call lifetime in both modes:
```
BLOCKING (call responsible for signaling):
[alloc state]->[wait]->[call on host]->[signal]->[free state]
^             ^
|             |
|             Call must signal before returning
Call receives signal_semaphore_list

NON_BLOCKING (queue signals, call runs detached):
[alloc state]->[wait]->[signal]->[call on host]->[free state]
^       ^
|       |
|       Call receives empty signal_semaphore_list
Queue signals immediately
```

NOTE: host calls can be extremely expensive and result in significant
performance issues. Some implementations are not able to natively support
host calls and require emulation with poller threads and other techniques
that add non-trivial latency in device->host->device situations. Avoid host
calls if at all possible.
````

<a id="sym-280850"></a>

## iree_hal_device_queue_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 692 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_dispatch(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_dispatch_config_t config,iree_const_byte_span_t constants,const iree_hal_buffer_ref_list_t bindings,iree_hal_dispatch_flags_t flags)
```

Комментарий исходника

```
Enqueues a dispatch over a 3D grid of workgroups.
The request may execute overlapped with any other queue operations. The
executable specified must be registered for use with the device driver owning
the queue it is scheduled on.

The provided constant data and binding list will be recorded into the queue
and need not remain live beyond the call. Binding buffers will be retained by
the queue until it the operation has completed.

All provided |bindings| must be directly specified and not reference binding
table slots.

See iree_hal_command_buffer_dispatch for more information.
```

<a id="sym-280851"></a>

## iree_hal_device_queue_execute

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 724 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_execute(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_command_buffer_t * command_buffer,iree_hal_buffer_binding_table_t binding_table,iree_hal_execute_flags_t flags)
```

Комментарий исходника

```
Executes a command buffer on a device queue.
No commands will execute until the wait fence has been reached and the signal
fence will be signaled when all commands have completed. If a command buffer
is omitted this will act as a barrier.

The queue is selected based on the command buffer submitted and the
|queue_affinity|. As the number of available queues can vary the
|queue_affinity| is used to hash into the available queues for the required
categories. For example if 2 queues support transfer commands and the
affinity is 5 the resulting queue could be index hash(5)=1. The affinity can
thus be treated as just a way to indicate whether two submissions must be
placed on to the same queue. Note that the exact hashing function is
implementation dependent.

A optional binding table must be provided if the command buffer has indirect
bindings and may otherwise be `iree_hal_buffer_binding_table_empty()`. The
binding table contents will be captured during the call and need not persist
after the call returns.

The submission behavior matches Vulkan's vkQueueSubmit, with each submission
executing its command buffers in the order they are defined but allowing the
command buffers to complete out-of-order. See:
https://www.khronos.org/registry/vulkan/specs/1.2-extensions/man/html/vkQueueSubmit.html
```

<a id="sym-280852"></a>

## iree_hal_device_queue_barrier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 735 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_barrier(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_execute_flags_t flags)
```

Комментарий исходника

```
Enqueues a barrier waiting for |wait_semaphore_list| and signaling
|signal_semaphore_list| when reached.
Equivalent to iree_hal_device_queue_execute with no command buffers.
```

<a id="sym-280853"></a>

## iree_hal_device_queue_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 744 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_flush(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity)
```

Комментарий исходника

```
Flushes any locally-pending submissions in the queue.
When submitting many queue operations this can be used to eagerly flush
earlier submissions while later ones are still being constructed.
```

<a id="sym-280854"></a>

## iree_hal_device_wait_semaphores

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 765 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_wait_semaphores(iree_hal_device_t * device,iree_hal_wait_mode_t wait_mode,const iree_hal_semaphore_list_t semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Комментарий исходника

```
Blocks the caller until the semaphores reach or exceed the specified payload
values or the |timeout| elapses. All semaphores in |semaphore_list| must be
created from this device (or be imported into it).

|wait_mode| can be used to decide when the wait will proceed; whether *all*
semaphores in |semaphore_list| must be signaled or whether *any* (one or
more) can be signaled before an early return.

Returns success if the wait is successful and semaphores have been signaled
satisfying the |wait_mode|.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the |timeout| elapses without the
|wait_mode| being satisfied. Note that even on success only a subset of the
semaphores may have been signaled and each can be queried to see which ones.

Returns IREE_STATUS_ABORTED if one or more semaphores has failed. Callers can
use iree_hal_semaphore_query on the semaphores to find the ones that have
failed and get the status.
```

<a id="sym-280855"></a>

## iree_hal_device_profiling_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 794 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_profiling_begin(iree_hal_device_t * device,const iree_hal_device_profiling_options_t * options)
```

Комментарий исходника

```
Begins a profile capture on |device| with the given |options|.
This will use an implementation-defined profiling API to capture all
supported device operations until the iree_hal_device_profiling_end is
called. If the device or current build configuration do not support profiling
this method is a no-op. See implementation-specific device creation APIs and
driver module registration for more information.

WARNING: the device must be idle before calling this method. Behavior is
undefined if there are any in-flight or pending queue operations or access
from another thread while profiling is starting/stopping.

WARNING: profiling in any mode can dramatically increase overhead with some
modes being significantly more expensive in both host and device time enough
to invalidate performance numbers from other mechanisms (perf/tracy/etc).
When measuring end-to-end performance use only
IREE_HAL_DEVICE_PROFILING_MODE_QUEUE_OPERATIONS.

Examples of APIs this maps to (where supported):
- CPU: perf_event_open/close or vendor APIs
- CUDA: cuProfilerStart/cuProfilerStop
- Direct3D: PIXBeginCapture/PIXEndCapture
- Metal: [MTLCaptureManager startCapture/stopCapture]
- Vulkan: vkAcquireProfilingLockKHR/vkReleaseProfilingLockKHR +
RenderDoc StartFrameCapture/EndFrameCapture
```

<a id="sym-280856"></a>

## iree_hal_device_profiling_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 800 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_profiling_flush(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280857"></a>

## iree_hal_device_profiling_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 805 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_profiling_end(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280858"></a>

## iree_hal_device_list_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 820 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_list_allocate(iree_host_size_t capacity,iree_allocator_t host_allocator,iree_hal_device_list_t ** out_list)
```

Комментарий исходника

```
Allocates an empty device list with the given capacity.
```

<a id="sym-280859"></a>

## iree_hal_device_list_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 825 · prototype

```
IREE_API_EXPORT void iree_hal_device_list_free(iree_hal_device_list_t * list)
```

Комментарий исходника

```
Frees a device |list|.
```

<a id="sym-280860"></a>

## iree_hal_device_list_push_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 828 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_list_push_back(iree_hal_device_list_t * list,iree_hal_device_t * device)
```

Комментарий исходника

```
Pushes a |device| onto the |list| and retains it.
```

<a id="sym-280861"></a>

## iree_hal_device_list_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 834 · prototype

```
IREE_API_EXPORT iree_hal_device_t * iree_hal_device_list_at(const iree_hal_device_list_t * list,iree_host_size_t i)
```

Комментарий исходника

```
Returns the device at index |i| in the |list| or NULL if out of range.
Callers must retain the device if it's possible for the returned pointer to
live beyond the list.
```

<a id="sym-280862"></a>

## iree_hal_device_vtable_t::iree_string_view_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 844 · prototype

```
iree_hal_device_vtable_t::iree_string_view_t(IREE_API_PTR * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280863"></a>

## iree_hal_device_vtable_t::iree_allocator_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 846 · prototype

```
iree_hal_device_vtable_t::iree_allocator_t(IREE_API_PTR * host_allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-280864"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 854 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * trim)
```

Реализация для этой записи пока не установлена.

<a id="sym-280865"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 856 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * query_i64)
```

Реализация для этой записи пока не установлена.

<a id="sym-280866"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 861 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * query_capabilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-280867"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 868 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * refine_topology_edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-280868"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 872 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * assign_topology_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-280869"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 876 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * create_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-280870"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 880 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * create_command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-280871"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 887 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * create_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-280872"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 891 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * create_executable_cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-280873"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 895 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * import_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-280874"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 900 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * create_semaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-280875"></a>

## iree_hal_device_vtable_t::iree_hal_semaphore_compatibility_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 905 · prototype

```
iree_hal_device_vtable_t::iree_hal_semaphore_compatibility_t(IREE_API_PTR * query_semaphore_compatibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-280876"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 909 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_alloca)
```

Реализация для этой записи пока не установлена.

<a id="sym-280877"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 917 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_dealloca)
```

Реализация для этой записи пока не установлена.

<a id="sym-280878"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 923 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_fill)
```

Реализация для этой записи пока не установлена.

<a id="sym-280879"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 931 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_update)
```

Реализация для этой записи пока не установлена.

<a id="sym-280880"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 939 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-280881"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 947 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_read)
```

Реализация для этой записи пока не установлена.

<a id="sym-280882"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 955 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_write)
```

Реализация для этой записи пока не установлена.

<a id="sym-280883"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 963 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_host_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-280884"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 970 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_dispatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-280885"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 980 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_execute)
```

Реализация для этой записи пока не установлена.

<a id="sym-280886"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 988 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * queue_flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-280887"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 991 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * wait_semaphores)
```

Реализация для этой записи пока не установлена.

<a id="sym-280888"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 996 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * profiling_begin)
```

Реализация для этой записи пока не установлена.

<a id="sym-280889"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 999 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * profiling_flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-280890"></a>

## iree_hal_device_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 1000 · prototype

```
iree_hal_device_vtable_t::iree_status_t(IREE_API_PTR * profiling_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-280891"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 1002 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_device_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-280892"></a>

## iree_hal_device_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device.h, строка 1004 · prototype

```
IREE_API_EXPORT void iree_hal_device_destroy(iree_hal_device_t * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-280893"></a>

## iree_hal_device_group_create_from_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 50 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_group_create_from_device(iree_hal_device_t * device,iree_allocator_t host_allocator,iree_hal_device_group_t ** out_group)
```

Комментарий исходника

```
Creates a single-device group.
Equivalent to initializing a builder, adding the device, and finalizing.
```

<a id="sym-280894"></a>

## iree_hal_device_group_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 55 · prototype

```
IREE_API_EXPORT void iree_hal_device_group_retain(iree_hal_device_group_t * group)
```

Комментарий исходника

```
Retains the given |group| for the caller.
```

<a id="sym-280895"></a>

## iree_hal_device_group_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 59 · prototype

```
IREE_API_EXPORT void iree_hal_device_group_release(iree_hal_device_group_t * group)
```

Комментарий исходника

```
Releases the given |group| from the caller.
```

<a id="sym-280896"></a>

## iree_hal_device_group_device_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 64 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_device_group_device_count(const iree_hal_device_group_t * group)
```

Реализация для этой записи пока не установлена.

<a id="sym-280897"></a>

## iree_hal_device_group_device_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 69 · prototype

```
IREE_API_EXPORT iree_hal_device_t * iree_hal_device_group_device_at(const iree_hal_device_group_t * group,iree_host_size_t index)
```

Комментарий исходника

```
Returns the device at |index| in the group.
The returned pointer is valid for the lifetime of the group. Callers must
retain the device if they need it to outlive the group.
```

<a id="sym-280898"></a>

## iree_hal_device_group_topology

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 74 · prototype

```
IREE_API_EXPORT const iree_hal_topology_t * iree_hal_device_group_topology(const iree_hal_device_group_t * group)
```

Комментарий исходника

```
Returns a pointer to the immutable topology matrix.
Valid for the lifetime of the group.
```

<a id="sym-280899"></a>

## iree_hal_device_group_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 102 · prototype

```
IREE_API_EXPORT void iree_hal_device_group_builder_initialize(iree_hal_device_group_builder_t * builder)
```

Комментарий исходника

```
Initializes a device group builder. The builder should be stack-allocated.
```

<a id="sym-280900"></a>

## iree_hal_device_group_builder_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 107 · prototype

```
IREE_API_EXPORT void iree_hal_device_group_builder_deinitialize(iree_hal_device_group_builder_t * builder)
```

Комментарий исходника

```
Deinitializes a device group builder. Safe to call on an already-finalized
(zeroed) builder.
```

<a id="sym-280901"></a>

## iree_hal_device_group_builder_add_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 114 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_group_builder_add_device(iree_hal_device_group_builder_t * builder,iree_hal_device_t * device)
```

Комментарий исходника

```
Adds a |device| to the builder. Does NOT retain the device (the builder
is ephemeral). Insertion order determines topology index: the first device
added is index 0.
Returns IREE_STATUS_RESOURCE_EXHAUSTED if the builder is at max capacity.
```

<a id="sym-280902"></a>

## iree_hal_device_group_builder_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/device_group.h, строка 127 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_group_builder_finalize(iree_hal_device_group_builder_t * builder,iree_allocator_t host_allocator,iree_hal_device_group_t ** out_group)
```

Комментарий исходника

```
Builds the topology, creates the device group, and invalidates the builder.

This queries capabilities from all devices, computes base edges via
iree_hal_topology_edge_from_capabilities(), calls
iree_hal_device_refine_topology_edge() for same-driver pairs, finalizes
the topology, and pushes topology info into each device via
iree_hal_device_assign_topology_info().

The group retains all devices. The builder is zeroed after this call
(whether it succeeds or fails) and must not be reused.
```

<a id="sym-280903"></a>

## iree_hal_driver_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 59 · prototype

```
IREE_API_EXPORT void iree_hal_driver_retain(iree_hal_driver_t * driver)
```

Комментарий исходника

```
Retains the given |driver| for the caller.
```

<a id="sym-280904"></a>

## iree_hal_driver_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 62 · prototype

```
IREE_API_EXPORT void iree_hal_driver_release(iree_hal_driver_t * driver)
```

Комментарий исходника

```
Releases the given |driver| from the caller.
```

<a id="sym-280905"></a>

## iree_hal_driver_query_available_devices

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 68 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_query_available_devices(iree_hal_driver_t * driver,iree_allocator_t host_allocator,iree_host_size_t * out_device_info_count,iree_hal_device_info_t ** out_device_infos)
```

Комментарий исходника

```
Queries available devices and returns them as a list.
The provided |allocator| will be used to allocate the returned list and after
the caller is done with it |out_device_infos| must be freed with that same
allocator by the caller.
```

<a id="sym-280906"></a>

## iree_hal_driver_dump_device_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 85 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_dump_device_info(iree_hal_driver_t * driver,iree_hal_device_id_t device_id,iree_string_builder_t * builder)
```

Комментарий исходника

```
Appends detailed info about a device with the given |device_id| to |builder|.
Only IDs as queried from the driver may be used.

!!! WARNING !!!
This information may contain personally identifiable information and should
only be used for diagnostics: don't mindlessly report this in analytics.

Callers should ensure the builder is at a newline before calling and drivers
should append a trailing newline if they append any information.

Returns success whether or not any information was added to the builder;
not all drivers or devices have information.
```

<a id="sym-280907"></a>

## iree_hal_driver_create_device_by_ordinal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 96 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_create_device_by_ordinal(iree_hal_driver_t * driver,iree_host_size_t device_ordinal,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device with the given |device_ordinal| as enumerated by
iree_hal_driver_query_available_devices. The ordering of devices is driver
dependent and may vary across driver instances and processes.

Optionally takes a list of key-value parameters as defined by the device
implementation. The parameters are only used during creation and need not
remain live after the function returns.
```

<a id="sym-280908"></a>

## iree_hal_driver_create_device_by_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 111 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_create_device_by_id(iree_hal_driver_t * driver,iree_hal_device_id_t device_id,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device with the given |device_id| obtained from
iree_hal_driver_query_available_devices. The |device_id| is an opaque value
that is stable for the lifetime of the driver but not across driver instances
or across processes. Only IDs as queried from the driver may be used. If an
ID of `IREE_HAL_DEVICE_ID_DEFAULT` is provided the driver will select a
device based on heuristics, flags, the environment, or a die roll.

Optionally takes a list of key-value parameters as defined by the device
implementation. The parameters are only used during creation and need not
remain live after the function returns.
```

<a id="sym-280909"></a>

## iree_hal_driver_create_device_by_path

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 124 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_create_device_by_path(iree_hal_driver_t * driver,iree_string_view_t driver_name,iree_string_view_t device_path,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device with the given device path specifier.
The |device_path| is a driver-dependent string that identifies a particular
device or type of device. If the path is omitted the driver will select a
device based on heuristics, flags, the environment, or a die roll.

Optionally takes a list of key-value parameters as defined by the device
implementation. The parameters are only used during creation and need not
remain live after the function returns.
```

<a id="sym-280910"></a>

## iree_hal_driver_create_device_by_uri

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 138 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_create_device_by_uri(iree_hal_driver_t * driver,iree_string_view_t device_uri,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device with the given `driver://path?params` URI.
The driver specifier is required in the URI but the path and params are
optional. The path is a driver-dependent string that identifies a particular
device or type of device. If the path is omitted the driver will select a
device based on heuristics, flags, the environment, or a die roll.

This is equivalent to performing URI parsing and calling
iree_hal_driver_create_device_by_path.
```

<a id="sym-280911"></a>

## iree_hal_driver_create_default_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 145 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_create_default_device(iree_hal_driver_t * driver,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates the driver-defined "default" device.
The driver will select a device based on heuristics, flags, the environment,
or a die roll.
```

<a id="sym-280912"></a>

## iree_hal_driver_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 156 · prototype

```
iree_hal_driver_vtable_t::iree_status_t(IREE_API_PTR * query_available_devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-280913"></a>

## iree_hal_driver_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 161 · prototype

```
iree_hal_driver_vtable_t::iree_status_t(IREE_API_PTR * dump_device_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-280914"></a>

## iree_hal_driver_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 165 · prototype

```
iree_hal_driver_vtable_t::iree_status_t(IREE_API_PTR * create_device_by_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280915"></a>

## iree_hal_driver_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 169 · prototype

```
iree_hal_driver_vtable_t::iree_status_t(IREE_API_PTR * create_device_by_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-280916"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 175 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_driver_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-280917"></a>

## iree_hal_driver_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver.h, строка 177 · prototype

```
IREE_API_EXPORT void iree_hal_driver_destroy(iree_hal_driver_t * driver)
```

Реализация для этой записи пока не установлена.

<a id="sym-280918"></a>

## iree_hal_driver_factory_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 57 · prototype

```
iree_hal_driver_factory_t::iree_status_t(IREE_API_PTR * enumerate)
```

Комментарий исходника

```
Queries the list of available drivers provided by the factory, if any.
|out_driver_infos| will be populated with a *reference* to factory data
structures (such as the driver name) that callers may choose to clone if
needed.

Implementers must make their factory enumeration results immutable for the
duration they are registered, though the behavior of try_create is allowed
to change call-to-call. If a factory needs to mutate its set of enumerated
devices then it must do so by first unregistering itself and re-registering
only after the changes have been made.

Called with the driver registry lock held; may be called from any thread.
```

<a id="sym-280919"></a>

## iree_hal_driver_factory_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 70 · prototype

```
iree_hal_driver_factory_t::iree_status_t(IREE_API_PTR * try_create)
```

Комментарий исходника

```
Tries to create a driver as previously queried with enumerate.
|driver_id| is the opaque ID returned from enumeration; note that there may
be a significant amount of time between enumeration and creation and the
driver registry lock may have been release between then.

Delay-loaded drivers may still fail here if - for example - required system
resources are unavailable or permission is denied.

Called with the driver registry lock held; may be called from any thread.
```

<a id="sym-280920"></a>

## iree_hal_driver_registry_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 88 · prototype

```
IREE_API_EXPORT iree_hal_driver_registry_t * iree_hal_driver_registry_default(void)
```

Комментарий исходника

```
Returns the default per-process driver registry.
In simple applications this is usually where you want to go to register and
create drivers. More sophisticated applications that want tighter control
over the visibility of drivers to certain callers such as when dealing with
requests from multiple users may choose to allocate their own registries and
manage their lifetime as desired.
```

<a id="sym-280921"></a>

## iree_hal_driver_registry_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 96 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_registry_allocate(iree_allocator_t host_allocator,iree_hal_driver_registry_t ** out_registry)
```

Комментарий исходника

```
Allocates a driver registry that can be used to register and enumerate
HAL drivers.

Callers must free the registry with iree_hal_driver_registry_free when it is
no longer needed.
```

<a id="sym-280922"></a>

## iree_hal_driver_registry_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 101 · prototype

```
IREE_API_EXPORT void iree_hal_driver_registry_free(iree_hal_driver_registry_t * registry)
```

Комментарий исходника

```
Frees a driver registry.
All factories will be implicitly unregistered.
```

<a id="sym-280923"></a>

## iree_hal_driver_registry_register_factory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 109 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_registry_register_factory(iree_hal_driver_registry_t * registry,const iree_hal_driver_factory_t * factory)
```

Комментарий исходника

```
Registers a driver factory to serve future queries/requests for drivers.
See iree_hal_driver_registry_t for more information.

Thread-safe. The factory is not retained and must be kept alive by the caller
until it is unregistered (or the application terminates).
```

<a id="sym-280924"></a>

## iree_hal_driver_registry_unregister_factory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 121 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_registry_unregister_factory(iree_hal_driver_registry_t * registry,const iree_hal_driver_factory_t * factory)
```

Комментарий исходника

```
Unregisters a driver factory.
Unregistering a factory only prevents new drivers from being created;
existing drivers may remain live even after unregistering. Factories can
expect that no new drivers will be created via the factory after the call
returns.

Thread-safe. As the factory is not retained by the registry the caller must
release its memory (if needed) after this call returns.
```

<a id="sym-280925"></a>

## iree_hal_driver_registry_enumerate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 136 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_registry_enumerate(iree_hal_driver_registry_t * registry,iree_allocator_t host_allocator,iree_host_size_t * out_driver_info_count,iree_hal_driver_info_t ** out_driver_infos)
```

Комментарий исходника

```
Enumerates all drivers from registered factories and returns them as a list.
The provided |host_allocator| will be used to allocate the returned list and
after the caller is done with it |out_driver_infos| must be freed with that
same allocator by the caller.

The set of drivers returned should be considered the superset of those that
may be available for successful creation as it's possible that delay-loaded
drivers may fail even if they appear in this list.

Thread-safe. Note that the factory may be unregistered between the query
completing and any attempt to instantiate the driver.
```

<a id="sym-280926"></a>

## iree_hal_driver_registry_try_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 149 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_driver_registry_try_create(iree_hal_driver_registry_t * registry,iree_string_view_t driver_name,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Attempts to create a driver registered with the given canonical driver name.
Effectively enumerate + find by name + try_create if found. Factories are
searched in most-recently-added order such that it's possible to override
drivers with newer registrations when multiple factories provide the same
driver name.

Thread-safe. May block the caller if the driver is delay-loaded and needs to
perform additional loading/verification/etc before returning.
```

<a id="sym-280927"></a>

## iree_hal_create_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/driver_registry.h, строка 174 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_create_device(iree_hal_driver_registry_t * registry,iree_string_view_t device_uri,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Attempts to create a device with the given `driver://path?params` URI.
Factories are searched in most-recently-added order such that it's possible
to override drivers with newer registrations when multiple factories provide
for the same driver name.

The driver specifier is required in the URI but the path and params are
optional. The path is a driver-dependent string that identifies a particular
device or type of device. If the path is omitted the driver will select a
device based on heuristics, flags, the environment, or a die roll.

!!!! WARNING !!!!
Each call to this function may create a new driver. Drivers are generally
very expensive to create and often taint the process for its lifetime by
loading shared libraries, connecting to system resources, etc. Some drivers
may only be able to have one instance live at a time or will fail in
spectacularly nasty ways if multiple instances are used simultaneously.
If creating multiple devices then instead create a driver once and use
iree_hal_driver_create_device_by_uri to create the devices.

Thread-safe. May block the caller if the driver is delay-loaded and needs to
perform additional loading/verification/etc before returning.
```

<a id="sym-280928"></a>

## iree_hal_amdgpu_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/allocator.h, строка 24 · prototype

```
iree_status_t iree_hal_amdgpu_allocator_create(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a buffer allocator used for persistent allocations and import/export.
```

<a id="sym-280929"></a>

## iree_hal_amdgpu_logical_device_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/api.h, строка 100 · prototype

```
IREE_API_EXPORT void iree_hal_amdgpu_logical_device_options_initialize(iree_hal_amdgpu_logical_device_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to default values.
```

<a id="sym-280930"></a>

## iree_hal_amdgpu_logical_device_options_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/api.h, строка 106 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_logical_device_options_parse(iree_hal_amdgpu_logical_device_options_t * options,iree_string_pair_list_t params)
```

Комментарий исходника

```
Parses |params| and updates |options|.
String views may be set to reference strings in the original parameters and
the caller must ensure the options does not outlive the storage.
```

<a id="sym-280931"></a>

## iree_hal_amdgpu_logical_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/api.h, строка 120 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_logical_device_create(iree_string_view_t identifier,const iree_hal_amdgpu_logical_device_options_t * options,const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a AMDGPU HAL device with the given |options| and |topology|.

The provided |identifier| will be used by programs to distinguish the device
type from other HAL implementations. If compiling programs with the IREE
compiler this must match the value used by `IREE::HAL::TargetDevice`.

|options|, |libhsa|, and |topology| will be cloned into the device and need
not live beyond the call.

|out_device| must be released by the caller (see iree_hal_device_release).
```

<a id="sym-280932"></a>

## iree_hal_amdgpu_driver_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/api.h, строка 144 · prototype

```
IREE_API_EXPORT void iree_hal_amdgpu_driver_options_initialize(iree_hal_amdgpu_driver_options_t * out_options)
```

Комментарий исходника

```
Initializes the given |out_options| with default driver creation options.
```

<a id="sym-280933"></a>

## iree_hal_amdgpu_driver_options_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/api.h, строка 150 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_driver_options_parse(iree_hal_amdgpu_driver_options_t * options,iree_string_pair_list_t params)
```

Комментарий исходника

```
Parses |params| and updates |options|.
String views may be set to reference strings in the original parameters and
the caller must ensure the options does not outlive the storage.
```

<a id="sym-280934"></a>

## iree_hal_amdgpu_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/api.h, строка 161 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_driver_create(iree_string_view_t identifier,const iree_hal_amdgpu_driver_options_t * options,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a AMDGPU HAL driver with the given |options|, from which AMDGPU
devices can be enumerated and created with specific parameters.

The provided |identifier| will be used by programs to distinguish the device
type from other HAL implementations. If compiling programs with the IREE
compiler this must match the value used by IREE::HAL::TargetDevice.

|out_driver| must be released by the caller (see iree_hal_driver_release).
```

<a id="sym-280935"></a>

## iree_hal_amdgpu_external_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer.h, строка 25 · prototype

```
iree_status_t iree_hal_amdgpu_external_buffer_wrap(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,uint64_t device_ptr,iree_hal_buffer_release_callback_t release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps an external device-accessible |device_ptr| allocation in an
iree_hal_buffer_t. The |release_callback| will be issued upon release of the
last buffer reference.
```

<a id="sym-280936"></a>

## iree_hal_amdgpu_transient_buffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer.h, строка 51 · prototype

```
void iree_hal_amdgpu_transient_buffer_initialize(iree_hal_buffer_placement_t placement,iree_hal_amdgpu_device_allocation_handle_t * handle,iree_hal_buffer_release_callback_t release_callback,iree_hal_amdgpu_transient_buffer_t * out_buffer)
```

Комментарий исходника

```
Initializes a transient buffer in-place with a 0 ref count.
The owning pool must increment the ref count to 1 before returning the
buffer to users.
```

<a id="sym-280937"></a>

## iree_hal_amdgpu_transient_buffer_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer.h, строка 58 · prototype

```
void iree_hal_amdgpu_transient_buffer_deinitialize(iree_hal_amdgpu_transient_buffer_t * buffer)
```

Комментарий исходника

```
Deinitializes a transient buffer in-place assuming it has a 0 ref count.
```

<a id="sym-280938"></a>

## iree_hal_amdgpu_transient_buffer_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer.h, строка 62 · prototype

```
void iree_hal_amdgpu_transient_buffer_reset(iree_hal_amdgpu_transient_buffer_t * buffer,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length)
```

Комментарий исходника

```
Resets |buffer| to the given parameters as if it had just been allocated.
```

<a id="sym-280939"></a>

## iree_hal_amdgpu_resolve_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer.h, строка 75 · prototype

```
iree_status_t iree_hal_amdgpu_resolve_buffer(iree_hal_buffer_t * buffer,iree_hal_amdgpu_device_buffer_type_t * out_type,uint64_t * out_bits)
```

Комментарий исходника

```
Resolves a HAL buffer to a device-side type and pointer/handle.
Returns success if the buffer is of a type that can be used toll-free on any
device but does not verify the memory referenced is accessible to any
particular device.
```

<a id="sym-280940"></a>

## iree_hal_amdgpu_resolve_transient_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer.h, строка 81 · prototype

```
iree_status_t iree_hal_amdgpu_resolve_transient_buffer(iree_hal_buffer_t * buffer,iree_hal_amdgpu_device_allocation_handle_t ** out_handle)
```

Комментарий исходника

```
Resolves a HAL buffer that is required to be a transient buffer allocated via
iree_hal_device_queue_alloca. Fails if the buffer is any other type.
```

<a id="sym-280941"></a>

## iree_hal_amdgpu_buffer_pool_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 70 · prototype

```
iree_hal_amdgpu_buffer_pool_block_t * list_head iree_hal_amdgpu_buffer_pool_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
A doubly-linked list of all allocated blocks.
```

<a id="sym-280942"></a>

## iree_hal_amdgpu_buffer_pool_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 72 · prototype

```
iree_hal_amdgpu_buffer_pool_block_t * free_head iree_hal_amdgpu_buffer_pool_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
A singly-linked list of blocks that have one or more free buffer.
```

<a id="sym-280943"></a>

## iree_hal_amdgpu_buffer_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 81 · prototype

```
iree_status_t iree_hal_amdgpu_buffer_pool_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_hal_buffer_placement_t placement,iree_host_size_t block_capacity,iree_allocator_t host_allocator,hsa_amd_memory_pool_t memory_pool,iree_hal_amdgpu_buffer_pool_t * out_buffer_pool)
```

Комментарий исходника

```
Initializes |out_buffer_pool| for use. Performs no allocation.
Buffers will be usable on all GPU devices in |topology|. |placement| is used
as the base placement for all buffers but exact queues will be assigned when
buffers are acquired. Device-accessible allocation handle storage will be
allocated from |memory_pool| as needed (not the actual buffers - just
iree_hal_amdgpu_device_allocation_handle_t).
```

<a id="sym-280944"></a>

## iree_hal_amdgpu_buffer_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 90 · prototype

```
void iree_hal_amdgpu_buffer_pool_deinitialize(iree_hal_amdgpu_buffer_pool_t * buffer_pool)
```

Комментарий исходника

```
Deinitializes |buffer_pool| and releases underlying memory.
All buffers created from the pool must have been released back to it.
```

<a id="sym-280945"></a>

## iree_hal_amdgpu_buffer_pool_preallocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 94 · prototype

```
iree_status_t iree_hal_amdgpu_buffer_pool_preallocate(iree_hal_amdgpu_buffer_pool_t * buffer_pool,iree_host_size_t count)
```

Комментарий исходника

```
Preallocates |count| buffer handles and adds them to the pool free list.
```

<a id="sym-280946"></a>

## iree_hal_amdgpu_buffer_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 103 · prototype

```
iree_status_t iree_hal_amdgpu_buffer_pool_acquire(iree_hal_amdgpu_buffer_pool_t * buffer_pool,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_hal_buffer_t ** out_buffer,iree_hal_amdgpu_device_allocation_handle_t ** out_handle)
```

Комментарий исходника

```
Acquires an |allocation_size| buffer from the pool with the given |params|.
The pool must remain live until the returned |out_buffer| has been fully
recycled (ref count 0). The returned |out_handle| is the device-side handle
owned by the buffer and is provided to callers as a convenience; it can be
accessed from the buffer in the future using
iree_hal_amdgpu_resolve_transient_buffer.
```

<a id="sym-280947"></a>

## iree_hal_amdgpu_buffer_pool_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/buffer_pool.h, строка 109 · prototype

```
void iree_hal_amdgpu_buffer_pool_trim(iree_hal_amdgpu_buffer_pool_t * buffer_pool)
```

Комментарий исходника

```
Trims all blocks that have no allocated buffers.
```

<a id="sym-280948"></a>

## iree_hal_amdgpu_channel_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/channel.h, строка 18 · prototype

```
iree_status_t iree_hal_amdgpu_channel_create(iree_hal_channel_params_t params,iree_allocator_t host_allocator,iree_hal_channel_t ** out_channel)
```

Комментарий исходника

```
Creates an AMDGPU HAL collective channel using the given |params|.
```

<a id="sym-280949"></a>

## iree_hal_amdgpu_command_buffer_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/command_buffer.h, строка 120 · prototype

```
void iree_hal_amdgpu_command_buffer_options_initialize(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_hal_amdgpu_command_buffer_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to its default values.
```

<a id="sym-280950"></a>

## iree_hal_amdgpu_command_buffer_options_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/command_buffer.h, строка 128 · prototype

```
iree_status_t iree_hal_amdgpu_command_buffer_options_verify(const iree_hal_amdgpu_command_buffer_options_t * options)
```

Комментарий исходника

```
Verifies command buffer options to ensure they meet the requirements of the
devices the command buffer will be scheduled on.
```

<a id="sym-280951"></a>

## iree_hal_amdgpu_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/command_buffer.h, строка 140 · prototype

```
iree_status_t iree_hal_amdgpu_command_buffer_create(const iree_hal_amdgpu_command_buffer_options_t * options,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates an AMDGPU command buffer with the given |options| controlling how
it is recorded and prepared for execution.

Referenced data structures in the options such as block pools must remain
live for the lifetime of the command buffer.
```

<a id="sym-280952"></a>

## iree_hal_amdgpu_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/command_buffer.h, строка 146 · prototype

```
bool iree_hal_amdgpu_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a AMDGPU command buffer.
```

<a id="sym-280953"></a>

## iree_hal_amdgpu_command_buffer_query_execution_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/command_buffer.h, строка 153 · prototype

```
iree_status_t iree_hal_amdgpu_command_buffer_query_execution_state(iree_hal_command_buffer_t * command_buffer,iree_host_size_t device_ordinal,IREE_AMDGPU_DEVICE_PTR iree_hal_amdgpu_device_command_buffer_t ** out_device_command_buffer,iree_host_size_t * out_max_kernarg_capacity)
```

Комментарий исходника

```
Queries the device-side command buffer representation for the GPU device
agent with |device_ordinal| in the system topology.
|out_max_kernarg_capacity| will be set to the minimum required kernarg
reservation used by any block in the command buffer.
```

<a id="sym-280954"></a>

## iree_hal_amdgpu_device_buffer_fill_emplace_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/blit.h, строка 59 · prototype

```
iree_hsa_kernel_dispatch_packet_t * IREE_AMDGPU_RESTRICT iree_hal_amdgpu_device_buffer_fill_emplace_reserve(const iree_hal_amdgpu_device_buffer_transfer_context_t * IREE_AMDGPU_RESTRICT context,void * target_ptr,const uint64_t length,const uint64_t pattern,const uint8_t pattern_length,uint64_t * IREE_AMDGPU_RESTRICT kernarg_ptr,const uint64_t packet_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280955"></a>

## iree_hal_amdgpu_device_buffer_fill_enqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/blit.h, строка 69 · prototype

```
void iree_hal_amdgpu_device_buffer_fill_enqueue(const iree_hal_amdgpu_device_buffer_transfer_context_t * IREE_AMDGPU_RESTRICT context,void * target_ptr,const uint64_t length,const uint64_t pattern,const uint8_t pattern_length,uint64_t * IREE_AMDGPU_RESTRICT kernarg_ptr)
```

Комментарий исходника

```
Enqueues a fill dispatch packet in the target queue.
The packet will be acquired at the current write_index and the queue doorbell
will be signaled.
```

<a id="sym-280956"></a>

## iree_hal_amdgpu_device_buffer_copy_emplace_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/blit.h, строка 81 · prototype

```
iree_hsa_kernel_dispatch_packet_t * IREE_AMDGPU_RESTRICT iree_hal_amdgpu_device_buffer_copy_emplace_reserve(const iree_hal_amdgpu_device_buffer_transfer_context_t * IREE_AMDGPU_RESTRICT context,const void * source_ptr,void * target_ptr,const uint64_t length,uint64_t * IREE_AMDGPU_RESTRICT kernarg_ptr,const uint64_t packet_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-280957"></a>

## iree_hal_amdgpu_device_buffer_copy_enqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/blit.h, строка 90 · prototype

```
void iree_hal_amdgpu_device_buffer_copy_enqueue(const iree_hal_amdgpu_device_buffer_transfer_context_t * IREE_AMDGPU_RESTRICT context,const void * source_ptr,void * target_ptr,const uint64_t length,uint64_t * IREE_AMDGPU_RESTRICT kernarg_ptr)
```

Комментарий исходника

```
Enqueues a copy dispatch packet in the target queue.
The packet will be acquired at the current write_index and the queue doorbell
will be signaled.
```

<a id="sym-280958"></a>

## iree_hal_amdgpu_device_command_buffer_enqueue_next_block

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/command_buffer.h, строка 989 · prototype

```
void iree_hal_amdgpu_device_command_buffer_enqueue_next_block(iree_hal_amdgpu_device_execution_state_t * IREE_AMDGPU_RESTRICT state)
```

Комментарий исходника

```
Launches a command buffer with the given initialized execution state.
The command buffer will begin execution at the block specified in the state
and continue (possibly rescheduling itself) until a return command is
reached.

Forward progress is only guaranteed so long as the hardware scheduling queue
is not blocked (such as by waiting on the completion signal). Upon completion
the command buffer return command will enqueue the scheduler so that it can
clean up the execution state and resume processing the queue.
```

<a id="sym-280959"></a>

## iree_hal_amdgpu_device_host_client_post

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/host_client.h, строка 93 · prototype

```
void iree_hal_amdgpu_device_host_client_post(const iree_hal_amdgpu_device_host_client_t * IREE_AMDGPU_RESTRICT client,uint16_t type,uint64_t return_address,uint64_t arg0,uint64_t arg1,uint64_t arg2,uint64_t arg3,iree_hsa_signal_t completion_signal)
```

Комментарий исходника

```
Enqueues a unidirection host agent packet ("post").
Since this is device->host only operation this only uses an acquire scope
from the agent and releases to the entire system so the host agent can
observe changes. The completion signal is optional and may be
`iree_hsa_signal_null()`.

NOTE: the barrier bit is set but the host processing is (today) synchronous
with respect to other packets and generally only executes in FIFO order with
respect to what each packet may affect anyway. We could tweak this in the
future e.g. posts to flush a ringbuffer don't need to block and can be
eagerly processed. Maybe. For non-post operations we'd rely on queue barrier
packets.

NOTE: we currently use the agent dispatch packet fields as intended (mostly)
so that tooling that intercepts them can work. We don't have to, though, and
could even have custom vendor packets instead to get the most bytes out of
the channel.
```

<a id="sym-280960"></a>

## iree_hal_amdgpu_device_host_client_post_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/host_client.h, строка 100 · prototype

```
void iree_hal_amdgpu_device_host_client_post_signal(const iree_hal_amdgpu_device_host_client_t * IREE_AMDGPU_RESTRICT client,uint64_t semaphore,uint64_t payload)
```

Комментарий исходника

```
Posts a semaphore signal notification to the host.
This is only needed for external semaphores that are managed by the host.
```

<a id="sym-280961"></a>

## iree_hal_amdgpu_device_host_client_post_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/host_client.h, строка 108 · prototype

```
void iree_hal_amdgpu_device_host_client_post_release(const iree_hal_amdgpu_device_host_client_t * IREE_AMDGPU_RESTRICT client,uint64_t resource0,uint64_t resource1,uint64_t resource2,uint64_t resource3,iree_hsa_signal_t completion_signal)
```

Комментарий исходника

```
Posts a multi-resource release request to the host.
The host will call iree_hal_resource_release on each non-NULL resource
pointer provided. The optional |completion_signal| will be signaled when the
release has completed.
```

<a id="sym-280962"></a>

## iree_hal_amdgpu_device_semaphore_list_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/semaphore.h, строка 85 · function

```
size_t iree_hal_amdgpu_device_semaphore_list_size(uint16_t count)
```

AST · строки 85–89

```
87 Объявляет — iree_hal_amdgpu_device_semaphore_list_t* list = NULL;
88 Возвращает sizeof(*list) + count * sizeof(list->entries[0])
```

<a id="sym-280963"></a>

## iree_amdgpu_align

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/common.h, строка 121 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_amdgpu_align(size_t value,size_t alignment)
```

AST · строки 121–123

```
122 Возвращает (value + (alignment - 1)) & ~(alignment - 1)
```

<a id="sym-280964"></a>

## iree_amdgpu_has_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/common.h, строка 126 · function

```
bool iree_amdgpu_has_alignment(size_t value,size_t alignment)
```

AST · строки 126–128

```
127 Возвращает iree_amdgpu_align(value, alignment) == value
```

<a id="sym-280965"></a>

## iree_amdgpu_yield

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/common.h, строка 321 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_amdgpu_yield(void)
```

Передаёт управление __builtin_amdgcn_s_sleep с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 321–323

```
322 Вызывает __builtin_amdgcn_s_sleep(1)
```

<a id="sym-280966"></a>

## iree_amdgpu_yield

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/common.h, строка 327 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_amdgpu_yield(void)
```

Передаёт управление iree_thread_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–329

```
328 Вызывает iree_thread_yield()
```

<a id="sym-280967"></a>

## iree_amdgpu_memcpy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/common.h, строка 344 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_amdgpu_memcpy(void * IREE_AMDGPU_RESTRICT dst,const void * IREE_AMDGPU_RESTRICT src,size_t length)
```

AST · строки 344–350

```
347 Цикл — for (size_t i = 0; i < length; ++i)
348   Записывает в ((char*)dst)[i] значение ((const char*)src)[i]
```

<a id="sym-280968"></a>

## iree_amdgpu_memset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/common.h, строка 356 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_amdgpu_memset(void * IREE_AMDGPU_RESTRICT dst,char value,size_t length)
```

AST · строки 356–361

```
358 Цикл — for (size_t i = 0; i < length; ++i)
359   Записывает в ((char*)dst)[i] значение value
```

<a id="sym-280969"></a>

## iree_hal_amdgpu_device_mutex_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/mutex.h, строка 32 · function

```
void iree_hal_amdgpu_device_mutex_initialize(iree_hal_amdgpu_device_mutex_t * IREE_AMDGPU_RESTRICT out_mutex)
```

Границы Ctags · строки 32–36

```
34 Объявляет — uint32_t initial_value = IREE_HAL_AMDGPU_DEVICE_MUTEX_UNLOCKED;
35 Вызывает IREE_AMDGPU_SCOPED_ATOMIC_INIT(out_mutex, initial_value)
```

<a id="sym-280970"></a>

## iree_hal_amdgpu_device_mutex_lock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/mutex.h, строка 39 · function

```
void iree_hal_amdgpu_device_mutex_lock(iree_hal_amdgpu_device_mutex_t * IREE_AMDGPU_RESTRICT mutex)
```

Границы Ctags · строки 39–58

```
41 Цикл — for (;;)
43   Объявляет — uint32_t prev = IREE_HAL_AMDGPU_DEVICE_MUTEX_UNLOCKED;
44   Если (iree_amdgpu_scoped_atomic_compare_exchange_strong( mutex, &prev, IREE_HAL_AMDGPU_DEVICE_MUTEX_LOCKED, iree_amdgpu_memory_order_acquire, iree_amdgpu_memory_order_acquire, iree_amdgpu_memory_scope_system))
48     Завершает вызов без значения
51   Цикл с условием — while (iree_amdgpu_scoped_atomic_load(mutex, iree_amdgpu_memory_order_relaxed, iree_amdgpu_memory_scope_system))
55     Вызывает iree_amdgpu_yield()
```

<a id="sym-280971"></a>

## iree_hal_amdgpu_device_mutex_unlock

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/mutex.h, строка 61 · function

```
void iree_hal_amdgpu_device_mutex_unlock(iree_hal_amdgpu_device_mutex_t * IREE_AMDGPU_RESTRICT mutex)
```

Передаёт управление iree_amdgpu_scoped_atomic_store с аргументами mutex, IREE_HAL_AMDGPU_DEVICE_MUTEX_UNLOCKED, iree_amdgpu_memory_order_release, iree_amdgpu_memory_scope_system. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 61–66

```
63 Вызывает iree_amdgpu_scoped_atomic_store(mutex, IREE_HAL_AMDGPU_DEVICE_MUTEX_UNLOCKED, iree_amdgpu_memory_order_release, iree_amdgpu_memory_scope_system)
```

<a id="sym-280972"></a>

## iree_amd_make_cached_queue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 175 · function

```
iree_amd_cached_queue_t iree_amd_make_cached_queue(iree_hsa_queue_t * queue)
```

AST · строки 175–191

```
177 Объявляет — iree_amd_cached_queue_t result = { /*.base_address=*/queue->base_address, /*.size=*/queue->size, /*.reserved=*/0u, /*.doorbell_signal=*/{queue->doorbell_signal.handle}, /*.write_dispatch_id=*/ (iree_amdgpu_scoped_atomic_uint64_t*)&((iree_amd_queue_t*)queue) ->write_dispatch_id, /*.read_dispatch_id=*/ (iree_amdgpu_scoped_atomic_uint64_t*)&((iree_amd_queue_t*)queue) ->read_dispatch_id, /*.queue=*/(iree_amd_queue_t*)queue, };
190 Возвращает result
```

<a id="sym-280973"></a>

## iree_hal_amdgpu_device_global_id_x

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 772 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_global_id_x(void)
```

AST · строки 772–777

```
773 Объявляет — const uint32_t local_id = __builtin_amdgcn_workitem_id_x();
774 Объявляет — const uint32_t group_id = __builtin_amdgcn_workgroup_id_x();
775 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[0];
776 Возвращает (group_id * group_size + local_id)
```

<a id="sym-280974"></a>

## iree_hal_amdgpu_device_global_id_y

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 779 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_global_id_y(void)
```

AST · строки 779–784

```
780 Объявляет — const uint32_t local_id = __builtin_amdgcn_workitem_id_y();
781 Объявляет — const uint32_t group_id = __builtin_amdgcn_workgroup_id_y();
782 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[1];
783 Возвращает (group_id * group_size + local_id)
```

<a id="sym-280975"></a>

## iree_hal_amdgpu_device_global_id_z

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 786 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_global_id_z(void)
```

AST · строки 786–791

```
787 Объявляет — const uint32_t local_id = __builtin_amdgcn_workitem_id_z();
788 Объявляет — const uint32_t group_id = __builtin_amdgcn_workgroup_id_z();
789 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[2];
790 Возвращает (group_id * group_size + local_id)
```

<a id="sym-280976"></a>

## iree_hal_amdgpu_device_group_count_x

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 800 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_group_count_x(void)
```

AST · строки 800–805

```
801 Объявляет — const uint32_t grid_size = iree_amdgcn_dispatch_ptr()->grid_size[0];
802 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[0];
803 Объявляет — const uint32_t q = grid_size / group_size;
804 Возвращает q + (grid_size > q * group_size)
```

<a id="sym-280977"></a>

## iree_hal_amdgpu_device_group_count_y

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 807 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_group_count_y(void)
```

AST · строки 807–812

```
808 Объявляет — const uint32_t grid_size = iree_amdgcn_dispatch_ptr()->grid_size[1];
809 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[1];
810 Объявляет — const uint32_t q = grid_size / group_size;
811 Возвращает q + (grid_size > q * group_size)
```

<a id="sym-280978"></a>

## iree_hal_amdgpu_device_group_count_z

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 814 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_group_count_z(void)
```

AST · строки 814–819

```
815 Объявляет — const uint32_t grid_size = iree_amdgcn_dispatch_ptr()->grid_size[2];
816 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[2];
817 Объявляет — const uint32_t q = grid_size / group_size;
818 Возвращает q + (grid_size > q * group_size)
```

<a id="sym-280979"></a>

## iree_hal_amdgpu_device_workgroup_size_x

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 828 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_workgroup_size_x(void)
```

AST · строки 828–834

```
829 Объявляет — const uint32_t group_id = __builtin_amdgcn_workgroup_id_x();
830 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[0];
831 Объявляет — const uint32_t grid_size = iree_amdgcn_dispatch_ptr()->grid_size[0];
832 Объявляет — const uint32_t r = grid_size - group_id * group_size;
833 Возвращает (r < group_size) ? r : group_size
```

<a id="sym-280980"></a>

## iree_hal_amdgpu_device_workgroup_size_y

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 836 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_workgroup_size_y(void)
```

AST · строки 836–842

```
837 Объявляет — const uint32_t group_id = __builtin_amdgcn_workgroup_id_y();
838 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[1];
839 Объявляет — const uint32_t grid_size = iree_amdgcn_dispatch_ptr()->grid_size[1];
840 Объявляет — const uint32_t r = grid_size - group_id * group_size;
841 Возвращает (r < group_size) ? r : group_size
```

<a id="sym-280981"></a>

## iree_hal_amdgpu_device_workgroup_size_z

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 844 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_workgroup_size_z(void)
```

AST · строки 844–850

```
845 Объявляет — const uint32_t group_id = __builtin_amdgcn_workgroup_id_z();
846 Объявляет — const uint32_t group_size = iree_amdgcn_dispatch_ptr()->workgroup_size[2];
847 Объявляет — const uint32_t grid_size = iree_amdgcn_dispatch_ptr()->grid_size[2];
848 Объявляет — const uint32_t r = grid_size - group_id * group_size;
849 Возвращает (r < group_size) ? r : group_size
```

<a id="sym-280982"></a>

## iree_hal_amdgpu_device_global_linear_id_1d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 853 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_global_linear_id_1d(void)
```

AST · строки 853–857

```
854 Возвращает iree_hal_amdgpu_device_group_id_x() * iree_amdgcn_dispatch_ptr()->workgroup_size[0] + iree_hal_amdgpu_device_local_id_x()
```

<a id="sym-280983"></a>

## iree_hal_amdgpu_device_global_linear_id_2d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 860 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_global_linear_id_2d(void)
```

AST · строки 860–868

```
861 Объявляет — const size_t id_x = iree_hal_amdgpu_device_group_id_x() * iree_amdgcn_dispatch_ptr()->workgroup_size[0] + iree_hal_amdgpu_device_local_id_x();
864 Объявляет — const size_t id_y = iree_hal_amdgpu_device_group_id_y() * iree_amdgcn_dispatch_ptr()->workgroup_size[1] + iree_hal_amdgpu_device_local_id_y();
867 Возвращает id_y * iree_amdgcn_dispatch_ptr()->grid_size[0] + id_x
```

<a id="sym-280984"></a>

## iree_hal_amdgpu_device_global_linear_id_3d

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 871 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE size_t iree_hal_amdgpu_device_global_linear_id_3d(void)
```

AST · строки 871–884

```
872 Объявляет — const size_t id_x = iree_hal_amdgpu_device_group_id_x() * iree_amdgcn_dispatch_ptr()->workgroup_size[0] + iree_hal_amdgpu_device_local_id_x();
875 Объявляет — const size_t id_y = iree_hal_amdgpu_device_group_id_y() * iree_amdgcn_dispatch_ptr()->workgroup_size[1] + iree_hal_amdgpu_device_local_id_y();
878 Объявляет — const size_t id_z = iree_hal_amdgpu_device_group_id_z() * iree_amdgcn_dispatch_ptr()->workgroup_size[2] + iree_hal_amdgpu_device_local_id_z();
881 Возвращает (id_z * iree_amdgcn_dispatch_ptr()->grid_size[1] + id_y) * iree_amdgcn_dispatch_ptr()->grid_size[0] + id_x
```

<a id="sym-280985"></a>

## iree_hsa_queue_load_read_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 898 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE uint64_t iree_hsa_queue_load_read_index(const iree_amd_cached_queue_t * IREE_AMDGPU_RESTRICT queue,iree_amdgpu_memory_order_t memory_order)
```

Возвращает результат iree_amdgpu_scoped_atomic_load с аргументами queue->read_dispatch_id, memory_order, iree_amdgpu_memory_scope_system. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–903

```
901 Возвращает iree_amdgpu_scoped_atomic_load(queue->read_dispatch_id, memory_order, iree_amdgpu_memory_scope_system)
```

<a id="sym-280986"></a>

## iree_hsa_queue_store_read_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 906 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_queue_store_read_index(const iree_amd_cached_queue_t * IREE_AMDGPU_RESTRICT queue,uint64_t value,iree_amdgpu_memory_order_t memory_order)
```

Передаёт управление iree_amdgpu_scoped_atomic_store с аргументами queue->read_dispatch_id, value, memory_order, iree_amdgpu_memory_scope_system. Сам вызов записан как отдельная инструкция.

AST · строки 906–911

```
909 Вызывает iree_amdgpu_scoped_atomic_store(queue->read_dispatch_id, value, memory_order, iree_amdgpu_memory_scope_system)
```

<a id="sym-280987"></a>

## iree_hsa_queue_load_write_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 914 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE uint64_t iree_hsa_queue_load_write_index(const iree_amd_cached_queue_t * IREE_AMDGPU_RESTRICT queue,iree_amdgpu_memory_order_t memory_order)
```

Возвращает результат iree_amdgpu_scoped_atomic_load с аргументами queue->write_dispatch_id, memory_order, iree_amdgpu_memory_scope_system. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–919

```
917 Возвращает iree_amdgpu_scoped_atomic_load(queue->write_dispatch_id, memory_order, iree_amdgpu_memory_scope_system)
```

<a id="sym-280988"></a>

## iree_hsa_queue_add_write_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 922 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE uint64_t iree_hsa_queue_add_write_index(const iree_amd_cached_queue_t * IREE_AMDGPU_RESTRICT queue,uint64_t value,iree_amdgpu_memory_order_t memory_order)
```

Возвращает результат iree_amdgpu_scoped_atomic_fetch_add с аргументами queue->write_dispatch_id, value, memory_order, iree_amdgpu_memory_scope_system. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–928

```
925 Возвращает iree_amdgpu_scoped_atomic_fetch_add(queue->write_dispatch_id, value, memory_order, iree_amdgpu_memory_scope_system)
```

<a id="sym-280989"></a>

## iree_hsa_queue_cas_write_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 931 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE uint64_t iree_hsa_queue_cas_write_index(const iree_amd_cached_queue_t * IREE_AMDGPU_RESTRICT queue,uint64_t expected,uint64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 931–940

```
935 Объявляет — uint64_t e = expected;
936 Вызывает iree_amdgpu_scoped_atomic_compare_exchange_strong( queue->write_dispatch_id, &e, value, memory_order, iree_amdgpu_memory_order_relaxed, iree_amdgpu_memory_scope_system)
939 Возвращает e
```

<a id="sym-280990"></a>

## iree_hsa_queue_store_write_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/queue.h, строка 943 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_queue_store_write_index(const iree_amd_cached_queue_t * IREE_AMDGPU_RESTRICT queue,uint64_t value,iree_amdgpu_memory_order_t memory_order)
```

Передаёт управление iree_amdgpu_scoped_atomic_store с аргументами queue->write_dispatch_id, value, memory_order, iree_amdgpu_memory_scope_system. Сам вызов записан как отдельная инструкция.

AST · строки 943–948

```
946 Вызывает iree_amdgpu_scoped_atomic_store(queue->write_dispatch_id, value, memory_order, iree_amdgpu_memory_scope_system)
```

<a id="sym-280991"></a>

## iree_hsa_evaluate_signal_condition

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 165 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE bool iree_hsa_evaluate_signal_condition(iree_hsa_signal_condition32_t condition,iree_hsa_signal_value_t current_value,iree_hsa_signal_value_t desired_value)
```

AST · строки 165–179

```
168 Выбор ветви — switch (condition)
169   Ветка default
170   Ветка IREE_HSA_SIGNAL_CONDITION_EQ
171     Возвращает current_value == desired_value
172   Ветка IREE_HSA_SIGNAL_CONDITION_NE
173     Возвращает current_value != desired_value
174   Ветка IREE_HSA_SIGNAL_CONDITION_LT
175     Возвращает current_value < desired_value
176   Ветка IREE_HSA_SIGNAL_CONDITION_GTE
177     Возвращает current_value >= desired_value
```

<a id="sym-280992"></a>

## iree_hsa_signal_update_mailbox

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 191 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_update_mailbox(const iree_amd_signal_t * IREE_AMDGPU_RESTRICT signal)
```

AST · строки 191–203

```
193 Объявляет — iree_amdgpu_scoped_atomic_uint64_t* mailbox = (iree_amdgpu_scoped_atomic_uint64_t*)signal->event_mailbox_ptr;
195 Если (mailbox)
196   Объявляет — const uint32_t event_id = signal->event_id;
197   Вызывает iree_amdgpu_scoped_atomic_store(mailbox, event_id, iree_amdgpu_memory_order_release, iree_amdgpu_memory_scope_system)
200   Вызывает __builtin_amdgcn_s_sendmsg(1 | (0 << 4), __builtin_amdgcn_readfirstlane(event_id) & 0xFF)
```

<a id="sym-280993"></a>

## iree_hsa_signal_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 205 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE int64_t iree_hsa_signal_load(const iree_hsa_signal_t signal,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 205–211

```
207 Объявляет — const iree_amd_signal_t* s = (const iree_amd_signal_t*)signal.handle;
208 Возвращает iree_amdgpu_scoped_atomic_load( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, memory_order, iree_amdgpu_memory_scope_system)
```

<a id="sym-280994"></a>

## iree_hsa_signal_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 213 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_add(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 213–221

```
216 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
217 Вызывает iree_amdgpu_scoped_atomic_fetch_add( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system)
220 Вызывает iree_hsa_signal_update_mailbox(s)
```

<a id="sym-280995"></a>

## iree_hsa_signal_and

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 223 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_and(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 223–231

```
226 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
227 Вызывает iree_amdgpu_scoped_atomic_fetch_and( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system)
230 Вызывает iree_hsa_signal_update_mailbox(s)
```

<a id="sym-280996"></a>

## iree_hsa_signal_or

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 233 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_or(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 233–241

```
236 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
237 Вызывает iree_amdgpu_scoped_atomic_fetch_or( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system)
240 Вызывает iree_hsa_signal_update_mailbox(s)
```

<a id="sym-280997"></a>

## iree_hsa_signal_xor

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 243 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_xor(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 243–251

```
246 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
247 Вызывает iree_amdgpu_scoped_atomic_fetch_xor( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system)
250 Вызывает iree_hsa_signal_update_mailbox(s)
```

<a id="sym-280998"></a>

## iree_hsa_signal_exchange

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 254 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE int64_t iree_hsa_signal_exchange(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 254–262

```
256 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
257 Объявляет — int64_t existing = iree_amdgpu_scoped_atomic_exchange( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system);
260 Вызывает iree_hsa_signal_update_mailbox(s)
261 Возвращает existing
```

<a id="sym-280999"></a>

## iree_hsa_signal_subtract

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 264 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_subtract(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 264–272

```
267 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
268 Вызывает iree_amdgpu_scoped_atomic_fetch_sub( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system)
271 Вызывает iree_hsa_signal_update_mailbox(s)
```

<a id="sym-281000"></a>

## iree_hsa_signal_cas

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 275 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE int64_t iree_hsa_signal_cas(iree_hsa_signal_t signal,int64_t expected,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 275–286

```
277 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
278 Объявляет — int64_t existing = expected;
279 Если (iree_amdgpu_scoped_atomic_compare_exchange_strong( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, &existing, value, memory_order, iree_amdgpu_memory_order_relaxed, iree_amdgpu_memory_scope_system))
283   Вызывает iree_hsa_signal_update_mailbox(s)
285 Возвращает existing
```

